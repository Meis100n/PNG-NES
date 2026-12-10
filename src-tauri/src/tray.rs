use crate::actions;
use crate::core::Core;
use crate::model::Settings;
use crate::window;
use std::sync::Arc;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

struct Labels {
    open: &'static str,
    mic: &'static str,
    emotion: &'static str,
    character: &'static str,
    reload: &'static str,
    quit: &'static str,
}

fn lang(settings: &Settings) -> String {
    match settings.language.as_str() {
        "ru" => "ru".into(),
        "en" => "en".into(),
        _ => {
            let is_ru = std::env::var("LANG")
                .or_else(|_| std::env::var("LC_ALL"))
                .map(|value| value.to_lowercase().starts_with("ru"))
                .unwrap_or(false);
            if is_ru {
                "ru".into()
            } else {
                "en".into()
            }
        }
    }
}

fn labels(lang: &str) -> Labels {
    if lang == "ru" {
        Labels {
            open: "Открыть панель",
            mic: "Микрофон",
            emotion: "Следующая эмоция",
            character: "Следующий персонаж",
            reload: "Перезагрузить пак",
            quit: "Выход",
        }
    } else {
        Labels {
            open: "Open panel",
            mic: "Microphone",
            emotion: "Next emotion",
            character: "Next character",
            reload: "Reload pack",
            quit: "Quit",
        }
    }
}

pub fn rebuild(app: &AppHandle) -> Result<(), String> {
    let Some(core) = app.try_state::<Arc<Core>>() else {
        return Ok(());
    };
    let settings = core.settings_snapshot();
    let lang = lang(&settings);
    let text = labels(&lang);

    let open =
        MenuItem::with_id(app, "open", text.open, true, None::<&str>).map_err(|e| e.to_string())?;
    let mic = CheckMenuItem::with_id(
        app,
        "mic",
        text.mic,
        true,
        settings.mic_enabled,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let emotion = MenuItem::with_id(app, "next_emotion", text.emotion, true, None::<&str>)
        .map_err(|e| e.to_string())?;
    let character = MenuItem::with_id(app, "next_character", text.character, true, None::<&str>)
        .map_err(|e| e.to_string())?;
    let reload = MenuItem::with_id(app, "reload", text.reload, true, None::<&str>)
        .map_err(|e| e.to_string())?;
    let quit =
        MenuItem::with_id(app, "quit", text.quit, true, None::<&str>).map_err(|e| e.to_string())?;
    let separator = PredefinedMenuItem::separator(app).map_err(|e| e.to_string())?;

    let menu = Menu::new(app).map_err(|e| e.to_string())?;
    menu.append(&open).map_err(|e| e.to_string())?;
    menu.append(&mic).map_err(|e| e.to_string())?;
    menu.append(&emotion).map_err(|e| e.to_string())?;
    menu.append(&character).map_err(|e| e.to_string())?;
    menu.append(&reload).map_err(|e| e.to_string())?;
    menu.append(&separator).map_err(|e| e.to_string())?;
    menu.append(&quit).map_err(|e| e.to_string())?;

    if let Some(tray) = app.tray_by_id("main") {
        tray.set_menu(Some(menu)).map_err(|e| e.to_string())?;
        return Ok(());
    }

    let icon = app
        .default_window_icon()
        .cloned()
        .ok_or_else(|| "missing tray icon".to_string())?;
    TrayIconBuilder::with_id("main")
        .icon(icon)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| actions::on_menu(app, event.id().as_ref()))
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                window::show_main(tray.app_handle());
            }
        })
        .build(app)
        .map_err(|e| e.to_string())?;
    Ok(())
}
