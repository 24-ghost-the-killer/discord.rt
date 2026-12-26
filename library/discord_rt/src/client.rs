//! The part of the library that a bot uses.

use crate::bridge::{self, Request, Signal};
use crate::core::Core;
use crate::model::Message;
use json::Value;
use std::fmt;
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::Duration;

#[derive(Clone, Debug)]
pub enum Error {
    /// Discord refused the request.
    Discord { status: u64, message: String },
    /// There were too many requests. Try again after this time.
    RateLimited(Duration),
    /// The request didn't get an answer. It may still have reached Discord.
    Failed(String),
    /// The bot is stopping.
    Stopping,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Discord { status, message } => write!(f, "Discord refused it with status {status}: {message}"),
            Error::RateLimited(wait) => write!(f, "there were too many requests, so wait {} ms", wait.as_millis()),
            Error::Failed(message) => write!(f, "it got no answer: {message}"),
            Error::Stopping => write!(f, "the bot is stopping"),
        }
    }
}

type OnMessage = Box<dyn Fn(&Context, &Message) + Send>;

/// A bot. Give it its handlers, and then call `run`.
pub struct Client {
    intents: u64,
    on_message: Option<OnMessage>,
}

impl Client {
    /// Makes a bot that gets the events of these [`intents`](crate::intents).
    ///
    /// ```rattle
    /// let client = Client::new(intents::GUILD_MESSAGES | intents::MESSAGE_CONTENT);
    /// ```
    pub fn new(intents: u64) -> Client {
        Client { intents, on_message: None }
    }

    /// Calls `handler` for each new message, one after the other. That includes the bot's own.
    ///
    /// ```rattle
    /// client.on_message(|_ctx, message| eprintln!("{}", message.content))
    /// ```
    pub fn on_message(mut self, handler: impl Fn(&Context, &Message) + Send + 'static) -> Client {
        self.on_message = Some(Box::new(handler));
        self
    }

    /// Connects, and runs until the bot is asked to stop. It exits with status 1 if Discord turns the bot away.
    ///
    /// Don't print to standard output in a bot, since the bridge reads it. Use `eprintln!`.
    ///
    /// ```rattle
    /// Client::new(intents::GUILD_MESSAGES).run();
    /// ```
    pub fn run(self) {
        let (signals, inbox) = mpsc::channel::<Signal>();
        let (messages, waiting) = mpsc::channel::<Message>();

        let context = Context { signals: signals.clone() };
        let on_message = self.on_message;
        // Handlers have a thread of their own, so that a slow one can't delay a heartbeat.
        thread::spawn(move || {
            while let Ok(message) = waiting.recv() {
                if let Some(handler) = &on_message {
                    handler(&context, &message);
                }
            }
        });
        thread::spawn(move || bridge::read_lines(signals));

        let mut core = Core::new(self.intents, messages);
        core.run(&inbox);
        if let Some(error) = core.error() {
            eprintln!("discord.rt: {error}");
            std::process::exit(1);
        }
    }
}

/// What a handler uses to act on Discord.
pub struct Context {
    signals: Sender<Signal>,
}

impl Context {
    /// Sends a message to a channel, and waits until Discord has it. Mentions in it notify nobody.
    ///
    /// ```rattle
    /// ctx.send(message.channel_id, "Hello!")?;
    /// ```
    pub fn send(&self, channel_id: u64, content: &str) -> Result<Message, Error> {
        self.create_message(channel_id, vec![("content", Value::from_text(content))])
    }

    /// Answers a message, and waits until Discord has the answer. Mentions in it notify nobody, nor does the answer.
    ///
    /// ```rattle
    /// ctx.reply(message, "Pong!")?;
    /// ```
    pub fn reply(&self, message: &Message, content: &str) -> Result<Message, Error> {
        let reference = Value::object(vec![
            ("message_id", Value::Text(message.id.to_string())),
            // If the message is gone, the answer is sent without the reference.
            ("fail_if_not_exists", Value::Bool(false)),
        ]);
        self.create_message(
            message.channel_id,
            vec![("content", Value::from_text(content)), ("message_reference", reference)],
        )
    }

    fn create_message(&self, channel_id: u64, mut fields: Vec<(&str, Value)>) -> Result<Message, Error> {
        let nobody = Value::object(vec![("parse", Value::Array(Vec::new())), ("replied_user", Value::Bool(false))]);
        fields.push(("allowed_mentions", nobody));
        let sent = self.request("POST", format!("/channels/{channel_id}/messages"), Value::object(fields))?;
        match Message::from_json(&sent) {
            Some(message) => Ok(message),
            None => Err(Error::Failed("Discord's answer isn't a message".to_string())),
        }
    }

    fn request(&self, method: &'static str, path: String, body: Value) -> Result<Value, Error> {
        let (answer, answers) = mpsc::channel::<Result<Value, Error>>();
        let request = Request { method, path, body, answer };
        if self.signals.send(Signal::Request(request)).is_err() {
            return Err(Error::Stopping);
        }
        match answers.recv() {
            Ok(result) => result,
            Err(_) => Err(Error::Stopping),
        }
    }
}
