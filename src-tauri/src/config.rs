use crate::model::{ProfileInfo, Settings};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

pub fn load_settings(path: &Path) -> (Settings, bool) {
    if !path.is_file() {
        return (Settings::default(), true);
    }
    match fs::read_to_string(path) {
        Ok(text) => match serde_json::from_str::<Settings>(&text) {
            Ok(mut settings) => {
                settings.normalize();
                (settings, false)
            }
            Err(err) => {
                eprintln!("[png-nes] invalid config {}: {err}", path.display());
                (Settings::default(), false)
            }
        },
        Err(err) => {
            eprintln!("[png-nes] cannot read config {}: {err}", path.display());
            (Settings::default(), false)
        }
    }
}

pub fn save_settings(path: &Path, settings: &Settings) -> Result<(), String> {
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
    // Windows `rename` refuses to replace an existing file.
    #[cfg(target_os = "windows")]
    {
        if path.exists() {
            fs::remove_file(path).map_err(|e| e.to_string())?;
        }
    }
    fs::rename(&tmp, path).map_err(|e| e.to_string())?;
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

pub fn list_profiles(dir: &Path) -> Vec<ProfileInfo> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<ProfileInfo> = entries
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
            Some(ProfileInfo {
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
    save_settings(&path, settings)
}

pub fn load_profile(dir: &Path, name: &str) -> Result<Settings, String> {
    let path = profile_path(dir, name)?;
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut settings: Settings =
        serde_json::from_str(&text).map_err(|e| format!("invalid profile: {e}"))?;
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
    save_settings(path, settings)
}

pub fn import_settings(path: &Path) -> Result<Settings, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut settings: Settings =
        serde_json::from_str(&text).map_err(|e| format!("invalid profile: {e}"))?;
    settings.normalize();
    Ok(settings)
}
