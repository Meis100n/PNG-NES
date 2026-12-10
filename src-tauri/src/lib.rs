mod actions;
mod audio;
mod commands;
mod config;
mod core;
mod engine;
mod model;
mod nowplaying;
mod pack;
mod server;
mod shortcuts;
mod tray;
mod twitch;
mod util;
mod window;

use crate::core::Core;
use crate::model::SCHEMA;
use std::sync::Arc;
use tauri::{Manager, RunEvent, WindowEvent};
use tauri_plugin_global_shortcut::ShortcutState;

pub fn run() {
    let startup_args: Vec<String> = std::env::args().skip(1).collect();

    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            let args: Vec<String> = argv.into_iter().skip(1).collect();
            actions::handle_cli(app, &args);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        actions::on_hotkey(app, shortcut);
                    }
                })
                .build(),
        )
        .setup(|app| {
            setup(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_control_state,
            commands::save_settings,
            commands::list_devices,
            commands::calibrate,
            commands::set_emotion,
            commands::set_mic_enabled,
            commands::reload_pack,
            commands::set_pack,
            commands::brb_start,
            commands::brb_stop,
            commands::clear_chat,
            commands::restart_twitch,
            commands::restart_now_playing,
            commands::open_settings,
            commands::hide_app,
            commands::quit_app,
            commands::list_profiles,
            commands::save_profile,
            commands::load_profile,
            commands::delete_profile,
            commands::export_profile,
            commands::import_profile,
        ]);

    let app = builder
        .build(tauri::generate_context!())
        .expect("failed to build PNG-NES");

    app.run(move |app_handle, event| {
        if let RunEvent::Ready = event {
            if !startup_args.is_empty() {
                actions::handle_cli(app_handle, &startup_args);
            }
        }
    });
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let config_dir = app.path().app_config_dir()?;
    std::fs::create_dir_all(&config_dir)?;
    let profiles_dir = config_dir.join("profiles");
    std::fs::create_dir_all(&profiles_dir)?;
    let config_path = config_dir.join("config.json");
    let legacy_overlay = app.path().config_dir().ok().map(|dir| {
        dir.join("io.github.meis100n.streamoverlay")
            .join("config.json")
    });

    let (mut settings, _migrated) = config::load(&config_path, legacy_overlay.as_deref());
    settings.schema = SCHEMA;
    settings.normalize();

    let pack_paths = pack::PackPaths::new(
        app.path().resource_dir().ok(),
        app.path().app_data_dir().ok(),
    );

    let mut pack_info = pack_paths
        .resolve(&settings.pack)
        .and_then(|path| pack::load_pack(&path).ok());
    if pack_info.is_none() {
        let packs = pack::scan_packs(&pack_paths);
        pack_info = packs
            .first()
            .and_then(|entry| pack_paths.resolve(&entry.id))
            .and_then(|path| pack::load_pack(&path).ok());
    }
    if let Some(info) = &pack_info {
        if settings.pack != info.view.id {
            settings.pack = info.view.id.clone();
        }
        if !info
            .view
            .emotions
            .iter()
            .any(|emotion| emotion.key == settings.emotion)
        {
            settings.emotion = info.view.default_emotion.clone();
        }
    } else {
        eprintln!("[png-nes] no character pack found");
    }

    if let Err(err) = config::save(&config_path, &settings) {
        eprintln!("[png-nes] cannot save config: {err}");
    }

    let audio = audio::AudioHandle::spawn(app.handle().clone());
    audio.configure(settings.audio.device.clone(), settings.mic_enabled);

    let core = Arc::new(Core::new(
        settings.clone(),
        config_path.clone(),
        profiles_dir,
        pack_paths,
        audio,
        pack_info,
    ));
    app.manage(core.clone());

    tauri::async_runtime::spawn(server::serve(core.clone()));
    engine::spawn(app.handle().clone(), core.clone());
    twitch::start(core.clone());
    nowplaying::start(core.clone());

    {
        let state = app.state::<Arc<Core>>();
        shortcuts::register(app.handle(), &settings, state.inner());
    }
    if let Err(err) = tray::rebuild(app.handle()) {
        eprintln!("[png-nes] tray: {err}");
    }

    Ok(())
}
