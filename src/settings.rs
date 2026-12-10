use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Settings {
    pub dark_mode: bool,
}

/// Small sibling store (separate from notes.json) for app-wide preferences.
pub struct SettingsStore {
    inner: Mutex<Settings>,
    file_path: PathBuf,
}

impl SettingsStore {
    pub fn load(file_path: PathBuf) -> Self {
        let settings = fs::read_to_string(&file_path)
            .ok()
            .and_then(|text| serde_json::from_str::<Settings>(&text).ok())
            .unwrap_or_default();
        Self {
            inner: Mutex::new(settings),
            file_path,
        }
    }

    pub fn get(&self) -> Settings {
        self.inner.lock().unwrap().clone()
    }

    pub fn set_dark_mode(&self, value: bool) {
        self.inner.lock().unwrap().dark_mode = value;
        self.save();
    }

    fn save(&self) {
        let settings = self.inner.lock().unwrap();
        if let Some(parent) = self.file_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(&*settings) {
            let _ = fs::write(&self.file_path, json);
        }
    }
}
