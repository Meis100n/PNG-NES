import { invoke } from "@tauri-apps/api/core";
import type { ControlState, Settings } from "./types";

export const api = {
  getState: () => invoke<ControlState>("get_control_state"),
  saveSettings: (settings: Settings) =>
    invoke<ControlState>("save_settings", { settings }),
  listDevices: () => invoke<string[]>("list_devices"),
  calibrate: (ms: number) => invoke<ControlState>("calibrate", { ms }),
  setEmotion: (emotion: string) =>
    invoke<ControlState>("set_emotion", { emotion }),
  setMicEnabled: (enabled: boolean) =>
    invoke<ControlState>("set_mic_enabled", { enabled }),
  reloadPack: () => invoke<ControlState>("reload_pack"),
  setPack: (pack: string) => invoke<ControlState>("set_pack", { pack }),
  brbStart: (minutes: number) => invoke<ControlState>("brb_start", { minutes }),
  brbStop: () => invoke<ControlState>("brb_stop"),
  clearChat: () => invoke<ControlState>("clear_chat"),
  restartTwitch: () => invoke<ControlState>("restart_twitch"),
  restartNowPlaying: () => invoke<ControlState>("restart_now_playing"),
  openSettings: () => invoke<void>("open_settings"),
  hide: () => invoke<void>("hide_app"),
  quit: () => invoke<void>("quit_app"),
  listProfiles: () => invoke<import("./types").ProfileInfo[]>("list_profiles"),
  saveProfile: (name: string) => invoke<void>("save_profile", { name }),
  loadProfile: (name: string) => invoke<ControlState>("load_profile", { name }),
  deleteProfile: (name: string) => invoke<void>("delete_profile", { name }),
  exportProfile: (path: string) => invoke<void>("export_profile", { path }),
  importProfile: (path: string) => invoke<ControlState>("import_profile", { path }),
};

export function errorText(err: unknown): string {
  if (typeof err === "string") return err;
  if (err instanceof Error) return err.message;
  try {
    return JSON.stringify(err);
  } catch {
    return String(err);
  }
}

export function baseUrl(control: ControlState | null): string {
  if (!control?.overlayUrl) return "";
  try {
    return new URL(control.overlayUrl).origin;
  } catch {
    return "";
  }
}

export function packUrl(control: ControlState | null, relative: string): string {
  const base = baseUrl(control);
  if (!base) return "";
  const encoded = relative
    .split("/")
    .map((part) => encodeURIComponent(part))
    .join("/");
  return `${base}/pack/${encoded}`;
}

export function sceneUrl(control: ControlState | null, scene: string): string {
  if (!control?.overlayUrl) return "";
  try {
    const url = new URL(control.overlayUrl);
    url.searchParams.set("scene", scene);
    return url.toString();
  } catch {
    return control.overlayUrl;
  }
}

export async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    const area = document.createElement("textarea");
    area.value = text;
    area.style.position = "fixed";
    area.style.opacity = "0";
    document.body.appendChild(area);
    area.select();
    const ok = document.execCommand("copy");
    area.remove();
    return ok;
  }
}
