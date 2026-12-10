use crate::core::Core;
use crate::model::ChatMessage;
use crate::util::{lock, now_ms};
use futures_util::{SinkExt, StreamExt};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio_tungstenite::tungstenite::Message;
use tokio_util::sync::CancellationToken;

const IRC_URL: &str = "wss://irc-ws.chat.twitch.tv:443";

pub fn start(core: Arc<Core>) {
    let cancel = CancellationToken::new();
    {
        let mut current = lock(&core.twitch_cancel);
        if let Some(old) = current.take() {
            old.cancel();
        }
        *current = Some(cancel.clone());
    }

    tauri::async_runtime::spawn(async move {
        loop {
            if cancel.is_cancelled() {
                break;
            }
            let channel = {
                let config = core.settings_snapshot();
                config
                    .chat
                    .channel
                    .trim()
                    .trim_start_matches('#')
                    .to_lowercase()
            };
            if channel.is_empty() {
                core.set_chat_connected(false);
                tokio::select! {
                    _ = cancel.cancelled() => break,
                    _ = tokio::time::sleep(Duration::from_secs(2)) => {}
                }
                continue;
            }

            if let Err(err) = run(&core, &channel, &cancel).await {
                eprintln!("[png-nes] twitch: {err}");
            }
            core.set_chat_connected(false);
            tokio::select! {
                _ = cancel.cancelled() => break,
                _ = tokio::time::sleep(Duration::from_secs(3)) => {}
            }
        }
        core.set_chat_connected(false);
    });
}

async fn run(core: &Arc<Core>, channel: &str, cancel: &CancellationToken) -> Result<(), String> {
    let (mut socket, _) = tokio_tungstenite::connect_async(IRC_URL)
        .await
        .map_err(|e| e.to_string())?;

    socket
        .send(Message::Text(
            "CAP REQ :twitch.tv/tags twitch.tv/commands".into(),
        ))
        .await
        .map_err(|e| e.to_string())?;
    socket
        .send(Message::Text("PASS SCHMOOPIIE".into()))
        .await
        .map_err(|e| e.to_string())?;
    socket
        .send(Message::Text(
            format!("NICK justinfan{}", now_ms() % 1_000_000).into(),
        ))
        .await
        .map_err(|e| e.to_string())?;
    socket
        .send(Message::Text(format!("JOIN #{channel}").into()))
        .await
        .map_err(|e| e.to_string())?;
    core.set_chat_connected(true);

    loop {
        tokio::select! {
            _ = cancel.cancelled() => break,
            incoming = socket.next() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {
                        for line in text.lines() {
                            if line.starts_with("PING") {
                                let _ = socket.send(Message::Text("PONG :tmi.twitch.tv".into())).await;
                            } else if line.contains("PRIVMSG") {
                                if let Some(message) = parse_privmsg(line) {
                                    core.push_chat(message);
                                }
                            } else if line.contains("RECONNECT") {
                                return Ok(());
                            }
                        }
                    }
                    Some(Ok(Message::Ping(payload))) => {
                        let _ = socket.send(Message::Pong(payload)).await;
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Err(err)) => return Err(err.to_string()),
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

static MESSAGE_SEQ: AtomicU64 = AtomicU64::new(0);

fn parse_privmsg(line: &str) -> Option<ChatMessage> {
    let (tags, rest) = if let Some(stripped) = line.strip_prefix('@') {
        let (tags, rest) = stripped.split_once(' ')?;
        (Some(tags), rest)
    } else {
        (None, line)
    };
    let (prefix, after) = rest.split_once(" PRIVMSG ")?;
    let (_, text) = after.split_once(" :")?;
    let login = prefix
        .split('!')
        .next()
        .unwrap_or("user")
        .trim_start_matches(':');
    let display = tag(tags, "display-name")
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| login.to_string());
    let color = tag(tags, "color")
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "#3dd6c4".into());
    let id = now_ms() * 1000 + MESSAGE_SEQ.fetch_add(1, Ordering::Relaxed) % 1000;

    Some(ChatMessage {
        id,
        user: display,
        color,
        text: text.to_string(),
        ts: now_ms(),
    })
}

fn tag(tags: Option<&str>, key: &str) -> Option<String> {
    tags?.split(';').find_map(|pair| {
        let (name, value) = pair.split_once('=')?;
        (name == key).then(|| value.to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_twitch_privmsg() {
        let line = "@badge-info=;badges=;color=#FF0000;display-name=Fox;emotes=;id=abc;mod=0;room-id=1;subscriber=0;tmi-sent-ts=1;turbo=0;user-id=2;user-type= :fox!fox@fox.tmi.twitch.tv PRIVMSG #channel :hello world";
        let message = parse_privmsg(line).expect("message parses");
        assert_eq!(message.user, "Fox");
        assert_eq!(message.color, "#FF0000");
        assert_eq!(message.text, "hello world");
    }
}
