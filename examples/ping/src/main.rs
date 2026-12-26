//! A bot that answers `!ping` with `Pong!`, and `!hello` with the author's name.

use discord_rt::{Client, intents};

fn main() {
    Client::new(intents::GUILD_MESSAGES | intents::DIRECT_MESSAGES | intents::MESSAGE_CONTENT)
        .on_message(|ctx, message| {
            // Two bots that answer each other would never stop.
            if message.author.is_bot {
                return;
            }
            let answer = match message.content.as_str() {
                "!ping" => "Pong!".to_string(),
                "!hello" => format!("Hello, {}!", message.author.username),
                _ => return,
            };
            if let Err(error) = ctx.reply(message, answer.as_str()) {
                eprintln!("ping: can't answer: {error}");
            }
        })
        .run();
}
