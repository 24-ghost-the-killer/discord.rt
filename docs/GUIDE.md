# Writing a bot

Is this your first one? [SETUP.md](SETUP.md) goes through it step by step.

## 1. A bot at Discord

[examples/bot/README.md](../examples/bot/README.md) says how to make one, and which switches to turn on.

## 2. The crate

The easiest start is a new project, with two commands and a test:

```sh
toolchain/install.sh              # once
toolchain/new_bot.sh ../my_bot
cd ../my_bot
./bot.sh test                     # needs no token. The first time takes some minutes
./bot.sh run                      # after you put the token in .env
```

On Windows, the same scripts end in `.bat`, and [SETUP.md](SETUP.md#on-windows) has the steps.

[TESTING.md](TESTING.md) says what tests can do. [examples/ping](../examples/ping) is the smallest bot, without a project of its own, and `examples/run.sh ping` starts it.

### By hand

To add the library to a project that you have, you need Rattle's compiler in `/rattle`. The container that `toolchain/install.sh` and `toolchain/run.sh` set up has it there. Then your project's `MODULE.bazel` names both:

```
module(name = "mybot")

bazel_dep(name = "discord_rt")
git_override(
    module_name = "discord_rt",
    remote = "https://github.com/24-ghost-the-killer/discord.rt.git",
    tag = "v2.1.2",
)

bazel_dep(name = "rattle")
local_path_override(
    module_name = "rattle",
    path = "/rattle/rattle",
)
```

Your project needs the second override even though this repository has one too, because Bazel only follows those of the project that it builds. Without it, you get `bad bazel_dep on module 'rattle' with no version`.

Your `BUILD.bazel`:

```
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "mybot",
    proved = False,
    deps = [
        "@discord_rt",
        "@rattle//library/std",
    ],
)
```

The code goes in `src/main.rt`, which has to start with `#![targets("x86_64-linux")]`. Your `.bazelversion` should say the same as the one here. [tests/outside](../tests/outside) is such a project, and GitHub builds it with the tests.

To build it, start the container with your project's folder:

```
docker run --rm -it --platform linux/amd64 -v rattle-toolchain:/rattle:ro -v mybot-cache:/root/.cache -v "$PWD:/work" discord-rt-toolchain bazel build //:mybot
```

The first build takes some minutes, since it compiles Rattle's own library too.

## 3. The encryption

**Let [stunnel](https://www.stunnel.org) do the encryption.** It is a well-known program for that, and [TUNNEL.md](TUNNEL.md) has the two commands that set it up:

```rattle
let client = Client::new(Token::from_env()?, intents::GUILDS).tunnel(Tunnel::new());
```

Without `.tunnel(...)`, the library encrypts its connections itself, which needs no setup. But no expert has reviewed [that code](TLS.md), and it carries your token. The shorter examples below leave the tunnel out.

## 4. Events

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
- **Several threads** run your function, so a slow event doesn't hold up others. Shared data needs a `Mutex`, and two events may be handled in another order than they came. Interactions have 16 threads of their own, and all other events share 4. `client.interaction_workers(32)` and `client.workers(8)` change that.
- **Slow handlers** make events wait. If over 10000 wait, the newest are lost. The terminal says so, and your function gets an `Event::Lost`. That many messages take some 100 MB. `client.queued_events(2000)` changes the limit.
- **A panic ends the whole bot**, since Rattle can't catch one. So handle errors with `match` or `?`, and not with `unwrap`. [HOSTING.md](HOSTING.md) shows how a server starts the bot again after that.
- **Other bots** write messages too. `message.is_from_bot()` keeps two bots from answering each other forever.

**What changed?** `context.old_message()` gives a message as it was before it was edited or deleted, if [the cache](CACHE.md) had it. Members, roles, channels, servers and voice states have the same:

```rattle
if let (Event::MemberChanged { member, .. }, Some(old)) = (event, context.old_member()) {
    if member.nick != old.nick {
        println!("{:?} is now {:?}", old.nick, member.nick);
    }
}
```

## 5. Commands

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

If the connection breaks during `answer`, the library tries again until the 3 seconds are over.

`follow_up` sends more messages after the answer. If the connection breaks there, you get an error, and the message may have arrived. Sending it again could show it twice. After `Reply::Later`, it only does that once `edit_answer` has filled in the answer.

Buttons, menus and forms come as interactions too. [COMPONENTS.md](COMPONENTS.md) shows them.

A bot with many commands can use the framework instead, which registers them, reads the options and checks who may use them. [FRAMEWORK.md](FRAMEWORK.md) shows it, and collectors, which wait for the next messages or clicks.

## 6. Pings

A message pings nobody unless you allow it, even if its text has `@everyone` or a mention from a user:

```rattle
let message = NewMessage::text(format!("Hello <@{user_id}>!").as_str()).allow_user(user_id);
rest.send_message(channel_id, &message)?;
```

Text from users can have formatting in it. `escape` shows it as it was typed, and there are helpers for the rest:

```rattle
let joined = member.joined_at.as_deref().and_then(seconds_of).unwrap_or(0);
let text = format!("{} came {}", bold(escape(user.name()).as_str()), timestamp(joined, TimeStyle::Relative));
```

## 7. Errors

| Error | What it means |
|---|---|
| `Discord { status, code, message }` | Discord said no. 50013 means that the bot lacks a permission, and 50001 that it can't see the channel |
| `RateLimited(wait)` | The wait would be too long. The library waits for shorter ones by itself |
| `Connection(why)` | Discord can't be reached. The library has tried again already, where that is safe |
| `Unauthorized` | The token is wrong. The bot stops asking, since Discord blocks those who go on |
| `BadAnswer(why)` | Discord's answer makes no sense. What you asked for may have happened |
| `Invalid(why)` | The library didn't send it, since Discord would refuse it |
| `Limit(why)` | The same for something too long, too large or missing. The text says which part, such as `embed 1: the title has 300 characters, and Discord takes 256` |
| `Say(text)` | A text for the user, from a function of [the framework](FRAMEWORK.md). The library itself gives it nowhere else |

`Client::run` only returns an error that trying again can't help.

Discord allows most bots 50 requests a second, and the library never sends more. If Discord gave your bot more, `client.requests_per_second(200)` says so.

## 8. The token

Whoever has the token controls the bot. `Token::from_env` reads it from `DISCORD_TOKEN`. The library never prints it, also not with `{:?}`. Data from Discord can have other secrets, such as the token of a webhook. `{:?}` hides those too, but `to_json` doesn't, so use `to_log` for a log. Keep all of them out of the code and out of git.

## 9. Log, latency and a clean stop

```rattle
let client = Client::new(Token::from_env()?, intents::GUILDS)
    .stops_on_signals()?
    .log_level(LogLevel::Debug)
    .logger(|level, text| println!("[{level:?}] {text}"));
```

- **`stops_on_signals`** ends the bot well at Ctrl-C, `docker stop` and `systemctl stop`: it shows as offline at once, and handlers finish. A second Ctrl-C doesn't wait for them. It has to come before your program starts a thread.
- **`logger`** gets the lines that the library writes about itself, which go to standard error otherwise. No token is in them. `log_level` leaves out what matters less, and at first that is only `Debug`.
- **`context.latency(shard)`** says how long Discord took to answer the last heartbeat.
- **`compressed`** lets Discord compress what it sends. That is worth it for bots in many large servers.

## More

- [API.md](API.md): channels, roles, webhooks, polls and everything else about servers
- [HOSTING.md](HOSTING.md): keeping the bot running, with systemd or Docker
- [CACHE.md](CACHE.md): what the bot knows without asking, permissions, shards and presence
- [FRAMEWORK.md](FRAMEWORK.md): commands with less code, and collectors
- [COMPONENTS.md](COMPONENTS.md): messages made of blocks, and forms
- [STABILITY.md](STABILITY.md): what can change in later versions, and [the changelog](../CHANGELOG.md)
- [PROOFS.md](PROOFS.md) and [TLS.md](TLS.md): what is proved, and what isn't
