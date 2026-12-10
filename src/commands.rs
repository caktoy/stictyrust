use std::sync::Arc;

use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};

use crate::note::{Note, Store, PALETTE};
use crate::settings::{Settings, SettingsStore};

pub type SharedStore = Arc<Store>;
pub type SharedSettings = Arc<SettingsStore>;

const CTX_MENU_LABEL: &str = "ctxmenu";
const CTX_MENU_WIDTH: f64 = 196.0;
const CTX_MENU_HEIGHT: f64 = 392.0;

/// Figure out a cascading screen position so new notes don't stack exactly
/// on top of each other.
fn next_position(existing: usize) -> (f64, f64) {
    let step = 28.0;
    let base_x = 120.0;
    let base_y = 120.0;
    let slot = (existing % 8) as f64;
    (base_x + slot * step, base_y + slot * step)
}

/// Opens (or re-opens) the OS window for a given note and wires up
/// persistence of its position/size/close behaviour.
pub fn open_note_window(app: &AppHandle, note: &Note) -> tauri::Result<()> {
    if app.get_webview_window(&note.id).is_some() {
        return Ok(());
    }

    let window = WebviewWindowBuilder::new(app, note.id.clone(), WebviewUrl::App("index.html".into()))
        .title("StictyRust")
        .inner_size(note.width, note.height)
        .min_inner_size(180.0, 160.0)
        .position(note.x, note.y)
        .decorations(false)
        .transparent(true)
        .shadow(true)
        .resizable(true)
        .always_on_top(note.pinned)
        .skip_taskbar(false)
        .visible(true)
        .build()?;

    let app_handle = app.clone();
    let label = note.id.clone();
    let window_for_events = window.clone();
    window.on_window_event(move |event| {
        let state: State<SharedStore> = app_handle.state();
        match event {
            WindowEvent::Moved(pos) => {
                if let Ok(mut notes) = state.notes.lock() {
                    if let Some(n) = notes.iter_mut().find(|n| n.id == label) {
                        n.x = pos.x as f64;
                        n.y = pos.y as f64;
                    }
                }
                state.mark_dirty();
            }
            WindowEvent::Resized(size) => {
                if let Ok(mut notes) = state.notes.lock() {
                    if let Some(n) = notes.iter_mut().find(|n| n.id == label) {
                        n.width = size.width as f64;
                        n.height = size.height as f64;
                    }
                }
                state.mark_dirty();
            }
            WindowEvent::CloseRequested { api, .. } => {
                // Closing (header button, Alt+F4, taskbar close) only hides
                // the note now. Deleting its data is a separate, explicit
                // action (context menu / tray "Delete Note").
                api.prevent_close();
                let _ = window_for_events.hide();
                crate::tray::refresh_tray_menu(&app_handle);
            }
            _ => {}
        }
    });

    Ok(())
}

#[tauri::command]
pub fn get_palette() -> Vec<&'static str> {
    PALETTE.to_vec()
}

#[tauri::command]
pub fn get_note(id: String, state: State<SharedStore>) -> Option<Note> {
    state.notes.lock().unwrap().iter().find(|n| n.id == id).cloned()
}

#[tauri::command]
pub fn get_settings(state: State<SharedSettings>) -> Settings {
    state.get()
}

#[tauri::command]
pub async fn create_note(app: AppHandle, state: State<'_, SharedStore>) -> Result<Note, String> {
    let count = state.notes.lock().unwrap().len();
    let (x, y) = next_position(count);
    let color = PALETTE[count % PALETTE.len()].to_string();
    let note = Note::new(x, y, color);

    state.notes.lock().unwrap().push(note.clone());
    state.save_now();

    open_note_window(&app, &note).map_err(|e| e.to_string())?;
    crate::tray::refresh_tray_menu(&app);
    Ok(note)
}

/// Hides a note window without touching its saved data. This is what the
/// note's own close (✕) button calls.
#[tauri::command]
pub fn hide_note(id: String, app: AppHandle) {
    if let Some(window) = app.get_webview_window(&id) {
        let _ = window.hide();
    }
    crate::tray::refresh_tray_menu(&app);
}

/// Permanently deletes a note's data and closes its window if open. This is
/// the explicit, deliberate delete action (context menu / tray "Delete Note"),
/// separate from simply hiding a note.
#[tauri::command]
pub fn delete_note(id: String, app: AppHandle, state: State<SharedStore>) -> Result<(), String> {
    state.notes.lock().unwrap().retain(|n| n.id != id);
    state.save_now();
    if let Some(window) = app.get_webview_window(&id) {
        let _ = window.destroy();
    }
    crate::tray::refresh_tray_menu(&app);
    Ok(())
}

