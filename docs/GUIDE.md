# Writing a bot

## 1. A bot at Discord

[examples/bot/README.md](../examples/bot/README.md) says how to make one, and which switches to turn on.

## 2. The crate

A bot is a Rattle program that depends on `discord_rt`. In your `BUILD.bazel`:

```
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "mybot",
    proved = False,
    deps = [
        "//library/discord_rt",
        "@rattle//library/std",
    ],
)
```

The code goes in `src/main.rt`, which has to start with `#![targets("x86_64-linux")]`. The easiest start is a copy of [examples/ping](../examples/ping) in this repository.

## 3. Events

`Client::run` connects, and calls your function for each event until the bot stops. A lost connection comes back by itself.

```rattle
let client = Client::new(Token::from_env()?, intents::GUILD_MESSAGES | intents::MESSAGE_CONTENT);
client.run(|context, event| match event {
    Event::Message(message) if message.content.as_str() == "!ping" => {
        let _ = context.rest.reply(message, &NewMessage::text("Pong!"));
    }
    _ => {}
})?;
```

- **Intents** say which events Discord sends. Without the right one, an event never comes. `GUILD_MEMBERS`, `GUILD_PRESENCES` and `MESSAGE_CONTENT` also have to be turned on in the developer portal.
- **Four threads** run your function, so a slow event doesn't hold up others. Shared data needs a `Mutex`, and two events may be handled in another order than they came.
- **Other bots** write messages too. `message.is_from_bot()` keeps two bots from answering each other forever.

## 4. Commands

Commands are set once, for one server or for all of them. Those of one server are there at once.

```rattle
let echo = Command::slash("echo", "Repeats a text")
    .option(CommandOption::new(OptionKind::Text, "text", "What to say").required());
rest.set_commands(rest.me()?.id, Some(guild_id), &[echo])?;
```

A command comes as `Event::Interaction`. It has to be answered within 3 seconds. For anything slower, answer with `Reply::Later` first, and then use `edit_answer`:

```rattle
if interaction.kind == InteractionKind::Command && interaction.name.as_str() == "echo" {
    let text = interaction.option("text").as_text().unwrap_or("Nothing");
    rest.answer(interaction, &Reply::text(text))?;
}
```

`follow_up` sends more messages after the answer. After `Reply::Later`, it only does that once `edit_answer` has filled in the answer.

Buttons, menus and forms come as interactions too. [COMPONENTS.md](COMPONENTS.md) shows them.

## 5. Pings

A message pings nobody unless you allow it, even if its text has `@everyone` or a mention from a user:

```rattle
let message = NewMessage::text(format!("Hello <@{user_id}>!").as_str()).allow_user(user_id);
rest.send_message(channel_id, &message)?;
```

## 6. Errors

| Error | What it means |
|---|---|
| `Discord { status, code, message }` | Discord said no. 50013 means that the bot lacks a permission, and 50001 that it can't see the channel |
| `RateLimited(wait)` | The wait would be too long. The library waits for shorter ones by itself |
| `Connection(why)` | Discord can't be reached. The library has tried again already, where that is safe |
| `Unauthorized` | The token is wrong. The bot stops asking, since Discord blocks those who go on |
| `BadAnswer(why)` | Discord's answer makes no sense. What you asked for may have happened |
| `Invalid(why)` | The library didn't send it, since Discord would refuse it |

`Client::run` only returns an error that trying again can't help.

## 7. The token

Whoever has the token controls the bot. `Token::from_env` reads it from `DISCORD_TOKEN`. The library never prints it, also not with `{:?}`. Keep it out of the code and out of git.

## More

- [API.md](API.md): channels, roles, webhooks, polls and everything else about servers
- [CACHE.md](CACHE.md): what the bot knows without asking, permissions, shards and presence
- [COMPONENTS.md](COMPONENTS.md): messages made of blocks, and forms
- [STABILITY.md](STABILITY.md): what can change in later versions
- [PROOFS.md](PROOFS.md) and [TLS.md](TLS.md): what is proved, and what isn't
