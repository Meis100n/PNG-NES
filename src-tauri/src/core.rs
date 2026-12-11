use crate::audio::{list_input_devices, AudioHandle};
use crate::config;
use crate::model::*;
use crate::pack::{self, PackInfo, PackPaths};
use crate::util::{lock, now_ms};
use crate::{nowplaying, shortcuts, tray, twitch};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::broadcast;

pub struct Core {
    pub settings: RwLock<Settings>,
    pub runtime: RwLock<Runtime>,
    pub pack: RwLock<Option<PackInfo>>,
    pub paths: PackPaths,
    pub audio: AudioHandle,
    state_tx: broadcast::Sender<Arc<String>>,
    voice_tx: broadcast::Sender<Arc<String>>,
    pub port: AtomicU16,
    pub server_error: Mutex<Option<String>>,
    pub config_path: PathBuf,
    pub profiles_dir: PathBuf,
    pub twitch_cancel: Mutex<Option<tokio_util::sync::CancellationToken>>,
    pub np_cancel: Mutex<Option<tokio_util::sync::CancellationToken>>,
    pub hotkeys_available: AtomicBool,
    pub hotkey_map: Mutex<Vec<(String, String)>>,
}

impl Core {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        settings: Settings,
        config_path: PathBuf,
        profiles_dir: PathBuf,
        paths: PackPaths,
        audio: AudioHandle,
        pack: Option<PackInfo>,
    ) -> Self {
        let (state_tx, _) = broadcast::channel(64);
        let (voice_tx, _) = broadcast::channel(64);
        Self {
            settings: RwLock::new(settings),
            runtime: RwLock::new(Runtime::default()),
            pack: RwLock::new(pack),
            paths,
            audio,
            state_tx,
            voice_tx,
            port: AtomicU16::new(0),
            server_error: Mutex::new(None),
            config_path,
            profiles_dir,
            twitch_cancel: Mutex::new(None),
            np_cancel: Mutex::new(None),
            hotkeys_available: AtomicBool::new(false),
            hotkey_map: Mutex::new(Vec::new()),
        }
    }

    pub fn subscribe_state(&self) -> broadcast::Receiver<Arc<String>> {
        self.state_tx.subscribe()
    }

    pub fn subscribe_voice(&self) -> broadcast::Receiver<Arc<String>> {
        self.voice_tx.subscribe()
    }

    pub fn settings_snapshot(&self) -> Settings {
        self.settings
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn pack_snapshot(&self) -> Option<PackInfo> {
        self.pack.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn voice_snapshot(&self) -> VoiceState {
        self.runtime.read().unwrap_or_else(|e| e.into_inner()).voice
    }

    pub fn build_state(&self) -> OverlayState {
        let settings = self.settings_snapshot();
        let pack = self.pack_snapshot().map(|p| p.view);
        let runtime = self.runtime.read().unwrap_or_else(|e| e.into_inner());
        let overlay = &settings.overlay;
        OverlayState {
            accent: overlay.accent.clone(),
            panel_color: overlay.panel_color.clone(),
            panel_opacity: overlay.panel_opacity,
            text_color: overlay.text_color.clone(),
            muted_color: overlay.muted_color.clone(),
            border_color: overlay.border_color.clone(),
            border_opacity: overlay.border_opacity,
            design: overlay.design.clone(),
            graphics_mode: overlay.graphics_mode.clone(),
            pack,
            emotion: settings.emotion.clone(),
            character: settings.character.clone(),
            chat_enabled: settings.chat.enabled,
            zone: overlay.zone.clone(),
            layout: overlay.layout.clone(),
            live: overlay.live.clone(),
            starting: overlay.starting.clone(),
            brb: overlay.brb.clone(),
            brb_ends_at: runtime.brb_ends_at,
            ending: overlay.ending.clone(),
            socials: overlay.socials.clone(),
            chat: runtime.chat.iter().cloned().collect(),
            chat_connected: runtime.chat_connected,
            now_playing_enabled: settings.now_playing.enabled,
            now_playing: runtime.now.clone(),
            voice: runtime.voice,
            server_time: now_ms(),
        }
    }

    pub fn state_json(&self) -> String {
        serde_json::to_string(&self.build_state()).unwrap_or_else(|_| "{}".into())
    }

    pub fn voice_json(&self) -> String {
        serde_json::to_string(&self.voice_snapshot()).unwrap_or_else(|_| "{}".into())
    }

    pub fn publish_state(&self) {
        let _ = self.state_tx.send(Arc::new(self.state_json()));
    }

    pub fn publish_voice(&self) {
        let _ = self.voice_tx.send(Arc::new(self.voice_json()));
    }

    pub fn overlay_url(&self, scene: &str) -> String {
        let port = self.port.load(Ordering::Relaxed);
        if port == 0 {
            String::new()
        } else {
            format!("http://127.0.0.1:{port}/overlay?scene={scene}")
        }
    }

    pub fn control_state(&self, version: String) -> ControlState {
        let settings = self.settings_snapshot();
        let pack = self.pack_snapshot().map(|p| p.view);
        let packs = pack::scan_packs(&self.paths);
        let runtime = self.runtime.read().unwrap_or_else(|e| e.into_inner());
        ControlState {
            settings,
            pack,
            packs,
            devices: list_input_devices(),
            voice: runtime.voice,
            mic_error: lock(&self.audio.error).clone(),
            chat: runtime.chat.iter().cloned().collect(),
            chat_connected: runtime.chat_connected,
            now_playing: runtime.now.clone(),
            now_error: runtime.now_error.clone(),
            brb_ends_at: runtime.brb_ends_at,
            overlay_url: self.overlay_url("live"),
            port: self.port.load(Ordering::Relaxed),
            server_error: lock(&self.server_error).clone(),
            hotkeys_available: self.hotkeys_available.load(Ordering::Relaxed),
            version,
            config_path: self.config_path.display().to_string(),
        }
    }

    pub fn update_settings<F>(&self, app: &AppHandle, change: F) -> Result<Settings, String>
    where
        F: FnOnce(&mut Settings),
    {
        let old = self.settings_snapshot();
        let mut next = old.clone();
        change(&mut next);
        next.schema = SCHEMA;
        next.normalize();
        config::save(&self.config_path, &next)?;

        *self.settings.write().unwrap_or_else(|e| e.into_inner()) = next.clone();
        if old.audio.device != next.audio.device || old.mic_enabled != next.mic_enabled {
            self.audio
                .configure(next.audio.device.clone(), next.mic_enabled);
        }
        if old.hotkeys != next.hotkeys {
            shortcuts::register(app, &next, self);
        }
        self.publish_state();
        if let Err(err) = tray::rebuild(app) {
            eprintln!("[png-nes] tray: {err}");
        }

        let core = app
            .try_state::<Arc<Core>>()
            .map(|state| state.inner().clone());
        if let Some(core) = core {
            if old.chat.channel != next.chat.channel {
                twitch::start(core.clone());
            }
            if old.now_playing.token != next.now_playing.token
                || old.now_playing.enabled != next.now_playing.enabled
            {
                nowplaying::start(core);
            }
        }

        let _ = app.emit("settings-changed", &next);
        Ok(next)
    }

    pub fn load_pack_id(&self, app: &AppHandle, id: &str) -> Result<PackView, String> {
        let path = self
            .paths
            .resolve(id)
            .ok_or_else(|| format!("pack not found: {id}"))?;
        let info = pack::load_pack(&path)?;
        let view = info.view.clone();
        let mut settings = self.settings_snapshot();
        settings.pack = view.id.clone();
        if !view.emotions.iter().any(|e| e.key == settings.emotion) {
            settings.emotion = view.default_emotion.clone();
        }
        settings.schema = SCHEMA;
        settings.normalize();
        config::save(&self.config_path, &settings)?;
        *self.settings.write().unwrap_or_else(|e| e.into_inner()) = settings;
        *self.pack.write().unwrap_or_else(|e| e.into_inner()) = Some(info);
        self.publish_state();
        if let Err(err) = tray::rebuild(app) {
            eprintln!("[png-nes] tray: {err}");
        }
        Ok(view)
    }

    pub fn reload_pack(&self, app: &AppHandle) -> Result<PackView, String> {
        let id = self.settings_snapshot().pack;
        if self.paths.resolve(&id).is_some() {
            return self.load_pack_id(app, &id);
        }
        let packs = pack::scan_packs(&self.paths);
        if let Some(first) = packs.first() {
            return self.load_pack_id(app, &first.id);
        }
        Err("no character packs found; add a pack and reload".into())
    }

    pub fn set_emotion_key(&self, app: &AppHandle, emotion: &str) -> Result<Settings, String> {
        let valid = self
            .pack_snapshot()
            .map(|p| p.view.emotions.iter().any(|e| e.key == emotion))
            .unwrap_or(false);
        if !valid {
            return Err(format!("unknown emotion: {emotion}"));
        }
        self.update_settings(app, |s| s.emotion = emotion.to_string())
    }

    pub fn next_emotion(&self, app: &AppHandle) -> Result<(), String> {
        let keys: Vec<String> = self
            .pack_snapshot()
            .map(|p| p.view.emotions.iter().map(|e| e.key.clone()).collect())
            .unwrap_or_default();
        if keys.is_empty() {
            return Err("no emotions in pack".into());
        }
        let current = self.settings_snapshot().emotion;
        let index = keys.iter().position(|k| k == &current).unwrap_or(0);
        self.set_emotion_key(app, &keys[(index + 1) % keys.len()])?;
        Ok(())
    }

    pub fn next_character(&self, app: &AppHandle) -> Result<(), String> {
        let packs = pack::scan_packs(&self.paths);
        if packs.is_empty() {
            return Err("no packs found".into());
        }
        let current = self.settings_snapshot().pack;
        let index = packs.iter().position(|p| p.id == current).unwrap_or(0);
        self.load_pack_id(app, &packs[(index + 1) % packs.len()].id)?;
        Ok(())
    }

    pub fn toggle_mic(&self, app: &AppHandle) -> Result<(), String> {
        self.update_settings(app, |s| s.mic_enabled = !s.mic_enabled)?;
        Ok(())
    }

    pub fn calibrate(&self, app: &AppHandle, ms: u64) -> Result<Settings, String> {
        let duration = std::time::Duration::from_millis(ms.clamp(1000, 10_000));
        let started = std::time::Instant::now();
        let mut samples = Vec::new();
        while started.elapsed() < duration {
            let db = f32::from_bits(self.audio.level.load(Ordering::Relaxed));
            if db > -89.0 {
                samples.push(db);
            }
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        if samples.len() < 10 {
            return Err("microphone is silent; check the input device".into());
        }
        samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let index = (samples.len() * 95 / 100).min(samples.len() - 1);
        let threshold = (samples[index] + 6.0).clamp(-55.0, -12.0);
        self.update_settings(app, |s| s.audio.threshold_db = threshold)
    }

    pub fn set_voice(&self, voice: VoiceState) {
        {
            let mut runtime = self.runtime.write().unwrap_or_else(|e| e.into_inner());
            runtime.voice = voice;
        }
        self.publish_voice();
    }

    pub fn set_chat_connected(&self, connected: bool) {
        {
            let mut runtime = self.runtime.write().unwrap_or_else(|e| e.into_inner());
            if runtime.chat_connected == connected {
                return;
            }
            runtime.chat_connected = connected;
        }
        self.publish_state();
    }

    pub fn push_chat(&self, message: ChatMessage) {
        let max = self.settings_snapshot().chat.max_messages;
        {
            let mut runtime = self.runtime.write().unwrap_or_else(|e| e.into_inner());
            runtime.chat.push_back(message);
            while runtime.chat.len() > max {
                runtime.chat.pop_front();
            }
        }
        self.publish_state();
    }

    pub fn clear_chat(&self) {
        {
            let mut runtime = self.runtime.write().unwrap_or_else(|e| e.into_inner());
            runtime.chat.clear();
        }
        self.publish_state();
    }

    pub fn set_now_playing(&self, now: NowPlaying, error: Option<String>) {
        {
            let mut runtime = self.runtime.write().unwrap_or_else(|e| e.into_inner());
            runtime.now = now;
            runtime.now_error = error;
        }
        self.publish_state();
    }

    pub fn set_now_error(&self, error: Option<String>) {
        {
            let mut runtime = self.runtime.write().unwrap_or_else(|e| e.into_inner());
            if runtime.now_error == error {
                return;
            }
            runtime.now_error = error;
        }
        self.publish_state();
    }

    pub fn brb_start(&self, minutes: u64) {
        let ends = now_ms() + minutes.clamp(1, 180) * 60_000;
        {
            let mut runtime = self.runtime.write().unwrap_or_else(|e| e.into_inner());
            runtime.brb_ends_at = Some(ends);
        }
        self.publish_state();
    }

    pub fn brb_stop(&self) {
        {
            let mut runtime = self.runtime.write().unwrap_or_else(|e| e.into_inner());
            runtime.brb_ends_at = None;
        }
        self.publish_state();
    }

    pub fn set_port(&self, port: u16) {
        self.port.store(port, Ordering::Relaxed);
    }

    pub fn set_server_error(&self, error: Option<String>) {
        *lock(&self.server_error) = error;
    }
}
