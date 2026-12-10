import { sceneUrl } from "../../lib/api";
import type { Dict } from "../../lib/i18n";
import type { ControlState } from "../../lib/types";
import { Card, CopyField } from "../ui";

interface Props {
  control: ControlState;
  t: (k: keyof Dict) => string;
}

const SCENES: { id: string; label: keyof Dict }[] = [
  { id: "live", label: "obs.live" },
  { id: "starting", label: "obs.starting" },
  { id: "brb", label: "obs.brb" },
  { id: "ending", label: "obs.ending" },
];

export default function ObsPanel({ control, t }: Props) {
  return (
    <div className="panel">
      <Card title={t("obs.title")} hint={t("obs.hint")}>
        <div className="obs-urls">
          {SCENES.map((scene) => (
            <div className="obs-url" key={scene.id}>
              <span>{t(scene.label)}</span>
              <CopyField
                value={sceneUrl(control, scene.id)}
                label={t("common.copy")}
                copiedLabel={t("common.copied")}
              />
            </div>
          ))}
        </div>
        <div className="preview-frame">
          <iframe title="PNG-NES preview" src={sceneUrl(control, "live")} />
        </div>
        <p className="hint">{t("obs.steps")}</p>
        <p className="hint">{t("obs.server")}</p>
      </Card>
    </div>
  );
}
