use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// Default sticky-note colors, pastel + modern.
pub const PALETTE: [&str; 6] = [
    "#FFF59D", // yellow
    "#FFCCBC", // peach
    "#C8E6C9", // mint
    "#B3E5FC", // sky blue
    "#D1C4E9", // lavender
    "#F8BBD0", // pink
];

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Note {
    pub id: String,
    pub content: String,
    pub color: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub pinned: bool,
}

impl Note {
    pub fn new(x: f64, y: f64, color: String) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            content: String::new(),
            color,
            x,
            y,
            width: 260.0,
            height: 260.0,
            pinned: false,
        }
    }
}

/// In-memory store backed by a JSON file on disk, with a dirty flag so that
/// frequent updates (typing, dragging, resizing) don't hammer the disk.
pub struct Store {
    pub notes: Mutex<Vec<Note>>,
    pub dirty: AtomicBool,
    pub file_path: PathBuf,
}

impl Store {
    pub fn load(file_path: PathBuf) -> Self {
        let notes = fs::read_to_string(&file_path)
            .ok()
            .and_then(|text| serde_json::from_str::<Vec<Note>>(&text).ok())
            .unwrap_or_default();

        Self {
            notes: Mutex::new(notes),
            dirty: AtomicBool::new(false),
            file_path,
        }
    }

    pub fn mark_dirty(&self) {
        self.dirty.store(true, Ordering::Relaxed);
    }

    pub fn save_if_dirty(&self) {
        if self
            .dirty
            .compare_exchange(true, false, Ordering::Relaxed, Ordering::Relaxed)
            .is_ok()
        {
            self.save_now();
        }
    }

    pub fn save_now(&self) {
        let notes = self.notes.lock().unwrap();
        if let Some(parent) = self.file_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(&*notes) {
            let _ = fs::write(&self.file_path, json);
        }
    }
}
