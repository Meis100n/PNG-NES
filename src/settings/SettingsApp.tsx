import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import { errorText, api } from "../lib/api";
import { makeT, type Dict } from "../lib/i18n";
import type {
  Bootstrap,
  Language,
  MicStatus,
  Pack,
  PackSummary,
  ProfileInfo,
  Settings,
} from "../lib/types";
import AudioPanel from "./panels/AudioPanel";
import CharacterPanel from "./panels/CharacterPanel";
import WindowPanel from "./panels/WindowPanel";
import HotkeysPanel from "./panels/HotkeysPanel";
import ProfilesPanel from "./panels/ProfilesPanel";
import AboutPanel from "./panels/AboutPanel";
import { Spinner } from "./ui";

type Tab = "audio" | "character" | "window" | "hotkeys" | "profiles" | "about";

const TABS: { id: Tab; label: keyof Dict; icon: IconName }[] = [
  { id: "audio", label: "tabs.audio", icon: "mic" },
  { id: "character", label: "tabs.character", icon: "user" },
  { id: "window", label: "tabs.window", icon: "window" },
  { id: "hotkeys", label: "tabs.hotkeys", icon: "keyboard" },
  { id: "profiles", label: "tabs.profiles", icon: "layers" },
  { id: "about", label: "tabs.about", icon: "info" },
];

type IconName = "mic" | "user" | "window" | "keyboard" | "layers" | "info";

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
    case "window":
      return (
        <svg {...common}>
          <rect x="3" y="4" width="18" height="16" rx="2" />
          <path d="M3 9h18" />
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
    default:
      return (
        <svg {...common}>
          <circle cx="12" cy="12" r="9" />
          <path d="M12 11v5M12 8h.01" />
        </svg>
      );
  }
}

export default function SettingsApp() {
  const [boot, setBoot] = useState<Bootstrap | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [pack, setPack] = useState<Pack | null>(null);
  const [packs, setPacks] = useState<PackSummary[]>([]);
  const [devices, setDevices] = useState<string[]>([]);
  const [profiles, setProfiles] = useState<ProfileInfo[]>([]);
  const [level, setLevel] = useState(-90);
  const [micStatus, setMicStatus] = useState<MicStatus | null>(null);
  const [calibrating, setCalibrating] = useState(false);
  const [profilesBusy, setProfilesBusy] = useState(false);
  const [tab, setTab] = useState<Tab>("audio");
  const [toast, setToast] = useState<{ kind: "ok" | "error"; text: string } | null>(null);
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

  const applyRemote = useCallback((next: Settings) => {
    lastSent.current = JSON.stringify(next);
    setSettings(next);
  }, []);

  useEffect(() => {
    let alive = true;
    (async () => {
      try {
        const b = await api.bootstrap();
        if (!alive) return;
        setBoot(b);
        applyRemote(b.settings);
        setPack(b.pack);
        setPacks(b.packs);
        setDevices(b.devices);
        setProfiles(await api.listProfiles());
      } catch (err) {
        if (alive) setFatal(errorText(err));
      }
    })();

    const unlisten = Promise.all([
      listen<Settings>("settings-changed", (e) => applyRemote(e.payload)),
      listen<Pack>("pack-changed", (e) => setPack(e.payload)),
      listen<number>("engine-level", (e) => setLevel(e.payload)),
      listen<MicStatus>("mic-status", (e) => setMicStatus(e.payload)),
      listen<PackSummary[]>("packs-changed", (e) => {
        setPacks(e.payload);
      }),
    ]);

    return () => {
      alive = false;
      unlisten.then((fns) => fns.forEach((fn) => fn()));
    };
  }, [applyRemote]);

  useEffect(() => {
    if (settings) document.title = `${t("app.name")} — ${t("app.settings")}`;
  }, [settings, t]);

  useEffect(() => {
    document.documentElement.dataset.uiGraphics = settings?.uiGraphics ?? "css";
  }, [settings?.uiGraphics]);

  // Persist local changes with a small debounce (slider drags produce many updates).
  useEffect(() => {
    if (!settings) return;
    const snapshot = JSON.stringify(settings);
    if (snapshot === lastSent.current) return;
    const id = window.setTimeout(async () => {
      try {
        const applied = await api.setSettings(settings);
        lastSent.current = JSON.stringify(applied);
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
      const next = await api.calibrate(3000);
      applyRemote(next);
      notify("ok", t("audio.calibrated"));
    } catch (err) {
      notify("error", errorText(err));
    } finally {
      setCalibrating(false);
    }
  }, [applyRemote, notify, t]);

  const refreshDevices = useCallback(async () => {
    try {
      setDevices(await api.listDevices());
    } catch (err) {
      notify("error", errorText(err));
    }
  }, [notify]);

  const reloadPack = useCallback(async () => {
    try {
      const p = await api.reloadPack();
      setPack(p);
      notify("ok", p.name);
    } catch (err) {
      notify("error", errorText(err));
    }
  }, [notify]);

  const setPackById = useCallback(
    async (id: string) => {
      try {
        const b = await api.setPack(id);
        setBoot(b);
        applyRemote(b.settings);
        setPack(b.pack);
        setPacks(b.packs);
        notify("ok", b.pack?.name ?? id);
      } catch (err) {
        notify("error", errorText(err));
      }
    },
    [applyRemote, notify],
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
        const next = await api.loadProfile(name);
        applyRemote(next);
        notify("ok", t("profiles.loaded"));
      } catch (err) {
        notify("error", errorText(err));
      } finally {
        setProfilesBusy(false);
      }
    },
    [applyRemote, notify, t],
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
      const next = await api.importProfile(path);
      applyRemote(next);
      await refreshProfiles();
      notify("ok", t("profiles.imported"));
    } catch (err) {
      notify("error", errorText(err));
    }
  }, [applyRemote, notify, refreshProfiles, t]);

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

  if (!boot || !settings) {
    return (
      <div className="settings-shell">
        <div className="fatal">
          <Spinner />
          <p>PNG-NES</p>
        </div>
      </div>
    );
  }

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
          {!boot.hotkeysAvailable && (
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
            <span className="mono">v{boot.version}</span>
            <button type="button" className="link" onClick={() => void api.quit()}>
              {t("common.close")}
            </button>
          </div>
        </nav>

        <main className="content">
          {tab === "audio" && (
            <AudioPanel
              settings={settings}
              devices={devices}
              level={level}
              micStatus={micStatus}
              calibrating={calibrating}
              t={t}
              update={update}
              onCalibrate={calibrate}
              onRefreshDevices={refreshDevices}
            />
          )}
          {tab === "character" && (
            <CharacterPanel
              pack={pack}
              packs={packs}
              settings={settings}
              lang={lang}
              t={t}
              update={update}
              onReload={reloadPack}
              onSetPack={setPackById}
            />
          )}
          {tab === "window" && (
            <WindowPanel settings={settings} t={t} update={update} />
          )}
          {tab === "hotkeys" && (
            <HotkeysPanel
              settings={settings}
              t={t}
              update={update}
              hotkeysAvailable={boot.hotkeysAvailable}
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
          {tab === "about" && (
            <AboutPanel
              t={t}
              version={boot.version}
              platform={boot.platform}
              configPath={boot.configPath}
            />
          )}
        </main>
      </div>

      {toast && <div className={`toast ${toast.kind}`}>{toast.text}</div>}
    </div>
  );
}