#[tauri::command]
pub fn update_content(id: String, content: String, state: State<SharedStore>) {
    if let Ok(mut notes) = state.notes.lock() {
        if let Some(n) = notes.iter_mut().find(|n| n.id == id) {
            n.content = content;
        }
    }
    state.mark_dirty();
}

#[tauri::command]
pub fn update_color(id: String, color: String, state: State<SharedStore>) {
    if let Ok(mut notes) = state.notes.lock() {
        if let Some(n) = notes.iter_mut().find(|n| n.id == id) {
            n.color = color;
        }
    }
    state.save_now();
}

#[tauri::command]
pub fn toggle_pin(id: String, app: AppHandle, state: State<SharedStore>) -> Result<bool, String> {
    let pinned = {
        let mut notes = state.notes.lock().unwrap();
        let n = notes
            .iter_mut()
            .find(|n| n.id == id)
            .ok_or_else(|| "note not found".to_string())?;
        n.pinned = !n.pinned;
        n.pinned
    };
    state.save_now();
    if let Some(window) = app.get_webview_window(&id) {
        let _ = window.set_always_on_top(pinned);
    }
    Ok(pinned)
}

/// Creates the floating context-menu window once, hidden, so opening it on
/// a right-click is just a reposition + show instead of spinning up a brand
/// new WebView2 instance every time (that creation cost is what made the
/// menu feel laggy compared to a native one). Safe to call repeatedly.
pub fn ensure_context_menu_window(app: &AppHandle) -> tauri::Result<()> {
    if app.get_webview_window(CTX_MENU_LABEL).is_some() {
        return Ok(());
    }

    WebviewWindowBuilder::new(app, CTX_MENU_LABEL, WebviewUrl::App("ctxmenu.html".into()))
        .inner_size(CTX_MENU_WIDTH, CTX_MENU_HEIGHT)
        .position(-10000.0, -10000.0)
        .decorations(false)
        .transparent(true)
        .shadow(true)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .focused(false)
        .build()?;

    Ok(())
}

/// Opens the floating right-click menu: its own small, undecorated,
/// always-on-top OS window positioned at the cursor. It deliberately is NOT
/// a DOM overlay inside the note's own page: a note window can be smaller
/// than the menu's content, and an in-page overlay can never render outside
/// its own window's physical bounds. A separate window has no such limit.
/// The window itself is created once (see `ensure_context_menu_window`) and
/// reused on every open — only its position and target note change.
#[tauri::command]
pub async fn open_context_menu(app: AppHandle, note_id: String, x: f64, y: f64) -> Result<(), String> {
    ensure_context_menu_window(&app).map_err(|e| e.to_string())?;
    let window = app
        .get_webview_window(CTX_MENU_LABEL)
        .ok_or_else(|| "context menu window missing".to_string())?;

    let mut px = x;
    let mut py = y;

    if let Ok(Some(monitor)) = app.primary_monitor() {
        let scale = monitor.scale_factor();
        let pos = monitor.position();
        let size = monitor.size();
        let mon_x = pos.x as f64 / scale;
        let mon_y = pos.y as f64 / scale;
        let mon_w = size.width as f64 / scale;
        let mon_h = size.height as f64 / scale;
        px = px.min(mon_x + mon_w - CTX_MENU_WIDTH).max(mon_x);
        py = py.min(mon_y + mon_h - CTX_MENU_HEIGHT).max(mon_y);
    }

    window
        .set_position(tauri::LogicalPosition::new(px, py))
        .map_err(|e| e.to_string())?;
    window.emit("show-menu", &note_id).map_err(|e| e.to_string())?;
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn close_context_menu(app: AppHandle) {
    if let Some(w) = app.get_webview_window(CTX_MENU_LABEL) {
        let _ = w.hide();
    }
}

/// Forwards a menu action picked in the floating context-menu window back
/// to the note window it was opened for, since that's where the live text
/// selection/editable content actually lives.
#[tauri::command]
pub fn relay_note_action(app: AppHandle, note_id: String, action: String, payload: Option<String>) {
    let _ = app.emit_to(
        note_id.as_str(),
        "note-action",
        serde_json::json!({ "action": action, "payload": payload }),
    );
}

/// Dark mode is a global, app-wide setting (not per-note), so flipping it
/// updates the shared settings file, broadcasts to every open note window,
/// and refreshes the tray's own checkbox to match.
#[tauri::command]
pub fn toggle_dark_mode(app: AppHandle, settings: State<SharedSettings>) -> bool {
    let new_value = !settings.get().dark_mode;
    settings.set_dark_mode(new_value);
    let _ = app.emit("theme-changed", new_value);
    crate::tray::refresh_tray_menu(&app);
    new_value
}
