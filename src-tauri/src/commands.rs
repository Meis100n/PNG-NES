use crate::config;
use crate::model::*;
use crate::util::lock;
use crate::window;
use crate::AppState;
use tauri::{AppHandle, State};

#[tauri::command]
pub fn get_bootstrap(app: AppHandle, state: State<'_, AppState>) -> Bootstrap {
    state.bootstrap(&app)
}

#[tauri::command]
pub fn set_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<Settings, String> {
    // Window position is owned by the backend (move events); a stale frontend
    // snapshot must not drag the window back.
    let (x, y) = {
        let current = lock(&state.settings);
        (current.window.x, current.window.y)
    };
    state.update_settings(&app, move |current| {
        *current = settings;
        current.window.x = x;
        current.window.y = y;
    })
}

#[tauri::command]
pub fn list_devices() -> Vec<String> {
    crate::audio::list_input_devices()
}

#[tauri::command]
pub fn calibrate(app: AppHandle, state: State<'_, AppState>, ms: u64) -> Result<Settings, String> {
    state.calibrate(&app, ms)
}

#[tauri::command]
pub fn set_emotion(
    app: AppHandle,
    state: State<'_, AppState>,
    emotion: String,
) -> Result<Settings, String> {
    state.set_emotion_key(&app, &emotion)
}

#[tauri::command]
pub fn set_mic_enabled(
    app: AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<Settings, String> {
    state.update_settings(&app, |s| s.mic_enabled = enabled)
}

#[tauri::command]
pub fn reload_pack(app: AppHandle, state: State<'_, AppState>) -> Result<PackView, String> {
    state.reload_pack(&app)
}

#[tauri::command]
pub fn set_pack(
    app: AppHandle,
    state: State<'_, AppState>,
    pack: String,
) -> Result<Bootstrap, String> {
    state.load_pack_id(&app, &pack)?;
    Ok(state.bootstrap(&app))
}

#[tauri::command]
pub fn open_settings(app: AppHandle) {
    window::open_settings(&app);
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}

#[tauri::command]
pub fn list_profiles(state: State<'_, AppState>) -> Vec<ProfileInfo> {
    config::list_profiles(&state.profiles_dir)
}

#[tauri::command]
pub fn save_profile(state: State<'_, AppState>, name: String) -> Result<(), String> {
    let settings = lock(&state.settings).clone();
    config::save_profile(&state.profiles_dir, &name, &settings)
}

#[tauri::command]
pub fn load_profile(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
) -> Result<Settings, String> {
    let next = config::load_profile(&state.profiles_dir, &name)?;
    state.update_settings(&app, |s| *s = next.clone())?;
    let _ = state.load_pack_id(&app, &next.pack);
    Ok(lock(&state.settings).clone())
}

#[tauri::command]
pub fn delete_profile(state: State<'_, AppState>, name: String) -> Result<(), String> {
    config::delete_profile(&state.profiles_dir, &name)
}

#[tauri::command]
pub fn export_profile(state: State<'_, AppState>, path: String) -> Result<(), String> {
    let settings = lock(&state.settings).clone();
    config::export_settings(std::path::Path::new(&path), &settings)
}

#[tauri::command]
pub fn import_profile(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<Settings, String> {
    let next = config::import_settings(std::path::Path::new(&path))?;
    state.update_settings(&app, |s| *s = next.clone())?;
    let _ = state.load_pack_id(&app, &next.pack);
    Ok(lock(&state.settings).clone())
}
