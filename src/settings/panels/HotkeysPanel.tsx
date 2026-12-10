import type { Dict } from "../../lib/i18n";
import type { HotkeySettings, Settings } from "../../lib/types";
import { Card, Field } from "../ui";

interface Props {
  settings: Settings;
  t: (k: keyof Dict) => string;
  update: (fn: (s: Settings) => Settings) => void;
  hotkeysAvailable: boolean;
}

export const DEFAULT_HOTKEYS: HotkeySettings = {
  toggleWindow: "CommandOrControl+Alt+H",
  toggleMic: "CommandOrControl+Alt+M",
  nextCharacter: "CommandOrControl+Alt+C",
  toggleChroma: "CommandOrControl+Alt+K",
  nextEmotion: "CommandOrControl+Alt+E",
  reloadPack: "CommandOrControl+Alt+R",
};

const ACTIONS: { key: keyof HotkeySettings; label: keyof Dict }[] = [
  { key: "toggleWindow", label: "hotkeys.toggleWindow" },
  { key: "toggleMic", label: "hotkeys.toggleMic" },
  { key: "nextCharacter", label: "hotkeys.nextCharacter" },
  { key: "toggleChroma", label: "hotkeys.toggleChroma" },
  { key: "nextEmotion", label: "hotkeys.nextEmotion" },
  { key: "reloadPack", label: "hotkeys.reloadPack" },
];

export default function HotkeysPanel({ settings, t, update, hotkeysAvailable }: Props) {
  const setHotkey = (key: keyof HotkeySettings, value: string) =>
    update((s) => ({ ...s, hotkeys: { ...s.hotkeys, [key]: value } }));

  return (
    <div className="panel">
      <Card
        title={t("hotkeys.title")}
        hint={t("hotkeys.hint")}
        actions={
          <button
            type="button"
            className="btn ghost"
            onClick={() => update((s) => ({ ...s, hotkeys: { ...DEFAULT_HOTKEYS } }))}
          >
            {t("common.reset")}
          </button>
        }
      >
        {!hotkeysAvailable && (
          <div className="banner warn">{t("hotkeys.unavailable")}</div>
        )}
        <div className="hotkey-list">
          {ACTIONS.map((a) => (
            <Field key={a.key} label={t(a.label)}>
              <input
                className="input mono"
                value={settings.hotkeys[a.key]}
                spellCheck={false}
                onChange={(e) => setHotkey(a.key, e.target.value)}
              />
            </Field>
          ))}
        </div>
        <p className="hint">{t("hotkeys.waylandHint")}</p>
        <pre className="code-block">{`# ~/.config/niri/config.kdl
binds {
    Mod+Alt+H { spawn "png-nes" "toggle"; }
    Mod+Alt+M { spawn "png-nes" "mic"; }
    Mod+Alt+E { spawn "png-nes" "emotion" "next"; }
}`}</pre>
      </Card>
    </div>
  );
}
