use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};

pub const SCHEMA: u32 = 2;
pub const DEFAULT_PACK: &str = "my-character";
pub const DEFAULT_EMOTION: &str = "neutral";
pub const ACCENT: &str = "#3dd6c4";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub schema: u32,
    pub language: String,
    pub ui_graphics: String,
    pub pack: String,
    pub emotion: String,
    pub mic_enabled: bool,
    pub audio: AudioSettings,
    pub character: CharacterSettings,
    pub chat: ChatSettings,
    pub now_playing: NowPlayingSettings,
    pub overlay: OverlaySettings,
    pub hotkeys: HotkeySettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            // 0 marks a legacy config; migration sets SCHEMA.
            schema: 0,
            language: "auto".into(),
            ui_graphics: "css".into(),
            pack: DEFAULT_PACK.into(),
            emotion: DEFAULT_EMOTION.into(),
            mic_enabled: true,
            audio: AudioSettings::default(),
            character: CharacterSettings::default(),
            chat: ChatSettings::default(),
            now_playing: NowPlayingSettings::default(),
            overlay: OverlaySettings::default(),
            hotkeys: HotkeySettings::default(),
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

        let c = &mut self.character;
        c.breathing_period_ms = c.breathing_period_ms.clamp(1500, 8000);
        c.scale = c.scale.clamp(0.5, 2.0);

        self.chat.channel = self.chat.channel.trim().trim_start_matches('#').to_string();
        self.chat.max_messages = self.chat.max_messages.clamp(5, 100);

        self.now_playing.token = self.now_playing.token.trim().to_string();

        let o = &mut self.overlay;
        if !is_hex_color(&o.accent) {
            o.accent = ACCENT.into();
        }
        if !is_hex_color(&o.panel_color) {
            o.panel_color = "#090d12".into();
        }
        if !is_hex_color(&o.text_color) {
            o.text_color = "#e8ecf3".into();
        }
        if !is_hex_color(&o.muted_color) {
            o.muted_color = "#93a0b4".into();
        }
        if !is_hex_color(&o.border_color) {
            o.border_color = "#ffffff".into();
        }
        o.panel_opacity = o.panel_opacity.clamp(0.0, 1.0);
        o.border_opacity = o.border_opacity.clamp(0.0, 1.0);
        if !matches!(o.design.as_str(), "neon" | "glass" | "broadcast") {
            o.design = "glass".into();
        }
        if !matches!(o.graphics_mode.as_str(), "css" | "svg") {
            o.graphics_mode = "css".into();
        }
        o.zone.width = o.zone.width.clamp(100, 1920);
        o.zone.height = o.zone.height.clamp(100, 1080);
        o.zone.x = o.zone.x.clamp(0, 1920);
        o.zone.y = o.zone.y.clamp(0, 1080);
        clamp_box(&mut o.layout.brand, 120, 48);
        clamp_box(&mut o.layout.socials, 80, 32);
        clamp_box(&mut o.layout.chat, 180, 160);
        clamp_box(&mut o.layout.now, 200, 60);
        clamp_box(&mut o.layout.starting, 300, 200);
        clamp_box(&mut o.layout.brb, 300, 200);
        clamp_box(&mut o.layout.ending, 300, 200);
        o.live.title = o.live.title.trim().to_string();
        o.live.subtitle = o.live.subtitle.trim().to_string();
        o.starting.title = o.starting.title.trim().to_string();
        o.starting.subtitle = o.starting.subtitle.trim().to_string();
        o.starting.message = o.starting.message.trim().to_string();
        o.starting.starts_at = o.starting.starts_at.trim().to_string();
        o.brb.title = o.brb.title.trim().to_string();
        o.brb.message = o.brb.message.trim().to_string();
        o.brb.duration_min = o.brb.duration_min.clamp(1, 180);
        o.ending.title = o.ending.title.trim().to_string();
        o.ending.message = o.ending.message.trim().to_string();
        o.socials.truncate(8);
        for social in &mut o.socials {
            social.label = social.label.trim().to_string();
            social.url = social.url.trim().to_string();
        }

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

