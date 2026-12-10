export type Language = "auto" | "ru" | "en";
export type WindowMode = "transparent" | "chromakey" | "solid";

export interface AudioSettings {
  device: string | null;
  thresholdDb: number;
  shoutOffsetDb: number;
  holdMs: number;
  attackMs: number;
  releaseMs: number;
  shoutEnabled: boolean;
}

export interface WindowSettings {
  mode: WindowMode;
  chromaColor: string;
  solidColor: string;
  width: number;
  height: number;
  scale: number;
  alwaysOnTop: boolean;
  clickThrough: boolean;
  breathing: boolean;
  breathingPeriodMs: number;
  x: number | null;
  y: number | null;
}

export interface HotkeySettings {
  toggleWindow: string;
  toggleMic: string;
  nextCharacter: string;
  toggleChroma: string;
  nextEmotion: string;
  reloadPack: string;
}

export interface Settings {
  language: Language;
  uiGraphics: "css" | "svg";
  pack: string;
  emotion: string;
  micEnabled: boolean;
  audio: AudioSettings;
  window: WindowSettings;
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

export interface Bootstrap {
  settings: Settings;
  pack: Pack | null;
  devices: string[];
  packs: PackSummary[];
  platform: string;
  version: string;
  firstRun: boolean;
  hotkeysAvailable: boolean;
  configPath: string;
}

export interface EngineState {
  talking: boolean;
  shout: boolean;
  level: number;
}

export interface MicStatus {
  ok: boolean;
  message: string;
}

export interface ProfileInfo {
  name: string;
  modifiedMs: number;
}
