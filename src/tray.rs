use std::sync::Arc;

use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};
use tauri_plugin_autostart::ManagerExt;

use crate::commands::{SharedSettings, SharedStore};
use crate::note::Note;

const TRAY_ID: &str = "main-tray";

/// Strips HTML tags for a short, readable preview in tray menu labels.
fn strip_html(input: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in input.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}

fn note_label(note: &Note) -> String {
    let text = strip_html(&note.content);
    let trimmed = text.trim();
    if trimmed.is_empty() {
        "Untitled note".to_string()
    } else {
        let preview: String = trimmed.chars().take(28).collect();
        if trimmed.chars().count() > 28 {
            format!("{preview}…")
        } else {
            preview
        }
    }
}

fn build_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let store: tauri::State<SharedStore> = app.state();
    let notes = store.notes.lock().unwrap().clone();

    let settings: tauri::State<SharedSettings> = app.state();
    let dark_mode = settings.get().dark_mode;
    let autostart_enabled = app.autolaunch().is_enabled().unwrap_or(false);

    let new_note = MenuItem::with_id(app, "new_note", "New Note", true, None::<&str>)?;
    let show_all = MenuItem::with_id(app, "show_all", "Show All Notes", true, None::<&str>)?;
    let hide_all = MenuItem::with_id(app, "hide_all", "Hide All Notes", true, None::<&str>)?;

    // "Notes": one checkable entry per note to show/hide it individually.
    let notes_submenu = if notes.is_empty() {
        let placeholder = MenuItem::with_id(app, "no_notes", "No notes yet", false, None::<&str>)?;
        Submenu::with_items(app, "Notes", true, &[&placeholder])?
    } else {
        let mut items: Vec<CheckMenuItem<Wry>> = Vec::new();
        for note in &notes {
            let visible = app
                .get_webview_window(&note.id)
                .map(|w| w.is_visible().unwrap_or(false))
                .unwrap_or(false);
            items.push(CheckMenuItem::with_id(
                app,
                format!("show_note:{}", note.id),
                note_label(note),
                true,
                visible,
                None::<&str>,
            )?);
        }
        let refs: Vec<&dyn IsMenuItem<Wry>> = items.iter().map(|i| i as &dyn IsMenuItem<Wry>).collect();
        Submenu::with_items(app, "Notes", true, &refs)?
    };

    // "Delete Note": permanently removes the chosen note (separate from hide).
    let delete_submenu = if notes.is_empty() {
        let placeholder = MenuItem::with_id(app, "no_notes_delete", "No notes yet", false, None::<&str>)?;
        Submenu::with_items(app, "Delete Note", true, &[&placeholder])?
    } else {
        let mut items: Vec<MenuItem<Wry>> = Vec::new();
        for note in &notes {
            items.push(MenuItem::with_id(
                app,
                format!("delete_note:{}", note.id),
                note_label(note),
                true,
                None::<&str>,
            )?);
        }
        let refs: Vec<&dyn IsMenuItem<Wry>> = items.iter().map(|i| i as &dyn IsMenuItem<Wry>).collect();
        Submenu::with_items(app, "Delete Note", true, &refs)?
    };

    let autostart = CheckMenuItem::with_id(
        app,
        "autostart",
        "Launch at startup",
        true,
        autostart_enabled,
        None::<&str>,
    )?;
    let dark = CheckMenuItem::with_id(app, "dark_mode", "Dark appearance", true, dark_mode, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

    Menu::with_items(
        app,
        &[
            &new_note,
            &show_all,
            &hide_all,
            &PredefinedMenuItem::separator(app)?,
            &notes_submenu,
            &delete_submenu,
            &PredefinedMenuItem::separator(app)?,
            &autostart,
            &dark,
            &PredefinedMenuItem::separator(app)?,
            &quit,
        ],
    )
}

/// Rebuilds the tray menu so it reflects the current notes/settings. Call
/// this after any change that should be visible next time the menu opens.
pub fn refresh_tray_menu(app: &AppHandle) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        if let Ok(menu) = build_menu(app) {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

pub fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let menu = build_menu(app)?;

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(app.default_window_icon().cloned().unwrap())
        .menu(&menu)
        .tooltip("StictyRust")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let id = event.id.as_ref();

            if let Some(note_id) = id.strip_prefix("show_note:") {
                if let Some(window) = app.get_webview_window(note_id) {
                    if window.is_visible().unwrap_or(false) {
                        let _ = window.hide();
                    } else {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
                refresh_tray_menu(app);
                return;
            }

            if let Some(note_id) = id.strip_prefix("delete_note:") {
                let state: tauri::State<SharedStore> = app.state();
                let _ = crate::commands::delete_note(note_id.to_string(), app.clone(), state);
                return;
            }

            match id {
                "new_note" => {
                    let state: tauri::State<SharedStore> = app.state();
                    let count = state.notes.lock().unwrap().len();
                    let (x, y) = (
                        120.0 + (count % 8) as f64 * 28.0,
                        120.0 + (count % 8) as f64 * 28.0,
                    );
                    let color = crate::note::PALETTE[count % crate::note::PALETTE.len()].to_string();
                    let note = Note::new(x, y, color);
                    state.notes.lock().unwrap().push(note.clone());
                    state.save_now();
                    let _ = crate::commands::open_note_window(app, &note);
                    refresh_tray_menu(app);
                }
                "show_all" => {
                    for (_, window) in app.webview_windows() {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                    refresh_tray_menu(app);
                }
                "hide_all" => {
                    for (_, window) in app.webview_windows() {
                        let _ = window.hide();
                    }
                    refresh_tray_menu(app);
                }
                "autostart" => {
                    let auto = app.autolaunch();
                    let now_enabled = auto.is_enabled().unwrap_or(false);
                    let _ = if now_enabled { auto.disable() } else { auto.enable() };
                }
                "dark_mode" => {
                    let settings: tauri::State<SharedSettings> = app.state();
                    let new_value = !settings.get().dark_mode;
                    settings.set_dark_mode(new_value);
                    let _ = app.emit("theme-changed", new_value);
                    refresh_tray_menu(app);
                }
                "quit" => {
                    let state: tauri::State<SharedStore> = app.state();
                    state.save_now();
                    app.exit(0);
                }
                _ => {}
            }
        })
        .on_tray_icon_event(|tray, event| {
            // Only react to a LEFT click here. Matching any button (including
            // right-click) used to steal focus right as the native context
            // menu opened, which made Windows dismiss it instantly.
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                let windows = app.webview_windows();
                let any_visible = windows.values().any(|w| w.is_visible().unwrap_or(false));

                if windows.is_empty() {
                    let state: tauri::State<SharedStore> = app.state();
                    let count = state.notes.lock().unwrap().len();
                    let color = crate::note::PALETTE[count % crate::note::PALETTE.len()].to_string();
                    let note = Note::new(130.0, 130.0, color);
                    state.notes.lock().unwrap().push(note.clone());
                    state.save_now();
                    let _ = crate::commands::open_note_window(app, &note);
                    refresh_tray_menu(app);
                } else if any_visible {
                    for (_, window) in windows {
                        let _ = window.hide();
                    }
                } else {
                    for (_, window) in windows {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
            }
        })
        .build(app)?;

    Ok(())
}

// keep Arc import used even if unused directly here on some builds
#[allow(dead_code)]
fn _touch(_a: Arc<()>) {}
