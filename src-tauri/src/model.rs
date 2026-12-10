use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const DEFAULT_PACK: &str = "my-character";
pub const DEFAULT_EMOTION: &str = "neutral";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub language: String,
    pub ui_graphics: String,
    pub pack: String,
    pub emotion: String,
    pub mic_enabled: bool,
    pub audio: AudioSettings,
    pub window: WindowSettings,
    pub hotkeys: HotkeySettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "auto".into(),
            ui_graphics: "css".into(),
            pack: DEFAULT_PACK.into(),
            emotion: DEFAULT_EMOTION.into(),
            mic_enabled: true,
            audio: AudioSettings::default(),
            window: WindowSettings::default(),
            hotkeys: HotkeySettings::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct AudioSettings {
    pub device: Option<String>,
    pub threshold_db: f32,
    pub shout_offset_db: f32,
    pub hold_ms: u64,
    pub attack_ms: f32,
    pub release_ms: f32,
    pub shout_enabled: bool,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            device: None,
            threshold_db: -28.0,
            shout_offset_db: 10.0,
            hold_ms: 120,
            attack_ms: 40.0,
            release_ms: 160.0,
            shout_enabled: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct WindowSettings {
    pub mode: String,
    pub chroma_color: String,
    pub solid_color: String,
    pub width: u32,
    pub height: u32,
    pub scale: f32,
    pub always_on_top: bool,
    pub click_through: bool,
    pub breathing: bool,
    pub breathing_period_ms: u32,
    pub x: Option<i32>,
    pub y: Option<i32>,
}

impl Default for WindowSettings {
    fn default() -> Self {
        Self {
            // Chroma key is the reliable path under Wayland compositors.
            mode: if cfg!(target_os = "linux") {
                "chromakey".into()
            } else {
                "transparent".into()
            },
            chroma_color: "#00FF00".into(),
            solid_color: "#101014".into(),
            width: 512,
            height: 512,
            scale: 1.0,
            always_on_top: true,
            click_through: false,
            breathing: true,
            breathing_period_ms: 3500,
            x: None,
            y: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct HotkeySettings {
    pub toggle_window: String,
    pub toggle_mic: String,
    pub next_character: String,
    pub toggle_chroma: String,
    pub next_emotion: String,
    pub reload_pack: String,
}

impl Default for HotkeySettings {
    fn default() -> Self {
        Self {
            toggle_window: "CommandOrControl+Alt+H".into(),
            toggle_mic: "CommandOrControl+Alt+M".into(),
            next_character: "CommandOrControl+Alt+C".into(),
            toggle_chroma: "CommandOrControl+Alt+K".into(),
            next_emotion: "CommandOrControl+Alt+E".into(),
            reload_pack: "CommandOrControl+Alt+R".into(),
        }
    }
}

impl Settings {
    pub fn normalize(&mut self) {
        if !matches!(self.language.as_str(), "auto" | "ru" | "en") {
            self.language = "auto".into();
        }
        if !matches!(self.ui_graphics.as_str(), "css" | "svg") {
            self.ui_graphics = "css".into();
        }
        if self.pack.trim().is_empty() {
            self.pack = DEFAULT_PACK.into();
        }
        if self.emotion.trim().is_empty() {
            self.emotion = DEFAULT_EMOTION.into();
        }

        let a = &mut self.audio;
        a.threshold_db = a.threshold_db.clamp(-60.0, -10.0);
        a.shout_offset_db = a.shout_offset_db.clamp(3.0, 20.0);
        a.hold_ms = a.hold_ms.clamp(20, 2000);
        a.attack_ms = a.attack_ms.clamp(5.0, 300.0);
        a.release_ms = a.release_ms.clamp(20.0, 800.0);
        if a.device.as_deref().map(str::trim).unwrap_or("").is_empty() {
            a.device = None;
        }

        let w = &mut self.window;
        if !matches!(w.mode.as_str(), "transparent" | "chromakey" | "solid") {
            w.mode = "chromakey".into();
        }
        if !is_hex_color(&w.chroma_color) {
            w.chroma_color = "#00FF00".into();
        }
        if !is_hex_color(&w.solid_color) {
            w.solid_color = "#101014".into();
        }
        w.width = w.width.clamp(128, 2048);
        w.height = w.height.clamp(128, 2048);
        w.scale = w.scale.clamp(0.5, 2.0);
        w.breathing_period_ms = w.breathing_period_ms.clamp(1500, 8000);

        let defaults = HotkeySettings::default();
        if self.hotkeys.toggle_window.trim().is_empty() {
            self.hotkeys.toggle_window = defaults.toggle_window;
        }
        if self.hotkeys.toggle_mic.trim().is_empty() {
            self.hotkeys.toggle_mic = defaults.toggle_mic;
        }
        if self.hotkeys.next_character.trim().is_empty() {
            self.hotkeys.next_character = defaults.next_character;
        }
        if self.hotkeys.toggle_chroma.trim().is_empty() {
            self.hotkeys.toggle_chroma = defaults.toggle_chroma;
        }
        if self.hotkeys.next_emotion.trim().is_empty() {
            self.hotkeys.next_emotion = defaults.next_emotion;
        }
        if self.hotkeys.reload_pack.trim().is_empty() {
            self.hotkeys.reload_pack = defaults.reload_pack;
        }
    }
}

fn is_hex_color(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(|b| b.is_ascii_hexdigit())
}

// ── pack ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackMeta {
    #[serde(default)]
    pub format: u32,
    #[serde(default)]
    pub id: Option<String>,
    pub name: String,
    #[serde(default)]
    pub canvas: CanvasMeta,
    #[serde(default)]
    pub default_emotion: Option<String>,
    #[serde(default)]
    pub emotions: BTreeMap<String, EmotionMeta>,
    #[serde(default)]
    pub shout: Option<ShoutMeta>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanvasMeta {
    pub width: u32,
    pub height: u32,
    pub fit: String,
    pub anchor: String,
}

impl Default for CanvasMeta {
    fn default() -> Self {
        Self {
            width: 512,
            height: 512,
            fit: "contain".into(),
            anchor: "bottom-center".into(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmotionMeta {
    #[serde(default)]
    pub name: Option<NameInput>,
    pub idle: String,
    pub talk: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum NameInput {
    Plain(String),
    Map(BTreeMap<String, String>),
}

impl NameInput {
    pub fn localized(&self) -> LocalizedName {
        match self {
            NameInput::Plain(value) => LocalizedName {
                ru: value.clone(),
                en: value.clone(),
            },
            NameInput::Map(map) => {
                let ru = map
                    .get("ru")
                    .or_else(|| map.get("en"))
                    .cloned()
                    .unwrap_or_default();
                let en = map
                    .get("en")
                    .or_else(|| map.get("ru"))
                    .cloned()
                    .unwrap_or_default();
                LocalizedName { ru, en }
            }
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShoutMeta {
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub emotion: String,
    #[serde(default = "default_shout_hold")]
    pub hold_ms: u64,
}

fn default_true() -> bool {
    true
}

fn default_shout_hold() -> u64 {
    300
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LocalizedName {
    pub ru: String,
    pub en: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmotionView {
    pub key: String,
    pub name: LocalizedName,
    pub idle: String,
    pub talk: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShoutView {
    pub enabled: bool,
    pub emotion: String,
    pub hold_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackView {
    pub id: String,
    pub name: String,
    pub canvas: CanvasMeta,
    pub default_emotion: String,
    pub emotions: Vec<EmotionView>,
    pub shout: Option<ShoutView>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackSummary {
    pub id: String,
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bootstrap {
    pub settings: Settings,
    pub pack: Option<PackView>,
    pub devices: Vec<String>,
    pub packs: Vec<PackSummary>,
    pub platform: String,
    pub version: String,
    pub first_run: bool,
    pub hotkeys_available: bool,
    pub config_path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileInfo {
    pub name: String,
    pub modified_ms: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EngineState {
    pub talking: bool,
    pub shout: bool,
    pub level: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_clamps_values() {
        let mut settings = Settings::default();
        settings.audio.threshold_db = -100.0;
        settings.audio.shout_offset_db = 200.0;
        settings.audio.hold_ms = 1;
        settings.window.width = 4;
        settings.window.height = 9000;
        settings.window.scale = 9.0;
        settings.window.mode = "bogus".into();
        settings.window.chroma_color = "green".into();
        settings.window.solid_color = "nope".into();
        settings.normalize();
        assert_eq!(settings.audio.threshold_db, -60.0);
        assert_eq!(settings.audio.shout_offset_db, 20.0);
        assert_eq!(settings.audio.hold_ms, 20);
        assert_eq!(settings.window.width, 128);
        assert_eq!(settings.window.height, 2048);
        assert_eq!(settings.window.scale, 2.0);
        assert_eq!(settings.window.mode, "chromakey");
        assert_eq!(settings.window.chroma_color, "#00FF00");
        assert_eq!(settings.window.solid_color, "#101014");
    }

    #[test]
    fn partial_window_settings_use_defaults() {
        let window: WindowSettings =
            serde_json::from_str(r#"{"mode":"chromakey"}"#).expect("partial settings parse");
        assert_eq!(window.solid_color, "#101014");
        assert_eq!(window.width, 512);
        assert!(window.breathing);
    }

    #[test]
    fn accepts_valid_hex_colors() {
        assert!(is_hex_color("#00FF00"));
        assert!(is_hex_color("#abc123"));
        assert!(!is_hex_color("00FF00"));
        assert!(!is_hex_color("#FFF"));
        assert!(!is_hex_color("#GGGGGG"));
    }
}
