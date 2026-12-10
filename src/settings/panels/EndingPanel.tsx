import type { Dict } from "../../lib/i18n";
import type { Settings } from "../../lib/types";
import { Card, Field } from "../ui";

interface Props {
  settings: Settings;
  t: (k: keyof Dict) => string;
  update: (fn: (s: Settings) => Settings) => void;
}

export default function EndingPanel({ settings, t, update }: Props) {
  const ending = settings.overlay.ending;
  const setEnding = (patch: Partial<typeof ending>) =>
    update((s) => ({
      ...s,
      overlay: { ...s.overlay, ending: { ...s.overlay.ending, ...patch } },
    }));

  return (
    <div className="panel">
      <Card title={t("ending.title")} hint={t("ending.hint")}>
        <div className="grid-two">
          <Field label={t("ending.titleField")}>
            <input
              className="input"
              value={ending.title}
              onChange={(e) => setEnding({ title: e.target.value })}
            />
          </Field>
          <Field label={t("ending.message")}>
            <input
              className="input"
              value={ending.message}
              onChange={(e) => setEnding({ message: e.target.value })}
            />
          </Field>
        </div>
      </Card>
    </div>
  );
}
