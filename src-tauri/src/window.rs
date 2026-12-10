use crate::model::WindowSettings;
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager};

pub fn apply_initial(app: &AppHandle, settings: &WindowSettings) {
    let Some(window) = app.get_webview_window("character") else {
        return;
    };
    let _ = window.set_size(LogicalSize::new(
        settings.width as f64,
        settings.height as f64,
    ));
    let _ = window.set_always_on_top(settings.always_on_top);
    if let Err(err) = window.set_ignore_cursor_events(settings.click_through) {
        if settings.click_through {
            eprintln!("[png-nes] click-through is not supported here: {err}");
        }
    }
    if let (Some(x), Some(y)) = (settings.x, settings.y) {
        let _ = window.set_position(LogicalPosition::new(x as f64, y as f64));
    }
}

pub fn apply_diff(app: &AppHandle, old: &WindowSettings, new: &WindowSettings) {
    let Some(window) = app.get_webview_window("character") else {
        return;
    };
    if old.width != new.width || old.height != new.height {
        let _ = window.set_size(LogicalSize::new(new.width as f64, new.height as f64));
    }
    if old.always_on_top != new.always_on_top {
        let _ = window.set_always_on_top(new.always_on_top);
    }
    if old.click_through != new.click_through {
        if let Err(err) = window.set_ignore_cursor_events(new.click_through) {
            eprintln!("[png-nes] click-through is not supported here: {err}");
        }
    }
    if old.x != new.x || old.y != new.y {
        if let (Some(x), Some(y)) = (new.x, new.y) {
            let _ = window.set_position(LogicalPosition::new(x as f64, y as f64));
        }
    }
}

pub fn show_character(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("character") {
        let _ = window.show();
    }
}

pub fn hide_character(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("character") {
        let _ = window.hide();
    }
}

pub fn toggle_character(app: &AppHandle) -> Result<bool, String> {
    let window = app
        .get_webview_window("character")
        .ok_or_else(|| "character window not found".to_string())?;
    let visible = window.is_visible().unwrap_or(true);
    if visible {
        window.hide().map_err(|e| e.to_string())?;
    } else {
        window.show().map_err(|e| e.to_string())?;
    }
    Ok(!visible)
}

pub fn open_settings(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("settings") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}
