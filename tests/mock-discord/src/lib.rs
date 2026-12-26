//! A Discord server for tests. It follows a script for each gateway connection, and records what it receives.
//!
//! It only listens on 127.0.0.1, and its only valid token is `mock-token`.

use axum::Json;
use axum::Router;
use axum::body::Bytes;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade};
use axum::extract::{RawQuery, State};
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{any, get};
use flate2::{Compress, Compression, FlushCompress};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::sync::Notify;
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep, timeout_at};

pub const TOKEN: &str = "mock-token";

/// One step of a connection's script. The server answers heartbeats all along, unless `Acks(false)` turns that off.
#[derive(Clone, Debug)]
pub enum Step {
    /// Sends a payload.
    Send(Value),
    /// Sends text as it is, such as JSON that is damaged.
    Raw(String),
    /// Sends bytes that aren't compressed.
    RawBinary(Vec<u8>),
    /// Waits for a payload with this opcode. If none comes in 10 seconds, it records a `Problem`.
    Expect(u64),
    Acks(bool),
    Wait(Duration),
    /// Closes with this code. The script ends here.
    Close(u16, &'static str),
    /// Drops the connection with no close frame. The script ends here.
    Drop,
}

pub fn hello(heartbeat_interval: u64) -> Step {
    Step::Send(json!({ "op": 10, "s": null, "t": null, "d": { "heartbeat_interval": heartbeat_interval } }))
}

pub fn dispatch(sequence: u64, name: &str, data: Value) -> Step {
    Step::Send(json!({ "op": 0, "s": sequence, "t": name, "d": data }))
}

/// What the server saw, in order. `connection` counts from 0.
#[derive(Clone, Debug, PartialEq)]
pub enum Record {
    Opened { connection: usize, path: String, query: String },
    Received { connection: usize, payload: Value },
    /// The client closed the connection, with this code if it gave one.
    Closed { connection: usize, code: Option<u16> },
    Request { method: String, path: String, query: Option<String>, headers: Vec<(String, String)>, body: Value },
    /// The client broke a rule, or didn't do what the script expects.
    Problem(String),
}

/// An answer to an HTTP request.
#[derive(Clone, Debug)]
pub struct Answer {
    pub status: u16,
    pub headers: Vec<(&'static str, String)>,
    pub body: String,
}

struct Shared {
    address: SocketAddr,
    scripts: Mutex<VecDeque<Vec<Step>>>,
    answers: Mutex<VecDeque<Answer>>,
    records: Mutex<Vec<Record>>,
    connections: Mutex<usize>,
    changed: Notify,
}

impl Shared {
    fn record(&self, record: Record) {
        self.records.lock().unwrap().push(record);
        self.changed.notify_waiters();
    }
}

pub struct MockDiscord {
    shared: Arc<Shared>,
    server: JoinHandle<()>,
}

impl Drop for MockDiscord {
    fn drop(&mut self) {
        self.server.abort();
    }
}

impl MockDiscord {
    /// The n-th connection follows the n-th script. One that has no script is refused.
    pub async fn start(scripts: Vec<Vec<Step>>) -> MockDiscord {
        MockDiscord::start_on(0, scripts).await
    }

    pub async fn start_on(port: u16, scripts: Vec<Vec<Step>>) -> MockDiscord {
        let listener = TcpListener::bind(("127.0.0.1", port)).await.expect("the port is free");
        let shared = Arc::new(Shared {
            address: listener.local_addr().unwrap(),
            scripts: Mutex::new(scripts.into()),
            answers: Mutex::default(),
            records: Mutex::default(),
            connections: Mutex::new(0),
            changed: Notify::new(),
        });
        let router = Router::new()
            .route("/", get(connect))
            .route("/resume", get(connect))
            .route("/api/v10/{*path}", any(request))
            .with_state(shared.clone());
        let server = tokio::spawn(async move { axum::serve(listener, router).await.expect("the server runs") });
        MockDiscord { shared, server }
    }

    /// What `--test-server` takes.
    pub fn base(&self) -> String {
        format!("http://{}", self.shared.address)
    }

    pub fn gateway(&self) -> String {
        format!("ws://{}/", self.shared.address)
    }

    pub fn resume_gateway(&self) -> String {
        format!("ws://{}/resume", self.shared.address)
    }

