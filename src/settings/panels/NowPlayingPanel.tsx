import type { Dict } from "../../lib/i18n";
import type { NowPlaying, Settings } from "../../lib/types";
import { Card, Field, Pill, Toggle } from "../ui";

interface Props {
  settings: Settings;
  now: NowPlaying;
  nowError: string | null;
  t: (k: keyof Dict) => string;
  update: (fn: (s: Settings) => Settings) => void;
  onRefresh: () => void;
}

export default function NowPlayingPanel({
  settings,
  now,
  nowError,
  t,
  update,
  onRefresh,
}: Props) {
  const config = settings.nowPlaying;
  const setConfig = (patch: Partial<typeof config>) =>
    update((s) => ({ ...s, nowPlaying: { ...s.nowPlaying, ...patch } }));

  return (
    <div className="panel">
      <Card
        title={t("now.title")}
        hint={t("now.hint")}
        actions={
          <Pill tone={now.playing ? "ok" : "muted"}>
            {now.playing ? t("now.playing") : t("now.none")}
          </Pill>
        }
      >
        <div className="grid-two">
          <Field label={t("now.enabled")}>
            <div className="row between">
              <Pill tone={config.enabled ? "accent" : "muted"}>
                {config.enabled ? t("common.on") : t("common.off")}
              </Pill>
              <Toggle
                checked={config.enabled}
                onChange={(enabled) => setConfig({ enabled })}
                label={t("now.enabled")}
              />
            </div>
          </Field>
          <Field label={t("now.token")} hint={t("now.tokenHint")}>
            <div className="row">
              <input
                className="input mono"
                type="password"
                autoComplete="off"
                value={config.token}
                onChange={(e) => setConfig({ token: e.target.value })}
                placeholder="obs_…"
              />
              <button type="button" className="btn" onClick={onRefresh}>
                {t("now.refresh")}
              </button>
            </div>
          </Field>
        </div>

        <div className="now-card">
          <div className="now-cover">
            {now.cover ? <img src={now.cover} alt="" /> : <span>♪</span>}
          </div>
          <div>
            <strong>{now.playing ? now.title : t("now.none")}</strong>
            <span className="hint">{now.playing ? now.artist : "Dotify"}</span>
          </div>
        </div>
        {nowError && <div className="banner error">{nowError}</div>}
      </Card>
    </div>
  );
}
