//! The lines to and from the bridge. `docs/PROTOCOL.md` describes them.

use crate::client::Error;
use json::Value;
use std::io::{self, Write};
use std::sync::mpsc::Sender;

pub(crate) const PROTOCOL: u64 = 1;

/// A request of a handler to Discord's HTTP API.
pub(crate) struct Request {
    pub method: &'static str,
    pub path: String,
    pub body: Value,
    pub answer: Sender<Result<Value, Error>>,
}

/// What wakes the main loop up.
pub(crate) enum Signal {
    Line(String),
    /// The bridge is gone.
    InputEnded,
    Request(Request),
}

/// Passes each line of standard input on. It never waits for the main loop, since the bridge must not wait for us.
pub(crate) fn read_lines(signals: Sender<Signal>) {
    for line in io::stdin().lines() {
        let Ok(line) = line else { break };
        if signals.send(Signal::Line(line)).is_err() {
            return;
        }
    }
    let _ = signals.send(Signal::InputEnded);
}

pub(crate) fn write_line(message: &Value) -> io::Result<()> {
    let mut line = message.to_json();
    line.push('\n');
    let mut output = io::stdout();
    output.write_all(line.as_bytes())?;
    output.flush()
}
