//! Reads the bot's requests, and hands each to its connection or to the HTTP client.

use crate::config::Config;
use crate::gateway::{self, Command, MAX_PAYLOAD};
use crate::http;
use crate::protocol::{Failure, Incoming, Line, MAX_LINE, Out, PROTOCOL, read_line};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::sync::mpsc::{Receiver, UnboundedSender, channel, unbounded_channel};
use tokio::sync::{Notify, Semaphore};
use tokio::task::JoinSet;
use tokio::time::timeout;

const HELLO_TIMEOUT: Duration = Duration::from_secs(10);

/// How long the bot has to end after a `shutdown`.
pub const SHUTDOWN_DEADLINE: Duration = Duration::from_secs(10);

/// How many HTTP requests run at once. The others wait.
const HTTP_REQUESTS: usize = 64;

/// The highest integer that every JSON parser reads exactly.
const MAX_ID: u64 = (1 << 53) - 1;

/// Why `serve` returned.
#[derive(Debug, PartialEq)]
pub enum End {
    /// The bot closed its output.
    BotEnded,
    /// The bot didn't say `hello` as it has to. The text says how.
    BadHello(String),
    /// The bot was still running after the deadline.
    DeadlinePassed,
    /// The TLS library couldn't start.
    NoClient(String),
}

/// Serves a bot until it closes `from_bot`. `shutdown` asks the bot to end, and a second one gives up on it.
pub async fn serve<R, W>(from_bot: R, to_bot: W, config: Config, shutdown: Arc<Notify>) -> End
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin + Send + 'static,
{
    // A process has one of these, so another call may have set it.
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let client = match http::client() {
        Ok(client) => client,
        Err(error) => return End::NoClient(error.to_string()),
    };

    let (sender, lines) = channel(256);
    let out = Out(sender);
    // The tasks end when this is dropped, and with them every connection.
    let mut tasks = JoinSet::new();
    tasks.spawn(write_lines(lines, to_bot));

    out.event(json!({
        "type": "hello", "protocol": PROTOCOL, "max_line_bytes": MAX_LINE, "bridge": env!("CARGO_PKG_VERSION"),
    }))
    .await;
    let mut from_bot = BufReader::with_capacity(64 * 1024, from_bot);
    match timeout(HELLO_TIMEOUT, read_line(&mut from_bot, MAX_LINE)).await {
        Err(_) => return End::BadHello("it sent no `hello` in 10 seconds".to_string()),
        Ok(Ok(Line::Text(line))) => {
            if let Err(message) = check_hello(&line) {
                return End::BadHello(message);
            }
        }
        Ok(Ok(Line::TooLong)) => return End::BadHello("its first line is too long".to_string()),
        Ok(Ok(Line::End) | Err(_)) => return End::BadHello("it ended before it said `hello`".to_string()),
    }

    let mut server = Server {
        config: Arc::new(config),
        client,
        out: out.clone(),
        connections: HashMap::new(),
        last_connection: None,
        requests: Arc::new(Semaphore::new(HTTP_REQUESTS)),
    };
    let ask = async {
        shutdown.notified().await;
        out.event(json!({ "type": "shutdown", "deadline_ms": SHUTDOWN_DEADLINE.as_millis() as u64 })).await;
        let _ = timeout(SHUTDOWN_DEADLINE, shutdown.notified()).await;
    };
    let read = async {
        loop {
            match read_line(&mut from_bot, MAX_LINE).await {
                Ok(Line::Text(line)) => server.handle(&line, &mut tasks).await,
                Ok(Line::TooLong) => server.out.protocol_error("a line is too long").await,
                Ok(Line::End) | Err(_) => return,
            }
        }
    };
    tokio::select! {
        () = read => End::BotEnded,
        () = ask => End::DeadlinePassed,
    }
}

async fn write_lines(mut lines: Receiver<String>, mut to_bot: impl AsyncWrite + Unpin) {
    while let Some(mut line) = lines.recv().await {
        line.push('\n');
        if to_bot.write_all(line.as_bytes()).await.is_err() || to_bot.flush().await.is_err() {
            return;
        }
    }
}

fn check_hello(line: &[u8]) -> Result<(), String> {
    match serde_json::from_slice::<Incoming>(line) {
        Ok(Incoming { kind, protocol: Some(PROTOCOL), .. }) if kind == "hello" => Ok(()),
        Ok(Incoming { kind, protocol: Some(other), .. }) if kind == "hello" => {
            Err(format!("it speaks version {other} of the protocol, and this bridge speaks {PROTOCOL}"))
        }
        _ => Err("its first line isn't a `hello`. A bot must print its logs to stderr".to_string()),
    }
}

