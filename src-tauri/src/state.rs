use crate::audio::AudioHandle;
use crate::config;
use crate::engine::Engine;
use crate::model::*;
use crate::pack::{self, PackPaths};
use crate::shortcuts;
use crate::tray;
use crate::util::lock;
use crate::window;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

pub struct AppState {
    pub settings: Arc<Mutex<Settings>>,
    pub pack: Arc<Mutex<Option<PackView>>>,
    pub audio: AudioHandle,
    pub engine: Engine,
    pub paths: PackPaths,
    pub config_path: PathBuf,
    pub profiles_dir: PathBuf,
    pub first_run: bool,
    pub hotkeys_available: Arc<AtomicBool>,
    pub hotkey_map: Mutex<Vec<(String, String)>>,
    pub last_position_save: Mutex<Instant>,
}

impl AppState {
    pub fn bootstrap(&self, app: &AppHandle) -> Bootstrap {
        Bootstrap {
            settings: lock(&self.settings).clone(),
            pack: lock(&self.pack).clone(),
            devices: crate::audio::list_input_devices(),
            packs: pack::scan_packs(&self.paths),
            platform: std::env::consts::OS.to_string(),
            version: app.package_info().version.to_string(),
            first_run: self.first_run,
            hotkeys_available: self.hotkeys_available.load(Ordering::Relaxed),
            config_path: self.config_path.display().to_string(),
        }
    }

    pub fn update_settings<F>(&self, app: &AppHandle, change: F) -> Result<Settings, String>
    where
        F: FnOnce(&mut Settings),
    {
        let old = lock(&self.settings).clone();
        let mut next = old.clone();
        change(&mut next);
        next.normalize();

        config::save_settings(&self.config_path, &next)?;

        if old.audio.device != next.audio.device || old.mic_enabled != next.mic_enabled {
            self.audio
                .configure(next.audio.device.clone(), next.mic_enabled);
        }
        window::apply_diff(app, &old.window, &next.window);
        if old.hotkeys != next.hotkeys {
            shortcuts::register(app, &next, self);
        }

        *lock(&self.settings) = next.clone();
        let _ = app.emit("settings-changed", &next);
        if let Err(err) = tray::rebuild(app) {
            eprintln!("[png-nes] tray: {err}");
        }
        Ok(next)
    }

    pub fn load_pack_id(&self, app: &AppHandle, id: &str) -> Result<PackView, String> {
        let path = self
            .paths
            .resolve(id)
            .ok_or_else(|| format!("pack not found: {id}"))?;
        let view = pack::load_pack(&path)?;

        let mut next = lock(&self.settings).clone();
        next.pack = view.id.clone();
        if !view.emotions.iter().any(|e| e.key == next.emotion) {
            next.emotion = view.default_emotion.clone();
        }
        next.normalize();
        config::save_settings(&self.config_path, &next)?;
        *lock(&self.settings) = next.clone();
        *lock(&self.pack) = Some(view.clone());

        let _ = app.emit("settings-changed", &next);
        let _ = app.emit("pack-changed", &view);
        let _ = app.emit("packs-changed", pack::scan_packs(&self.paths));
        if let Err(err) = tray::rebuild(app) {
            eprintln!("[png-nes] tray: {err}");
        }
        Ok(view)
    }

    pub fn reload_pack(&self, app: &AppHandle) -> Result<PackView, String> {
        let id = lock(&self.settings).pack.clone();
        if self.paths.resolve(&id).is_some() {
            return self.load_pack_id(app, &id);
        }
        // The configured pack may have been removed; pick the first available one.
        let packs = pack::scan_packs(&self.paths);
        if let Some(first) = packs.first() {
            return self.load_pack_id(app, &first.id);
        }
        Err("no character packs found; add a pack and reload".into())
    }

    pub fn set_emotion_key(&self, app: &AppHandle, emotion: &str) -> Result<Settings, String> {
        let valid = lock(&self.pack)
            .as_ref()
            .map(|p| p.emotions.iter().any(|e| e.key == emotion))
            .unwrap_or(false);
        if !valid {
            return Err(format!("unknown emotion: {emotion}"));
        }
        self.update_settings(app, |s| s.emotion = emotion.to_string())
    }

    pub fn next_emotion(&self, app: &AppHandle) -> Result<(), String> {
        let keys: Vec<String> = lock(&self.pack)
            .as_ref()
            .map(|p| p.emotions.iter().map(|e| e.key.clone()).collect())
            .unwrap_or_default();
        if keys.is_empty() {
            return Err("no emotions in pack".into());
        }
        let current = lock(&self.settings).emotion.clone();
        let index = keys.iter().position(|k| k == &current).unwrap_or(0);
        let next = keys[(index + 1) % keys.len()].clone();
        self.set_emotion_key(app, &next)?;
        Ok(())
    }

    pub fn next_character(&self, app: &AppHandle) -> Result<(), String> {
        let packs = pack::scan_packs(&self.paths);
        if packs.is_empty() {
            return Err("no packs found".into());
        }
        let current = lock(&self.settings).pack.clone();
        let index = packs.iter().position(|p| p.id == current).unwrap_or(0);
        let next = packs[(index + 1) % packs.len()].id.clone();
        self.load_pack_id(app, &next)?;
        Ok(())
    }

    pub fn toggle_mic(&self, app: &AppHandle) -> Result<(), String> {
        self.update_settings(app, |s| s.mic_enabled = !s.mic_enabled)?;
        Ok(())
    }

    pub fn toggle_chroma(&self, app: &AppHandle) -> Result<(), String> {
        self.update_settings(app, |s| {
            s.window.mode = if s.window.mode == "chromakey" {
                "transparent".into()
            } else {
                "chromakey".into()
            };
        })?;
        Ok(())
    }

    pub fn remember_position(&self, x: i32, y: i32) {
        // Wayland does not expose global window coordinates to clients.
        if crate::util::is_wayland() {
            return;
        }
        {
            let mut settings = lock(&self.settings);
            settings.window.x = Some(x);
            settings.window.y = Some(y);
        }
        let mut last = lock(&self.last_position_save);
        if last.elapsed() < Duration::from_millis(500) {
            return;
        }
        *last = Instant::now();
        let snapshot = lock(&self.settings).clone();
        drop(last);
        if let Err(err) = config::save_settings(&self.config_path, &snapshot) {
            eprintln!("[png-nes] cannot save window position: {err}");
        }
    }

    pub fn calibrate(&self, app: &AppHandle, ms: u64) -> Result<Settings, String> {
        let duration = Duration::from_millis(ms.clamp(1000, 10_000));
        let started = Instant::now();
        let mut samples = Vec::new();
        while started.elapsed() < duration {
            let db = f32::from_bits(self.audio.level.load(Ordering::Relaxed));
            if db > -89.0 {
                samples.push(db);
            }
            std::thread::sleep(Duration::from_millis(30));
        }
        if samples.len() < 10 {
            return Err("microphone is silent; check the input device".into());
        }
        samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let index = (samples.len() * 95 / 100).min(samples.len() - 1);
        let threshold = (samples[index] + 6.0).clamp(-55.0, -12.0);
        self.update_settings(app, |s| s.audio.threshold_db = threshold)
    }

    pub fn maybe_persist_position(&self) {
        let snapshot = lock(&self.settings).clone();
        if let Err(err) = config::save_settings(&self.config_path, &snapshot) {
            eprintln!("[png-nes] cannot save settings: {err}");
        }
    }
}
