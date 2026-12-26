//! The main loop. It owns the connection's state, its timers and all that is written to the bridge.

use crate::bridge::{PROTOCOL, Request, Signal, write_line};
use crate::client::Error;
use crate::model::Message;
use gateway::{Event, Phase, step};
use json::Value;
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

/// Discord allows one Identify in 5 seconds.
const IDENTIFY_EVERY: Duration = Duration::from_secs(5);
/// How long Hello may take.
const GREETING: Duration = Duration::from_secs(30);
/// How many times opening a connection may fail before the bot gives its old session up.
const MAX_RESUMES: u32 = 3;

/// What a reply of the bridge is for.
enum Pending {
    GatewayUrl,
    Open(u64),
    Answer(Sender<Result<Value, Error>>),
    Nothing,
}

struct Session {
    id: String,
    url: String,
}

pub(crate) struct Core {
    intents: u64,
    messages: Sender<Message>,

    phase: Phase,
    /// The newest connection. Events of any other are old, and are ignored.
    conn: u64,
    last_id: u64,
    pending: HashMap<u64, Pending>,

    gateway_url: Option<String>,
    session: Option<Session>,
    sequence: Option<u64>,

    heartbeat: Duration,
    next_heartbeat: Option<Instant>,
    is_acknowledged: bool,
    greet_by: Option<Instant>,
    dial_at: Option<Instant>,
    last_identify: Option<Instant>,
    /// How many connections in a row didn't get to `Online`.
    failures: u32,
    /// No HTTP request goes out before this, since Discord answered one with 429.
    blocked_until: Option<Instant>,

    has_ended: bool,
    error: Option<String>,
}

impl Core {
    pub(crate) fn new(intents: u64, messages: Sender<Message>) -> Core {
        Core {
            intents,
            messages,
            phase: Phase::Offline,
            conn: 0,
            last_id: 0,
            pending: HashMap::new(),
            gateway_url: None,
            session: None,
            sequence: None,
            heartbeat: Duration::from_secs(40),
            next_heartbeat: None,
            is_acknowledged: true,
            greet_by: None,
            dial_at: None,
            last_identify: None,
            failures: 0,
            blocked_until: None,
            has_ended: false,
            error: None,
        }
    }

