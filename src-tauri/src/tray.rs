use crate::actions;
use crate::model::{LocalizedName, Settings};
use crate::pack;
use crate::util::lock;
use crate::window;
use crate::AppState;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

struct Labels {
    show_hide: &'static str,
    mic: &'static str,
    chroma: &'static str,
    aot: &'static str,
    emotions: &'static str,
    characters: &'static str,
    settings: &'static str,
    reload: &'static str,
    quit: &'static str,
}

fn labels(lang: &str) -> Labels {
    if lang == "ru" {
        Labels {
            show_hide: "Показать/скрыть",
            mic: "Микрофон",
            chroma: "Хромакей",
            aot: "Поверх всех окон",
            emotions: "Эмоции",
            characters: "Персонажи",
            settings: "Настройки…",
            reload: "Перезагрузить пак",
            quit: "Выход",
        }
    } else {
        Labels {
            show_hide: "Show/Hide",
            mic: "Microphone",
            chroma: "Chroma key",
            aot: "Always on top",
            emotions: "Emotions",
            characters: "Characters",
            settings: "Settings…",
            reload: "Reload pack",
            quit: "Quit",
        }
    }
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

fn emotion_name(name: &LocalizedName, lang: &str) -> String {
    if lang == "ru" {
        name.ru.clone()
    } else {
        name.en.clone()
    }
}

pub fn rebuild(app: &AppHandle) -> Result<(), String> {
    let Some(state) = app.try_state::<AppState>() else {
        return Ok(());
    };
    let settings = lock(&state.settings).clone();
    let pack = lock(&state.pack).clone();
    let lang = lang(&settings);
    let text = labels(&lang);

    let menu = Menu::new(app).map_err(|e| e.to_string())?;
    let toggle = MenuItem::with_id(app, "toggle", text.show_hide, true, None::<&str>)
        .map_err(|e| e.to_string())?;
    let mic = CheckMenuItem::with_id(
        app,
        "mic",
        text.mic,
        true,
        settings.mic_enabled,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let chroma = CheckMenuItem::with_id(
        app,
        "chroma",
        text.chroma,
        true,
        settings.window.mode == "chromakey",
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let aot = CheckMenuItem::with_id(
        app,
        "aot",
        text.aot,
        true,
        settings.window.always_on_top,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let settings_item = MenuItem::with_id(app, "settings", text.settings, true, None::<&str>)
        .map_err(|e| e.to_string())?;
    let reload = MenuItem::with_id(app, "reload", text.reload, true, None::<&str>)
        .map_err(|e| e.to_string())?;
    let quit =
        MenuItem::with_id(app, "quit", text.quit, true, None::<&str>).map_err(|e| e.to_string())?;
    let sep1 = PredefinedMenuItem::separator(app).map_err(|e| e.to_string())?;
    let sep2 = PredefinedMenuItem::separator(app).map_err(|e| e.to_string())?;

    menu.append(&toggle).map_err(|e| e.to_string())?;
    menu.append(&mic).map_err(|e| e.to_string())?;
    menu.append(&chroma).map_err(|e| e.to_string())?;
    menu.append(&aot).map_err(|e| e.to_string())?;
    menu.append(&sep1).map_err(|e| e.to_string())?;

    if let Some(pack) = &pack {
        let emotions = Submenu::new(app, text.emotions, true).map_err(|e| e.to_string())?;
        for emotion in &pack.emotions {
            let item = CheckMenuItem::with_id(
                app,
                format!("emotion:{}", emotion.key),
                emotion_name(&emotion.name, &lang),
                true,
                settings.emotion == emotion.key,
                None::<&str>,
            )
            .map_err(|e| e.to_string())?;
            emotions.append(&item).map_err(|e| e.to_string())?;
        }
        menu.append(&emotions).map_err(|e| e.to_string())?;
    }

    let packs = pack::scan_packs(&state.paths);
    if packs.len() > 1 {
        let characters = Submenu::new(app, text.characters, true).map_err(|e| e.to_string())?;
        for entry in &packs {
            let item = CheckMenuItem::with_id(
                app,
                format!("pack:{}", entry.id),
                &entry.name,
                true,
                settings.pack == entry.id,
                None::<&str>,
            )
            .map_err(|e| e.to_string())?;
            characters.append(&item).map_err(|e| e.to_string())?;
        }
        menu.append(&characters).map_err(|e| e.to_string())?;
    }

    menu.append(&sep2).map_err(|e| e.to_string())?;
    menu.append(&settings_item).map_err(|e| e.to_string())?;
    menu.append(&reload).map_err(|e| e.to_string())?;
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
                window::open_settings(tray.app_handle());
            }
        })
        .build(app)
        .map_err(|e| e.to_string())?;
    Ok(())
}
