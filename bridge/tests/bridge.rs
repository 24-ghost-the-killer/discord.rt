//! Runs the bridge against the mock server, with the test as the bot.

use discord_rt_bridge::{Config, End, MAX_LINE, serve};
use mock_discord::{Answer, MockDiscord, Record, Step, dispatch, hello, message, ready};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream};
use tokio::sync::Notify;
use tokio::task::JoinHandle;
use tokio::time::timeout;

struct Bot {
    input: BufReader<DuplexStream>,
    output: DuplexStream,
    shutdown: Arc<Notify>,
    bridge: JoinHandle<End>,
}

impl Bot {
    fn start(server: &MockDiscord) -> Bot {
        let config = Config::test_server(&server.base()).unwrap_or_else(|error| panic!("{error}"));
        let (output, from_bot) = tokio::io::duplex(1 << 16);
        let (to_bot, input) = tokio::io::duplex(1 << 16);
        let shutdown = Arc::new(Notify::new());
        let bridge = tokio::spawn(serve(from_bot, to_bot, config, shutdown.clone()));
        Bot { input: BufReader::new(input), output, shutdown, bridge }
    }

    async fn greeted(server: &MockDiscord) -> Bot {
        let mut bot = Bot::start(server);
        let hello = bot.read().await;
        assert_eq!((&hello["type"], &hello["protocol"]), (&json!("hello"), &json!(1)));
        assert_eq!(hello["max_line_bytes"], MAX_LINE);
        bot.write(json!({ "type": "hello", "protocol": 1, "library": "test" })).await;
        bot
    }

    /// Opens connection 1 with request 1.
    async fn connected(server: &MockDiscord) -> Bot {
        let mut bot = Bot::greeted(server).await;
        bot.write(json!({ "type": "ws_open", "id": 1, "conn": 1, "url": server.gateway() })).await;
        assert_eq!(bot.read().await, json!({ "type": "reply", "id": 1, "ok": true, "result": {} }));
        bot
    }

    async fn read(&mut self) -> Value {
        let mut line = String::new();
        let size = timeout(Duration::from_secs(20), self.input.read_line(&mut line)).await.expect("a line comes").unwrap();
        assert!(size > 0 && size <= MAX_LINE, "the line has {size} bytes");
        serde_json::from_str(&line).unwrap()
    }

    async fn write(&mut self, message: Value) {
        self.write_raw(&format!("{message}\n")).await;
    }

    async fn write_raw(&mut self, text: &str) {
        self.output.write_all(text.as_bytes()).await.unwrap();
    }

    async fn error_of(&mut self, request: Value) -> String {
        let id = request["id"].clone();
        self.write(request).await;
        let reply = self.read().await;
        assert_eq!((&reply["type"], &reply["id"], &reply["ok"]), (&json!("reply"), &id, &json!(false)), "{reply}");
        reply["error"]["code"].as_str().unwrap().to_string()
    }

    async fn end(self) -> End {
        drop(self.output);
        timeout(Duration::from_secs(20), self.bridge).await.expect("the bridge ends").unwrap()
    }
}

fn no_problems(records: &[Record]) {
    assert!(!records.iter().any(|it| matches!(it, Record::Problem(_))), "{records:#?}");
}

