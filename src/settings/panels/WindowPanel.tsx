import type { Dict } from "../../lib/i18n";
import type { Settings, WindowMode } from "../../lib/types";
import { Card, ColorField, Field, NumberInput, Range, Segmented, Toggle } from "../ui";

interface Props {
  settings: Settings;
  t: (k: keyof Dict) => string;
  update: (fn: (s: Settings) => Settings) => void;
}

const PRESETS: { label: string; width: number; height: number }[] = [
  { label: "512×512", width: 512, height: 512 },
  { label: "640×512", width: 640, height: 512 },
  { label: "768×768", width: 768, height: 768 },
];

export default function WindowPanel({ settings, t, update }: Props) {
  const win = settings.window;
  const setWin = (patch: Partial<typeof win>) =>
    update((s) => ({ ...s, window: { ...s.window, ...patch } }));

  const modes: { value: WindowMode; label: string }[] = [
    { value: "transparent", label: t("window.mode.transparent") },
    { value: "chromakey", label: t("window.mode.chromakey") },
    { value: "solid", label: t("window.mode.solid") },
  ];

  return (
    <div className="panel">
      <Card title={t("window.title")} hint={t("window.modeHint")}>
        <Field label={t("window.mode")} wide>
          <Segmented
            value={win.mode}
            options={modes}
            onChange={(mode) => setWin({ mode })}
          />
        </Field>

        {win.mode === "chromakey" && (
          <Field label={t("window.color")}>
            <ColorField
              value={win.chromaColor}
              onChange={(chromaColor) => setWin({ chromaColor })}
            />
          </Field>
        )}
        {win.mode === "solid" && (
          <Field label={t("window.solidColor")}>
            <ColorField
              value={win.solidColor}
              onChange={(solidColor) => setWin({ solidColor })}
            />
          </Field>
        )}

        <div className="grid-two">
          <Field label={t("window.size")}>
            <div className="row">
              <NumberInput
                value={win.width}
                min={128}
                max={2048}
                step={16}
                onChange={(width) => setWin({ width })}
              />
              <span className="muted-text">×</span>
              <NumberInput
                value={win.height}
                min={128}
                max={2048}
                step={16}
                onChange={(height) => setWin({ height })}
              />
            </div>
          </Field>
          <Field label={t("window.preset")}>
            <div className="row wrap">
              {PRESETS.map((p) => (
                <button
                  key={p.label}
                  type="button"
                  className={`btn small${
                    win.width === p.width && win.height === p.height ? " active" : ""
                  }`}
                  onClick={() => setWin({ width: p.width, height: p.height })}
                >
                  {p.label}
                </button>
              ))}
            </div>
          </Field>
        </div>

        <Field label={t("window.scale")}>
          <Range
            value={win.scale}
            min={0.5}
            max={2}
            step={0.01}
            onChange={(scale) => setWin({ scale })}
          />
        </Field>

        <div className="grid-two">
          <Field label={t("window.breathing")}>
            <div className="row between">
              <span className={`pill ${win.breathing ? "accent" : "muted"}`}>
                {win.breathing ? t("common.on") : t("common.off")}
              </span>
              <Toggle
                checked={win.breathing}
                onChange={(breathing) => setWin({ breathing })}
                label={t("window.breathing")}
              />
            </div>
          </Field>
          <Field label={t("window.period")}>
            <NumberInput
              value={win.breathingPeriodMs}
              min={1500}
              max={8000}
              step={100}
              onChange={(breathingPeriodMs) => setWin({ breathingPeriodMs })}
            />
          </Field>
        </div>

        <div className="grid-two">
          <Field label={t("window.aot")}>
            <div className="row between">
              <span className={`pill ${win.alwaysOnTop ? "accent" : "muted"}`}>
                {win.alwaysOnTop ? t("common.on") : t("common.off")}
              </span>
              <Toggle
                checked={win.alwaysOnTop}
                onChange={(alwaysOnTop) => setWin({ alwaysOnTop })}
                label={t("window.aot")}
              />
            </div>
          </Field>
          <Field label={t("window.clickThrough")} hint="Windows / X11">
            <div className="row between">
              <span className={`pill ${win.clickThrough ? "accent" : "muted"}`}>
                {win.clickThrough ? t("common.on") : t("common.off")}
              </span>
              <Toggle
                checked={win.clickThrough}
                onChange={(clickThrough) => setWin({ clickThrough })}
                label={t("window.clickThrough")}
              />
            </div>
          </Field>
        </div>
      </Card>

      <Card title={t("window.obsTitle")} hint={t("window.obsHint")}>
        <div className="obs-steps">
          <span className="mono">#00FF00</span>
          <span className="muted-text">→ Chroma Key → Similarity ≈ 400</span>
        </div>
      </Card>
    </div>
  );
}
