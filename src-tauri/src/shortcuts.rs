use crate::model::Settings;
use crate::util::lock;
use crate::AppState;
use std::str::FromStr;
use std::sync::atomic::Ordering;
use tauri::AppHandle;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

pub fn register(app: &AppHandle, settings: &Settings, state: &AppState) -> bool {
    let shortcuts = app.global_shortcut();
    let _ = shortcuts.unregister_all();

    let pairs = [
        (&settings.hotkeys.toggle_window, "toggle_window"),
        (&settings.hotkeys.toggle_mic, "toggle_mic"),
        (&settings.hotkeys.next_character, "next_character"),
        (&settings.hotkeys.toggle_chroma, "toggle_chroma"),
        (&settings.hotkeys.next_emotion, "next_emotion"),
        (&settings.hotkeys.reload_pack, "reload_pack"),
    ];

    let mut map = Vec::new();
    for (accelerator, action) in pairs {
        match Shortcut::from_str(accelerator) {
            Ok(shortcut) => match shortcuts.register(shortcut) {
                Ok(()) => map.push((shortcut.to_string(), action.to_string())),
                Err(err) => {
                    eprintln!("[png-nes] cannot register {accelerator}: {err}");
                }
            },
            Err(err) => {
                eprintln!("[png-nes] invalid accelerator {accelerator}: {err}");
            }
        }
    }

    let ok = !map.is_empty();
    *lock(&state.hotkey_map) = map;
    state.hotkeys_available.store(ok, Ordering::Relaxed);
    ok
}