#[tokio::test]
async fn identifies_and_passes_events_on() {
    let text = "line\nbreak, \u{1f980} and \"quotes\"";
    let server = MockDiscord::start(vec![vec![
        hello(45_000),
        Step::Expect(2),
        dispatch(1, "READY", ready("ws://127.0.0.1:1/", "s")),
        dispatch(2, "MESSAGE_CREATE", message(1, text)),
        Step::Raw("{\n  \"op\": 7,\r\n  \"d\": 12345678901234567890\n}".to_string()),
    ]])
    .await;
    let mut bot = Bot::connected(&server).await;

    let event = bot.read().await;
    assert_eq!((&event["type"], &event["conn"]), (&json!("ws_message"), &json!(1)));
    assert_eq!(event["data"]["d"]["heartbeat_interval"], 45_000);
    // A token from the bot is replaced.
    bot.write(json!({ "type": "ws_identify", "id": 2, "conn": 1, "d": { "intents": 513, "token": "other" } })).await;
    assert_eq!(bot.read().await["ok"], true);
    assert_eq!(bot.read().await["data"]["t"], "READY");
    assert_eq!(bot.read().await["data"]["d"]["content"], text);
    assert_eq!(bot.read().await["data"]["d"], json!(12_345_678_901_234_567_890_u64));

    let records = server.records();
    no_problems(&records);
    let Record::Opened { query, path, .. } = &records[0] else { panic!("{records:?}") };
    assert_eq!((path.as_str(), query.as_str()), ("/", "v=10&encoding=json&compress=zlib-stream"));
    let identify = json!({ "op": 2, "d": { "intents": 513, "token": "mock-token" } });
    assert_eq!(records[1], Record::Received { connection: 0, payload: identify });
    assert_eq!(bot.end().await, End::BotEnded);
}

#[tokio::test]
async fn reports_how_a_connection_ended() {
    let server = MockDiscord::start(vec![
        vec![Step::Close(4009, "Session timed out.")],
        vec![Step::Drop],
        vec![Step::RawBinary(b"damaged\x00\x00\xff\xff".to_vec())],
        vec![],
    ])
    .await;
    let mut bot = Bot::connected(&server).await;
    let closed = json!({ "type": "ws_closed", "conn": 1, "code": 4009, "reason": "Session timed out." });
    assert_eq!(bot.read().await, closed);
    for conn in [2, 3] {
        bot.write(json!({ "type": "ws_open", "id": conn, "conn": conn, "url": server.gateway() })).await;
        assert_eq!(bot.read().await["ok"], true);
        let event = bot.read().await;
        assert_eq!((&event["type"], &event["conn"], &event["code"]), (&json!("ws_closed"), &json!(conn), &Value::Null));
    }

    bot.write(json!({ "type": "ws_open", "id": 4, "conn": 4, "url": server.resume_gateway() })).await;
    assert_eq!(bot.read().await["ok"], true);
    bot.write(json!({ "type": "ws_resume", "id": 5, "conn": 4, "d": { "session_id": "s", "seq": 7 } })).await;
    assert_eq!(bot.read().await["ok"], true);
    bot.write(json!({ "type": "ws_close", "id": 6, "conn": 4, "code": 4000 })).await;
    assert_eq!(bot.read().await, json!({ "type": "reply", "id": 6, "ok": true, "result": {} }));
    assert_eq!(bot.read().await["type"], "ws_closed");
    let records = server.wait_for("the close", |it| matches!(it.last(), Some(Record::Closed { .. }))).await;
    assert!(records.contains(&Record::Closed { connection: 3, code: Some(4000) }), "{records:#?}");
    let resume = json!({ "op": 6, "d": { "session_id": "s", "seq": 7, "token": "mock-token" } });
    assert!(records.contains(&Record::Received { connection: 3, payload: resume }), "{records:#?}");
    let late = json!({ "type": "ws_send", "id": 7, "conn": 4, "payload": { "op": 1, "d": null } });
    assert_eq!(bot.error_of(late).await, "unknown_connection");
}

#[tokio::test]
async fn a_damaged_or_huge_payload_does_not_end_the_connection() {
    let huge = |size: usize| format!("{{\"op\":0,\"d\":\"{}\"}}", "x".repeat(size));
    let server = MockDiscord::start(vec![vec![
        Step::Raw("{\"op\":".to_string()),
        Step::Raw(huge(MAX_LINE)),
        Step::Raw(huge(MAX_LINE - 1000)),
        hello(1),
    ]])
    .await;
    let mut bot = Bot::connected(&server).await;
    assert_eq!(bot.read().await, json!({ "type": "ws_dropped", "conn": 1, "reason": "invalid_json", "bytes": 6 }));
    let event = bot.read().await;
    assert_eq!((&event["type"], &event["reason"]), (&json!("ws_dropped"), &json!("too_large")));
    assert_eq!(bot.read().await["data"]["d"].as_str().unwrap().len(), MAX_LINE - 1000);
    assert_eq!(bot.read().await["data"]["op"], 10);
}

