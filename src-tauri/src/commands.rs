use crate::audio;
use crate::config;
use crate::core::Core;
use crate::model::{ControlState, ProfileInfo, Settings};
use crate::{nowplaying, twitch, window};
use std::sync::Arc;
use tauri::{AppHandle, State};

fn version(app: &AppHandle) -> String {
    app.package_info().version.to_string()
}

#[tauri::command]
pub fn get_control_state(app: AppHandle, core: State<'_, Arc<Core>>) -> ControlState {
    core.control_state(version(&app))
}

#[tauri::command]
pub fn save_settings(
    app: AppHandle,
    core: State<'_, Arc<Core>>,
    settings: Settings,
) -> Result<ControlState, String> {
    core.update_settings(&app, move |current| *current = settings)?;
    Ok(core.control_state(version(&app)))
}

#[tauri::command]
pub fn list_devices() -> Vec<String> {
    audio::list_input_devices()
}

#[tauri::command]
pub fn calibrate(
    app: AppHandle,
    core: State<'_, Arc<Core>>,
    ms: u64,
) -> Result<ControlState, String> {
    core.calibrate(&app, ms)?;
    Ok(core.control_state(version(&app)))
}

#[tauri::command]
pub fn set_emotion(
    app: AppHandle,
    core: State<'_, Arc<Core>>,
    emotion: String,
) -> Result<ControlState, String> {
    core.set_emotion_key(&app, &emotion)?;
    Ok(core.control_state(version(&app)))
}

#[tauri::command]
pub fn set_mic_enabled(
    app: AppHandle,
    core: State<'_, Arc<Core>>,
    enabled: bool,
) -> Result<ControlState, String> {
    core.update_settings(&app, |s| s.mic_enabled = enabled)?;
    Ok(core.control_state(version(&app)))
}

#[tauri::command]
pub fn reload_pack(app: AppHandle, core: State<'_, Arc<Core>>) -> Result<ControlState, String> {
    core.reload_pack(&app)?;
    Ok(core.control_state(version(&app)))
}

#[tauri::command]
pub fn set_pack(
    app: AppHandle,
    core: State<'_, Arc<Core>>,
    pack: String,
) -> Result<ControlState, String> {
    core.load_pack_id(&app, &pack)?;
    Ok(core.control_state(version(&app)))
}

#[tauri::command]
pub fn brb_start(app: AppHandle, core: State<'_, Arc<Core>>, minutes: u64) -> ControlState {
    core.brb_start(minutes);
    core.control_state(version(&app))
}

#[tauri::command]
pub fn brb_stop(app: AppHandle, core: State<'_, Arc<Core>>) -> ControlState {
    core.brb_stop();
    core.control_state(version(&app))
}

#[tauri::command]
pub fn clear_chat(app: AppHandle, core: State<'_, Arc<Core>>) -> ControlState {
    core.clear_chat();
    core.control_state(version(&app))
}

#[tauri::command]
pub fn restart_twitch(app: AppHandle, core: State<'_, Arc<Core>>) -> ControlState {
    twitch::start(core.inner().clone());
    core.control_state(version(&app))
}

#[tauri::command]
pub fn restart_now_playing(app: AppHandle, core: State<'_, Arc<Core>>) -> ControlState {
    nowplaying::start(core.inner().clone());
    core.control_state(version(&app))
}

#[tauri::command]
pub fn open_settings(app: AppHandle) {
    window::show_main(&app);
}

#[tauri::command]
pub fn hide_app(app: AppHandle) {
    window::hide_main(&app);
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}

#[tauri::command]
pub fn list_profiles(core: State<'_, Arc<Core>>) -> Vec<ProfileInfo> {
    config::list_profiles(&core.profiles_dir)
}

#[tauri::command]
pub fn save_profile(core: State<'_, Arc<Core>>, name: String) -> Result<(), String> {
    config::save_profile(&core.profiles_dir, &name, &core.settings_snapshot())
}

#[tauri::command]
pub fn load_profile(
    app: AppHandle,
    core: State<'_, Arc<Core>>,
    name: String,
) -> Result<ControlState, String> {
    let next = config::load_profile(&core.profiles_dir, &name)?;
    core.update_settings(&app, |s| *s = next.clone())?;
    let _ = core.load_pack_id(&app, &next.pack);
    Ok(core.control_state(version(&app)))
}

#[tauri::command]
pub fn delete_profile(core: State<'_, Arc<Core>>, name: String) -> Result<(), String> {
    config::delete_profile(&core.profiles_dir, &name)
}

#[tauri::command]
pub fn export_profile(core: State<'_, Arc<Core>>, path: String) -> Result<(), String> {
    config::export_settings(std::path::Path::new(&path), &core.settings_snapshot())
}

#[tauri::command]
pub fn import_profile(
    app: AppHandle,
    core: State<'_, Arc<Core>>,
    path: String,
) -> Result<ControlState, String> {
    let next = config::import_settings(std::path::Path::new(&path))?;
    core.update_settings(&app, |s| *s = next.clone())?;
    let _ = core.load_pack_id(&app, &next.pack);
    Ok(core.control_state(version(&app)))
}
