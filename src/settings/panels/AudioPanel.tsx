import type { Dict } from "../../lib/i18n";
import type { MicStatus, Settings } from "../../lib/types";
import { Card, Field, NumberInput, Range, Spinner, Toggle } from "../ui";

interface Props {
  settings: Settings;
  devices: string[];
  level: number;
  micStatus: MicStatus | null;
  calibrating: boolean;
  t: (k: keyof Dict) => string;
  update: (fn: (s: Settings) => Settings) => void;
  onCalibrate: () => void;
  onRefreshDevices: () => void;
}

const MIN_DB = -60;
const MAX_DB = 0;

export default function AudioPanel({
  settings,
  devices,
  level,
  micStatus,
  calibrating,
  t,
  update,
  onCalibrate,
  onRefreshDevices,
}: Props) {
  const audio = settings.audio;
  const pct = Math.max(0, Math.min(100, ((level - MIN_DB) / (MAX_DB - MIN_DB)) * 100));
  const thresholdPct = Math.max(
    0,
    Math.min(100, ((audio.thresholdDb - MIN_DB) / (MAX_DB - MIN_DB)) * 100),
  );
  const setAudio = (patch: Partial<typeof audio>) =>
    update((s) => ({ ...s, audio: { ...s.audio, ...patch } }));

  return (
    <div className="panel">
      <Card title={t("audio.title")}>
        <div className="grid-two">
          <Field label={t("audio.device")} hint={t("audio.deviceHint")} wide>
            <div className="row">
              <select
                className="input"
                value={audio.device ?? ""}
                onChange={(e) => setAudio({ device: e.target.value || null })}
              >
                <option value="">{t("common.default")}</option>
                {devices.map((d) => (
                  <option key={d} value={d}>
                    {d}
                  </option>
                ))}
              </select>
              <button type="button" className="btn ghost" onClick={onRefreshDevices}>
                {t("common.refresh")}
              </button>
            </div>
          </Field>

          <Field label={t("audio.micEnabled")}>
            <div className="row between">
              <span className={`pill ${settings.micEnabled ? "ok" : "muted"}`}>
                {settings.micEnabled ? t("common.on") : t("common.off")}
              </span>
              <Toggle
                checked={settings.micEnabled}
                onChange={(v) => update((s) => ({ ...s, micEnabled: v }))}
                label={t("audio.micEnabled")}
              />
            </div>
          </Field>
        </div>

        {micStatus && !micStatus.ok && (
          <div className="banner error">
            {t("audio.deviceError")}: {micStatus.message}
          </div>
        )}

        <div className="meter-wrap">
          <div className="meter-head">
            <span>{t("audio.level")}</span>
            <span className="mono">{level <= -89 ? "—" : `${level.toFixed(1)} dB`}</span>
          </div>
          <div className="meter">
            <div className="meter-fill" style={{ width: `${pct}%` }} />
            <div className="meter-threshold" style={{ left: `${thresholdPct}%` }} />
          </div>
        </div>

        <Field label={t("audio.threshold")} hint={t("audio.thresholdHint")} wide>
          <Range
            value={audio.thresholdDb}
            min={-60}
            max={-10}
            step={1}
            suffix=" dB"
            onChange={(v) => setAudio({ thresholdDb: v })}
          />
        </Field>

        <div className="row between calibrate-row">
          <div>
            <button
              type="button"
              className="btn primary"
              onClick={onCalibrate}
              disabled={calibrating || !settings.micEnabled}
            >
              {calibrating && <Spinner />}
              {calibrating ? t("audio.calibrating") : t("audio.calibrate")}
            </button>
            <p className="hint">{t("audio.calibrateHint")}</p>
          </div>
        </div>
      </Card>

      <Card title={t("audio.shout")} hint={t("audio.shoutHint")}>
        <Field label={t("audio.shout")}>
          <div className="row between">
            <span className={`pill ${audio.shoutEnabled ? "accent" : "muted"}`}>
              {audio.shoutEnabled ? t("common.on") : t("common.off")}
            </span>
            <Toggle
              checked={audio.shoutEnabled}
              onChange={(v) => setAudio({ shoutEnabled: v })}
              label={t("audio.shout")}
            />
          </div>
        </Field>
        {audio.shoutEnabled && (
          <Field label={t("audio.shoutOffset")}>
            <Range
              value={audio.shoutOffsetDb}
              min={3}
              max={20}
              step={1}
              suffix=" dB"
              onChange={(v) => setAudio({ shoutOffsetDb: v })}
            />
          </Field>
        )}

        <details className="advanced">
          <summary>{t("audio.advanced")}</summary>
          <div className="grid-three">
            <Field label={t("audio.hold")}>
              <NumberInput
                value={audio.holdMs}
                min={20}
                max={2000}
                step={10}
                onChange={(holdMs) => setAudio({ holdMs })}
              />
            </Field>
            <Field label={t("audio.attack")}>
              <NumberInput
                value={audio.attackMs}
                min={5}
                max={300}
                step={5}
                onChange={(attackMs) => setAudio({ attackMs })}
              />
            </Field>
            <Field label={t("audio.release")}>
              <NumberInput
                value={audio.releaseMs}
                min={20}
                max={800}
                step={10}
                onChange={(releaseMs) => setAudio({ releaseMs })}
              />
            </Field>
          </div>
        </details>
      </Card>
    </div>
  );
}
