//! The lines between the bridge and the bot.

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use tokio::io::{AsyncBufRead, AsyncBufReadExt};
use tokio::sync::mpsc::Sender;

pub const PROTOCOL: u32 = 1;

/// The longest line in either direction, in bytes, with its line feed.
pub const MAX_LINE: usize = 16 * 1024 * 1024;

/// A line from the bot. Which fields it needs depends on `kind`.
#[derive(Deserialize)]
pub(crate) struct Incoming {
    #[serde(rename = "type")]
    pub kind: String,
    pub id: Option<u64>,
    pub protocol: Option<u32>,
    pub conn: Option<u64>,
    pub url: Option<String>,
    pub payload: Option<Box<RawValue>>,
    pub d: Option<serde_json::Map<String, serde_json::Value>>,
    pub code: Option<u16>,
    pub method: Option<String>,
    pub path: Option<String>,
    #[serde(default)]
    pub query: Vec<(String, String)>,
    pub body: Option<Box<RawValue>>,
    pub reason: Option<String>,
}

pub(crate) struct Failure {
    pub code: &'static str,
    pub message: String,
}

impl Failure {
    pub fn new(code: &'static str, message: impl Into<String>) -> Failure {
        Failure { code, message: message.into() }
    }

    pub fn missing(field: &str) -> Failure {
        Failure::new("bad_request", format!("`{field}` is missing"))
    }
}

/// Sends lines to the bot, in order.
#[derive(Clone)]
pub(crate) struct Out(pub Sender<String>);

impl Out {
    /// If the bot is gone, the message is lost, and `serve` ends by itself.
    pub async fn event(&self, event: impl Serialize) {
        let line = serde_json::to_string(&event).expect("an event has only string keys");
        let _ = self.0.send(line).await;
    }

    pub async fn reply<T: Serialize>(&self, id: u64, result: Result<T, Failure>) {
        #[derive(Serialize)]
        #[serde(untagged)]
        enum Reply<'a, T> {
            Success { r#type: &'a str, id: u64, ok: bool, result: T },
            Failure { r#type: &'a str, id: u64, ok: bool, error: Error<'a> },
        }
        #[derive(Serialize)]
        struct Error<'a> {
            code: &'a str,
            message: &'a str,
        }
        match result {
            Ok(result) => self.event(Reply::Success { r#type: "reply", id, ok: true, result }).await,
            Err(Failure { code, message }) => {
                let error = Error { code, message: &message };
                let reply: Reply<'_, T> = Reply::Failure { r#type: "reply", id, ok: false, error };
                self.event(reply).await;
            }
        }
    }

    pub async fn protocol_error(&self, message: &str) {
        self.event(serde_json::json!({ "type": "protocol_error", "message": message })).await;
    }
}

/// JSON that is valid and on one line.
pub(crate) fn one_line(text: String) -> Option<Box<RawValue>> {
    // JSON has raw line breaks only between its tokens, where a space means the same.
    let text = if text.contains(['\n', '\r']) { text.replace(['\n', '\r'], " ") } else { text };
    RawValue::from_string(text).ok()
}

pub(crate) enum Line {
    Text(Vec<u8>),
    TooLong,
    End,
}

/// Reads a line without its line feed. It skips the rest of one that is too long, and never holds more than `limit`.
pub(crate) async fn read_line(input: &mut (impl AsyncBufRead + Unpin), limit: usize) -> std::io::Result<Line> {
    let (mut line, mut is_too_long) = (Vec::new(), false);
    loop {
        let bytes = input.fill_buf().await?;
        if bytes.is_empty() {
            // A line that the bot didn't finish is dropped.
            return Ok(Line::End);
        }
        let end = bytes.iter().position(|&byte| byte == b'\n');
        let taken = &bytes[..end.unwrap_or(bytes.len())];
        if line.len() + taken.len() + 1 > limit {
            is_too_long = true;
            line = Vec::new();
        }
        if !is_too_long {
            line.extend_from_slice(taken);
        }
        let used = taken.len() + usize::from(end.is_some());
        input.consume(used);
        if end.is_some() {
            return Ok(if is_too_long { Line::TooLong } else { Line::Text(line) });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn long_lines_are_skipped_whole() {
        let mut input = tokio::io::BufReader::with_capacity(3, &b"1234\n12345678\n\n1\nunfinished"[..]);
        let mut seen = Vec::new();
        loop {
            match read_line(&mut input, 5).await.unwrap() {
                Line::Text(line) => seen.push(String::from_utf8(line).unwrap()),
                Line::TooLong => seen.push("too long".to_string()),
                Line::End => break,
            }
        }
        assert_eq!(seen, ["1234", "too long", "", "1"]);
    }

    #[test]
    fn json_goes_on_one_line() {
        assert_eq!(one_line("{\r\n\"a\": \"b\\nc\"\n}".into()).unwrap().get(), "{  \"a\": \"b\\nc\" }");
        assert!(one_line("{\"a\": \"b\nc\"".into()).is_none());
        assert!(one_line("{} {}".into()).is_none());
    }
}
