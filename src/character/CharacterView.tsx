import { useEffect, useMemo, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api } from "../lib/api";
import type { EngineState, Pack, Settings } from "../lib/types";

export default function CharacterView() {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [pack, setPack] = useState<Pack | null>(null);
  const [engine, setEngine] = useState<EngineState>({ talking: false, shout: false, level: -90 });

  useEffect(() => {
    let alive = true;
    api
      .bootstrap()
      .then((b) => {
        if (!alive) return;
        setSettings(b.settings);
        setPack(b.pack);
      })
      .catch(() => {});
    const unlisten = Promise.all([
      listen<Settings>("settings-changed", (e) => setSettings(e.payload)),
      listen<Pack>("pack-changed", (e) => setPack(e.payload)),
      listen<EngineState>("engine-state", (e) => setEngine(e.payload)),
    ]);
    return () => {
      alive = false;
      unlisten.then((fns) => fns.forEach((fn) => fn()));
    };
  }, []);

  useEffect(() => {
    if (!pack) return;
    for (const emotion of pack.emotions) {
      for (const src of [emotion.idle, emotion.talk]) {
        const image = new Image();
        image.src = src;
        if (typeof image.decode === "function") {
          image.decode().catch(() => {});
        }
      }
    }
  }, [pack]);

  const frame = useMemo(() => {
    if (!pack) return null;
    const shoutActive = engine.shout && pack.shout?.enabled;
    const key = shoutActive ? pack.shout!.emotion : settings?.emotion;
    const emotion =
      pack.emotions.find((e) => e.key === key) ??
      pack.emotions.find((e) => e.key === pack.defaultEmotion) ??
      pack.emotions[0];
    if (!emotion) return null;
    return engine.talking || engine.shout ? emotion.talk : emotion.idle;
  }, [pack, settings?.emotion, engine.talking, engine.shout]);

  if (!settings || !pack || !frame) return null;

  const { mode, chromaColor, solidColor, scale, breathing, breathingPeriodMs } =
    settings.window;
  const background =
    mode === "chromakey" ? chromaColor : mode === "solid" ? solidColor : "transparent";

  return (
    <div
      className={`char-window mode-${mode}`}
      style={{ background }}
      data-tauri-drag-region
      onContextMenu={(e) => {
        e.preventDefault();
        void api.openSettings();
      }}
      onDoubleClick={() => void api.openSettings()}
      title=""
    >
      <div className="char-stage" data-tauri-drag-region>
        <div
          className="char-zoom"
          style={{ transform: `scale(${scale})` }}
          data-tauri-drag-region
        >
          <div
            className={`char-breathe${breathing ? " is-breathing" : ""}`}
            style={{ animationDuration: `${breathingPeriodMs}ms` }}
            data-tauri-drag-region
          >
            <img src={frame} alt="" draggable={false} />
          </div>
        </div>
      </div>
    </div>
  );
}
