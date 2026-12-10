use crate::model::{EngineState, Settings};
use crate::util::lock;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

pub struct Engine {
    pub state: Arc<Mutex<EngineState>>,
    pub stop: Arc<AtomicBool>,
}

impl Engine {
    pub fn spawn(app: AppHandle, settings: Arc<Mutex<Settings>>, level: Arc<AtomicU32>) -> Self {
        let state = Arc::new(Mutex::new(EngineState {
            talking: false,
            shout: false,
            level: -90.0,
        }));
        let stop = Arc::new(AtomicBool::new(false));

        let thread_state = state.clone();
        let thread_stop = stop.clone();
        std::thread::Builder::new()
            .name("png-nes-engine".into())
            .spawn(move || {
                run(app, settings, level, thread_state, thread_stop);
            })
            .ok();

        Self { state, stop }
    }

    pub fn snapshot(&self) -> EngineState {
        *lock(&self.state)
    }
}

fn run(
    app: AppHandle,
    settings: Arc<Mutex<Settings>>,
    level: Arc<AtomicU32>,
    state: Arc<Mutex<EngineState>>,
    stop: Arc<AtomicBool>,
) {
    let tick = Duration::from_millis(33);
    let mut smooth = -90.0f32;
    let mut talking = false;
    let mut shout = false;
    let mut last_voice = Instant::now();
    let mut last_shout = Instant::now();
    let mut last_level_emit = Instant::now();
    let mut last_state_emit = Instant::now() - Duration::from_secs(2);
    let mut last_frame = Instant::now();

    while !stop.load(Ordering::Relaxed) {
        std::thread::sleep(tick);
        let now = Instant::now();
        let dt = now
            .duration_since(last_frame)
            .as_secs_f32()
            .clamp(0.005, 0.2);
        last_frame = now;

        let cfg = lock(&settings).clone();
        let raw = f32::from_bits(level.load(Ordering::Relaxed));
        let target = if cfg.mic_enabled { raw } else { -90.0 };
        let tau = if target > smooth {
            cfg.audio.attack_ms
        } else {
            cfg.audio.release_ms
        };
        let alpha = 1.0 - (-dt / (tau / 1000.0).max(0.005)).exp();
        smooth += (target - smooth) * alpha;
        if !cfg.mic_enabled {
            smooth = -90.0;
        }

        let threshold = cfg.audio.threshold_db;
        let release_threshold = threshold - 3.0;

        if smooth > release_threshold {
            last_voice = now;
        }
        if smooth > threshold {
            talking = true;
            last_voice = now;
        }
        if talking && now.duration_since(last_voice).as_millis() as u64 >= cfg.audio.hold_ms {
            talking = false;
        }

        if cfg.audio.shout_enabled && smooth > threshold + cfg.audio.shout_offset_db {
            shout = true;
            last_shout = now;
            talking = true;
            last_voice = now;
        }
        if shout && now.duration_since(last_shout).as_millis() as u64 >= 300 {
            shout = false;
        }
        if !cfg.audio.shout_enabled || !cfg.mic_enabled {
            shout = false;
        }
        if !cfg.mic_enabled {
            talking = false;
            last_voice = now - Duration::from_secs(10);
        }

        let changed = {
            let mut guard = lock(&state);
            let changed = guard.talking != talking || guard.shout != shout;
            guard.talking = talking;
            guard.shout = shout;
            guard.level = smooth;
            changed
        };
        if changed || last_state_emit.elapsed() >= Duration::from_millis(1000) {
            last_state_emit = now;
            let _ = app.emit(
                "engine-state",
                EngineState {
                    talking,
                    shout,
                    level: smooth,
                },
            );
        }

        if last_level_emit.elapsed() >= Duration::from_millis(66) {
            last_level_emit = now;
            let _ = app.emit("engine-level", smooth);
        }
    }
}
