use crate::core::Core;
use crate::model::VoiceState;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

pub fn spawn(app: AppHandle, core: Arc<Core>) {
    std::thread::Builder::new()
        .name("png-nes-engine".into())
        .spawn(move || run(app, core))
        .ok();
}

fn run(app: AppHandle, core: Arc<Core>) {
    let tick = Duration::from_millis(33);
    let mut smooth = -90.0f32;
    let mut talking = false;
    let mut shout = false;
    let mut last_voice = Instant::now();
    let mut last_shout = Instant::now();
    let mut last_level_emit = Instant::now();
    let mut last_publish = Instant::now();
    let mut last_frame = Instant::now();
    let mut last_state = VoiceState::default();

    loop {
        std::thread::sleep(tick);
        let now = Instant::now();
        let dt = now
            .duration_since(last_frame)
            .as_secs_f32()
            .clamp(0.005, 0.2);
        last_frame = now;

        let settings = core.settings_snapshot();
        let raw = f32::from_bits(core.audio.level.load(Ordering::Relaxed));
        let target = if settings.mic_enabled { raw } else { -90.0 };
        let tau = if target > smooth {
            settings.audio.attack_ms
        } else {
            settings.audio.release_ms
        };
        let alpha = 1.0 - (-dt / (tau / 1000.0).max(0.005)).exp();
        smooth += (target - smooth) * alpha;
        if !settings.mic_enabled {
            smooth = -90.0;
        }

        let threshold = settings.audio.threshold_db;
        let release_threshold = threshold - 3.0;
        if smooth > release_threshold {
            last_voice = now;
        }
        if smooth > threshold {
            talking = true;
            last_voice = now;
        }
        if talking && now.duration_since(last_voice).as_millis() as u64 >= settings.audio.hold_ms {
            talking = false;
        }
        if settings.audio.shout_enabled && smooth > threshold + settings.audio.shout_offset_db {
            shout = true;
            last_shout = now;
            talking = true;
            last_voice = now;
        }
        if shout && now.duration_since(last_shout).as_millis() as u64 >= 300 {
            shout = false;
        }
        if !settings.audio.shout_enabled || !settings.mic_enabled {
            shout = false;
        }
        if !settings.mic_enabled {
            talking = false;
            last_voice = now - Duration::from_secs(10);
        }

        let voice = VoiceState {
            talking,
            shout,
            level: smooth,
            mic_enabled: settings.mic_enabled,
        };
        let changed = voice != last_state;
        last_state = voice;

        if changed || last_publish.elapsed() >= Duration::from_millis(66) {
            last_publish = now;
            core.set_voice(voice);
        }
        if last_level_emit.elapsed() >= Duration::from_millis(66) {
            last_level_emit = now;
            let _ = app.emit("engine-level", smooth);
        }
        if changed {
            let _ = app.emit("engine-state", voice);
        }
    }
}
