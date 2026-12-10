use crate::model::{
    AudioSettings, BrbSettings, CharacterSettings, EndingSettings, HotkeySettings, LiveSettings,
    OverlaySettings, Settings, Social, StartingSettings, ZoneSettings, SCHEMA,
};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

pub fn load(config_path: &Path, legacy_overlay_path: Option<&Path>) -> (Settings, bool) {
    let legacy_overlay = legacy_overlay_path.and_then(read_json);
    if !config_path.is_file() {
        return (migrated(None, legacy_overlay.as_ref()), true);
    }

    let Ok(text) = fs::read_to_string(config_path) else {
        return (migrated(None, legacy_overlay.as_ref()), true);
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        eprintln!("[png-nes] invalid config {}", config_path.display());
        return (migrated(None, legacy_overlay.as_ref()), true);
    };

    let schema = value.get("schema").and_then(Value::as_u64).unwrap_or(0) as u32;
    if schema >= SCHEMA {
        if let Ok(mut settings) = serde_json::from_value::<Settings>(value.clone()) {
            settings.schema = SCHEMA;
            settings.normalize();
            return (settings, false);
        }
    }

    (migrated(Some(&value), legacy_overlay.as_ref()), true)
}

fn read_json(path: &Path) -> Option<Value> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn merged_default() -> Settings {
    Settings {
        schema: SCHEMA,
        ..Settings::default()
    }
}

fn migrated(legacy_png: Option<&Value>, legacy_overlay: Option<&Value>) -> Settings {
    let mut settings = merged_default();

    if let Some(value) = legacy_png {
        if let Some(language) = value.get("language").and_then(Value::as_str) {
            settings.language = language.to_string();
        }
        if let Some(ui) = value.get("uiGraphics").and_then(Value::as_str) {
            settings.ui_graphics = ui.to_string();
        }
        if let Some(pack) = value.get("pack").and_then(Value::as_str) {
            settings.pack = pack.to_string();
        }
        if let Some(emotion) = value.get("emotion").and_then(Value::as_str) {
            settings.emotion = emotion.to_string();
        }
        if let Some(enabled) = value.get("micEnabled").and_then(Value::as_bool) {
            settings.mic_enabled = enabled;
        }
        if let Some(audio) = value.get("audio") {
            if let Ok(mut audio) = serde_json::from_value::<AudioSettings>(audio.clone()) {
                audio.threshold_db = audio.threshold_db.clamp(-60.0, -10.0);
                settings.audio = audio;
            }
        }
        if let Some(window) = value.get("window") {
            let mut character = CharacterSettings::default();
            if let Some(breathing) = window.get("breathing").and_then(Value::as_bool) {
                character.breathing = breathing;
            }
            if let Some(period) = window.get("breathingPeriodMs").and_then(Value::as_u64) {
                character.breathing_period_ms = period as u32;
            }
            if let Some(scale) = window.get("scale").and_then(Value::as_f64) {
                character.scale = scale as f32;
            }
            settings.character = character;
        }
        if let Some(hotkeys) = value.get("hotkeys") {
            let mut hk = HotkeySettings::default();
            copy_string(hotkeys, "toggleWindow", &mut hk.toggle_window);
            copy_string(hotkeys, "toggleMic", &mut hk.toggle_mic);
            copy_string(hotkeys, "nextCharacter", &mut hk.next_character);
            copy_string(hotkeys, "nextEmotion", &mut hk.next_emotion);
            copy_string(hotkeys, "reloadPack", &mut hk.reload_pack);
            settings.hotkeys = hk;
        }
    }

    if let Some(value) = legacy_overlay {
        if let Some(channel) = value.get("twitchChannel").and_then(Value::as_str) {
            settings.chat.channel = channel.to_string();
        }
        if let Some(enabled) = value.get("chatEnabled").and_then(Value::as_bool) {
            settings.chat.enabled = enabled;
        }
        if let Some(max) = value.get("chatMaxMessages").and_then(Value::as_u64) {
            settings.chat.max_messages = max as usize;
        }
        if let Some(enabled) = value.get("nowPlayingEnabled").and_then(Value::as_bool) {
            settings.now_playing.enabled = enabled;
        }
        if let Some(token) = value.get("dotifyToken").and_then(Value::as_str) {
            settings.now_playing.token = token.to_string();
        }

        let mut overlay = OverlaySettings::default();
        if let Some(accent) = value.get("accent").and_then(Value::as_str) {
            overlay.accent = accent.to_string();
        }
        if let Some(mode) = value.get("graphicsMode").and_then(Value::as_str) {
            overlay.graphics_mode = mode.to_string();
        }
        if let Some(zone) = value.get("zone") {
            if let Ok(zone) = serde_json::from_value::<ZoneSettings>(zone.clone()) {
                overlay.zone = zone;
            }
        }
        if let Some(live) = value.get("live") {
            if let Ok(live) = serde_json::from_value::<LiveSettings>(live.clone()) {
                overlay.live = live;
            }
        }
        if let Some(starting) = value.get("starting") {
            if let Ok(starting) = serde_json::from_value::<StartingSettings>(starting.clone()) {
                overlay.starting = starting;
            }
        }
        if let Some(brb) = value.get("brb") {
            if let Ok(brb) = serde_json::from_value::<BrbSettings>(brb.clone()) {
                overlay.brb = brb;
            }
        }
        if let Some(ending) = value.get("ending") {
            if let Ok(ending) = serde_json::from_value::<EndingSettings>(ending.clone()) {
                overlay.ending = ending;
            }
        }
        if let Some(socials) = value.get("socials") {
            if let Ok(mut socials) = serde_json::from_value::<Vec<Social>>(socials.clone()) {
                socials.truncate(8);
                overlay.socials = socials;
            }
        }
        settings.overlay = overlay;
    }

    settings.schema = SCHEMA;
    settings.normalize();
    settings
}

