import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import { errorText, api, packUrl } from "../lib/api";
import { makeT, type Dict } from "../lib/i18n";
import type {
  ControlState,
  Language,
  ProfileInfo,
  Settings,
  Tab,
} from "../lib/types";
import LivePanel from "./panels/LivePanel";
import StartingPanel from "./panels/StartingPanel";
import BrbPanel from "./panels/BrbPanel";
import EndingPanel from "./panels/EndingPanel";
import ChatPanel from "./panels/ChatPanel";
import NowPlayingPanel from "./panels/NowPlayingPanel";
import AudioPanel from "./panels/AudioPanel";
import CharacterPanel from "./panels/CharacterPanel";
import HotkeysPanel from "./panels/HotkeysPanel";
import ProfilesPanel from "./panels/ProfilesPanel";
import ObsPanel from "./panels/ObsPanel";
import AboutPanel from "./panels/AboutPanel";
import { Spinner } from "./ui";

const TABS: { id: Tab; label: keyof Dict; icon: IconName }[] = [
  { id: "live", label: "tabs.live", icon: "live" },
  { id: "character", label: "tabs.character", icon: "user" },
  { id: "audio", label: "tabs.audio", icon: "mic" },
  { id: "starting", label: "tabs.starting", icon: "clock" },
  { id: "brb", label: "tabs.brb", icon: "pause" },
  { id: "ending", label: "tabs.ending", icon: "flag" },
  { id: "chat", label: "tabs.chat", icon: "chat" },
  { id: "now", label: "tabs.now", icon: "music" },
  { id: "hotkeys", label: "tabs.hotkeys", icon: "keyboard" },
  { id: "profiles", label: "tabs.profiles", icon: "layers" },
  { id: "obs", label: "tabs.obs", icon: "broadcast" },
  { id: "about", label: "tabs.about", icon: "info" },
];

type IconName =
  | "live"
  | "mic"
  | "user"
  | "clock"
  | "pause"
  | "flag"
  | "chat"
  | "music"
  | "keyboard"
  | "layers"
  | "broadcast"
  | "info";

function Icon({ name }: { name: IconName }) {
  const common = {
    width: 18,
    height: 18,
    viewBox: "0 0 24 24",
    fill: "none",
    stroke: "currentColor",
    strokeWidth: 1.8,
    strokeLinecap: "round" as const,
    strokeLinejoin: "round" as const,
  };
  switch (name) {
    case "live":
      return (
        <svg {...common}>
          <circle cx="12" cy="12" r="4" />
          <path d="M5 5a10 10 0 0 0 0 14M19 5a10 10 0 0 1 0 14" />
        </svg>
      );
    case "mic":
      return (
        <svg {...common}>
          <rect x="9" y="3" width="6" height="11" rx="3" />
          <path d="M5 11a7 7 0 0 0 14 0M12 18v3" />
        </svg>
      );
    case "user":
      return (
        <svg {...common}>
          <circle cx="12" cy="8" r="4" />
          <path d="M4 21c0-4 3.6-6 8-6s8 2 8 6" />
        </svg>
      );
    case "clock":
      return (
        <svg {...common}>
          <circle cx="12" cy="12" r="9" />
          <path d="M12 7v5l3 2" />
        </svg>
      );
    case "pause":
      return (
        <svg {...common}>
          <path d="M9 5v14M15 5v14" />
        </svg>
      );
    case "flag":
      return (
        <svg {...common}>
          <path d="M5 21V4M5 4h11l-1.5 4L16 12H5" />
        </svg>
      );
    case "chat":
      return (
        <svg {...common}>
          <path d="M4 5h16v11H8l-4 4V5Z" />
        </svg>
      );
    case "music":
      return (
        <svg {...common}>
          <path d="M9 18V5l10-2v13" />
          <circle cx="6" cy="18" r="3" />
          <circle cx="16" cy="16" r="3" />
        </svg>
      );
    case "keyboard":
      return (
        <svg {...common}>
          <rect x="2" y="6" width="20" height="12" rx="2" />
          <path d="M6 10h.01M10 10h.01M14 10h.01M18 10h.01M8 14h8" />
        </svg>
      );
    case "layers":
      return (
        <svg {...common}>
          <path d="m12 3 9 5-9 5-9-5 9-5Z" />
          <path d="m3 13 9 5 9-5" />
        </svg>
      );
    case "broadcast":
      return (
        <svg {...common}>
          <rect x="3" y="6" width="18" height="12" rx="2" />
          <path d="m8 21 4-3 4 3" />
        </svg>
      );
    default:
      return (
        <svg {...common}>
          <circle cx="12" cy="12" r="9" />
          <path d="M12 11v5M12 8h.01" />
        </svg>
      );
  }
}

