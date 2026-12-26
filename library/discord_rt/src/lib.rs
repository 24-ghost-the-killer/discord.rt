//! Discord bots in Rattle.
//!
//! This is in Rattle's Rust dialect. `discord-rt-bridge` runs the bot and connects it to Discord.

mod bridge;
mod client;
mod core;
mod model;

pub use client::{Client, Context, Error};
pub use model::{Message, User};

/// Which events Discord sends to the bot. Add them up with `|`.
///
/// ```rattle
/// Client::new(intents::GUILD_MESSAGES | intents::MESSAGE_CONTENT)
/// ```
pub mod intents {
    pub const GUILDS: u64 = 1 << 0;
    /// Messages in servers.
    pub const GUILD_MESSAGES: u64 = 1 << 9;
    /// Messages in private chats with the bot.
    pub const DIRECT_MESSAGES: u64 = 1 << 12;
    /// The text of messages. Turn it on in Discord's developer portal too.
    pub const MESSAGE_CONTENT: u64 = 1 << 15;
}