    /// Why the bot stopped, if that wasn't asked for.
    pub(crate) fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub(crate) fn run(&mut self, inbox: &Receiver<Signal>) {
        if !self.greet(inbox) {
            return;
        }
        self.dial_at = Some(Instant::now());
        while !self.has_ended {
            self.keep_time(Instant::now());
            match inbox.recv_timeout(self.time_to_wait(Instant::now())) {
                Ok(Signal::Line(line)) => self.read(line.as_str()),
                Ok(Signal::Request(request)) => self.send_request(request),
                Ok(Signal::InputEnded) => return,
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    // ---- The bridge

    fn greet(&mut self, inbox: &Receiver<Signal>) -> bool {
        let Ok(Signal::Line(line)) = inbox.recv() else {
            self.error = Some("start the bot with discord-rt-bridge".to_string());
            return false;
        };
        let version = match json::parse(line.as_str()) {
            Ok(hello) => hello.get("protocol").as_u64(),
            Err(_) => None,
        };
        self.write(Value::object(vec![
            ("type", Value::from_text("hello")),
            ("protocol", Value::from_u64(PROTOCOL)),
            ("library", Value::from_text("discord.rt 0.1.0")),
        ]));
        if version != Some(PROTOCOL) {
            self.error = Some("this bot and the bridge have different versions".to_string());
            return false;
        }
        true
    }

    fn write(&mut self, message: Value) {
        if write_line(&message).is_err() {
            self.has_ended = true;
        }
    }

    /// Sends a request to the bridge, with its `type`, its fields and a new id.
    fn ask(&mut self, kind: &str, mut fields: Vec<(&str, Value)>, purpose: Pending) {
        self.last_id += 1;
        fields.push(("type", Value::from_text(kind)));
        fields.push(("id", Value::from_u64(self.last_id)));
        self.pending.insert(self.last_id, purpose);
        self.write(Value::object(fields));
    }

    fn read(&mut self, line: &str) {
        let message = match json::parse(line) {
            Ok(message) => message,
            Err(error) => {
                eprintln!("discord.rt: a message can't be read, at byte {}: {}", error.at, error.message);
                return;
            }
        };
        let is_current = message.get("conn").as_u64() == Some(self.conn);
        match message.get("type").as_text().unwrap_or("") {
            "reply" => self.take_reply(&message),
            "ws_message" if is_current => self.take_payload(message.get("data")),
            "ws_closed" if is_current => self.take_close(message.get("code").as_u64()),
            "ws_dropped" => eprintln!("discord.rt: an event was lost, since the bridge couldn't pass it on"),
            "shutdown" => self.stop(),
            "protocol_error" => {
                eprintln!("discord.rt: the bridge says: {}", message.get("message").as_text().unwrap_or("?"));
            }
            _ => {}
        }
    }

    fn take_reply(&mut self, reply: &Value) {
        let Some(id) = reply.get("id").as_u64() else { return };
        let Some(purpose) = self.pending.remove(&id) else { return };
        let result = if reply.get("ok").as_bool() == Some(true) {
            Ok(reply.get("result"))
        } else {
            Err(reply.get("error").get("message").as_text().unwrap_or("the bridge gave no reason").to_string())
        };
        match purpose {
            Pending::Nothing => {}
            Pending::Open(conn) => {
                if conn != self.conn {
                    return;
                }
                match result {
                    Ok(_) => {
                        if self.advance(Event::Opened) {
                            self.greet_by = Some(Instant::now() + GREETING);
                        }
                    }
                    Err(error) => {
                        eprintln!("discord.rt: can't connect: {error}");
                        self.lose();
                    }
                }
            }
            Pending::GatewayUrl => match self.take_response(result) {
                Ok(body) => self.take_gateway(&body),
                Err(error) => {
                    eprintln!("discord.rt: can't get the gateway's address: {error}");
                    self.dial_later();
                }
            },
            Pending::Answer(answer) => {
                // If the handler is gone, nobody needs the answer.
                let _ = answer.send(self.take_response(result));
            }
        }
    }

    // ---- HTTP

    fn send_request(&mut self, request: Request) {
        if let Phase::Stopped = self.phase {
            let _ = request.answer.send(Err(Error::Stopping));
            return;
        }
        let now = Instant::now();
        if let Some(until) = self.blocked_until {
            if until > now {
                let _ = request.answer.send(Err(Error::RateLimited(until.duration_since(now))));
                return;
            }
        }
        let fields = vec![
            ("method", Value::from_text(request.method)),
            ("path", Value::Text(request.path)),
            ("body", request.body),
        ];
        self.ask("http", fields, Pending::Answer(request.answer));
    }

    fn take_response(&mut self, result: Result<&Value, String>) -> Result<Value, Error> {
        let response = match result {
            Ok(response) => response,
            Err(message) => return Err(Error::Failed(message)),
        };
        let (status, body) = (response.get("status").as_u64().unwrap_or(0), response.get("body"));
        if status >= 200 && status < 300 {
            return Ok(body.clone());
        }
        if status == 429 {
            // A wait that makes no sense counts as a second, or as a day.
            let seconds = body.get("retry_after").as_f64().unwrap_or(1.0);
            let millis = if seconds >= 0.0 && seconds < 86400.0 { (seconds * 1000.0) as u64 + 1 } else { 86400000 };
            let wait = Duration::from_millis(millis);
            self.blocked_until = Some(Instant::now() + wait);
            return Err(Error::RateLimited(wait));
        }
        if status == 401 {
            self.fail("Discord doesn't accept the token. Check DISCORD_TOKEN");
        }
        let message = body.get("message").as_text().unwrap_or("Discord gave no reason").to_string();
        Err(Error::Discord { status, message })
    }

    fn take_gateway(&mut self, body: &Value) {
        let Some(url) = body.get("url").as_text() else {
            eprintln!("discord.rt: Discord gave no gateway address");
            return self.dial_later();
        };
        self.gateway_url = Some(url.to_string());
        let limit = body.get("session_start_limit");
        let mut wait = Duration::from_secs(0);
        if limit.get("remaining").as_u64() == Some(0) {
            wait = Duration::from_millis(limit.get("reset_after").as_u64().unwrap_or(0).min(86400000));
            eprintln!("discord.rt: the bot started too often, and may start again in {} s", wait.as_secs());
        }
        self.dial_at = Some(Instant::now() + wait);
    }

    // ---- The gateway

    /// Moves on to the next phase, or gives `false` if the event can't happen in this one.
    fn advance(&mut self, event: Event) -> bool {
        match step(self.phase, event) {
            Some(next) => {
                self.phase = next;
                true
            }
            None => false,
        }
    }

    fn take_payload(&mut self, payload: &Value) {
        let data = payload.get("d");
        match payload.get("op").as_u64() {
            Some(0) => {
                if let Some(sequence) = payload.get("s").as_u64() {
                    self.sequence = Some(sequence);
                }
                self.take_event(payload.get("t").as_text().unwrap_or(""), data);
            }
            Some(1) => self.send_heartbeat(),
            Some(7) => self.abandon("Discord asked for a new connection"),
            Some(9) => {
                if data.as_bool() != Some(true) {
                    self.forget_session();
                }
                self.abandon("Discord ended the session");
            }
            Some(10) => self.take_hello(data),
            Some(11) => self.is_acknowledged = true,
            _ => {}
        }
    }

    fn take_event(&mut self, name: &str, data: &Value) {
        match name {
            "READY" => {
                let (id, url) = (data.get("session_id").as_text(), data.get("resume_gateway_url").as_text());
                if let (Some(id), Some(url)) = (id, url) {
                    self.session = Some(Session { id: id.to_string(), url: url.to_string() });
                }
                if self.advance(Event::Accepted) {
                    self.failures = 0;
                    eprintln!("discord.rt: online as {}", data.get("user").get("username").as_text().unwrap_or("?"));
                }
            }
            "RESUMED" => {
                if self.advance(Event::Accepted) {
                    self.failures = 0;
                    eprintln!("discord.rt: online again");
                }
            }
            "MESSAGE_CREATE" => match Message::from_json(data) {
                Some(message) => {
                    let _ = self.messages.send(message);
                }
                None => eprintln!("discord.rt: a message lacks a field, and is ignored"),
            },
            _ => {}
        }
    }

    fn take_hello(&mut self, data: &Value) {
        let session = match (&self.session, self.sequence) {
            (Some(session), Some(sequence)) => Some((session.id.clone(), sequence)),
            _ => None,
        };
        let event = if session.is_some() { Event::HelloAgain } else { Event::HelloFresh };
        if !self.advance(event) {
            return;
        }
        let now = Instant::now();
        self.greet_by = None;
        // Neither a busy loop nor a wait without end can come from a wrong number.
        self.heartbeat = Duration::from_millis(data.get("heartbeat_interval").as_u64().unwrap_or(40000).clamp(100, 600000));
        self.is_acknowledged = true;
        // Discord wants the first one after a random part of the interval.
        self.next_heartbeat = Some(now + self.heartbeat * random_percent() / 100);

        let (kind, data) = match session {
            Some((id, sequence)) => (
                "ws_resume",
                Value::object(vec![("session_id", Value::Text(id)), ("seq", Value::from_u64(sequence))]),
            ),
            None => {
                self.last_identify = Some(now);
                let properties = Value::object(vec![
                    ("os", Value::from_text("linux")),
                    ("browser", Value::from_text("discord.rt")),
                    ("device", Value::from_text("discord.rt")),
                ]);
                (
                    "ws_identify",
                    Value::object(vec![("intents", Value::from_u64(self.intents)), ("properties", properties)]),
                )
            }
        };
        self.ask(kind, vec![("conn", Value::from_u64(self.conn)), ("d", data)], Pending::Nothing);
    }

    fn send_heartbeat(&mut self) {
        let sequence = match self.sequence {
            Some(sequence) => Value::from_u64(sequence),
            None => Value::Null,
        };
        let payload = Value::object(vec![("op", Value::from_u64(1)), ("d", sequence)]);
        self.ask("ws_send", vec![("conn", Value::from_u64(self.conn)), ("payload", payload)], Pending::Nothing);
    }

    fn close(&mut self, code: u64) {
        self.next_heartbeat = None;
        self.greet_by = None;
        self.ask(
            "ws_close",
            vec![("conn", Value::from_u64(self.conn)), ("code", Value::from_u64(code))],
            Pending::Nothing,
        );
    }

    /// Leaves this connection for a new one. The code keeps the session alive.
    fn abandon(&mut self, reason: &str) {
        if self.advance(Event::Abandon) {
            eprintln!("discord.rt: {reason}");
            self.close(4000);
        }
    }

    fn forget_session(&mut self) {
        self.session = None;
        self.sequence = None;
    }

    fn take_close(&mut self, code: Option<u64>) {
        if let Phase::Stopped = self.phase {
            self.has_ended = true;
            return;
        }
        match code {
            Some(4004) => return self.fail("Discord doesn't accept the token. Check DISCORD_TOKEN"),
            Some(4010) => return self.fail("Discord says that the shard is invalid"),
            Some(4011) => return self.fail("the bot is in so many servers that it needs sharding"),
            Some(4012) => return self.fail("Discord no longer has this version of its API"),
            Some(4013) => return self.fail("an intent is invalid"),
            Some(4014) => return self.fail("turn the bot's privileged intents on in Discord's developer portal"),
            // The session is over, or its sequence number was wrong.
            Some(4003 | 4007 | 4009) => self.forget_session(),
            _ => {}
        }
        self.lose();
    }

    /// The connection is gone, or was never there.
    fn lose(&mut self) {
        if let Phase::Stopped = self.phase {
            self.has_ended = true;
            return;
        }
        if self.advance(Event::Lost) {
            self.next_heartbeat = None;
            self.greet_by = None;
            self.dial_later();
            if self.failures > MAX_RESUMES {
                self.forget_session();
            }
        }
    }

    /// Waits 1 second, then 2, 4 and so on, up to about a minute.
    fn dial_later(&mut self) {
        let seconds = 1u64 << self.failures.min(6);
        self.failures = self.failures.saturating_add(1);
        let extra = Duration::from_millis(random_percent() as u64 * 5);
        self.dial_at = Some(Instant::now() + Duration::from_secs(seconds) + extra);
    }

    fn dial(&mut self, now: Instant) {
        self.dial_at = None;
        let url = match (&self.session, &self.gateway_url) {
            (Some(session), _) => session.url.clone(),
            (None, Some(url)) => {
                if let Some(last) = self.last_identify {
                    if last + IDENTIFY_EVERY > now {
                        self.dial_at = Some(last + IDENTIFY_EVERY);
                        return;
                    }
                }
                url.clone()
            }
            (None, None) => {
                let fields = vec![("method", Value::from_text("GET")), ("path", Value::from_text("/gateway/bot"))];
                return self.ask("http", fields, Pending::GatewayUrl);
            }
        };
        if self.advance(Event::Dial) {
            self.conn += 1;
            let fields = vec![("conn", Value::from_u64(self.conn)), ("url", Value::Text(url))];
            self.ask("ws_open", fields, Pending::Open(self.conn));
        }
    }

    // ---- Stopping

    fn stop(&mut self) {
        let has_socket = !matches!(self.phase, Phase::Offline | Phase::Connecting | Phase::Stopped);
        if !self.advance(Event::Fatal) {
            return;
        }
        self.dial_at = None;
        if has_socket {
            // The bot shows as offline at once. The loop ends when the socket is closed.
            self.close(1000);
        } else {
            self.has_ended = true;
        }
    }

    fn fail(&mut self, error: &str) {
        self.error = Some(error.to_string());
        self.has_ended = true;
        self.advance(Event::Fatal);
    }

    // ---- Time

    fn keep_time(&mut self, now: Instant) {
        if is_due(self.dial_at, now) {
            self.dial(now);
        }
        if is_due(self.greet_by, now) {
            self.abandon("Discord didn't say hello");
        }
        if is_due(self.next_heartbeat, now) {
            if self.is_acknowledged {
                self.is_acknowledged = false;
                self.next_heartbeat = Some(now + self.heartbeat);
                self.send_heartbeat();
            } else {
                self.abandon("Discord stopped answering");
            }
        }
    }

    fn time_to_wait(&self, now: Instant) -> Duration {
        let mut wait = Duration::from_secs(60);
        for timer in [self.dial_at, self.greet_by, self.next_heartbeat] {
            if let Some(at) = timer {
                wait = wait.min(at.saturating_duration_since(now));
            }
        }
        wait
    }
}

fn is_due(timer: Option<Instant>, now: Instant) -> bool {
    match timer {
        Some(at) => at <= now,
        None => false,
    }
}

/// From 0 to 99. The clock is random enough to spread bots out, and nothing secret depends on it.
fn random_percent() -> u32 {
    match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(time) => time.subsec_nanos() / 1000 % 100,
        Err(_) => 50,
    }
}
