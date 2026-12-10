import type { Dict } from "../../lib/i18n";
import type { ChatMessage, Settings } from "../../lib/types";
import { Card, Field, NumberInput, Pill, Toggle } from "../ui";

interface Props {
  settings: Settings;
  chat: ChatMessage[];
  connected: boolean;
  t: (k: keyof Dict) => string;
  update: (fn: (s: Settings) => Settings) => void;
  onRestart: () => void;
  onClear: () => void;
}

export default function ChatPanel({
  settings,
  chat,
  connected,
  t,
  update,
  onRestart,
  onClear,
}: Props) {
  const chatSettings = settings.chat;
  const setChat = (patch: Partial<typeof chatSettings>) =>
    update((s) => ({ ...s, chat: { ...s.chat, ...patch } }));

  return (
    <div className="panel">
      <Card
        title={t("chat.title")}
        hint={t("chat.hint")}
        actions={
          <Pill tone={connected ? "ok" : "muted"}>
            {connected ? t("chat.connected") : t("chat.disconnected")}
          </Pill>
        }
      >
        <div className="grid-two">
          <Field label={t("chat.channel")} hint={t("chat.channelHint")}>
            <input
              className="input"
              value={chatSettings.channel}
              placeholder="my_channel"
              onChange={(e) => setChat({ channel: e.target.value })}
            />
          </Field>
          <Field label={t("chat.enabled")}>
            <div className="row between">
              <Pill tone={chatSettings.enabled ? "accent" : "muted"}>
                {chatSettings.enabled ? t("common.on") : t("common.off")}
              </Pill>
              <Toggle
                checked={chatSettings.enabled}
                onChange={(enabled) => setChat({ enabled })}
                label={t("chat.enabled")}
              />
            </div>
          </Field>
        </div>
        <div className="grid-two">
          <Field label={t("chat.max")}>
            <NumberInput
              value={chatSettings.maxMessages}
              min={5}
              max={100}
              onChange={(maxMessages) => setChat({ maxMessages })}
            />
          </Field>
          <Field label={t("chat.status")} hint={t("chat.readOnly")}>
            <div className="row">
              <button type="button" className="btn" onClick={onRestart}>
                {t("chat.reconnect")}
              </button>
              <button type="button" className="btn ghost" onClick={onClear}>
                {t("chat.clear")}
              </button>
            </div>
          </Field>
        </div>
      </Card>

      <Card title={t("chat.recent")}>
        <div className="chat-list">
          {chat.length === 0 ? (
            <p className="hint">
              {chatSettings.channel ? t("chat.empty") : t("chat.channelHint")}
            </p>
          ) : (
            chat.map((message) => (
              <div className="chat-line" key={message.id}>
                <strong style={{ color: message.color }}>{message.user}</strong>
                <span>{message.text}</span>
              </div>
            ))
          )}
        </div>
      </Card>
    </div>
  );
}
