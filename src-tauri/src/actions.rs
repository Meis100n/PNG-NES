use crate::util::lock;
use crate::{window, AppState};
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::Shortcut;

pub fn on_hotkey(app: &AppHandle, shortcut: &Shortcut) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let normalized = shortcut.to_string();
    let action = lock(&state.hotkey_map)
        .iter()
        .find(|(value, _)| value == &normalized)
        .map(|(_, action)| action.clone());
    if let Some(action) = action {
        if let Err(err) = dispatch(app, &action) {
            eprintln!("[png-nes] hotkey {action}: {err}");
        }
    }
}

pub fn on_menu(app: &AppHandle, id: &str) {
    let result = if let Some(emotion) = id.strip_prefix("emotion:") {
        with_state(app, |state| state.set_emotion_key(app, emotion).map(|_| ()))
    } else if let Some(pack_id) = id.strip_prefix("pack:") {
        with_state(app, |state| state.load_pack_id(app, pack_id).map(|_| ()))
    } else {
        match id {
            "toggle" => window::toggle_character(app).map(|_| ()),
            "mic" => with_state(app, |state| state.toggle_mic(app)),
            "chroma" => with_state(app, |state| state.toggle_chroma(app)),
            "aot" => with_state(app, |state| {
                state.update_settings(app, |s| {
                    s.window.always_on_top = !s.window.always_on_top;
                })?;
                Ok(())
            }),
            "settings" => {
                window::open_settings(app);
                Ok(())
            }
            "reload" => with_state(app, |state| state.reload_pack(app).map(|_| ())),
            "quit" => {
                app.exit(0);
                Ok(())
            }
            _ => Ok(()),
        }
    };
    if let Err(err) = result {
        eprintln!("[png-nes] menu {id}: {err}");
    }
}

pub fn handle_cli(app: &AppHandle, args: &[String]) {
    let Some(command) = args.first().map(String::as_str) else {
        window::open_settings(app);
        return;
    };
    let result = match command {
        "toggle" => window::toggle_character(app).map(|_| ()),
        "show" => {
            window::show_character(app);
            Ok(())
        }
        "hide" => {
            window::hide_character(app);
            Ok(())
        }
        "mic" => match args.get(1).map(String::as_str) {
            Some("on") => with_state(app, |state| {
                state
                    .update_settings(app, |s| s.mic_enabled = true)
                    .map(|_| ())
            }),
            Some("off") => with_state(app, |state| {
                state
                    .update_settings(app, |s| s.mic_enabled = false)
                    .map(|_| ())
            }),
            _ => with_state(app, |state| state.toggle_mic(app)),
        },
        "threshold" => match args.get(1).and_then(|v| v.parse::<f32>().ok()) {
            Some(db) => with_state(app, |state| {
                state
                    .update_settings(app, |s| s.audio.threshold_db = db)
                    .map(|_| ())
            }),
            None => Err("usage: png-nes threshold -30".into()),
        },
        "chromakey" | "chroma" => with_state(app, |state| state.toggle_chroma(app)),
        "settings" => {
            window::open_settings(app);
            Ok(())
        }
        "reload" => with_state(app, |state| state.reload_pack(app).map(|_| ())),
        "calibrate" => with_state(app, |state| state.calibrate(app, 3000).map(|_| ())),
        "emotion" => match args.get(1).map(String::as_str) {
            Some("next") | None => with_state(app, |state| state.next_emotion(app)),
            Some(key) => with_state(app, |state| state.set_emotion_key(app, key).map(|_| ())),
        },
        "character" | "pack" => match args.get(1).map(String::as_str) {
            Some("next") | None => with_state(app, |state| state.next_character(app)),
            Some(id) => with_state(app, |state| state.load_pack_id(app, id).map(|_| ())),
        },
        "quit" => {
            app.exit(0);
            Ok(())
        }
        other => Err(format!("unknown command: {other}")),
    };
    if let Err(err) = result {
        eprintln!("[png-nes] cli: {err}");
    }
}

fn dispatch(app: &AppHandle, action: &str) -> Result<(), String> {
    match action {
        "toggle_window" => window::toggle_character(app).map(|_| ()),
        "toggle_mic" => with_state(app, |state| state.toggle_mic(app)),
        "next_character" => with_state(app, |state| state.next_character(app)),
        "toggle_chroma" => with_state(app, |state| state.toggle_chroma(app)),
        "next_emotion" => with_state(app, |state| state.next_emotion(app)),
        "reload_pack" => with_state(app, |state| state.reload_pack(app).map(|_| ())),
        other => Err(format!("unknown action: {other}")),
    }
}

fn with_state<F>(app: &AppHandle, f: F) -> Result<(), String>
where
    F: FnOnce(&AppState) -> Result<(), String>,
{
    let Some(state) = app.try_state::<AppState>() else {
        return Err("app is not ready yet".into());
    };
    f(&state)
}
