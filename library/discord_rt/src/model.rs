//! What Discord sends, as types.

use json::Value;

#[derive(Clone, Debug)]
pub struct User {
    pub id: u64,
    pub username: String,
    pub is_bot: bool,
}

#[derive(Clone, Debug)]
pub struct Message {
    pub id: u64,
    pub channel_id: u64,
    /// It is `None` in a private chat.
    pub guild_id: Option<u64>,
    pub author: User,
    /// It is empty without the intent `MESSAGE_CONTENT`, except in private chats and for messages that mention the bot.
    pub content: String,
}

impl Message {
    /// Gives `None` if a field that every message has is missing.
    pub(crate) fn from_json(value: &Value) -> Option<Message> {
        let author = value.get("author");
        Some(Message {
            id: value.get("id").as_id()?,
            channel_id: value.get("channel_id").as_id()?,
            guild_id: value.get("guild_id").as_id(),
            author: User {
                id: author.get("id").as_id()?,
                username: author.get("username").as_text().unwrap_or("").to_string(),
                is_bot: author.get("bot").as_bool().unwrap_or(false),
            },
            content: value.get("content").as_text().unwrap_or("").to_string(),
        })
    }
}
