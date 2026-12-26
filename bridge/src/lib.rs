//! Connects a bot to Discord. `docs/PROTOCOL.md` describes the messages between the two.
//!
//! The bridge makes no decisions about the gateway. It never reconnects, retries or sends a heartbeat by itself.

mod config;
mod gateway;
mod http;
mod inflate;
mod protocol;
mod serve;

pub use config::{Config, Token};
pub use protocol::{MAX_LINE, PROTOCOL};
pub use serve::{End, serve};