    /// Gives the next HTTP request this answer, in place of the usual one.
    pub fn answer_next(&self, answer: Answer) {
        self.shared.answers.lock().unwrap().push_back(answer);
    }

    pub fn records(&self) -> Vec<Record> {
        self.shared.records.lock().unwrap().clone()
    }

    /// Waits until the records meet a condition. It panics after 20 seconds, and shows them.
    pub async fn wait_for(&self, what: &str, is_met: impl Fn(&[Record]) -> bool) -> Vec<Record> {
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            let changed = self.shared.changed.notified();
            tokio::pin!(changed);
            changed.as_mut().enable();
            let records = self.records();
            if is_met(&records) {
                return records;
            }
            if timeout_at(deadline, changed).await.is_err() {
                panic!("still waiting for {what}. The records are {records:#?}");
            }
        }
    }
}

/// The payload of a `READY`.
pub fn ready(resume_gateway: &str, session: &str) -> Value {
    json!({
        "v": 10,
        "user": { "id": "100", "username": "mock-bot", "discriminator": "0", "bot": true },
        "guilds": [{ "id": "200", "unavailable": true }],
        "session_id": session,
        "resume_gateway_url": resume_gateway,
        "application": { "id": "100", "flags": 0 },
    })
}

/// The payload of a `MESSAGE_CREATE` in channel 300.
pub fn message(id: u64, content: &str) -> Value {
    json!({
        "id": id.to_string(),
        "channel_id": "300",
        "guild_id": "200",
        "author": { "id": "400", "username": "person", "discriminator": "0" },
        "content": content,
        "timestamp": "2026-12-26T12:00:00.000000+00:00",
        "edited_timestamp": null,
        "tts": false,
        "mention_everyone": false,
        "mentions": [],
        "mention_roles": [],
        "attachments": [],
        "embeds": [],
        "pinned": false,
        "type": 0,
    })
}

async fn request(
    State(shared): State<Arc<Shared>>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let path = uri.path().trim_start_matches("/api/v10").to_string();
    let body = if body.is_empty() { Value::Null } else { serde_json::from_slice(&body).unwrap_or_else(|_| json!("not JSON")) };
    shared.record(Record::Request {
        method: method.to_string(),
        path: path.clone(),
        query: uri.query().map(str::to_string),
        headers: headers.iter().map(|(name, value)| (name.to_string(), String::from_utf8_lossy(value.as_bytes()).into_owned())).collect(),
        body: body.clone(),
    });

    let answer = shared.answers.lock().unwrap().pop_front();
    if let Some(answer) = answer {
        let mut response = (StatusCode::from_u16(answer.status).unwrap(), answer.body).into_response();
        for (name, value) in answer.headers {
            response.headers_mut().insert(name, value.parse().unwrap());
        }
        return response;
    }
    if headers.get("authorization").is_none_or(|value| value != format!("Bot {TOKEN}").as_str()) {
        shared.record(Record::Problem(format!("{method} {path} has a wrong token")));
        return (StatusCode::UNAUTHORIZED, Json(json!({ "message": "401: Unauthorized", "code": 0 }))).into_response();
    }
    let parts: Vec<&str> = path.split('/').skip(1).collect();
    match (method.as_str(), parts.as_slice()) {
        ("GET", ["gateway", "bot"]) => Json(json!({
            "url": format!("ws://{}/", shared.address),
            "shards": 1,
            "session_start_limit": { "total": 1000, "remaining": 999, "reset_after": 14_400_000, "max_concurrency": 1 },
        }))
        .into_response(),
        ("POST", ["channels", channel, "messages"]) => {
            let mut sent = message(900, body["content"].as_str().unwrap_or(""));
            sent["channel_id"] = json!(channel);
            Json(sent).into_response()
        }
        _ => (StatusCode::NOT_FOUND, Json(json!({ "message": "404: Not Found", "code": 0 }))).into_response(),
    }
}

async fn connect(State(shared): State<Arc<Shared>>, RawQuery(query): RawQuery, uri: Uri, upgrade: WebSocketUpgrade) -> Response {
    let Some(script) = shared.scripts.lock().unwrap().pop_front() else {
        shared.record(Record::Problem("there is no script for another connection".to_string()));
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let connection = {
        let mut connections = shared.connections.lock().unwrap();
        *connections += 1;
        *connections - 1
    };
    let query = query.unwrap_or_default();
    let is_compressed = query.split('&').any(|part| part == "compress=zlib-stream");
    shared.record(Record::Opened { connection, path: uri.path().to_string(), query });
    upgrade.on_upgrade(move |socket| async move {
        let deflater = is_compressed.then(|| Compress::new(Compression::default(), true));
        Connection { shared, connection, socket, deflater, acks: true, received: VecDeque::new() }.run(script).await;
    })
}

struct Connection {
    shared: Arc<Shared>,
    connection: usize,
    socket: WebSocket,
    deflater: Option<Compress>,
    acks: bool,
    /// The opcodes that no `Expect` has taken yet.
    received: VecDeque<u64>,
}

/// The connection is over.
struct Over;

impl Connection {
    async fn run(mut self, script: Vec<Step>) {
        for step in script {
            if self.step(step).await.is_err() {
                return;
            }
        }
        while self.receive().await.is_ok() {}
    }

    async fn step(&mut self, step: Step) -> Result<(), Over> {
        match step {
            Step::Send(payload) => self.send(payload.to_string()).await,
            Step::Raw(text) => self.send(text).await,
            Step::RawBinary(bytes) => self.socket.send(Message::Binary(bytes.into())).await.map_err(|_| Over),
            Step::Acks(acks) => {
                self.acks = acks;
                Ok(())
            }
            Step::Expect(opcode) => {
                let deadline = Instant::now() + Duration::from_secs(10);
                loop {
                    if let Some(at) = self.received.iter().position(|&it| it == opcode) {
                        self.received.remove(at);
                        return Ok(());
                    }
                    match timeout_at(deadline, self.receive()).await {
                        Ok(result) => result?,
                        Err(_) => {
                            let connection = self.connection;
                            self.shared.record(Record::Problem(format!("connection {connection} got no opcode {opcode}")));
                            return Err(Over);
                        }
                    }
                }
            }
            Step::Wait(duration) => {
                let deadline = Instant::now() + duration;
                while let Ok(result) = timeout_at(deadline, self.receive()).await {
                    result?;
                }
                Ok(())
            }
            Step::Close(code, reason) => {
                let _ = self.socket.send(Message::Close(Some(CloseFrame { code, reason: reason.into() }))).await;
                // This gives the client time to answer.
                sleep(Duration::from_millis(100)).await;
                Err(Over)
            }
            Step::Drop => Err(Over),
        }
    }

    async fn send(&mut self, text: String) -> Result<(), Over> {
        let message = match &mut self.deflater {
            None => Message::Text(text.into()),
            Some(deflater) => {
                let mut bytes = Vec::with_capacity(text.len() + 1024);
                deflater.compress_vec(text.as_bytes(), &mut bytes, FlushCompress::Sync).expect("there is room");
                Message::Binary(bytes.into())
            }
        };
        self.socket.send(message).await.map_err(|_| Over)
    }

    async fn receive(&mut self) -> Result<(), Over> {
        let connection = self.connection;
        match self.socket.recv().await {
            Some(Ok(Message::Text(text))) => {
                let Ok(payload) = serde_json::from_str::<Value>(&text) else {
                    self.shared.record(Record::Problem(format!("connection {connection} sent damaged JSON")));
                    return self.step_close(4002, "Error while decoding payload.").await;
                };
                let opcode = payload["op"].as_u64();
                self.shared.record(Record::Received { connection, payload: payload.clone() });
                if matches!(opcode, Some(2 | 6)) && payload["d"]["token"] != TOKEN {
                    self.shared.record(Record::Problem(format!("connection {connection} sent a wrong token")));
                    return self.step_close(4004, "Authentication failed.").await;
                }
                if opcode == Some(1) && self.acks {
                    self.send(json!({ "op": 11 }).to_string()).await?;
                }
                self.received.extend(opcode);
                Ok(())
            }
            Some(Ok(Message::Close(frame))) => {
                self.shared.record(Record::Closed { connection, code: frame.map(|frame| frame.code) });
                Err(Over)
            }
            Some(Ok(_)) => Ok(()),
            Some(Err(_)) | None => {
                self.shared.record(Record::Closed { connection, code: None });
                Err(Over)
            }
        }
    }

    async fn step_close(&mut self, code: u16, reason: &'static str) -> Result<(), Over> {
        Box::pin(self.step(Step::Close(code, reason))).await
    }
}