fn clamp_box(value: &mut LayoutBox, min_width: i32, min_height: i32) {
    value.x = value.x.clamp(0, 1920 - min_width);
    value.y = value.y.clamp(0, 1080 - min_height);
    value.width = value.width.clamp(min_width, 1920 - value.x);
    value.height = value.height.clamp(min_height, 1080 - value.y);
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
pub struct CharacterSettings {
    pub breathing: bool,
    pub breathing_period_ms: u32,
    pub scale: f32,
}

impl Default for CharacterSettings {
    fn default() -> Self {
        Self {
            breathing: true,
            breathing_period_ms: 3500,
            scale: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ChatSettings {
    pub channel: String,
    pub enabled: bool,
    pub max_messages: usize,
}

impl Default for ChatSettings {
    fn default() -> Self {
        Self {
            channel: String::new(),
            enabled: true,
            max_messages: 30,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct NowPlayingSettings {
    pub enabled: bool,
    pub token: String,
}

impl Default for NowPlayingSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            token: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct LayoutBox {
    pub visible: bool,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Default for LayoutBox {
    fn default() -> Self {
        Self {
            visible: true,
            x: 0,
            y: 0,
            width: 400,
            height: 200,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct OverlayLayout {
    pub brand: LayoutBox,
    pub socials: LayoutBox,
    pub chat: LayoutBox,
    pub now: LayoutBox,
    pub starting: LayoutBox,
    pub brb: LayoutBox,
    pub ending: LayoutBox,
}

impl Default for OverlayLayout {
    fn default() -> Self {
        Self {
            // Matches the default 1920×1080 live composition.
            brand: LayoutBox {
                visible: true,
                x: 68,
                y: 38,
                width: 360,
                height: 84,
            },
            socials: LayoutBox {
                visible: true,
                x: 1252,
                y: 38,
                width: 600,
                height: 44,
            },
            chat: LayoutBox {
                visible: true,
                x: 1454,
                y: 180,
                width: 404,
                height: 724,
            },
            now: LayoutBox {
                visible: true,
                x: 70,
                y: 924,
                width: 680,
                height: 92,
            },
            starting: LayoutBox {
                visible: true,
                x: 300,
                y: 190,
                width: 1320,
                height: 700,
            },
            brb: LayoutBox {
                visible: true,
                x: 300,
                y: 190,
                width: 1320,
                height: 700,
            },
            ending: LayoutBox {
                visible: true,
                x: 300,
                y: 190,
                width: 1320,
                height: 700,
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct OverlaySettings {
    pub accent: String,
    pub panel_color: String,
    pub panel_opacity: f32,
    pub text_color: String,
    pub muted_color: String,
    pub border_color: String,
    pub border_opacity: f32,
    pub design: String,
    pub graphics_mode: String,
    pub zone: ZoneSettings,
    pub layout: OverlayLayout,
    pub live: LiveSettings,
    pub starting: StartingSettings,
    pub brb: BrbSettings,
    pub ending: EndingSettings,
    pub socials: Vec<Social>,
}

impl Default for OverlaySettings {
    fn default() -> Self {
        Self {
            accent: ACCENT.into(),
            panel_color: "#090d12".into(),
            panel_opacity: 0.8,
            text_color: "#e8ecf3".into(),
            muted_color: "#93a0b4".into(),
            border_color: "#ffffff".into(),
            border_opacity: 0.09,
            design: "glass".into(),
            graphics_mode: "css".into(),
            zone: ZoneSettings::default(),
            layout: OverlayLayout::default(),
            live: LiveSettings::default(),
            starting: StartingSettings::default(),
            brb: BrbSettings::default(),
            ending: EndingSettings::default(),
            socials: default_socials(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ZoneSettings {
    pub enabled: bool,
    pub visible: bool,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Default for ZoneSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            visible: true,
            x: 70,
            y: 190,
            width: 680,
            height: 720,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct LiveSettings {
    pub title: String,
    pub subtitle: String,
}

impl Default for LiveSettings {
    fn default() -> Self {
        Self {
            title: "STREAM".into(),
            subtitle: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct StartingSettings {
    pub title: String,
    pub subtitle: String,
    pub starts_at: String,
    pub message: String,
}

impl Default for StartingSettings {
    fn default() -> Self {
        Self {
            title: "Скоро начнём".into(),
            subtitle: String::new(),
            starts_at: String::new(),
            message: "Настройся поудобнее — стрим вот-вот начнётся.".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct BrbSettings {
    pub title: String,
    pub message: String,
    pub duration_min: u64,
}

impl Default for BrbSettings {
    fn default() -> Self {
        Self {
            title: "Перерыв".into(),
            message: "Скоро вернусь — не переключайся.".into(),
            duration_min: 5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct EndingSettings {
    pub title: String,
    pub message: String,
}

impl Default for EndingSettings {
    fn default() -> Self {
        Self {
            title: "Спасибо за стрим!".into(),
            message: "Увидимся в следующий раз.".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Social {
    pub label: String,
    pub url: String,
}

fn default_socials() -> Vec<Social> {
    ["Twitch", "YouTube", "Discord", "Telegram"]
        .into_iter()
        .map(|label| Social {
            label: label.into(),
            url: String::new(),
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct HotkeySettings {
    pub toggle_window: String,
    pub toggle_mic: String,
    pub next_character: String,
    pub next_emotion: String,
    pub reload_pack: String,
}

impl Default for HotkeySettings {
    fn default() -> Self {
        Self {
            toggle_window: "CommandOrControl+Alt+H".into(),
            toggle_mic: "CommandOrControl+Alt+M".into(),
            next_character: "CommandOrControl+Alt+C".into(),
            next_emotion: "CommandOrControl+Alt+E".into(),
            reload_pack: "CommandOrControl+Alt+R".into(),
        }
    }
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
    /// Relative path inside the pack; prefix `/pack/` for the overlay.
    pub idle: String,
    /// Relative path inside the pack; prefix `/pack/` for the overlay.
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
pub struct ProfileInfo {
    pub name: String,
    pub modified_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub id: u64,
    pub user: String,
    pub color: String,
    pub text: String,
    pub ts: u64,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct NowPlaying {
    pub playing: bool,
    pub title: String,
    pub artist: String,
    pub cover: String,
    pub duration_ms: u64,
    pub position_ms: u64,
    pub fetched_at: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct VoiceState {
    pub talking: bool,
    pub shout: bool,
    pub level: f32,
    pub mic_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct OverlayState {
    pub accent: String,
    pub panel_color: String,
    pub panel_opacity: f32,
    pub text_color: String,
    pub muted_color: String,
    pub border_color: String,
    pub border_opacity: f32,
    pub design: String,
    pub graphics_mode: String,
    pub pack: Option<PackView>,
    pub emotion: String,
    pub character: CharacterSettings,
    pub chat_enabled: bool,
    pub zone: ZoneSettings,
    pub layout: OverlayLayout,
    pub live: LiveSettings,
    pub starting: StartingSettings,
    pub brb: BrbSettings,
    pub brb_ends_at: Option<u64>,
    pub ending: EndingSettings,
    pub socials: Vec<Social>,
    pub chat: Vec<ChatMessage>,
    pub chat_connected: bool,
    pub now_playing_enabled: bool,
    pub now_playing: NowPlaying,
    pub voice: VoiceState,
    pub server_time: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ControlState {
    pub settings: Settings,
    pub pack: Option<PackView>,
    pub packs: Vec<PackSummary>,
    pub devices: Vec<String>,
    pub voice: VoiceState,
    pub mic_error: Option<String>,
    pub chat: Vec<ChatMessage>,
    pub chat_connected: bool,
    pub now_playing: NowPlaying,
    pub now_error: Option<String>,
    pub brb_ends_at: Option<u64>,
    pub overlay_url: String,
    pub port: u16,
    pub server_error: Option<String>,
    pub hotkeys_available: bool,
    pub version: String,
    pub config_path: String,
}

#[derive(Debug, Default)]
pub struct Runtime {
    pub chat: VecDeque<ChatMessage>,
    pub chat_connected: bool,
    pub now: NowPlaying,
    pub now_error: Option<String>,
    pub brb_ends_at: Option<u64>,
    pub voice: VoiceState,
}
