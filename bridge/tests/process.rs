//! Runs the bridge's program, with shell scripts as bots.

use std::io::{BufRead, BufReader, Read};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

const HELLO: &str = r#"read hello; echo '{"type":"hello","protocol":1}'; "#;

fn bridge(arguments: &[&str], token: Option<&str>) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_discord-rt-bridge"));
    command.args(arguments).env_remove("DISCORD_TOKEN").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some(token) = token {
        command.env("DISCORD_TOKEN", token);
    }
    command
}

fn run(script: &str, token: Option<&str>) -> (i32, String) {
    // This port is never used, since these bots connect to nothing.
    let test_server = ["--test-server", "http://127.0.0.1:9", "/bin/sh", "-c", script];
    let arguments = if token.is_some() { &test_server[2..] } else { &test_server[..] };
    let Output { status, stdout, stderr } = bridge(arguments, token).output().unwrap();
    assert!(stdout.is_empty());
    (status.code().unwrap(), String::from_utf8(stderr).unwrap())
}

#[test]
fn the_bot_never_gets_the_token() {
    let script = format!("{HELLO} env >&2; echo \"$hello\" >&2; echo nonsense; read error; echo \"$error\" >&2");
    let (status, logs) = run(&script, Some("very-secret-token"));
    assert_eq!(status, 0, "{logs}");
    assert!(logs.contains("PATH=") && logs.contains("protocol_error"), "{logs}");
    assert!(!logs.contains("DISCORD_TOKEN") && !logs.contains("very-secret"), "{logs}");
}

#[test]
fn a_bad_token_is_not_shown() {
    let (status, logs) = run("true", Some("Bot very-secret-token"));
    assert_eq!(status, 64);
    assert!(logs.contains("DISCORD_TOKEN") && !logs.contains("very-secret"), "{logs}");
}

#[test]
fn passes_the_status_on() {
    assert_eq!(run(&format!("{HELLO} exit 7"), None).0, 7);
    let (status, logs) = run(&format!("{HELLO} kill -ILL $$"), None);
    assert_eq!(status, 132);
    assert!(logs.contains("Rattle panic"), "{logs}");
    assert_eq!(run("echo hi", None).0, 65);
}

#[test]
fn reports_a_wrong_call() {
    for (arguments, token, status) in [
        (&[][..], Some("t"), 64),
        (&["/bin/sh"], None, 64),
        (&["--test-server", "https://discord.com", "/bin/sh"], None, 64),
        (&["/there/is/no/such/bot"], Some("t"), 69),
    ] {
        assert_eq!(bridge(arguments, token).output().unwrap().status.code(), Some(status), "{arguments:?}");
    }
}

#[test]
fn sigterm_stops_the_bot_cleanly() {
    let script = format!("{HELLO} echo ready >&2; read message; echo \"$message\" >&2; exit 3");
    let mut child = bridge(&["--test-server", "http://127.0.0.1:9", "/bin/sh", "-c", &script], None).spawn().unwrap();
    let mut logs = BufReader::new(child.stderr.take().unwrap());
    let mut line = String::new();
    logs.read_line(&mut line).unwrap();
    assert_eq!(line, "ready\n");

    let asked = Instant::now();
    assert!(Command::new("kill").args(["-TERM", &child.id().to_string()]).status().unwrap().success());
    let mut rest = String::new();
    logs.read_to_string(&mut rest).unwrap();
    assert_eq!(child.wait().unwrap().code(), Some(3), "{rest}");
    assert!(rest.contains("\"shutdown\"") && asked.elapsed() < Duration::from_secs(8), "{rest}");
}
