use crate::model::{
    CanvasMeta, EmotionView, LocalizedName, NameInput, PackMeta, PackSummary, PackView, ShoutView,
};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct PackPaths {
    pub dirs: Vec<PathBuf>,
}

impl PackPaths {
    pub fn new(resource_dir: Option<PathBuf>, app_data_dir: Option<PathBuf>) -> Self {
        let mut dirs = Vec::new();

        if let Some(data) = app_data_dir {
            dirs.push(data.join("packs"));
        }
        if let Some(res) = resource_dir {
            for candidate in [
                res.join("packs"),
                res.join("_up_").join("packs"),
                res.join("resources").join("packs"),
            ] {
                if candidate.is_dir() {
                    dirs.push(candidate);
                }
            }
        }
        // Development / portable layout: packs next to the repository root.
        let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .map(|p| p.join("packs"));
        if let Some(dev) = dev {
            if dev.is_dir() {
                dirs.push(dev);
            }
        }
        if let Ok(cwd) = std::env::current_dir() {
            let local = cwd.join("packs");
            if local.is_dir() {
                dirs.push(local);
            }
        }

        let mut seen = std::collections::HashSet::new();
        dirs.retain(|d| seen.insert(d.clone()));
        Self { dirs }
    }

    pub fn resolve(&self, id_or_path: &str) -> Option<PathBuf> {
        let path = PathBuf::from(id_or_path);
        if path.is_absolute() && path.join("meta.json").is_file() {
            return Some(path);
        }
        for dir in &self.dirs {
            let candidate = dir.join(id_or_path);
            if candidate.join("meta.json").is_file() {
                return Some(candidate);
            }
        }
        // The folder name and `meta.json` id may differ.
        scan_packs(self)
            .into_iter()
            .find(|pack| pack.id == id_or_path)
            .map(|pack| PathBuf::from(pack.path))
    }
}

pub fn scan_packs(paths: &PackPaths) -> Vec<PackSummary> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for dir in &paths.dirs {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        let mut local: Vec<PackSummary> = entries
            .flatten()
            .filter(|e| e.path().is_dir())
            .filter_map(|e| {
                let path = e.path();
                let meta_path = path.join("meta.json");
                if !meta_path.is_file() {
                    return None;
                }
                let text = fs::read_to_string(meta_path).ok()?;
                let meta: PackMeta = serde_json::from_str(&text).ok()?;
                let id = meta
                    .id
                    .clone()
                    .or_else(|| path.file_name()?.to_str().map(str::to_string))?;
                Some(PackSummary {
                    id,
                    name: meta.name,
                    path: path.to_string_lossy().to_string(),
                })
            })
            .collect();
        local.sort_by_key(|a| a.name.to_lowercase());
        for pack in local {
            if seen.insert(pack.id.clone()) {
                out.push(pack);
            }
        }
    }
    out
}

