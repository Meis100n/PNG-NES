import { useState } from "react";
import type { Dict } from "../../lib/i18n";
import type { ProfileInfo } from "../../lib/types";
import { Card, Empty } from "../ui";

interface Props {
  profiles: ProfileInfo[];
  busy: boolean;
  t: (k: keyof Dict) => string;
  onSave: (name: string) => void;
  onLoad: (name: string) => void;
  onDelete: (name: string) => void;
  onExport: () => void;
  onImport: () => void;
}

export default function ProfilesPanel({
  profiles,
  busy,
  t,
  onSave,
  onLoad,
  onDelete,
  onExport,
  onImport,
}: Props) {
  const [name, setName] = useState("");

  return (
    <div className="panel">
      <Card title={t("profiles.title")} hint={t("profiles.hint")}>
        <div className="row">
          <input
            className="input"
            placeholder={t("profiles.name")}
            value={name}
            onChange={(e) => setName(e.target.value)}
          />
          <button
            type="button"
            className="btn primary"
            disabled={!name.trim() || busy}
            onClick={() => {
              onSave(name.trim());
              setName("");
            }}
          >
            {t("profiles.saveCurrent")}
          </button>
        </div>

        <div className="row wrap profile-actions">
          <button type="button" className="btn" onClick={onExport} disabled={busy}>
            {t("common.export")}
          </button>
          <button type="button" className="btn" onClick={onImport} disabled={busy}>
            {t("common.import")}
          </button>
        </div>

        {profiles.length === 0 ? (
          <Empty title={t("profiles.empty")} />
        ) : (
          <div className="profile-list">
            {profiles.map((p) => (
              <div key={p.name} className="profile-row">
                <div>
                  <strong>{p.name}</strong>
                  <span className="hint">
                    {new Date(p.modifiedMs).toLocaleString()}
                  </span>
                </div>
                <div className="row">
                  <button
                    type="button"
                    className="btn small"
                    onClick={() => onLoad(p.name)}
                    disabled={busy}
                  >
                    {t("common.load")}
                  </button>
                  <button
                    type="button"
                    className="btn small danger"
                    onClick={() => onDelete(p.name)}
                    disabled={busy}
                  >
                    {t("common.delete")}
                  </button>
                </div>
              </div>
            ))}
          </div>
        )}
      </Card>
    </div>
  );
}
