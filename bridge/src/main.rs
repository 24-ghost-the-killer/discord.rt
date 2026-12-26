//! `discord-rt-bridge [--test-server URL] BOT [ARGUMENT..]` runs a bot, and connects it to Discord.

use discord_rt_bridge::{Config, End, Token, serve};
use std::os::unix::process::ExitStatusExt;
use std::process::{ExitCode, Stdio};
use std::sync::Arc;
use std::time::Duration;
use tokio::process::Command;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::Notify;
use tokio::time::timeout;

const USAGE: &str = "usage: discord-rt-bridge [--test-server http://127.0.0.1:PORT] BOT [ARGUMENT..]";

// These are from sysexits.h.
const BAD_USAGE: u8 = 64;
const BAD_PROTOCOL: u8 = 65;
const NOT_STARTED: u8 = 69;

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(status) => ExitCode::from(status),
        Err((status, message)) => {
            eprintln!("bridge: {message}");
            ExitCode::from(status)
        }
    }
}

async fn run() -> Result<u8, (u8, String)> {
    let mut arguments = std::env::args_os().skip(1).peekable();
    let config = if arguments.next_if(|it| it == "--test-server").is_some() {
        let url = arguments.next().and_then(|it| it.into_string().ok()).ok_or((BAD_USAGE, USAGE.to_string()))?;
        Config::test_server(&url).map_err(|error| (BAD_USAGE, error.to_string()))?
    } else {
        let text = std::env::var("DISCORD_TOKEN")
            .map_err(|_| (BAD_USAGE, "set DISCORD_TOKEN to your bot's token".to_string()))?;
        Config::discord(Token::new(&text).map_err(|error| (BAD_USAGE, format!("DISCORD_TOKEN: {error}")))?)
    };
    let bot = arguments.next().ok_or((BAD_USAGE, USAGE.to_string()))?;

    // This comes before the bot starts, so that no signal can end the bridge without a clean shutdown.
    let shutdown = Arc::new(Notify::new());
    for kind in [SignalKind::interrupt(), SignalKind::terminate()] {
        let mut signals = signal(kind).map_err(|error| (NOT_STARTED, format!("can't wait for signals: {error}")))?;
        let shutdown = shutdown.clone();
        tokio::spawn(async move {
            while signals.recv().await.is_some() {
                shutdown.notify_one();
            }
        });
    }

    let failed = |error: std::io::Error| (NOT_STARTED, format!("can't start {}: {error}", bot.display()));
    // The bot has a process group of its own, so Ctrl-C reaches only the bridge, which then asks the bot to end.
    let mut child = Command::new(&bot)
        .args(arguments)
        .env_remove("DISCORD_TOKEN")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .process_group(0)
        .kill_on_drop(true)
        .spawn()
        .map_err(failed)?;
    let (to_bot, from_bot) = (child.stdin.take().expect("it is piped"), child.stdout.take().expect("it is piped"));

    let end = serve(from_bot, to_bot, config, shutdown.clone()).await;
    if end == End::BotEnded {
        // It closed its output, so it should be about to exit.
        tokio::select! {
            _ = timeout(Duration::from_secs(5), child.wait()) => {}
            () = shutdown.notified() => {}
        }
    }
    let _ = child.start_kill();
    let status = child.wait().await.map_err(failed)?;
    match end {
        End::BadHello(message) => return Err((BAD_PROTOCOL, format!("the bot isn't usable: {message}"))),
        End::NoClient(message) => return Err((NOT_STARTED, message)),
        End::DeadlinePassed => eprintln!("bridge: the bot didn't stop in time, so it was killed"),
        End::BotEnded => {}
    }
    if let Some(number) = status.signal() {
        let hint = if number == 4 { ", as after a Rattle panic" } else { "" };
        eprintln!("bridge: signal {number} ended the bot{hint}");
        return Ok(128 + number as u8);
    }
    Ok(status.code().unwrap_or(1) as u8)
}
