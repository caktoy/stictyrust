// Suppresses the console window that Windows otherwise always opens
// alongside a Rust binary (the default "console" subsystem). Only applied
// in release builds, so `println!`/`dbg!` output is still visible while
// developing with `cargo tauri dev` / debug builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod note;
mod settings;
mod tray;

use std::sync::Arc;
use std::time::Duration;

use tauri::Manager;

pub use note::Store;
pub type SharedStore = Arc<Store>;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app data dir");
            let notes_file = app_data_dir.join("notes.json");

            let store: SharedStore = Arc::new(note::Store::load(notes_file));
            app.manage(store.clone());

            let settings_file = app_data_dir.join("settings.json");
            let settings_store: commands::SharedSettings =
                Arc::new(settings::SettingsStore::load(settings_file));
            app.manage(settings_store);

            // Background autosave loop: flushes dirty changes (typing,
            // dragging, resizing) to disk roughly once a second instead of
            // on every single event.
            let bg_store = store.clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_millis(800));
                bg_store.save_if_dirty();
            });

            // Restore previously open notes, or create a friendly first note
            // on a brand-new install.
            let existing: Vec<note::Note> = store.notes.lock().unwrap().clone();
            if existing.is_empty() {
                let mut welcome = note::Note::new(140.0, 140.0, note::PALETTE[0].to_string());
                welcome.content =
                    "Welcome to StictyRust! ✨\n\nRight-click the tray icon to create a new note.".into();
                store.notes.lock().unwrap().push(welcome.clone());
                store.save_now();
                commands::open_note_window(app.handle(), &welcome)?;
            } else {
                for note in existing {
                    commands::open_note_window(app.handle(), &note)?;
                }
            }

            tray::build_tray(app.handle())?;
            commands::ensure_context_menu_window(app.handle())?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_palette,
            commands::get_note,
            commands::get_settings,
            commands::create_note,
            commands::hide_note,
            commands::delete_note,
            commands::update_content,
            commands::update_color,
            commands::toggle_pin,
            commands::open_context_menu,
            commands::close_context_menu,
            commands::relay_note_action,
            commands::toggle_dark_mode,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app_handle, event| {
            if let tauri::RunEvent::ExitRequested { api, .. } = event {
                // Keep running in the tray even if every note window is closed.
                let state: tauri::State<SharedStore> = app_handle.state();
                state.save_now();
                api.prevent_exit();
            }
        });
}
