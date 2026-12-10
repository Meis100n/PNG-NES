use crate::core::Core;
use crate::model::NowPlaying;
use crate::util::{lock, now_ms};
use serde::Deserialize;
use std::sync::Arc;
use std::time::Duration;
use tokio_util::sync::CancellationToken;

pub fn start(core: Arc<Core>) {
    let cancel = CancellationToken::new();
    {
        let mut current = lock(&core.np_cancel);
        if let Some(old) = current.take() {
            old.cancel();
        }
        *current = Some(cancel.clone());
    }

    tauri::async_runtime::spawn(async move {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(8))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        let mut last_error: Option<String> = None;

        loop {
            if cancel.is_cancelled() {
                break;
            }
            let (enabled, token) = {
                let config = core.settings_snapshot();
                (config.now_playing.enabled, config.now_playing.token.clone())
            };
            if !enabled || token.is_empty() {
                core.set_now_playing(NowPlaying::default(), None);
                last_error = None;
                tokio::select! {
                    _ = cancel.cancelled() => break,
                    _ = tokio::time::sleep(Duration::from_secs(3)) => {}
                }
                continue;
            }

            match fetch(&client, &token).await {
                Ok(now) => {
                    core.set_now_playing(now, None);
                    last_error = None;
                }
                Err(err) => {
                    if last_error.as_deref() != Some(err.as_str()) {
                        eprintln!("[png-nes] dotify: {err}");
                        last_error = Some(err.clone());
                    }
                    core.set_now_error(Some(err));
                }
            }

            tokio::select! {
                _ = cancel.cancelled() => break,
                _ = tokio::time::sleep(Duration::from_secs(2)) => {}
            }
        }
    });
}

#[derive(Debug, Deserialize)]
struct DotifyNow {
    #[serde(default)]
    is_playing: bool,
    track: Option<DotifyTrack>,
    #[serde(default)]
    position_ms: u64,
    #[serde(default)]
    updated_at: u64,
}

#[derive(Debug, Deserialize)]
struct DotifyTrack {
    title: Option<String>,
    artist: Option<String>,
    cover_art: Option<String>,
    #[serde(default)]
    duration_ms: u64,
}

async fn fetch(client: &reqwest::Client, token: &str) -> Result<NowPlaying, String> {
    let mut url =
        reqwest::Url::parse("https://api.dotify.fun/oauth/now").map_err(|e| e.to_string())?;
    url.query_pairs_mut().append_pair("token", token);
    let response = client
        .get(url)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| format!("Dotify: {}", describe_error(&e)))?;

    if response.status() == reqwest::StatusCode::UNAUTHORIZED
        || response.status() == reqwest::StatusCode::FORBIDDEN
    {
        return Err("Токен Dotify недействителен".into());
    }
    if !response.status().is_success() {
        return Err(format!("Dotify HTTP {}", response.status()));
    }

    let data: DotifyNow = response
        .json()
        .await
        .map_err(|_| "Dotify: invalid response".to_string())?;
    let now = now_ms();
    let updated = if data.updated_at > 10_000_000_000 {
        data.updated_at
    } else {
        data.updated_at.saturating_mul(1000)
    };

    let track = data.track;
    let duration_ms = track.as_ref().map(|t| t.duration_ms).unwrap_or(0);
    let mut position = data.position_ms;
    if data.is_playing && updated > 0 {
        position = position.saturating_add(now.saturating_sub(updated).min(15_000));
    }
    if duration_ms > 0 {
        position = position.min(duration_ms);
    }

    Ok(NowPlaying {
        playing: data.is_playing && track.is_some(),
        title: track
            .as_ref()
            .and_then(|t| t.title.clone())
            .unwrap_or_default(),
        artist: track
            .as_ref()
            .and_then(|t| t.artist.clone())
            .unwrap_or_default(),
        cover: track
            .as_ref()
            .and_then(|t| t.cover_art.clone())
            .map(absolute_cover)
            .unwrap_or_default(),
        duration_ms,
        position_ms: position,
        fetched_at: now,
    })
}

fn describe_error(err: &reqwest::Error) -> &'static str {
    if err.is_timeout() {
        "timeout"
    } else if err.is_connect() {
        "connection failed"
    } else if err.is_decode() {
        "invalid response"
    } else if err.is_status() {
        "bad status"
    } else {
        "request failed"
    }
}

fn absolute_cover(value: String) -> String {
    if value.starts_with("http://") || value.starts_with("https://") {
        value
    } else if let Some(rest) = value.strip_prefix("//") {
        format!("https://{rest}")
    } else if value.starts_with('/') {
        format!("https://api.dotify.fun{value}")
    } else if value.is_empty() {
        value
    } else {
        format!("https://api.dotify.fun/{value}")
    }
}
