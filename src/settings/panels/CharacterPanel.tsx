import type { Dict } from "../../lib/i18n";
import { localized } from "../../lib/i18n";
import type { Pack, PackSummary, Settings } from "../../lib/types";
import { Card, Empty } from "../ui";

interface Props {
  pack: Pack | null;
  packs: PackSummary[];
  settings: Settings;
  lang: "ru" | "en";
  t: (k: keyof Dict) => string;
  update: (fn: (s: Settings) => Settings) => void;
  onReload: () => void;
  onSetPack: (id: string) => void;
  packSrc: (relative: string) => string;
}

export default function CharacterPanel({
  pack,
  packs,
  settings,
  lang,
  t,
  update,
  onReload,
  onSetPack,
  packSrc,
}: Props) {
  if (!pack) {
    return (
      <div className="panel">
        <Card
          title={t("character.title")}
          actions={
            <button type="button" className="btn ghost" onClick={onReload}>
              {t("character.rescan")}
            </button>
          }
        >
          <Empty title={t("character.noPack")} hint={t("character.noPackHint")} />
        </Card>
      </div>
    );
  }

  const shoutKey = pack.shout?.enabled ? pack.shout.emotion : null;

  return (
    <div className="panel">
      <Card
        title={t("character.title")}
        actions={
          <button type="button" className="btn ghost" onClick={onReload}>
            {t("character.reload")}
          </button>
        }
      >
        <div className="pack-head">
          <div className="pack-avatar">
            {pack.emotions[0] && <img src={packSrc(pack.emotions[0].idle)} alt="" />}
          </div>
          <div className="pack-meta">
            <strong>{pack.name}</strong>
            <span className="hint">{t("character.packPath")}</span>
            <span className="mono muted-text break">{pack.source}</span>
            <span className="hint">
              {pack.canvas.width}×{pack.canvas.height} · {pack.emotions.length}{" "}
              {t("character.emotions").toLowerCase()}
            </span>
          </div>
        </div>
      </Card>

      <Card title={t("character.emotions")} hint={t("character.emotionHint")}>
        <div className="emotion-grid">
          {pack.emotions.map((emotion) => {
            const active = settings.emotion === emotion.key;
            return (
              <button
                key={emotion.key}
                type="button"
                className={`emotion-card${active ? " active" : ""}`}
                onClick={() => update((s) => ({ ...s, emotion: emotion.key }))}
              >
                <div className="emotion-thumb">
                  <img src={packSrc(emotion.idle)} alt={localized(emotion.name, lang, emotion.key)} />
                </div>
                <div className="emotion-label">
                  <span>{localized(emotion.name, lang, emotion.key)}</span>
                  {shoutKey === emotion.key && (
                    <span className="tag">{t("character.shout")}</span>
                  )}
                </div>
              </button>
            );
          })}
        </div>
      </Card>

      {packs.length > 1 && (
        <Card title={t("character.library")}>
          <div className="pack-list">
            {packs.map((p) => (
              <button
                key={p.id}
                type="button"
                className={`pack-row${settings.pack === p.id ? " active" : ""}`}
                onClick={() => onSetPack(p.id)}
              >
                <span>{p.name}</span>
                <span className="mono muted-text">{p.id}</span>
              </button>
            ))}
          </div>
        </Card>
      )}
    </div>
  );
}
