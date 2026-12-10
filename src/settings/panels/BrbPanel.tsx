import { useEffect, useState } from "react";
import type { Dict } from "../../lib/i18n";
import type { Settings } from "../../lib/types";
import { Card, Field, NumberInput, Pill } from "../ui";

interface Props {
  settings: Settings;
  brbEndsAt: number | null;
  t: (k: keyof Dict, vars?: Record<string, string>) => string;
  update: (fn: (s: Settings) => Settings) => void;
  onStart: () => void;
  onStop: () => void;
}

function formatRemaining(ms: number) {
  const total = Math.max(0, Math.floor(ms / 1000));
  const minutes = Math.floor(total / 60);
  const seconds = total % 60;
  return `${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}`;
}

export default function BrbPanel({
  settings,
  brbEndsAt,
  t,
  update,
  onStart,
  onStop,
}: Props) {
  const brb = settings.overlay.brb;
  const [now, setNow] = useState(Date.now());
  useEffect(() => {
    const timer = window.setInterval(() => setNow(Date.now()), 1000);
    return () => window.clearInterval(timer);
  }, []);
  const remaining = brbEndsAt ? Math.max(0, brbEndsAt - now) : null;
  const setBrb = (patch: Partial<typeof brb>) =>
    update((s) => ({
      ...s,
      overlay: { ...s.overlay, brb: { ...s.overlay.brb, ...patch } },
    }));

  return (
    <div className="panel">
      <Card title={t("brb.title")} hint={t("brb.hint")}>
        <div className="row between">
          <Pill tone={brbEndsAt ? "accent" : "muted"}>
            {brbEndsAt
              ? t("brb.timer", { time: formatRemaining(remaining ?? 0) })
              : t("brb.notRunning")}
          </Pill>
          <div className="row">
            <button type="button" className="btn primary" onClick={onStart}>
              {t("common.start")}
            </button>
            <button type="button" className="btn" onClick={onStop}>
              {t("common.stop")}
            </button>
          </div>
        </div>
        <div className="grid-two">
          <Field label={t("brb.titleField")}>
            <input
              className="input"
              value={brb.title}
              onChange={(e) => setBrb({ title: e.target.value })}
            />
          </Field>
          <Field label={t("brb.duration")}>
            <NumberInput
              value={brb.durationMin}
              min={1}
              max={180}
              onChange={(durationMin) => setBrb({ durationMin })}
            />
          </Field>
        </div>
        <Field label={t("brb.message")}>
          <input
            className="input"
            value={brb.message}
            onChange={(e) => setBrb({ message: e.target.value })}
          />
        </Field>
      </Card>
    </div>
  );
}
