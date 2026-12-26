//! One gateway connection.

use crate::inflate::{Inflated, Inflater};
use crate::protocol::{Failure, MAX_LINE, Out, one_line};
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use serde_json::value::RawValue;
use std::time::Duration;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time::{Instant, sleep_until, timeout};
use tokio_tungstenite::connect_async_with_config;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::{CloseFrame, WebSocketConfig};
use url::Url;

/// Discord closes a connection that sends more.
pub(crate) const MAX_PAYLOAD: usize = 4096;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
const CLOSE_TIMEOUT: Duration = Duration::from_secs(2);

/// What is around a payload in a `ws_message` is shorter than this.
const ENVELOPE: usize = 128;

pub(crate) enum Command {
    Send { id: u64, text: String },
    Close { id: u64, code: u16 },
}

/// Opens the connection, replies to `id`, and then runs until the connection is over.
pub(crate) async fn run(conn: u64, id: u64, url: Url, mut commands: UnboundedReceiver<Command>, out: Out) {
    let config = WebSocketConfig::default().max_message_size(Some(MAX_LINE)).max_frame_size(Some(MAX_LINE));
    let mut socket = match timeout(CONNECT_TIMEOUT, connect_async_with_config(url.as_str(), Some(config), true)).await {
        Ok(Ok((socket, _))) => socket,
        Ok(Err(error)) => return out.reply::<()>(id, Err(Failure::new("connect_failed", error.to_string()))).await,
        Err(_) => return out.reply::<()>(id, Err(Failure::new("timeout", "the gateway didn't answer"))).await,
    };
    out.reply(id, Ok(json!({}))).await;

    let mut inflater = Inflater::new(MAX_LINE);
    // It is set once the bot has closed the connection.
    let mut deadline: Option<Instant> = None;
    let (code, reason) = loop {
        tokio::select! {
            message = socket.next() => match message {
                Some(Ok(Message::Text(text))) => pass_on(conn, text.as_str().to_string(), &out).await,
                Some(Ok(Message::Binary(bytes))) => match inflater.push(&bytes) {
                    Ok(Inflated::Partial) => {}
                    Ok(Inflated::Payload(payload)) => match String::from_utf8(payload) {
                        Ok(text) => pass_on(conn, text, &out).await,
                        Err(error) => dropped(conn, "invalid_json", error.as_bytes().len(), &out).await,
                    },
                    Ok(Inflated::TooLarge(size)) => dropped(conn, "too_large", size, &out).await,
                    Err(error) => break (None, error.to_string()),
                },
                Some(Ok(Message::Close(frame))) => {
                    // This sends the answer to the close frame.
                    let _ = timeout(CLOSE_TIMEOUT, socket.flush()).await;
                    break match frame {
                        Some(frame) => (Some(u16::from(frame.code)), frame.reason.as_str().to_string()),
                        None => (None, "the gateway gave no close code".to_string()),
                    };
                }
                Some(Ok(_)) => {}
                Some(Err(error)) => break (None, error.to_string()),
                None => break (None, "the connection ended".to_string()),
            },
            command = commands.recv() => match command {
                Some(Command::Send { id, .. }) if deadline.is_some() => {
                    out.reply::<()>(id, Err(Failure::new("unknown_connection", "the connection is closing"))).await;
                }
                Some(Command::Send { id, text }) => match socket.send(Message::text(text)).await {
                    Ok(()) => out.reply(id, Ok(json!({}))).await,
                    Err(error) => {
                        out.reply::<()>(id, Err(Failure::new("send_failed", error.to_string()))).await;
                        break (None, error.to_string());
                    }
                },
                Some(Command::Close { id, code }) => {
                    let frame = CloseFrame { code: code.into(), reason: "".into() };
                    // If it fails, the connection is over anyway.
                    let _ = timeout(CLOSE_TIMEOUT, socket.close(Some(frame))).await;
                    out.reply(id, Ok(json!({}))).await;
                    deadline.get_or_insert(Instant::now() + CLOSE_TIMEOUT);
                }
                // The bot is gone.
                None => return,
            },
            () = sleep_until(deadline.unwrap_or_else(Instant::now)), if deadline.is_some() => {
                break (None, "the gateway didn't answer the close".to_string());
            }
        }
    };

    // Requests that came too late still get their reply.
    commands.close();
    while let Some(Command::Send { id, .. } | Command::Close { id, .. }) = commands.recv().await {
        out.reply::<()>(id, Err(Failure::new("unknown_connection", "the connection is over"))).await;
    }
    out.event(json!({ "type": "ws_closed", "conn": conn, "code": code, "reason": reason })).await;
}

async fn pass_on(conn: u64, text: String, out: &Out) {
    #[derive(serde::Serialize)]
    struct Event {
        r#type: &'static str,
        conn: u64,
        data: Box<RawValue>,
    }
    let size = text.len();
    if size + ENVELOPE > MAX_LINE {
        return dropped(conn, "too_large", size, out).await;
    }
    match one_line(text) {
        Some(data) => out.event(Event { r#type: "ws_message", conn, data }).await,
        None => dropped(conn, "invalid_json", size, out).await,
    }
}

async fn dropped(conn: u64, reason: &str, size: usize, out: &Out) {
    out.event(json!({ "type": "ws_dropped", "conn": conn, "reason": reason, "bytes": size })).await;
}
