import { invoke } from "@tauri-apps/api/core";
import type {
  Bootstrap,
  Pack,
  ProfileInfo,
  Settings,
} from "./types";

export const api = {
  bootstrap: () => invoke<Bootstrap>("get_bootstrap"),
  setSettings: (settings: Settings) => invoke<Settings>("set_settings", { settings }),
  listDevices: () => invoke<string[]>("list_devices"),
  calibrate: (ms: number) => invoke<Settings>("calibrate", { ms }),
  setEmotion: (emotion: string) => invoke<Settings>("set_emotion", { emotion }),
  setMicEnabled: (enabled: boolean) => invoke<Settings>("set_mic_enabled", { enabled }),
  reloadPack: () => invoke<Pack>("reload_pack"),
  setPack: (pack: string) => invoke<Bootstrap>("set_pack", { pack }),
  openSettings: () => invoke<void>("open_settings"),
  quit: () => invoke<void>("quit_app"),
  listProfiles: () => invoke<ProfileInfo[]>("list_profiles"),
  saveProfile: (name: string) => invoke<void>("save_profile", { name }),
  loadProfile: (name: string) => invoke<Settings>("load_profile", { name }),
  deleteProfile: (name: string) => invoke<void>("delete_profile", { name }),
  exportProfile: (path: string) => invoke<void>("export_profile", { path }),
  importProfile: (path: string) => invoke<Settings>("import_profile", { path }),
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
