mod actions;
mod audio;
mod commands;
mod config;
mod engine;
mod model;
mod pack;
mod shortcuts;
mod state;
mod tray;
mod util;
mod window;

pub use state::AppState;

use model::{PackView, Settings};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{Manager, RunEvent, WindowEvent};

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
                    if event.state == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        actions::on_hotkey(app, shortcut);
                    }
                })
                .build(),
        )
        .setup(|app| {
            setup(app)?;
            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = window.hide();
            }
            WindowEvent::Moved(position) if window.label() == "character" => {
                let app = window.app_handle();
                if let Some(state) = app.try_state::<AppState>() {
                    state.remember_position(position.x, position.y);
                }
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_bootstrap,
            commands::set_settings,
            commands::list_devices,
            commands::calibrate,
            commands::set_emotion,
            commands::set_mic_enabled,
            commands::reload_pack,
            commands::set_pack,
            commands::open_settings,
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

    app.run(move |app_handle, event| match event {
        RunEvent::Ready => {
            if !startup_args.is_empty() {
                actions::handle_cli(app_handle, &startup_args);
            }
        }
        RunEvent::ExitRequested { .. } | RunEvent::Exit => {
            if let Some(state) = app_handle.try_state::<AppState>() {
                state.maybe_persist_position();
            }
        }
        _ => {}
    });
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let config_dir = app.path().app_config_dir()?;
    std::fs::create_dir_all(&config_dir)?;
    let profiles_dir = config_dir.join("profiles");
    std::fs::create_dir_all(&profiles_dir)?;
    let config_path = config_dir.join("config.json");

    let (mut settings, first_run) = config::load_settings(&config_path);
    settings.normalize();
    if util::is_wayland() {
        // Wayland clients cannot choose/query global window positions.
        settings.window.x = None;
        settings.window.y = None;
    }

    let pack_paths = pack::PackPaths::new(
        app.path().resource_dir().ok(),
        app.path().app_data_dir().ok(),
    );
    let pack_view = load_initial_pack(&pack_paths, &mut settings, &config_path);

    let settings_arc = Arc::new(Mutex::new(settings.clone()));
    let audio = audio::AudioHandle::spawn(app.handle().clone());
    audio.configure(settings.audio.device.clone(), settings.mic_enabled);
    let engine = engine::Engine::spawn(
        app.handle().clone(),
        settings_arc.clone(),
        audio.level.clone(),
    );

    let state = AppState {
        settings: settings_arc,
        pack: Arc::new(Mutex::new(pack_view)),
        audio,
        engine,
        paths: pack_paths,
        config_path,
        profiles_dir,
        first_run,
        hotkeys_available: Arc::new(AtomicBool::new(false)),
        hotkey_map: Mutex::new(Vec::new()),
        last_position_save: Mutex::new(Instant::now() - Duration::from_secs(10)),
    };
    app.manage(state);

    window::apply_initial(app.handle(), &settings.window);

    {
        let state = app.state::<AppState>();
        shortcuts::register(app.handle(), &settings, &state);
    }

    if let Err(err) = tray::rebuild(app.handle()) {
        eprintln!("[png-nes] tray: {err}");
    }

    if first_run {
        window::open_settings(app.handle());
    }

    Ok(())
}

fn load_initial_pack(
    paths: &pack::PackPaths,
    settings: &mut Settings,
    config_path: &Path,
) -> Option<PackView> {
    let mut view = paths
        .resolve(&settings.pack)
        .and_then(|path| pack::load_pack(&path).ok());

    if view.is_none() {
        let packs = pack::scan_packs(paths);
        view = packs
            .first()
            .and_then(|entry| paths.resolve(&entry.id))
            .and_then(|path| pack::load_pack(&path).ok());
    }

    if let Some(view) = &view {
        if !view.emotions.iter().any(|e| e.key == settings.emotion) {
            settings.emotion = view.default_emotion.clone();
        }
        if settings.pack != view.id {
            settings.pack = view.id.clone();
        }
        if let Err(err) = config::save_settings(config_path, settings) {
            eprintln!("[png-nes] cannot save initial settings: {err}");
        }
    } else {
        eprintln!("[png-nes] no character pack found");
    }

    view
}