#[tokio::test]
async fn refuses_bad_requests() {
    let server = MockDiscord::start(vec![vec![]]).await;
    let mut bot = Bot::connected(&server).await;
    let send = |id: u64, payload: Value| json!({ "type": "ws_send", "id": id, "conn": 1, "payload": payload });
    for (code, request) in [
        ("unknown_type", json!({ "type": "ws_dance", "id": 10 })),
        ("connection_in_use", json!({ "type": "ws_open", "id": 11, "conn": 1, "url": server.gateway() })),
        ("bad_request", json!({ "type": "ws_open", "id": 12, "url": server.gateway() })),
        ("forbidden_url", json!({ "type": "ws_open", "id": 13, "conn": 2, "url": "wss://evil.example" })),
        ("unknown_connection", json!({ "type": "ws_close", "id": 14, "conn": 9, "code": 1000 })),
        ("bad_request", json!({ "type": "ws_close", "id": 15, "conn": 1, "code": 1006 })),
        ("bad_request", send(16, json!({ "op": 2, "d": {} }))),
        ("bad_request", send(17, json!({ "op": 6, "d": {} }))),
        ("bad_request", send(18, json!({ "d": {} }))),
        ("too_large", send(19, json!({ "op": 3, "d": "x".repeat(4096) }))),
        ("bad_request", json!({ "type": "http", "id": 20, "method": "TRACE", "path": "/x" })),
        ("forbidden_url", json!({ "type": "http", "id": 21, "method": "GET", "path": "/../../x" })),
        ("bad_request", json!({ "type": "http", "id": 22, "method": 5 })),
    ] {
        assert_eq!(bot.error_of(request.clone()).await, code, "{request}");
    }
    for line in ["", "nonsense", "[]", "{\"type\":\"http\"}", "{\"type\":\"http\",\"id\":-1}", "{\"type\":\"http\",\"id\":9007199254740992}"] {
        bot.write_raw(&format!("{line}\n")).await;
        assert_eq!(bot.read().await["type"], "protocol_error", "{line}");
    }
    let long = format!("{}\n", "x".repeat(MAX_LINE));
    bot.write_raw(&long).await;
    assert_eq!(bot.read().await, json!({ "type": "protocol_error", "message": "a line is too long" }));
    // Nothing of this reached the server, and the bridge still works.
    assert_eq!(server.records().len(), 1);
    bot.write(send(30, json!({ "op": 1, "d": null }))).await;
    let (first, second) = (bot.read().await, bot.read().await);
    assert!([&first, &second].iter().any(|it| it["id"] == 30 && it["ok"] == true));
    assert!([&first, &second].iter().any(|it| it["data"]["op"] == 11));
}

