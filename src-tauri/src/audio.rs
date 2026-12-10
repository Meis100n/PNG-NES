use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample, Stream, StreamConfig};
use serde::Serialize;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MicStatus {
    pub ok: bool,
    pub message: String,
}

pub enum AudioCmd {
    Configure {
        device: Option<String>,
        enabled: bool,
    },
    Shutdown,
}

pub struct AudioHandle {
    tx: Mutex<Sender<AudioCmd>>,
    pub level: Arc<AtomicU32>,
    pub error: Arc<Mutex<Option<String>>>,
}

impl AudioHandle {
    pub fn spawn(app: AppHandle) -> Self {
        let (tx, rx) = mpsc::channel();
        let level = Arc::new(AtomicU32::new((-90.0f32).to_bits()));
        let error = Arc::new(Mutex::new(None));
        let thread_level = level.clone();
        let thread_error = error.clone();
        std::thread::Builder::new()
            .name("png-nes-audio".into())
            .spawn(move || audio_thread(rx, app, thread_level, thread_error))
            .ok();
        Self {
            tx: Mutex::new(tx),
            level,
            error,
        }
    }

    pub fn configure(&self, device: Option<String>, enabled: bool) {
        if let Ok(tx) = self.tx.lock() {
            let _ = tx.send(AudioCmd::Configure { device, enabled });
        }
    }

    pub fn shutdown(&self) {
        if let Ok(tx) = self.tx.lock() {
            let _ = tx.send(AudioCmd::Shutdown);
        }
    }
}