struct Server {
    config: Arc<Config>,
    client: reqwest::Client,
    out: Out,
    connections: HashMap<u64, UnboundedSender<Command>>,
    last_connection: Option<u64>,
    requests: Arc<Semaphore>,
}

impl Server {
    async fn handle(&mut self, line: &[u8], tasks: &mut JoinSet<()>) {
        // This also frees what the tasks that have ended still hold.
        while tasks.try_join_next().is_some() {}

        let request: Incoming = match serde_json::from_slice(line) {
            Ok(request) => request,
            Err(error) => {
                // The error has a position and a type, and none of the line's text except for a wrong value.
                let place = format!("line isn't a request: {:?} error at byte {}", error.classify(), error.column());
                return match serde_json::from_slice::<OnlyId>(line) {
                    Ok(OnlyId { id }) if id <= MAX_ID => {
                        self.out.reply::<()>(id, Err(Failure::new("bad_request", place))).await;
                    }
                    _ => self.out.protocol_error(&place).await,
                };
            }
        };
        let Some(id) = request.id.filter(|&id| id <= MAX_ID) else {
            return self.out.protocol_error("a request has no usable `id`").await;
        };
        let result = match request.kind.as_str() {
            "ws_open" => self.open(id, request, tasks),
            "ws_send" | "ws_identify" | "ws_resume" | "ws_close" => self.command(id, request),
            "http" => {
                let (config, client, out) = (self.config.clone(), self.client.clone(), self.out.clone());
                let requests = self.requests.clone();
                tasks.spawn(async move {
                    let _permit = requests.acquire().await;
                    out.reply(id, http::send(&client, &config, request).await).await;
                });
                Ok(())
            }
            _ => Err(Failure::new("unknown_type", "there is no such request")),
        };
        // Whoever does the work sends the reply if it succeeds.
        if let Err(failure) = result {
            self.out.reply::<()>(id, Err(failure)).await;
        }
    }

    fn open(&mut self, id: u64, request: Incoming, tasks: &mut JoinSet<()>) -> Result<(), Failure> {
        let conn = request.conn.filter(|&conn| conn <= MAX_ID).ok_or_else(|| Failure::missing("conn"))?;
        if self.last_connection.is_some_and(|last| conn <= last) {
            return Err(Failure::new("connection_in_use", "`conn` has to be higher than every one before it"));
        }
        let url = request.url.ok_or_else(|| Failure::missing("url"))?;
        let url = self
            .config
            .gateway_url(&url)
            .ok_or_else(|| Failure::new("forbidden_url", "`url` isn't one of Discord's gateways"))?;

        self.connections.retain(|_, commands| !commands.is_closed());
        self.last_connection = Some(conn);
        // It has no bound, so that a slow connection never stops the bridge from reading.
        let (sender, commands) = unbounded_channel();
        self.connections.insert(conn, sender);
        tasks.spawn(gateway::run(conn, id, url, commands, self.out.clone()));
        Ok(())
    }

    fn command(&mut self, id: u64, request: Incoming) -> Result<(), Failure> {
        let conn = request.conn.ok_or_else(|| Failure::missing("conn"))?;
        let command = match request.kind.as_str() {
            "ws_close" => match request.code {
                Some(code @ (1000 | 1001 | 3000..=4999)) => Command::Close { id, code },
                _ => return Err(Failure::new("bad_request", "`code` isn't 1000, 1001 or from 3000 to 4999")),
            },
            "ws_send" => {
                let payload = request.payload.ok_or_else(|| Failure::missing("payload"))?;
                match serde_json::from_str::<OnlyOp>(payload.get()) {
                    Ok(OnlyOp { op: 2 | 6 }) => {
                        return Err(Failure::new("bad_request", "use `ws_identify` or `ws_resume` for this opcode"));
                    }
                    Ok(_) => Command::Send { id, text: payload.get().to_string() },
                    Err(_) => return Err(Failure::new("bad_request", "`payload` has no usable `op`")),
                }
            }
            kind => {
                let mut data = request.d.ok_or_else(|| Failure::missing("d"))?;
                data.insert("token".to_string(), Value::from(self.config.token.for_payload()));
                let op = if kind == "ws_identify" { 2 } else { 6 };
                Command::Send { id, text: json!({ "op": op, "d": data }).to_string() }
            }
        };
        if let Command::Send { text, .. } = &command
            && text.len() > MAX_PAYLOAD
        {
            return Err(Failure::new("too_large", "Discord takes at most 4096 bytes"));
        }
        self.connections
            .get(&conn)
            .and_then(|commands| commands.send(command).ok())
            .ok_or_else(|| Failure::new("unknown_connection", format!("connection {conn} is not open")))
    }
}

#[derive(Deserialize)]
struct OnlyId {
    id: u64,
}

#[derive(Deserialize)]
struct OnlyOp {
    op: u64,
}
