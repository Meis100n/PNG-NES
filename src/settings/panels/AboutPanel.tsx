import type { Dict } from "../../lib/i18n";
import { Card } from "../ui";

interface Props {
  t: (k: keyof Dict) => string;
  version: string;
  platform: string;
  configPath: string;
}

export default function AboutPanel({ t, version, platform, configPath }: Props) {
  return (
    <div className="panel">
      <Card title={t("about.title")}>
        <div className="about-grid">
          <span>{t("about.version")}</span>
          <span className="mono">{version}</span>
          <span>{t("about.platform")}</span>
          <span className="mono">{platform}</span>
          <span>{t("about.config")}</span>
          <span className="mono break">{configPath}</span>
          <span>{t("about.packFormat")}</span>
          <span>{t("about.packFormatText")}</span>
        </div>
      </Card>

      <Card title={t("about.obsTitle")}>
        <ul className="steps">
          <li>{t("about.obs1")}</li>
          <li>{t("about.obs2")}</li>
          <li>{t("about.obs3")}</li>
          <li>{t("about.obs4")}</li>
        </ul>
      </Card>
    </div>
  );
}