fn audio_thread(
    rx: Receiver<AudioCmd>,
    app: AppHandle,
    level: Arc<AtomicU32>,
    error: Arc<Mutex<Option<String>>>,
) {
    let host = cpal::default_host();
    let mut stream: Option<Stream> = None;
    let mut enabled = false;
    let mut device: Option<String> = None;
    let mut retry_at: Option<Instant> = None;
    let mut attempts = 0u8;
    let mut last_status: Option<String> = None;

    loop {
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(AudioCmd::Configure {
                device: new_device,
                enabled: new_enabled,
            }) => {
                // Drop the old stream before opening a new one.
                stream = None;
                enabled = new_enabled;
                device = new_device;
                retry_at = None;
                attempts = 0;
                last_status = None;

                if !enabled {
                    store_db(&level, -90.0);
                    set_error(&error, None);
                    emit_status(&app, true, "disabled", &mut last_status);
                    continue;
                }

                set_error(&error, None);
                match open_stream(&host, device.clone(), level.clone(), error.clone()) {
                    Ok((new_stream, name)) => {
                        stream = Some(new_stream);
                        emit_status(&app, true, &name, &mut last_status);
                    }
                    Err(message) => {
                        store_db(&level, -90.0);
                        set_error(&error, Some(message.clone()));
                        emit_status(&app, false, &message, &mut last_status);
                        retry_at = Some(Instant::now() + Duration::from_secs(2));
                        attempts = 1;
                    }
                }
            }
            Ok(AudioCmd::Shutdown) => break,
            Err(RecvTimeoutError::Timeout) => {
                // The device may be busy right after startup (e.g. after a crash
                // or another instance). Retry a few times without user action.
                if enabled
                    && stream.is_none()
                    && attempts < 6
                    && retry_at.is_some_and(|at| Instant::now() >= at)
                {
                    retry_at = None;
                    attempts += 1;
                    match open_stream(&host, device.clone(), level.clone(), error.clone()) {
                        Ok((new_stream, name)) => {
                            stream = Some(new_stream);
                            set_error(&error, None);
                            emit_status(&app, true, &name, &mut last_status);
                        }
                        Err(message) => {
                            store_db(&level, -90.0);
                            set_error(&error, Some(message.clone()));
                            emit_status(&app, false, &message, &mut last_status);
                            retry_at = Some(Instant::now() + Duration::from_secs(2));
                        }
                    }
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    drop(stream);
    store_db(&level, -90.0);
}

fn open_stream(
    host: &cpal::Host,
    device: Option<String>,
    level: Arc<AtomicU32>,
    error: Arc<Mutex<Option<String>>>,
) -> Result<(Stream, String), String> {
    let (stream, name) = build_stream(host, device, level, error)?;
    stream
        .play()
        .map_err(|err| format!("cannot start stream: {err}"))?;
    Ok((stream, name))
}

fn emit_status(app: &AppHandle, ok: bool, message: &str, last: &mut Option<String>) {
    if last.as_deref() == Some(message) {
        return;
    }
    *last = Some(message.to_string());
    let _ = app.emit(
        "mic-status",
        MicStatus {
            ok,
            message: message.to_string(),
        },
    );
}

fn build_stream(
    host: &cpal::Host,
    device_name: Option<String>,
    level: Arc<AtomicU32>,
    error: Arc<Mutex<Option<String>>>,
) -> Result<(Stream, String), String> {
    let device = match device_name.as_deref() {
        Some(name) => {
            let mut found = None;
            if let Ok(devices) = host.input_devices() {
                for device in devices {
                    if device.to_string() == name {
                        found = Some(device);
                        break;
                    }
                }
            }
            found.ok_or_else(|| format!("input device not found: {name}"))?
        }
        None => host
            .default_input_device()
            .ok_or_else(|| "no default input device".to_string())?,
    };

    let name = device.to_string();
    let supported = device
        .default_input_config()
        .map_err(|e| format!("no input config: {e}"))?;
    let channels = supported.channels() as usize;
    let format = supported.sample_format();
    let config: StreamConfig = supported.into();

    let stream = match format {
        SampleFormat::F32 => make_stream::<f32>(&device, &config, channels, level, error),
        SampleFormat::I16 => make_stream::<i16>(&device, &config, channels, level, error),
        SampleFormat::U16 => make_stream::<u16>(&device, &config, channels, level, error),
        SampleFormat::I32 => make_stream::<i32>(&device, &config, channels, level, error),
        other => Err(format!("unsupported sample format: {other:?}")),
    }?;

    Ok((stream, name))
}

fn make_stream<T>(
    device: &cpal::Device,
    config: &StreamConfig,
    channels: usize,
    level: Arc<AtomicU32>,
    error: Arc<Mutex<Option<String>>>,
) -> Result<Stream, String>
where
    T: SizedSample + Copy,
    f32: FromSample<T>,
{
    let error_cb = {
        let error = error.clone();
        move |err: cpal::Error| set_error(&error, Some(err.to_string()))
    };
    device
        .build_input_stream(
            *config,
            move |data: &[T], _| {
                let value = rms(data, channels);
                store_level(&level, value);
            },
            error_cb,
            None,
        )
        .map_err(|e| format!("cannot open input stream: {e}"))
}

fn rms<T>(data: &[T], channels: usize) -> f32
where
    T: SizedSample + Copy,
    f32: FromSample<T>,
{
    if channels == 0 || data.is_empty() {
        return 0.0;
    }
    let mut sum = 0.0f64;
    let mut frames = 0usize;
    for frame in data.chunks(channels) {
        let mut acc = 0.0f64;
        for sample in frame {
            let value: f32 = f32::from_sample(*sample);
            acc += value as f64;
        }
        let mono = acc / frame.len() as f64;
        sum += mono * mono;
        frames += 1;
    }
    if frames == 0 {
        0.0
    } else {
        (sum / frames as f64).sqrt() as f32
    }
}

fn store_level(level: &AtomicU32, rms: f32) {
    let db = if !rms.is_finite() || rms <= 1e-7 {
        -90.0
    } else {
        (20.0 * rms.log10()).clamp(-90.0, 0.0)
    };
    level.store(db.to_bits(), Ordering::Relaxed);
}

fn store_db(level: &AtomicU32, db: f32) {
    level.store(db.to_bits(), Ordering::Relaxed);
}

fn set_error(error: &Mutex<Option<String>>, value: Option<String>) {
    if let Ok(mut guard) = error.lock() {
        *guard = value;
    }
}

pub fn list_input_devices() -> Vec<String> {
    let host = cpal::default_host();
    let mut names: Vec<String> = Vec::new();
    if let Ok(devices) = host.input_devices() {
        for device in devices {
            let name = device.to_string();
            if !names.iter().any(|n| n == &name) {
                names.push(name);
            }
        }
    }
    names
}
