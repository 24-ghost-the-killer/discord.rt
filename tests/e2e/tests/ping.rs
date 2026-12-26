//! Runs `examples/ping` with the bridge, against the mock server.
//!
//! It needs `cargo build --workspace` first. `PING_BOT` names another executable, such as the one that Rattle built.

use mock_discord::{Answer, MockDiscord, Record, Step, dispatch, hello, message, ready};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncReadExt;
use tokio::process::{Child, Command};
use tokio::time::timeout;

fn built(name: &str) -> PathBuf {
    let test = std::env::current_exe().unwrap();
    let path = test.parent().unwrap().parent().unwrap().join(name);
    assert!(path.exists(), "{} is missing. Run `cargo build --workspace` first", path.display());
    path
}

fn start(server: &MockDiscord) -> Child {
    let bot = std::env::var_os("PING_BOT").map_or_else(|| built("ping"), PathBuf::from);
    Command::new(built("discord-rt-bridge"))
        .args(["--test-server", &server.base()])
        .arg(bot)
        .env_remove("DISCORD_TOKEN")
        .stdin(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap()
}

/// Asks the bridge to stop, and gives its status and logs.
async fn stop(bridge: Child) -> (Option<i32>, String) {
    let id = bridge.id().unwrap().to_string();
    assert!(Command::new("kill").args(["-TERM", &id]).status().await.unwrap().success());
    end(bridge).await
}

async fn end(mut bridge: Child) -> (Option<i32>, String) {
    let mut logs = String::new();
    let mut stderr = bridge.stderr.take().unwrap();
    timeout(Duration::from_secs(20), stderr.read_to_string(&mut logs)).await.expect("the bridge ends").unwrap();
    (bridge.wait().await.unwrap().code(), logs)
}

fn payloads(records: &[Record], on: usize, op: u64) -> Vec<Value> {
    let of = |record: &Record| match record {
        Record::Received { connection, payload } if *connection == on && payload["op"] == op => Some(payload["d"].clone()),
        _ => None,
    };
    records.iter().filter_map(of).collect()
}

fn answers(records: &[Record]) -> Vec<Value> {
    let of = |record: &Record| match record {
        Record::Request { method, body, .. } if method == "POST" => Some(body.clone()),
        _ => None,
    };
    records.iter().filter_map(of).collect()
}

fn no_problems(records: &[Record]) {
    assert!(!records.iter().any(|it| matches!(it, Record::Problem(_))), "{records:#?}");
}

/// The mock server has no script yet when its address is needed, so a port is picked first.
async fn server(script: impl Fn(&str) -> Vec<Vec<Step>>) -> MockDiscord {
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    MockDiscord::start_on(port, script(&format!("ws://127.0.0.1:{port}/resume"))).await
}

#[tokio::test]
async fn answers_ping() {
    let server = server(|resume| {
        let mut from_bot = message(3, "!ping");
        from_bot["author"]["bot"] = json!(true);
        vec![vec![
            hello(45_000),
            Step::Expect(2),
            dispatch(1, "READY", ready(resume, "s1")),
            Step::Raw("{\"op\": 0, damaged".to_string()),
            dispatch(2, "SOMETHING_NEW", json!({ "a": [1, { "b": null }] })),
            dispatch(3, "MESSAGE_CREATE", json!({ "content": "!ping" })),
            dispatch(4, "MESSAGE_CREATE", message(2, "just talking")),
            dispatch(5, "MESSAGE_CREATE", from_bot),
            dispatch(6, "MESSAGE_CREATE", message(4, "!ping")),
            dispatch(7, "MESSAGE_CREATE", message(5, "!hello")),
        ]]
    })
    .await;
    let bridge = start(&server);
    let records = server.wait_for("two answers", |it| answers(it).len() == 2).await;
    let answer = |id: &str, content: &str| {
        json!({
            "content": content,
            "message_reference": { "message_id": id, "fail_if_not_exists": false },
            "allowed_mentions": { "parse": [], "replied_user": false },
        })
    };
    assert_eq!(answers(&records), [answer("4", "Pong!"), answer("5", "Hello, person!")]);
    let identify = &payloads(&records, 0, 2)[0];
    assert_eq!(identify["intents"], (1 << 9) + (1 << 12) + (1 << 15));

    let (status, logs) = stop(bridge).await;
    assert_eq!(status, Some(0), "{logs}");
    let records = server.records();
    no_problems(&records);
    assert_eq!(records.last(), Some(&Record::Closed { connection: 0, code: Some(1000) }), "{records:#?}");
}

#[tokio::test]
async fn keeps_heartbeats_going_and_resumes() {
    let server = server(|resume| {
        vec![
            vec![
                hello(300),
                Step::Expect(2),
                dispatch(1, "READY", ready(resume, "s1")),
                Step::Expect(1),
                dispatch(41, "SOMETHING", json!({})),
                Step::Expect(1),
                Step::Expect(1),
                Step::Drop,
            ],
            // This one asks for a heartbeat at once, and then for a new connection.
            vec![hello(45_000), Step::Expect(6), dispatch(42, "RESUMED", json!({})), Step::Send(json!({ "op": 1 })), Step::Expect(1), Step::Send(json!({ "op": 7, "d": null }))],
            // This one stops answering heartbeats.
            vec![Step::Acks(false), hello(200), Step::Expect(6), dispatch(43, "RESUMED", json!({}))],
            vec![hello(45_000), Step::Expect(6), dispatch(44, "RESUMED", json!({})), dispatch(45, "MESSAGE_CREATE", message(9, "!ping"))],
        ]
    })
    .await;
    let bridge = start(&server);
    let records = server.wait_for("an answer", |it| answers(it).len() == 1).await;
    no_problems(&records);
    assert!(payloads(&records, 0, 1).contains(&json!(41)));
    for (connection, sequence) in [(1, 41), (2, 42), (3, 43)] {
        let resume = json!({ "session_id": "s1", "seq": sequence, "token": "mock-token" });
        assert_eq!(payloads(&records, connection, 6), [resume]);
        assert!(payloads(&records, connection, 2).is_empty());
    }
    for connection in [1, 2] {
        assert!(records.contains(&Record::Closed { connection, code: Some(4000) }), "{records:#?}");
    }
    assert_eq!(payloads(&records, 1, 1), [json!(42)]);
    assert_eq!(payloads(&records, 2, 1).len(), 1);
    let paths: Vec<&str> = records.iter().filter_map(|it| if let Record::Opened { path, .. } = it { Some(path.as_str()) } else { None }).collect();
    assert_eq!(paths, ["/", "/resume", "/resume", "/resume"]);
    assert_eq!(stop(bridge).await.0, Some(0));
}

#[tokio::test]
async fn starts_over_when_the_session_is_gone() {
    let server = server(|resume| {
        vec![
            vec![hello(45_000), Step::Expect(2), dispatch(1, "READY", ready(resume, "s1")), Step::Close(4000, "")],
            vec![hello(45_000), Step::Expect(6), Step::Send(json!({ "op": 9, "d": false }))],
            vec![hello(45_000), Step::Expect(2), dispatch(1, "READY", ready(resume, "s2")), Step::Close(4009, "")],
            vec![hello(45_000), Step::Expect(2), dispatch(1, "READY", ready(resume, "s3")), dispatch(2, "MESSAGE_CREATE", message(9, "!ping"))],
        ]
    })
    .await;
    let bridge = start(&server);
    let records = server.wait_for("an answer", |it| answers(it).len() == 1).await;
    no_problems(&records);
    assert_eq!(payloads(&records, 1, 6)[0]["session_id"], "s1");
    assert!(payloads(&records, 2, 6).is_empty() && payloads(&records, 3, 6).is_empty());
    assert_eq!(stop(bridge).await.0, Some(0));
}

#[tokio::test]
async fn stops_when_discord_turns_it_away() {
    let server = server(|_| vec![vec![hello(45_000), Step::Expect(2), Step::Close(4014, "Disallowed intent(s).")]]).await;
    let (status, logs) = end(start(&server)).await;
    assert_eq!(status, Some(1), "{logs}");
    assert!(logs.contains("privileged intents"), "{logs}");

    let server = MockDiscord::start(vec![]).await;
    server.answer_next(Answer { status: 401, headers: vec![], body: "{\"message\": \"401: Unauthorized\"}".to_string() });
    let (status, logs) = end(start(&server)).await;
    assert_eq!(status, Some(1), "{logs}");
    assert!(logs.contains("DISCORD_TOKEN"), "{logs}");
    assert_eq!(server.records().len(), 1);
}

#[tokio::test]
async fn keeps_running_when_an_answer_fails() {
    let server = server(|resume| {
        vec![vec![
            hello(45_000),
            Step::Expect(2),
            dispatch(1, "READY", ready(resume, "s1")),
            Step::Wait(Duration::from_millis(500)),
            dispatch(2, "MESSAGE_CREATE", message(1, "!ping")),
            Step::Wait(Duration::from_millis(300)),
            dispatch(3, "MESSAGE_CREATE", message(2, "!ping")),
            Step::Wait(Duration::from_millis(1500)),
            dispatch(4, "MESSAGE_CREATE", message(3, "!ping")),
        ]]
    })
    .await;
    let bridge = start(&server);
    server.wait_for("the identify", |it| !payloads(it, 0, 2).is_empty()).await;
    server.answer_next(Answer { status: 429, headers: vec![], body: "{\"retry_after\": 1.0}".to_string() });
    let records = server.wait_for("two requests", |it| answers(it).len() == 2).await;
    // The second message came during the wait, so no request went out for it.
    let ids: Vec<Value> = answers(&records).iter().map(|it| it["message_reference"]["message_id"].clone()).collect();
    assert_eq!(ids, ["1", "3"]);
    let (status, logs) = stop(bridge).await;
    assert_eq!(status, Some(0), "{logs}");
    assert_eq!(logs.matches("too many requests").count(), 2, "{logs}");
}
