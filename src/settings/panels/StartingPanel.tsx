import type { Dict } from "../../lib/i18n";
import type { Settings } from "../../lib/types";
import { Card, Field } from "../ui";

interface Props {
  settings: Settings;
  t: (k: keyof Dict) => string;
  update: (fn: (s: Settings) => Settings) => void;
}

function inMinutes(minutes: number) {
  const date = new Date(Date.now() + minutes * 60_000);
  const two = (value: number) => String(value).padStart(2, "0");
  return `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}T${two(
    date.getHours(),
  )}:${two(date.getMinutes())}`;
}

export default function StartingPanel({ settings, t, update }: Props) {
  const starting = settings.overlay.starting;
  const setStarting = (patch: Partial<typeof starting>) =>
    update((s) => ({
      ...s,
      overlay: { ...s.overlay, starting: { ...s.overlay.starting, ...patch } },
    }));

  return (
    <div className="panel">
      <Card
        title={t("starting.title")}
        hint={t("starting.hint")}
        actions={
          <button
            type="button"
            className="btn"
            onClick={() => setStarting({ startsAt: inMinutes(10) })}
          >
            {t("starting.quick")}
          </button>
        }
      >
        <div className="grid-two">
          <Field label={t("starting.titleField")}>
            <input
              className="input"
              value={starting.title}
              onChange={(e) => setStarting({ title: e.target.value })}
            />
          </Field>
          <Field label={t("starting.subtitle")}>
            <input
              className="input"
              value={starting.subtitle}
              onChange={(e) => setStarting({ subtitle: e.target.value })}
            />
          </Field>
        </div>
        <div className="grid-two">
          <Field label={t("starting.startsAt")} hint={t("starting.startsAtHint")}>
            <input
              className="input"
              type="datetime-local"
              value={starting.startsAt}
              onChange={(e) => setStarting({ startsAt: e.target.value })}
            />
          </Field>
          <Field label={t("starting.message")}>
            <input
              className="input"
              value={starting.message}
              onChange={(e) => setStarting({ message: e.target.value })}
            />
          </Field>
        </div>
      </Card>
    </div>
  );
}
