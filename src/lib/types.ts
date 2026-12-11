export type Language = "auto" | "ru" | "en";
export type Scene = "live" | "starting" | "brb" | "ending";
export type Tab = Scene | "character" | "audio" | "chat" | "now" | "hotkeys" | "profiles" | "obs" | "about";
export type GraphicsMode = "css" | "svg";
export type OverlayDesign = "neon" | "glass" | "broadcast";

export interface AudioSettings {
  device: string | null;
  thresholdDb: number;
  shoutOffsetDb: number;
  holdMs: number;
  attackMs: number;
  releaseMs: number;
  shoutEnabled: boolean;
}

export interface CharacterSettings {
  breathing: boolean;
  breathingPeriodMs: number;
  scale: number;
}

export interface ChatSettings {
  channel: string;
  enabled: boolean;
  maxMessages: number;
}

export interface NowPlayingSettings {
  enabled: boolean;
  token: string;
}

export interface ZoneSettings {
  enabled: boolean;
  visible: boolean;
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface LiveSettings {
  title: string;
  subtitle: string;
}

export interface StartingSettings {
  title: string;
  subtitle: string;
  startsAt: string;
  message: string;
}

export interface BrbSettings {
  title: string;
  message: string;
  durationMin: number;
}

export interface EndingSettings {
  title: string;
  message: string;
}

export interface Social {
  label: string;
  url: string;
}

export interface LayoutBox {
  visible: boolean;
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface OverlayLayout {
  brand: LayoutBox;
  socials: LayoutBox;
  chat: LayoutBox;
  now: LayoutBox;
  starting: LayoutBox;
  brb: LayoutBox;
  ending: LayoutBox;
}

export interface OverlaySettings {
  accent: string;
  panelColor: string;
  panelOpacity: number;
  textColor: string;
  mutedColor: string;
  borderColor: string;
  borderOpacity: number;
  design: OverlayDesign;
  graphicsMode: GraphicsMode;
  zone: ZoneSettings;
  layout: OverlayLayout;
  live: LiveSettings;
  starting: StartingSettings;
  brb: BrbSettings;
  ending: EndingSettings;
  socials: Social[];
}

export interface HotkeySettings {
  toggleWindow: string;
  toggleMic: string;
  nextCharacter: string;
  nextEmotion: string;
  reloadPack: string;
}

export interface Settings {
  schema: number;
  language: Language;
  uiGraphics: GraphicsMode;
  pack: string;
  emotion: string;
  micEnabled: boolean;
  audio: AudioSettings;
  character: CharacterSettings;
  chat: ChatSettings;
  nowPlaying: NowPlayingSettings;
  overlay: OverlaySettings;
  hotkeys: HotkeySettings;
}

export interface LocalizedName {
  ru: string;
  en: string;
}

export interface PackCanvas {
  width: number;
  height: number;
  fit: string;
  anchor: string;
}

export interface PackEmotion {
  key: string;
  name: LocalizedName;
  idle: string;
  talk: string;
}

export interface ShoutConfig {
  enabled: boolean;
  emotion: string;
  holdMs: number;
}

export interface Pack {
  id: string;
  name: string;
  canvas: PackCanvas;
  defaultEmotion: string;
  emotions: PackEmotion[];
  shout: ShoutConfig | null;
  source: string;
}

export interface PackSummary {
  id: string;
  name: string;
  path: string;
}

export interface ChatMessage {
  id: number;
  user: string;
  color: string;
  text: string;
  ts: number;
}

export interface NowPlaying {
  playing: boolean;
  title: string;
  artist: string;
  cover: string;
  durationMs: number;
  positionMs: number;
  fetchedAt: number;
}

export interface VoiceState {
  talking: boolean;
  shout: boolean;
  level: number;
  micEnabled: boolean;
}

export interface MicStatus {
  ok: boolean;
  message: string;
}

export interface ControlState {
  settings: Settings;
  pack: Pack | null;
  packs: PackSummary[];
  devices: string[];
  voice: VoiceState;
  micError: string | null;
  chat: ChatMessage[];
  chatConnected: boolean;
  nowPlaying: NowPlaying;
  nowError: string | null;
  brbEndsAt: number | null;
  overlayUrl: string;
  port: number;
  serverError: string | null;
  hotkeysAvailable: boolean;
  version: string;
  configPath: string;
}

export interface ProfileInfo {
  name: string;
  modifiedMs: number;
}
