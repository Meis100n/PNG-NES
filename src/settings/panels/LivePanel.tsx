import type { Dict } from "../../lib/i18n";
import type {
  GraphicsMode,
  OverlayDesign,
  Settings,
} from "../../lib/types";
import {
  Card,
  ColorField,
  Field,
  NumberInput,
  Range,
  Segmented,
  Toggle,
} from "../ui";
import LayoutEditor, {
  DEFAULT_CHARACTER_BOX,
  DEFAULT_LAYOUT,
} from "./LayoutEditor";

const DESIGNS: { id: OverlayDesign; label: keyof Dict; hint: keyof Dict }[] = [
  { id: "neon", label: "live.designNeon", hint: "live.designNeonHint" },
  { id: "glass", label: "live.designGlass", hint: "live.designGlassHint" },
  {
    id: "broadcast",
    label: "live.designBroadcast",
    hint: "live.designBroadcastHint",
  },
];

interface Props {
  settings: Settings;
  t: (k: keyof Dict) => string;
  update: (fn: (s: Settings) => Settings) => void;
}

export default function LivePanel({ settings, t, update }: Props) {
  const overlay = settings.overlay;
  const zone = overlay.zone;
  const character = settings.character;
  const setOverlay = (patch: Partial<typeof overlay>) =>
    update((s) => ({ ...s, overlay: { ...s.overlay, ...patch } }));
  const setZone = (patch: Partial<typeof zone>) =>
    setOverlay({ zone: { ...zone, ...patch } });
  const setCharacter = (patch: Partial<typeof character>) =>
    update((s) => ({ ...s, character: { ...s.character, ...patch } }));

  const layoutVisibility = {
    character: zone.visible !== false,
    brand: overlay.layout.brand.visible !== false,
    socials: overlay.layout.socials.visible !== false,
    chat: settings.chat.enabled,
    now: settings.nowPlaying.enabled,
    starting: overlay.layout.starting.visible !== false,
    brb: overlay.layout.brb.visible !== false,
    ending: overlay.layout.ending.visible !== false,
  };

  const toggleLayoutItem = (key: keyof typeof layoutVisibility, value: boolean) => {
    if (key === "character") {
      setZone({ visible: value });
    } else if (key === "chat") {
      update((s) => ({ ...s, chat: { ...s.chat, enabled: value } }));
    } else if (key === "now") {
      update((s) => ({
        ...s,
        nowPlaying: { ...s.nowPlaying, enabled: value },
      }));
    } else {
      setOverlay({
        layout: {
          ...overlay.layout,
          [key]: { ...overlay.layout[key], visible: value },
        },
      });
    }
  };

  return (
    <div className="panel">
      <Card title={t("live.brandTitle")} hint={t("live.brandHint")}>
        <div className="row between">
          <span
            className={`pill ${overlay.layout.brand.visible !== false ? "accent" : "muted"}`}
          >
            {t("live.brandVisible")}:{" "}
            {overlay.layout.brand.visible !== false
              ? t("common.on")
              : t("common.off")}
          </span>
          <Toggle
            checked={overlay.layout.brand.visible !== false}
            onChange={(visible) =>
              setOverlay({
                layout: {
                  ...overlay.layout,
                  brand: { ...overlay.layout.brand, visible },
                },
              })
            }
            label={t("live.brandVisible")}
          />
        </div>
        <div className="grid-two">
          <Field label={t("live.titleField")}>
            <input
              className="input"
              value={overlay.live.title}
              onChange={(e) =>
                setOverlay({ live: { ...overlay.live, title: e.target.value } })
              }
            />
          </Field>
          <Field label={t("live.subtitle")}>
            <input
              className="input"
              value={overlay.live.subtitle}
              onChange={(e) =>
                setOverlay({ live: { ...overlay.live, subtitle: e.target.value } })
              }
            />
          </Field>
        </div>
      </Card>

      <Card title={t("live.zone")} hint={t("live.zoneHint")}>
        <div className="row between">
          <span className={`pill ${zone.enabled ? "accent" : "muted"}`}>
            {t("live.frame")}: {zone.enabled ? t("common.on") : t("common.off")}
          </span>
          <Toggle
            checked={zone.enabled}
            onChange={(enabled) => setZone({ enabled })}
            label={t("live.frame")}
          />
        </div>
        <div className="grid-four">
          <Field label="X">
            <NumberInput
              value={zone.x}
              min={0}
              max={1920}
              onChange={(x) => setZone({ x })}
            />
          </Field>
          <Field label="Y">
            <NumberInput
              value={zone.y}
              min={0}
              max={1080}
              onChange={(y) => setZone({ y })}
            />
          </Field>
          <Field label="W">
            <NumberInput
              value={zone.width}
              min={100}
              max={1920}
              onChange={(width) => setZone({ width })}
            />
          </Field>
          <Field label="H">
            <NumberInput
              value={zone.height}
              min={100}
              max={1080}
              onChange={(height) => setZone({ height })}
            />
          </Field>
        </div>
        <div className="grid-two">
          <Field label={t("live.scale")}>
            <Range
              value={character.scale}
              min={0.5}
              max={2}
              step={0.01}
              onChange={(scale) => setCharacter({ scale })}
            />
          </Field>
          <Field label={t("live.breathing")}>
            <div className="row between">
              <span className={`pill ${character.breathing ? "accent" : "muted"}`}>
                {character.breathing ? t("common.on") : t("common.off")}
              </span>
              <Toggle
                checked={character.breathing}
                onChange={(breathing) => setCharacter({ breathing })}
                label={t("live.breathing")}
              />
            </div>
          </Field>
        </div>
        <Field label={t("live.breathingPeriod")}>
          <NumberInput
            value={character.breathingPeriodMs}
            min={1500}
            max={8000}
            step={100}
            onChange={(breathingPeriodMs) => setCharacter({ breathingPeriodMs })}
          />
        </Field>
      </Card>

      <Card title={t("live.layout")} hint={t("live.layoutHint")}>
        <LayoutEditor
          zone={zone}
          layout={overlay.layout}
          t={t}
          onZone={setZone}
          onLayout={(key, patch) =>
            setOverlay({
              layout: {
                ...overlay.layout,
                [key]: { ...overlay.layout[key], ...patch },
              },
            })
          }
          visibility={layoutVisibility}
          onToggle={toggleLayoutItem}
          onReset={() => {
            setZone({ ...DEFAULT_CHARACTER_BOX });
            setOverlay({ layout: structuredClone(DEFAULT_LAYOUT) });
          }}
        />
      </Card>

      <Card title={t("live.socials")} hint={t("live.socialsHint")}>
        <div className="social-editor">
          {overlay.socials.map((social, index) => (
            <div className="social-row" key={index}>
              <input
                className="input social-label"
                value={social.label}
                placeholder={t("live.socialLabel")}
                onChange={(e) =>
                  setOverlay({
                    socials: overlay.socials.map((item, i) =>
                      i === index ? { ...item, label: e.target.value } : item,
                    ),
                  })
                }
              />
              <input
                className="input"
                value={social.url}
                placeholder={t("live.socialUrl")}
                onChange={(e) =>
                  setOverlay({
                    socials: overlay.socials.map((item, i) =>
                      i === index ? { ...item, url: e.target.value } : item,
                    ),
                  })
                }
              />
            </div>
          ))}
        </div>
        <div className="row">
          <button
            type="button"
            className="btn ghost"
            onClick={() =>
              setOverlay({
                socials: [...overlay.socials, { label: "", url: "" }],
              })
            }
          >
            {t("live.addSocial")}
          </button>
        </div>
      </Card>

      <Card title={t("live.design")} hint={t("live.designHint")}>
        <div className="design-grid">
          {DESIGNS.map((item) => (
            <button
              key={item.id}
              type="button"
              className={`design-card${overlay.design === item.id ? " active" : ""}`}
              onClick={() => setOverlay({ design: item.id })}
            >
              <span
                className={`design-sample design-sample-${item.id}`}
                aria-hidden="true"
              >
                <span />
                <span />
                <span />
              </span>
              <strong>{t(item.label)}</strong>
              <span className="hint">{t(item.hint)}</span>
            </button>
          ))}
        </div>
      </Card>

      <Card title={t("live.colors")} hint={t("live.colorsHint")}>
        <div className="grid-two">
          <Field label={t("live.accent")} hint={t("live.accentHint")}>
            <ColorField
              value={overlay.accent}
              onChange={(accent) => setOverlay({ accent })}
            />
          </Field>
          <Field label={t("live.panelColor")}>
            <ColorField
              value={overlay.panelColor}
              onChange={(panelColor) => setOverlay({ panelColor })}
            />
          </Field>
        </div>
        <Field label={t("live.panelOpacity")}>
          <Range
            value={overlay.panelOpacity}
            min={0}
            max={1}
            step={0.01}
            onChange={(panelOpacity) => setOverlay({ panelOpacity })}
          />
        </Field>
        <div className="grid-two">
          <Field label={t("live.textColor")}>
            <ColorField
              value={overlay.textColor}
              onChange={(textColor) => setOverlay({ textColor })}
            />
          </Field>
          <Field label={t("live.mutedColor")}>
            <ColorField
              value={overlay.mutedColor}
              onChange={(mutedColor) => setOverlay({ mutedColor })}
            />
          </Field>
        </div>
        <div className="grid-two">
          <Field label={t("live.borderColor")}>
            <ColorField
              value={overlay.borderColor}
              onChange={(borderColor) => setOverlay({ borderColor })}
            />
          </Field>
          <Field label={t("live.borderOpacity")}>
            <Range
              value={overlay.borderOpacity}
              min={0}
              max={1}
              step={0.01}
              onChange={(borderOpacity) => setOverlay({ borderOpacity })}
            />
          </Field>
        </div>
      </Card>

      <Card title={t("live.graphics")} hint={t("live.graphicsHint")}>
        <div className="grid-two">
          <Field label={t("live.overlayGraphics")}>
            <Segmented<GraphicsMode>
              value={overlay.graphicsMode}
              options={[
                { value: "css", label: "CSS" },
                { value: "svg", label: "SVG" },
              ]}
              onChange={(graphicsMode) => setOverlay({ graphicsMode })}
            />
          </Field>
          <Field label={t("live.uiGraphics")}>
            <Segmented<GraphicsMode>
              value={settings.uiGraphics}
              options={[
                { value: "css", label: "CSS" },
                { value: "svg", label: "SVG" },
              ]}
              onChange={(uiGraphics) => update((s) => ({ ...s, uiGraphics }))}
            />
          </Field>
        </div>
      </Card>
    </div>
  );
}