#[tokio::test]
async fn sends_http_requests() {
    let server = MockDiscord::start(vec![]).await;
    let mut bot = Bot::greeted(&server).await;
    bot.write(json!({ "type": "http", "id": 1, "method": "GET", "path": "/gateway/bot" })).await;
    let reply = bot.read().await;
    assert_eq!((&reply["result"]["status"], &reply["result"]["body"]["url"]), (&json!(200), &json!(server.gateway())));

    server.answer_next(Answer {
        status: 429,
        headers: vec![("retry-after", "2".into()), ("x-ratelimit-scope", "user".into()), ("set-cookie", "a=b".into())],
        body: "{\"retry_after\": 1.5}".to_string(),
    });
    bot.write(json!({
        "type": "http", "id": 2, "method": "POST", "path": "/channels/300/messages",
        "query": [["a", "b&c"]], "body": { "content": "hi" }, "reason": "a\nb",
    }))
    .await;
    let result = json!({
        "status": 429, "headers": { "retry-after": "2", "x-ratelimit-scope": "user" }, "body": { "retry_after": 1.5 },
    });
    assert_eq!(bot.read().await, json!({ "type": "reply", "id": 2, "ok": true, "result": result }));

    // A redirect could lead the token elsewhere, so it is not followed.
    server.answer_next(Answer { status: 302, headers: vec![("location", "/api/v10/other".into())], body: "<html>".into() });
    bot.write(json!({ "type": "http", "id": 3, "method": "GET", "path": "/x" })).await;
    let result = json!({ "status": 302, "headers": {}, "body": null });
    assert_eq!(bot.read().await, json!({ "type": "reply", "id": 3, "ok": true, "result": result }));

    let records = server.records();
    no_problems(&records);
    assert_eq!(records.len(), 3);
    let Record::Request { query, headers, body, .. } = &records[1] else { panic!("{records:?}") };
    assert_eq!((query.as_deref(), body), (Some("a=b%26c"), &json!({ "content": "hi" })));
    let header = |name: &str| headers.iter().find(|it| it.0 == name).map(|it| it.1.as_str());
    assert_eq!(header("authorization"), Some("Bot mock-token"));
    assert_eq!(header("x-audit-log-reason"), Some("a%0Ab"));
    let agent = concat!("DiscordBot (https://github.com/24-ghost-the-killer/discord.rt, ", env!("CARGO_PKG_VERSION"), ")");
    assert_eq!(header("user-agent"), Some(agent));
}

#[tokio::test]
async fn a_failed_request_gets_a_reply() {
    let server = MockDiscord::start(vec![]).await;
    let mut bot = Bot::greeted(&server).await;
    // There is no script, so the server refuses.
    let open = json!({ "type": "ws_open", "id": 1, "conn": 1, "url": server.gateway() });
    assert_eq!(bot.error_of(open).await, "connect_failed");
    drop(server);
    tokio::time::sleep(Duration::from_millis(100)).await;
    bot.write(json!({ "type": "http", "id": 2, "method": "GET", "path": "/webhooks/1/secret" })).await;
    let reply = bot.read().await;
    assert_eq!(reply["error"]["code"], "http_failed");
    assert!(!reply.to_string().contains("secret"), "{reply}");
}

#[tokio::test]
async fn wants_a_hello_first() {
    let server = MockDiscord::start(vec![]).await;
    for (line, part) in [
        ("{\"type\":\"hello\",\"protocol\":2}\n", "version 2"),
        ("starting up\n", "stderr"),
        ("{\"type\":\"http\",\"id\":1}\n", "stderr"),
    ] {
        let mut bot = Bot::start(&server);
        bot.write_raw(line).await;
        let End::BadHello(message) = bot.end().await else { panic!("{line} was accepted") };
        assert!(message.contains(part), "{message}");
    }
    assert!(matches!(Bot::start(&server).end().await, End::BadHello(_)));
}

#[tokio::test]
async fn asks_the_bot_to_stop() {
    let server = MockDiscord::start(vec![vec![]]).await;
    let mut bot = Bot::connected(&server).await;
    bot.shutdown.notify_one();
    assert_eq!(bot.read().await, json!({ "type": "shutdown", "deadline_ms": 10_000 }));
    // It still serves requests.
    bot.write(json!({ "type": "ws_close", "id": 2, "conn": 1, "code": 1000 })).await;
    assert_eq!(bot.read().await["ok"], true);
    assert_eq!(bot.read().await["type"], "ws_closed");
    assert_eq!(bot.end().await, End::BotEnded);

    let server = MockDiscord::start(vec![]).await;
    let mut bot = Bot::greeted(&server).await;
    bot.shutdown.notify_one();
    assert_eq!(bot.read().await["type"], "shutdown");
    bot.shutdown.notify_one();
    assert_eq!(timeout(Duration::from_secs(5), bot.bridge).await.unwrap().unwrap(), End::DeadlinePassed);
}