pub fn load_pack(dir: &Path) -> Result<PackView, String> {
    let dir = dir
        .canonicalize()
        .map_err(|e| format!("pack path {}: {e}", dir.display()))?;
    let meta_path = dir.join("meta.json");
    let text = fs::read_to_string(&meta_path)
        .map_err(|e| format!("cannot read {}: {e}", meta_path.display()))?;
    let meta: PackMeta =
        serde_json::from_str(&text).map_err(|e| format!("invalid meta.json: {e}"))?;
    if meta.format > 1 {
        return Err(format!("unsupported pack format: {}", meta.format));
    }

    if meta.emotions.is_empty() {
        return Err("pack has no emotions".into());
    }

    let id = meta
        .id
        .clone()
        .or_else(|| dir.file_name().and_then(|n| n.to_str()).map(str::to_string))
        .unwrap_or_else(|| "pack".into());
    let default_emotion = pick_default(&meta);
    let mut ordered: Vec<(&String, &crate::model::EmotionMeta)> = meta.emotions.iter().collect();
    ordered.sort_by(|(ka, _), (kb, _)| {
        let da = *ka == &default_emotion;
        let db = *kb == &default_emotion;
        db.cmp(&da).then_with(|| ka.cmp(kb))
    });

    let mut emotions = Vec::with_capacity(ordered.len());
    for (key, emotion) in ordered {
        let idle = data_url(&dir, &emotion.idle)?;
        let talk = data_url(&dir, &emotion.talk)?;
        emotions.push(EmotionView {
            key: key.clone(),
            name: emotion_name(emotion.name.as_ref(), key),
            idle,
            talk,
        });
    }

    let shout = meta.shout.and_then(|s| {
        if meta.emotions.contains_key(&s.emotion) {
            Some(ShoutView {
                enabled: s.enabled,
                emotion: s.emotion,
                hold_ms: s.hold_ms.clamp(120, 1500),
            })
        } else {
            None
        }
    });

    Ok(PackView {
        id,
        name: meta.name,
        canvas: CanvasMeta {
            width: meta.canvas.width.clamp(64, 4096),
            height: meta.canvas.height.clamp(64, 4096),
            fit: meta.canvas.fit,
            anchor: meta.canvas.anchor,
        },
        default_emotion,
        emotions,
        shout,
        source: dir.to_string_lossy().to_string(),
    })
}

fn pick_default(meta: &PackMeta) -> String {
    if let Some(wanted) = meta.default_emotion.as_ref() {
        if meta.emotions.contains_key(wanted) {
            return wanted.clone();
        }
    }
    if meta.emotions.contains_key("neutral") {
        return "neutral".into();
    }
    meta.emotions.keys().next().cloned().unwrap_or_default()
}

fn emotion_name(name: Option<&NameInput>, key: &str) -> LocalizedName {
    match name {
        Some(input) => input.localized(),
        None => {
            let pretty = key
                .split(['_', '-'])
                .map(|part| {
                    let mut chars = part.chars();
                    match chars.next() {
                        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                        None => String::new(),
                    }
                })
                .collect::<Vec<_>>()
                .join(" ");
            LocalizedName {
                ru: pretty.clone(),
                en: pretty,
            }
        }
    }
}

fn data_url(base: &Path, relative: &str) -> Result<String, String> {
    let path = base.join(relative);
    let canonical = path
        .canonicalize()
        .map_err(|e| format!("missing sprite {}: {e}", path.display()))?;
    if !canonical.starts_with(base) {
        return Err(format!("sprite path escapes pack: {relative}"));
    }
    let bytes = fs::read(&canonical)
        .map_err(|e| format!("cannot read sprite {}: {e}", canonical.display()))?;
    let mime = mime_for(&canonical);
    Ok(format!("data:{mime};base64,{}", STANDARD.encode(bytes)))
}

fn mime_for(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "webp" => "image/webp",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "avif" => "image/avif",
        _ => "image/png",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_pack_from_directory() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root =
            std::env::temp_dir().join(format!("png-nes-pack-test-{}-{stamp}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let png = include_bytes!("../tests/fixtures/1x1.png");
        fs::write(root.join("neutral_idle.png"), png).unwrap();
        fs::write(root.join("neutral_talk.png"), png).unwrap();
        fs::write(
            root.join("meta.json"),
            r#"{"format":1,"id":"test","name":"Test","emotions":{"neutral":{"idle":"neutral_idle.png","talk":"neutral_talk.png"}}}"#,
        )
        .unwrap();

        let pack = load_pack(&root).expect("pack loads");
        assert_eq!(pack.id, "test");
        assert_eq!(pack.emotions.len(), 1);
        assert_eq!(pack.default_emotion, "neutral");
        assert!(pack.emotions[0].idle.starts_with("data:image/png;base64,"));
        assert!(pack.shout.is_none());

        let _ = fs::remove_dir_all(&root);
    }
}
