import { useEffect, useRef, useState, type PointerEvent as ReactPointerEvent } from "react";
import type { Dict } from "../../lib/i18n";
import type {
  LayoutBox,
  OverlayLayout,
  ZoneSettings,
} from "../../lib/types";
import { Field, NumberInput, Toggle } from "../ui";

type LayoutKey = keyof OverlayLayout;
type BoxKey = LayoutKey | "character";

interface Props {
  zone: ZoneSettings;
  layout: OverlayLayout;
  t: (k: keyof Dict) => string;
  onZone: (patch: Partial<ZoneSettings>) => void;
  onLayout: (key: LayoutKey, patch: Partial<LayoutBox>) => void;
  visibility: Record<BoxKey, boolean>;
  onToggle: (key: BoxKey, value: boolean) => void;
  onReset: () => void;
}

const DEFAULT_LAYOUT: OverlayLayout = {
  brand: { visible: true, x: 68, y: 38, width: 360, height: 84 },
  socials: { visible: true, x: 1252, y: 38, width: 600, height: 44 },
  chat: { visible: true, x: 1454, y: 180, width: 404, height: 724 },
  now: { visible: true, x: 70, y: 924, width: 680, height: 92 },
  starting: { visible: true, x: 300, y: 190, width: 1320, height: 700 },
  brb: { visible: true, x: 300, y: 190, width: 1320, height: 700 },
  ending: { visible: true, x: 300, y: 190, width: 1320, height: 700 },
};

export const DEFAULT_CHARACTER_BOX: LayoutBox = {
  visible: true,
  x: 70,
  y: 190,
  width: 680,
  height: 720,
};

const VIEWS: { id: "live" | "starting" | "brb" | "ending"; label: keyof Dict }[] = [
  { id: "live", label: "tabs.live" },
  { id: "starting", label: "tabs.starting" },
  { id: "brb", label: "tabs.brb" },
  { id: "ending", label: "tabs.ending" },
];

const VIEW_ITEMS: Record<"live" | "starting" | "brb" | "ending", BoxKey[]> = {
  live: ["character", "brand", "socials", "chat", "now"],
  starting: ["starting"],
  brb: ["brb"],
  ending: ["ending"],
};

const ITEMS: { key: BoxKey; label: keyof Dict }[] = [
  { key: "character", label: "live.layoutCharacter" },
  { key: "brand", label: "live.layoutBrand" },
  { key: "socials", label: "live.layoutSocials" },
  { key: "chat", label: "live.layoutChat" },
  { key: "now", label: "live.layoutNow" },
  { key: "starting", label: "live.layoutStarting" },
  { key: "brb", label: "live.layoutBrb" },
  { key: "ending", label: "live.layoutEnding" },
];

const MIN_SIZE: Record<BoxKey, [number, number]> = {
  character: [100, 100],
  brand: [120, 48],
  socials: [80, 32],
  chat: [180, 160],
  now: [200, 60],
  starting: [300, 200],
  brb: [300, 200],
  ending: [300, 200],
};

function clamp(value: number, min: number, max: number) {
  return Math.max(min, Math.min(max, value));
}