function shadeHex(hex: string, amount: number): string {
  const match = /^#([0-9a-f]{6})$/i.exec(hex.trim());
  if (!match) return hex;
  const value = parseInt(match[1], 16);
  const channel = (shift: number) => {
    const base = (value >> shift) & 255;
    return Math.max(0, Math.min(255, Math.round(base * (1 + amount))));
  };
  return `#${[channel(16), channel(8), channel(0)]
    .map((part) => part.toString(16).padStart(2, "0"))
    .join("")}`;
}

export default function SettingsApp() {
  const [control, setControl] = useState<ControlState | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [profiles, setProfiles] = useState<ProfileInfo[]>([]);
  const [calibrating, setCalibrating] = useState(false);
  const [profilesBusy, setProfilesBusy] = useState(false);
  const [tab, setTab] = useState<Tab>("live");
  const [toast, setToast] = useState<{ kind: "ok" | "error"; text: string } | null>(
    null,
  );
  const [fatal, setFatal] = useState<string | null>(null);

  const lastSent = useRef("");
  const toastTimer = useRef<number | null>(null);

  const { lang, t } = useMemo(
    () => makeT(settings?.language ?? "auto"),
    [settings?.language],
  );

  const notify = useCallback((kind: "ok" | "error", text: string) => {
    setToast({ kind, text });
    if (toastTimer.current) window.clearTimeout(toastTimer.current);
    toastTimer.current = window.setTimeout(() => setToast(null), 3200);
  }, []);

  const applyControl = useCallback((next: ControlState, force: boolean) => {
    setControl(next);
    const snapshot = JSON.stringify(next.settings);
    if (force || snapshot !== lastSent.current) {
      lastSent.current = snapshot;
      setSettings(next.settings);
    }
  }, []);

  useEffect(() => {
    let alive = true;
    (async () => {
      try {
        const next = await api.getState();
        if (!alive) return;
        applyControl(next, true);
        setProfiles(await api.listProfiles());
      } catch (err) {
        if (alive) setFatal(errorText(err));
      }
    })();

    const unlisten = listen<Settings>("settings-changed", (event) => {
      const snapshot = JSON.stringify(event.payload);
      if (snapshot === lastSent.current) return;
      lastSent.current = snapshot;
      setSettings(event.payload);
    });

    const timer = window.setInterval(async () => {
      try {
        const next = await api.getState();
        if (!alive) return;
        applyControl(next, false);
      } catch {
        /* transient while the core is starting */
      }
    }, 600);

    return () => {
      alive = false;
      unlisten.then((fn) => fn());
      window.clearInterval(timer);
    };
  }, [applyControl]);

  useEffect(() => {
    if (settings) document.title = `${t("app.name")} — ${t("app.settings")}`;
  }, [settings, t]);

  useEffect(() => {
    document.documentElement.dataset.uiGraphics = settings?.uiGraphics ?? "css";
  }, [settings?.uiGraphics]);

  useEffect(() => {
    if (!settings) return;
    const root = document.documentElement.style;
    root.setProperty("--accent", settings.overlay.accent);
    root.setProperty("--accent-2", shadeHex(settings.overlay.accent, -0.18));
    root.setProperty("--text", settings.overlay.textColor);
    root.setProperty("--muted", settings.overlay.mutedColor);
  }, [
    settings?.overlay.accent,
    settings?.overlay.textColor,
    settings?.overlay.mutedColor,
  ]);

  // Persist local changes with a small debounce (slider drags produce many updates).
  useEffect(() => {
    if (!settings) return;
    const snapshot = JSON.stringify(settings);
    if (snapshot === lastSent.current) return;
    const id = window.setTimeout(async () => {
      try {
        const next = await api.saveSettings(settings);
        lastSent.current = JSON.stringify(next.settings);
        setControl(next);
      } catch (err) {
        notify("error", errorText(err));
      }
    }, 250);
    return () => window.clearTimeout(id);
  }, [settings, notify]);

  const update = useCallback((fn: (s: Settings) => Settings) => {
    setSettings((s) => (s ? fn(s) : s));
  }, []);

  const refreshProfiles = useCallback(async () => {
    try {
      setProfiles(await api.listProfiles());
    } catch (err) {
      notify("error", errorText(err));
    }
  }, [notify]);

  const calibrate = useCallback(async () => {
    setCalibrating(true);
    try {
      applyControl(await api.calibrate(3000), true);
      notify("ok", t("audio.calibrated"));
    } catch (err) {
      notify("error", errorText(err));
    } finally {
      setCalibrating(false);
    }
  }, [applyControl, notify, t]);

  const refreshDevices = useCallback(async () => {
    try {
      const devices = await api.listDevices();
      setControl((state) => (state ? { ...state, devices } : state));
    } catch (err) {
      notify("error", errorText(err));
    }
  }, [notify]);

  const reloadPack = useCallback(async () => {
    try {
      const next = await api.reloadPack();
      applyControl(next, true);
      notify("ok", next.pack?.name ?? t("toast.saved"));
    } catch (err) {
      notify("error", errorText(err));
    }
  }, [applyControl, notify, t]);

  const setPackById = useCallback(
    async (id: string) => {
      try {
        const next = await api.setPack(id);
        applyControl(next, true);
        notify("ok", next.pack?.name ?? id);
      } catch (err) {
        notify("error", errorText(err));
      }
    },
    [applyControl, notify],
  );

  const saveProfile = useCallback(
    async (name: string) => {
      setProfilesBusy(true);
      try {
        await api.saveProfile(name);
        await refreshProfiles();
        notify("ok", t("profiles.saved"));
      } catch (err) {
        notify("error", errorText(err));
      } finally {
        setProfilesBusy(false);
      }
    },
    [notify, refreshProfiles, t],
  );

  const loadProfile = useCallback(
    async (name: string) => {
      setProfilesBusy(true);
      try {
        applyControl(await api.loadProfile(name), true);
        notify("ok", t("profiles.loaded"));
      } catch (err) {
        notify("error", errorText(err));
      } finally {
        setProfilesBusy(false);
      }
    },
    [applyControl, notify, t],
  );

  const deleteProfile = useCallback(
    async (name: string) => {
      if (!window.confirm(`${t("common.delete")}: ${name}?`)) return;
      setProfilesBusy(true);
      try {
        await api.deleteProfile(name);
        await refreshProfiles();
        notify("ok", t("profiles.deleted"));
      } catch (err) {
        notify("error", errorText(err));
      } finally {
        setProfilesBusy(false);
      }
    },
    [notify, refreshProfiles, t],
  );

  const exportProfile = useCallback(async () => {
    try {
      const path = await save({
        defaultPath: "png-nes-profile.json",
        filters: [{ name: "JSON", extensions: ["json"] }],
      });
      if (!path) return;
      await api.exportProfile(path);
      notify("ok", t("profiles.exported"));
    } catch (err) {
      notify("error", errorText(err));
    }
  }, [notify, t]);

  const importProfile = useCallback(async () => {
    try {
      const path = await open({
        multiple: false,
        filters: [{ name: "JSON", extensions: ["json"] }],
      });
      if (!path || Array.isArray(path)) return;
      applyControl(await api.importProfile(path), true);
      await refreshProfiles();
      notify("ok", t("profiles.imported"));
    } catch (err) {
      notify("error", errorText(err));
    }
  }, [applyControl, notify, refreshProfiles, t]);

  const brbStart = useCallback(async () => {
    if (!settings) return;
    try {
      const next = await api.brbStart(settings.overlay.brb.durationMin);
      setControl(next);
      notify("ok", t("brb.started"));
    } catch (err) {
      notify("error", errorText(err));
    }
  }, [settings, notify, t]);

  const brbStop = useCallback(async () => {
    try {
      const next = await api.brbStop();
      setControl(next);
      notify("ok", t("brb.stopped"));
    } catch (err) {
      notify("error", errorText(err));
    }
  }, [notify, t]);

  const clearChat = useCallback(async () => {
    try {
      setControl(await api.clearChat());
    } catch (err) {
      notify("error", errorText(err));
    }
  }, [notify]);

  const restartTwitch = useCallback(async () => {
    try {
      setControl(await api.restartTwitch());
    } catch (err) {
      notify("error", errorText(err));
    }
  }, [notify]);

  const refreshNow = useCallback(async () => {
    try {
      setControl(await api.restartNowPlaying());
    } catch (err) {
      notify("error", errorText(err));
    }
  }, [notify]);

  if (fatal) {
    return (
      <div className="settings-shell">
        <div className="fatal">
          <h1>PNG-NES</h1>
          <p>{fatal}</p>
          <button type="button" className="btn primary" onClick={() => location.reload()}>
            {t("common.refresh")}
          </button>
        </div>
      </div>
    );
  }

  if (!control || !settings) {
    return (
      <div className="settings-shell">
        <div className="fatal">
          <Spinner />
          <p>PNG-NES</p>
        </div>
      </div>
    );
  }

  const packSrc = (relative: string) => packUrl(control, relative);

  return (
    <div className="settings-shell">
      <header className="topbar">
        <div className="brand">
          <div className="brand-mark">PN</div>
          <div className="brand-text">
            <strong>{t("app.name")}</strong>
            <span>{t("app.tagline")}</span>
          </div>
        </div>
        <div className="topbar-right">
          {control.serverError ? (
            <span className="pill danger" title={control.serverError}>
              {t("app.status.serverError")}
            </span>
          ) : control.port ? (
            <span className="pill ok">:{control.port}</span>
          ) : (
            <span className="pill muted">{t("app.status.serverStarting")}</span>
          )}
          <div className="ui-switch" aria-label="UI graphics">
            <button
              type="button"
              className={settings.uiGraphics === "css" ? "active" : ""}
              onClick={() => update((s) => ({ ...s, uiGraphics: "css" }))}
            >
              CSS
            </button>
            <button
              type="button"
              className={settings.uiGraphics === "svg" ? "active" : ""}
              onClick={() => update((s) => ({ ...s, uiGraphics: "svg" }))}
            >
              SVG
            </button>
          </div>
          <span className={`pill ${settings.micEnabled ? "ok" : "muted"}`}>
            {settings.micEnabled ? t("app.status.micOn") : t("app.status.micOff")}
          </span>
          {!control.hotkeysAvailable && (
            <span className="pill warn" title={t("hotkeys.waylandHint")}>
              {t("hotkeys.unavailable")}
            </span>
          )}
          <select
            className="input compact"
            value={settings.language}
            onChange={(e) =>
              update((s) => ({ ...s, language: e.target.value as Language }))
            }
            aria-label="Language"
          >
            <option value="auto">Auto</option>
            <option value="ru">Русский</option>
            <option value="en">English</option>
          </select>
        </div>
      </header>

      <div className="layout">
        <nav className="sidebar">
          {TABS.map((item) => (
            <button
              key={item.id}
              type="button"
              className={`nav-item${tab === item.id ? " active" : ""}`}
              onClick={() => setTab(item.id)}
            >
              <Icon name={item.icon} />
              <span>{t(item.label)}</span>
            </button>
          ))}
          <div className="sidebar-foot">
            <span className="mono">v{control.version}</span>
            <button type="button" className="link" onClick={() => void api.quit()}>
              {t("common.close")}
            </button>
          </div>
        </nav>

        <main className="content">
          {tab === "live" && (
            <LivePanel settings={settings} t={t} update={update} />
          )}
          {tab === "character" && (
            <CharacterPanel
              pack={control.pack}
              packs={control.packs}
              settings={settings}
              lang={lang}
              t={t}
              update={update}
              onReload={reloadPack}
              onSetPack={setPackById}
              packSrc={packSrc}
            />
          )}
          {tab === "audio" && (
            <AudioPanel
              settings={settings}
              devices={control.devices}
              level={control.voice.level}
              micError={control.micError}
              calibrating={calibrating}
              t={t}
              update={update}
              onCalibrate={calibrate}
              onRefreshDevices={refreshDevices}
            />
          )}
          {tab === "starting" && (
            <StartingPanel settings={settings} t={t} update={update} />
          )}
          {tab === "brb" && (
            <BrbPanel
              settings={settings}
              brbEndsAt={control.brbEndsAt}
              t={t}
              update={update}
              onStart={brbStart}
              onStop={brbStop}
            />
          )}
          {tab === "ending" && (
            <EndingPanel settings={settings} t={t} update={update} />
          )}
          {tab === "chat" && (
            <ChatPanel
              settings={settings}
              chat={control.chat}
              connected={control.chatConnected}
              t={t}
              update={update}
              onRestart={restartTwitch}
              onClear={clearChat}
            />
          )}
          {tab === "now" && (
            <NowPlayingPanel
              settings={settings}
              now={control.nowPlaying}
              nowError={control.nowError}
              t={t}
              update={update}
              onRefresh={refreshNow}
            />
          )}
          {tab === "hotkeys" && (
            <HotkeysPanel
              settings={settings}
              t={t}
              update={update}
              hotkeysAvailable={control.hotkeysAvailable}
            />
          )}
          {tab === "profiles" && (
            <ProfilesPanel
              profiles={profiles}
              busy={profilesBusy}
              t={t}
              onSave={saveProfile}
              onLoad={loadProfile}
              onDelete={deleteProfile}
              onExport={exportProfile}
              onImport={importProfile}
            />
          )}
          {tab === "obs" && <ObsPanel control={control} t={t} />}
          {tab === "about" && (
            <AboutPanel
              t={t}
              version={control.version}
              configPath={control.configPath}
            />
          )}
        </main>
      </div>

      {toast && <div className={`toast ${toast.kind}`}>{toast.text}</div>}
    </div>
  );
}