fn copy_string(value: &Value, key: &str, target: &mut String) {
    if let Some(text) = value.get(key).and_then(Value::as_str) {
        if !text.trim().is_empty() {
            *target = text.to_string();
        }
    }
}

pub fn save(path: &Path, settings: &Settings) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = path.with_extension(format!("json.{stamp}.tmp"));
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    #[cfg(target_os = "windows")]
    {
        if path.exists() {
            fs::remove_file(path).map_err(|e| e.to_string())?;
        }
    }
    fs::rename(&tmp, path).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn sanitize_profile_name(name: &str) -> Result<String, String> {
    let cleaned: String = name
        .trim()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.'))
        .collect();
    let cleaned = cleaned.trim().trim_matches('.').to_string();
    if cleaned.is_empty() {
        return Err("empty profile name".into());
    }
    if cleaned.chars().count() > 64 {
        return Err("profile name is too long".into());
    }
    Ok(cleaned)
}

fn profile_path(dir: &Path, name: &str) -> Result<PathBuf, String> {
    let name = sanitize_profile_name(name)?;
    Ok(dir.join(format!("{name}.json")))
}

pub fn list_profiles(dir: &Path) -> Vec<crate::model::ProfileInfo> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<crate::model::ProfileInfo> = entries
        .flatten()
        .filter(|e| e.path().extension().and_then(|x| x.to_str()) == Some("json"))
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_stem()?.to_str()?.to_string();
            let modified = entry
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            Some(crate::model::ProfileInfo {
                name,
                modified_ms: modified,
            })
        })
        .collect();
    out.sort_by_key(|a| std::cmp::Reverse(a.modified_ms));
    out
}

pub fn save_profile(dir: &Path, name: &str, settings: &Settings) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let path = profile_path(dir, name)?;
    let mut settings = settings.clone();
    settings.schema = SCHEMA;
    settings.normalize();
    save(&path, &settings)
}

pub fn load_profile(dir: &Path, name: &str) -> Result<Settings, String> {
    let path = profile_path(dir, name)?;
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut settings: Settings =
        serde_json::from_str(&text).map_err(|e| format!("invalid profile: {e}"))?;
    settings.schema = SCHEMA;
    settings.normalize();
    Ok(settings)
}

pub fn delete_profile(dir: &Path, name: &str) -> Result<(), String> {
    let path = profile_path(dir, name)?;
    if path.is_file() {
        fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn export_settings(path: &Path, settings: &Settings) -> Result<(), String> {
    let mut settings = settings.clone();
    settings.schema = SCHEMA;
    save(path, &settings)
}

pub fn import_settings(path: &Path) -> Result<Settings, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut settings: Settings =
        serde_json::from_str(&text).map_err(|e| format!("invalid profile: {e}"))?;
    settings.schema = SCHEMA;
    settings.normalize();
    Ok(settings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn migrates_legacy_configs() {
        let png = json!({
            "language": "ru",
            "uiGraphics": "svg",
            "pack": "shork",
            "emotion": "happy",
            "micEnabled": false,
            "audio": { "device": null, "thresholdDb": -27.0, "shoutOffsetDb": 12.0, "holdMs": 100, "attackMs": 30.0, "releaseMs": 150.0, "shoutEnabled": false },
            "window": { "breathing": false, "breathingPeriodMs": 4200, "scale": 1.25 },
            "hotkeys": { "toggleWindow": "Ctrl+Alt+H" }
        });
        let overlay = json!({
            "twitchChannel": "#ShorkAlartim",
            "graphicsMode": "svg",
            "chatEnabled": true,
            "chatMaxMessages": 42,
            "dotifyToken": "secret",
            "zone": { "enabled": true, "x": 10, "y": 20, "width": 400, "height": 400 },
            "live": { "title": "STREAM", "subtitle": "hi" }
        });

        let settings = migrated(Some(&png), Some(&overlay));
        assert_eq!(settings.schema, SCHEMA);
        assert_eq!(settings.language, "ru");
        assert_eq!(settings.ui_graphics, "svg");
        assert_eq!(settings.pack, "shork");
        assert_eq!(settings.emotion, "happy");
        assert!(!settings.mic_enabled);
        assert_eq!(settings.audio.threshold_db, -27.0);
        assert!(!settings.audio.shout_enabled);
        assert!(!settings.character.breathing);
        assert_eq!(settings.character.breathing_period_ms, 4200);
        assert_eq!(settings.character.scale, 1.25);
        assert_eq!(settings.hotkeys.toggle_window, "Ctrl+Alt+H");
        assert_eq!(settings.chat.channel, "ShorkAlartim");
        assert_eq!(settings.chat.max_messages, 42);
        assert_eq!(settings.now_playing.token, "secret");
        assert_eq!(settings.overlay.graphics_mode, "svg");
        assert_eq!(settings.overlay.zone.width, 400);
        assert_eq!(settings.overlay.live.subtitle, "hi");
    }
}