export default function LayoutEditor({
  zone,
  layout,
  t,
  onZone,
  onLayout,
  visibility,
  onToggle,
  onReset,
}: Props) {
  const [selected, setSelected] = useState<BoxKey>("character");
  const [view, setView] = useState<"live" | "starting" | "brb" | "ending">(
    "live",
  );
  const stageRef = useRef<HTMLDivElement>(null);
  const dragRef = useRef<{
    key: BoxKey;
    mode: "move" | "resize";
    startX: number;
    startY: number;
    scale: number;
    box: LayoutBox;
  } | null>(null);

  const boxFor = (key: BoxKey): LayoutBox =>
    key === "character" ? zone : layout[key];

  const applyRef = useRef<(key: BoxKey, patch: Partial<LayoutBox>) => void>(
    () => {},
  );
  applyRef.current = (key, patch) => {
    if (key === "character") {
      onZone(patch);
    } else {
      onLayout(key, patch);
    }
  };

  useEffect(() => {
    const move = (event: PointerEvent) => {
      const drag = dragRef.current;
      if (!drag) return;
      const dx = (event.clientX - drag.startX) / drag.scale;
      const dy = (event.clientY - drag.startY) / drag.scale;
      const [minW, minH] = MIN_SIZE[drag.key];
      const start = drag.box;

      if (drag.mode === "move") {
        const x = clamp(Math.round(start.x + dx), 0, 1920 - start.width);
        const y = clamp(Math.round(start.y + dy), 0, 1080 - start.height);
        applyRef.current(drag.key, { x, y, width: start.width, height: start.height });
        return;
      }

      const width = clamp(
        Math.round(start.width + dx),
        minW,
        1920 - start.x,
      );
      const height = clamp(
        Math.round(start.height + dy),
        minH,
        1080 - start.y,
      );
      applyRef.current(drag.key, {
        x: start.x,
        y: start.y,
        width,
        height,
      });
    };

    const up = () => {
      if (!dragRef.current) return;
      dragRef.current = null;
      document.body.classList.remove("layout-dragging");
    };

    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("pointercancel", up);
    return () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      window.removeEventListener("pointercancel", up);
      document.body.classList.remove("layout-dragging");
    };
  }, []);

  const begin = (
    event: ReactPointerEvent,
    key: BoxKey,
    mode: "move" | "resize",
  ) => {
    const stage = stageRef.current;
    if (!stage) return;
    event.preventDefault();
    event.stopPropagation();
    setSelected(key);
    dragRef.current = {
      key,
      mode,
      startX: event.clientX,
      startY: event.clientY,
      scale: Math.max(0.01, stage.getBoundingClientRect().width / 1920),
      box: { ...boxFor(key) },
    };
    document.body.classList.add("layout-dragging");
  };

  const selectedBox = boxFor(selected);
  const selectedItem = ITEMS.find((item) => item.key === selected);
  const setField = (field: keyof LayoutBox, value: number) => {
    const next = { ...selectedBox, [field]: value };
    const [minW, minH] = MIN_SIZE[selected];
    next.x = clamp(next.x, 0, 1920 - minW);
    next.y = clamp(next.y, 0, 1080 - minH);
    next.width = clamp(next.width, minW, 1920 - next.x);
    next.height = clamp(next.height, minH, 1080 - next.y);
    applyRef.current(selected, next);
  };

  const choose = (key: BoxKey) => {
    setSelected(key);
    if (key === "starting" || key === "brb" || key === "ending") {
      setView(key);
    } else {
      setView("live");
    }
  };

  return (
    <div className="layout-editor">
      <div className="layout-visibility">
        <div className="layout-visibility-title">{t("live.layoutVisibility")}</div>
        <div className="layout-visibility-grid">
          {ITEMS.map((item) => (
            <label className="layout-visibility-item" key={item.key}>
              <span>{t(item.label)}</span>
              <Toggle
                checked={visibility[item.key]}
                onChange={(value) => onToggle(item.key, value)}
                label={t(item.label)}
              />
            </label>
          ))}
        </div>
      </div>

      <div className="row wrap layout-views">
        {VIEWS.map((item) => (
          <button
            key={item.id}
            type="button"
            className={`btn small${view === item.id ? " primary" : ""}`}
            onClick={() => {
              setView(item.id);
              setSelected(item.id === "live" ? "character" : item.id);
            }}
          >
            {t(item.label)}
          </button>
        ))}
      </div>

      <div className="layout-stage" ref={stageRef}>
        {VIEW_ITEMS[view].map((key) => {
          const item = ITEMS.find((entry) => entry.key === key)!;
          const box = boxFor(item.key);
          const active = selected === item.key;
          return (
            <div
              key={item.key}
              className={`layout-block${active ? " active" : ""}${
                visibility[item.key] ? "" : " off"
              }`}
              style={{
                left: `${(box.x / 1920) * 100}%`,
                top: `${(box.y / 1080) * 100}%`,
                width: `${(box.width / 1920) * 100}%`,
                height: `${(box.height / 1080) * 100}%`,
              }}
              onPointerDown={(event) => begin(event, item.key, "move")}
            >
              <span className="layout-block-label">{t(item.label)}</span>
              <span
                className="layout-handle"
                onPointerDown={(event) => begin(event, item.key, "resize")}
              />
            </div>
          );
        })}
      </div>

      <div className="row between layout-toolbar">
        <span className="pill accent">
          {t("live.layoutSelected")}: {selectedItem ? t(selectedItem.label) : ""}
        </span>
        <label className="layout-selected-vis">
          <span>
            {t("live.layoutVisible")}:{" "}
            {visibility[selected] ? t("common.on") : t("common.off")}
          </span>
          <Toggle
            checked={visibility[selected]}
            onChange={(value) => onToggle(selected, value)}
            label={t("live.layoutVisible")}
          />
        </label>
        <button type="button" className="btn ghost" onClick={onReset}>
          {t("live.layoutReset")}
        </button>
      </div>

      <div className="grid-four">
        <Field label={t("live.layoutX")}>
          <NumberInput
            value={selectedBox.x}
            min={0}
            max={1900}
            onChange={(value) => setField("x", value)}
          />
        </Field>
        <Field label={t("live.layoutY")}>
          <NumberInput
            value={selectedBox.y}
            min={0}
            max={1060}
            onChange={(value) => setField("y", value)}
          />
        </Field>
        <Field label={t("live.layoutW")}>
          <NumberInput
            value={selectedBox.width}
            min={MIN_SIZE[selected][0]}
            max={1920}
            onChange={(value) => setField("width", value)}
          />
        </Field>
        <Field label={t("live.layoutH")}>
          <NumberInput
            value={selectedBox.height}
            min={MIN_SIZE[selected][1]}
            max={1080}
            onChange={(value) => setField("height", value)}
          />
        </Field>
      </div>

      <div className="row wrap layout-presets">
        {ITEMS.map((item) => (
          <button
            key={item.key}
            type="button"
            className={`btn small${selected === item.key ? " primary" : ""}`}
            onClick={() => choose(item.key)}
          >
            {t(item.label)}
          </button>
        ))}
      </div>
    </div>
  );
}

export { DEFAULT_LAYOUT };
