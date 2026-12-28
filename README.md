# discord.rt

A Discord bot library for [Rattle](https://github.com/anthropics/rattle), written in Rattle.

This is an unofficial project. It has nothing to do with Discord Inc. or Anthropic.

**New here? [Set up your first bot](docs/SETUP.md)**, step by step. Or let Claude Code make it: [this skill](plugins/discord-bot/README.md) asks what your bot should do, and builds it.

```rattle
use discord_rt::{Client, Error, Event, NewMessage, Token, intents};

fn run() -> Result<(), Error> {
    let client = Client::new(Token::from_env()?, intents::GUILD_MESSAGES | intents::MESSAGE_CONTENT);
    client.run(|context, event| {
        if let Event::Message(message) = event {
            if message.content.as_str() == "!ping" {
                if let Err(error) = context.rest.reply(message, &NewMessage::text("Pong!")) {
                    eprintln!("{error}");
                }
            }
        }
    })
}

fn main() -> u8 {
    match run() {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("{error}");
            1
        }
    }
}
```

`toolchain/new_bot.sh ../my_bot` makes a project to start from, and [docs/GUIDE.md](docs/GUIDE.md) shows how to write a bot. [examples](examples/README.md) has three to start from, with the steps to run them.

**Rattle is an unmaintained research preview, and nobody has audited its security or this library's.** Don't use them for anything that matters. Bots only run on x86-64 Linux.

## What it does

- **Gateway**: connects, identifies, sends heartbeats, resumes a lost session and reconnects with growing waits.
- **REST**: messages, files, reactions, channels, servers, members, roles, bans and direct messages. All 250 endpoints have a function, and `Rest::call` reaches new ones. It keeps to Discord's rate limits by itself, and tries again after a short failure without sending a message twice.
- **Everything else in the bot API**: threads, forums, webhooks, polls, planned events, AutoMod, the audit log, emojis, stickers, sounds, stages, invites, onboarding and more. [docs/API.md](docs/API.md) shows how.
- **Interactions**: slash commands with translations and limits, entries in menus, autocomplete, buttons, selects and forms.
- **A framework for commands, and collectors**, for those who want them: typed options, checks, cooldowns and `/help`, and waiting for the next messages or clicks. [docs/FRAMEWORK.md](docs/FRAMEWORK.md) shows how.
- **Components V2**: messages made of blocks, and forms with every kind of field. [docs/COMPONENTS.md](docs/COMPONENTS.md) shows how.
- **Cache and permissions**: what the bot knows of its servers without asking, and what a member may do in a channel. [docs/CACHE.md](docs/CACHE.md) shows how.
- **Helpers**: long lists page by page, links to pictures, times that everyone sees in their own time zone, and text that shows as it was typed.
- **Shards**: as many connections as Discord wants, in one process or several.
- **Without the gateway**: commands and webhook events over HTTP, with checked signatures. Users can sign in, and get linked roles. [docs/HTTP.md](docs/HTTP.md) shows how.
- **Large bots**: several processes share Discord's limits, and a copy of the cache can be in a database. [docs/LARGE_BOTS.md](docs/LARGE_BOTS.md) shows how.
- **Voice**: `discord_voice` joins voice channels, plays MP3 and Opus files, mixes sounds, and hears users who agree to it, with end-to-end encryption. All of that is in Rattle. It is new and has only been in a few short calls, and nobody has reviewed it. [docs/VOICE.md](docs/VOICE.md) shows how.
- **Tests without Discord**: `discord_mock` pretends to be it. [docs/TESTING.md](docs/TESTING.md) shows how.
- **Safe by default**: a message notifies nobody unless you name whom it may. The token can't be printed.

## Use it in your project

[docs/SETUP.md](docs/SETUP.md) explains each step. In short: you need Docker, on a Mac, Linux or Windows. This makes a project with a bot and a test in it:

```sh
git clone https://github.com/discord-rt/discord.rt.git
cd discord.rt
toolchain/install.sh              # once. It gets the compiler
toolchain/new_bot.sh ../my_bot
cd ../my_bot
./bot.sh test                     # needs no token. The first time takes some minutes
./bot.sh run                      # after you put the token in .env
```

On Windows, use `toolchain\install.bat`, `toolchain\new_bot.bat` and `.\bot.bat` in place of the three scripts. [That is new](docs/SETUP.md#on-windows), and nobody has tried it on a real Windows yet.

Rattle has no package manager. A project that you have already gets the library with Bazel, from the tag of a version, and [docs/GUIDE.md](docs/GUIDE.md#by-hand) has the lines for that. Bots run on x86-64 Linux, also in Docker.

## The parts

| Folder | What it is |
|---|---|
| `library/discord_rt` | The public library |
| `library/discord_voice` | Voice channels, for bots that want them |
| `library/discord_mock` | A pretend Discord, for tests of bots |
| `doctest` | Compiles every example in the comments and the documents |
| `website` | Makes a website of the documents and all types. `toolchain/website.sh` writes it to `build/site` |
| `codegen` | Writes most of the endpoints and types from Discord's own description |
| `library/gateway` | Which step of a connection may follow which |
| `library/permissions` | What a member may do |
| `library/rate_limit` | Discord's rate limits |
| `library/tls`, `library/crypto` | The encryption |
| `library/opus` | Packs and unpacks sound, for the volume, mixing and listening |
| `library/mp3` | Unpacks MP3 files |
| `library/voice` | The steps, packets and files of a voice connection |
| `library/dave`, `library/mls` | The end-to-end encryption of voice |
| `library/websocket`, `library/http`, `library/json` | The formats on the wire |

[docs/PARITY.md](docs/PARITY.md) compares the library with all that Discord offers. [docs/PROOFS.md](docs/PROOFS.md) says what is proved. [docs/STABILITY.md](docs/STABILITY.md) says what can change in later versions, and [CHANGELOG.md](CHANGELOG.md) what did.

## Building

Rattle's compiler only runs on x86-64 Linux, so it runs in Docker here.

```
toolchain/install.sh                   # once. bootstrap.sh builds the compiler instead, in hours
toolchain/run.sh bazel test //...      # the tests, which need no token
toolchain/run.sh bazel build //...     # the proofs too
```

The machine that a bot runs on needs its list of trusted roots, which is the package `ca-certificates` on Debian or Ubuntu. [docs/HOSTING.md](docs/HOSTING.md) keeps a bot running, with systemd or Docker.

[docs/UPGRADING_RATTLE.md](docs/UPGRADING_RATTLE.md) is about moving to a newer compiler, [CONTRIBUTING.md](CONTRIBUTING.md) is for those who want to help, and [SECURITY.md](SECURITY.md) says how to report a security problem.

## Encryption

The library encrypts its connections itself, with a TLS 1.3 client in Rattle. **No expert has reviewed that code.** [docs/TLS.md](docs/TLS.md) says what it checks and what it leaves out. Until one has, let [stunnel](docs/TUNNEL.md) do the encryption.
