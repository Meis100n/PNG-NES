use crate::core::Core;
use crate::util::lock;
use crate::window;
use std::sync::Arc;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::Shortcut;

pub fn on_hotkey(app: &AppHandle, shortcut: &Shortcut) {
    let Some(core) = app.try_state::<Arc<Core>>() else {
        return;
    };
    let normalized = shortcut.to_string();
    let action = lock(&core.hotkey_map)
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
    let result = match id {
        "open" | "settings" => {
            window::show_main(app);
            Ok(())
        }
        "mic" => with_core(app, |core| core.toggle_mic(app)),
        "next_emotion" => with_core(app, |core| core.next_emotion(app)),
        "next_character" => with_core(app, |core| core.next_character(app)),
        "reload" => with_core(app, |core| core.reload_pack(app).map(|_| ())),
        "quit" => {
            app.exit(0);
            Ok(())
        }
        _ => Ok(()),
    };
    if let Err(err) = result {
        eprintln!("[png-nes] menu {id}: {err}");
    }
}

pub fn handle_cli(app: &AppHandle, args: &[String]) {
    let Some(command) = args.first().map(String::as_str) else {
        window::show_main(app);
        return;
    };
    let result = match command {
        "toggle" => window::toggle_main(app).map(|_| ()),
        "show" => {
            window::show_main(app);
            Ok(())
        }
        "hide" => {
            window::hide_main(app);
            Ok(())
        }
        "settings" => {
            window::show_main(app);
            Ok(())
        }
        "mic" => match args.get(1).map(String::as_str) {
            Some("on") => with_core(app, |core| {
                core.update_settings(app, |s| s.mic_enabled = true)
                    .map(|_| ())
            }),
            Some("off") => with_core(app, |core| {
                core.update_settings(app, |s| s.mic_enabled = false)
                    .map(|_| ())
            }),
            _ => with_core(app, |core| core.toggle_mic(app)),
        },
        "threshold" => match args.get(1).and_then(|v| v.parse::<f32>().ok()) {
            Some(db) => with_core(app, |core| {
                core.update_settings(app, |s| s.audio.threshold_db = db)
                    .map(|_| ())
            }),
            None => Err("usage: png-nes threshold -30".into()),
        },
        "calibrate" => with_core(app, |core| core.calibrate(app, 3000).map(|_| ())),
        "reload" => with_core(app, |core| core.reload_pack(app).map(|_| ())),
        "emotion" => match args.get(1).map(String::as_str) {
            Some("next") | None => with_core(app, |core| core.next_emotion(app)),
            Some(key) => with_core(app, |core| core.set_emotion_key(app, key).map(|_| ())),
        },
        "character" | "pack" => match args.get(1).map(String::as_str) {
            Some("next") | None => with_core(app, |core| core.next_character(app)),
            Some(id) => with_core(app, |core| core.load_pack_id(app, id).map(|_| ())),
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
        "toggle_window" => window::toggle_main(app).map(|_| ()),
        "toggle_mic" => with_core(app, |core| core.toggle_mic(app)),
        "next_character" => with_core(app, |core| core.next_character(app)),
        "next_emotion" => with_core(app, |core| core.next_emotion(app)),
        "reload_pack" => with_core(app, |core| core.reload_pack(app).map(|_| ())),
        other => Err(format!("unknown action: {other}")),
    }
}

fn with_core<F>(app: &AppHandle, f: F) -> Result<(), String>
where
    F: FnOnce(&Core) -> Result<(), String>,
{
    let Some(core) = app.try_state::<Arc<Core>>() else {
        return Err("app is not ready yet".into());
    };
    f(&core)
}
