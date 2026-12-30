<p align="center">
  <img alt="discord.rt" src="https://raw.githubusercontent.com/discord-rt/.github/main/profile/wordmark-dark.png" width="100%">
</p>

<p align="center">
  <a href="https://discord.gg/mjQnPc2yMW"><img alt="Join the Discord server" src="https://img.shields.io/badge/Discord-join%20the%20server-555?logo=discord&logoColor=white"></a>
  <a href="https://github.com/discord-rt/discord.rt/actions/workflows/tests.yml"><img alt="Tests" src="https://github.com/discord-rt/discord.rt/actions/workflows/tests.yml/badge.svg?branch=main"></a>
  <a href="CHANGELOG.md"><img alt="Version" src="https://img.shields.io/github/v/tag/discord-rt/discord.rt?sort=semver&label=version&color=FF6B5E"></a>
  <a href="https://github.com/anthropics/rattle"><img alt="language: Rattle" src="https://img.shields.io/badge/language-Rattle-FF6B5E"></a>
  <a href="LICENSE"><img alt="license: Apache-2.0" src="https://img.shields.io/badge/license-Apache--2.0-FF6B5E"></a>
</p>

<p align="center">
  <b>
    <a href="https://docs.discordrt.com/docs/first-bot">Your first bot</a> &nbsp;·&nbsp;
    <a href="https://docs.discordrt.com">Docs</a> &nbsp;·&nbsp;
    <a href="https://docs.discordrt.com/reference">API reference</a> &nbsp;·&nbsp;
    <a href="examples/README.md">Examples</a> &nbsp;·&nbsp;
    <a href="https://discordrt.com">Website</a>
  </b>
</p>

**discord.rt** is a library for making Discord bots in [Rattle](https://github.com/anthropics/rattle). It covers Discord's bot API from slash commands to voice, and all of it is written in Rattle. This is a whole bot:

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

> [!WARNING]
> Rattle is an unmaintained research preview, and nobody has audited its security or this library's. Don't use them for anything that matters.

## What you get

| Part | What it does |
|---|---|
| [Commands](docs/FRAMEWORK.md) | Slash commands, buttons, menus and forms, with typed options, checks, cooldowns and `/help` |
| [Messages](docs/COMPONENTS.md) | Texts, files, embeds, polls, and messages made of blocks (Components V2) |
| [Voice](docs/VOICE.md) | Plays MP3 and Opus files, mixes sounds, and hears users who agree to it, with end-to-end encryption. It is new |
| [Servers](docs/API.md) | Channels, roles, members, webhooks, AutoMod and more. All 250 endpoints have a function |
| [Cache](docs/CACHE.md) | What the bot knows without asking, and what a member may do |
| [HTTP](docs/HTTP.md) | Commands without a gateway connection, sign-in and linked roles |
| [Large bots](docs/LARGE_BOTS.md) | Shards, and limits that several processes share |
| [Tests](docs/TESTING.md) | A pretend Discord, so you can test a bot without a token |

It keeps to Discord's rate limits by itself, and connects again when the connection breaks. A message pings nobody unless you say whom it may, and the token can't be printed.

## Get started

You need Git, and Docker on a Mac, x86-64 Linux or Windows. This makes a project with a bot and a test in it:

```sh
git clone https://github.com/discord-rt/discord.rt.git
cd discord.rt
toolchain/install.sh              # once. It gets the compiler
toolchain/new_bot.sh ../my_bot
cd ../my_bot
./bot.sh test                     # needs no token. The first time takes some minutes
./bot.sh run                      # after you put the token in .env
```

[Set up your first bot](docs/SETUP.md) explains each step, also [for Windows](docs/SETUP.md#on-windows). That part is new, and nobody has tried it on a real Windows yet. If you use Claude Code, [this skill](plugins/discord-bot/README.md) asks what your bot should do, and builds it.

[Writing a bot](docs/GUIDE.md) comes after that. Finished bots run on x86-64 Linux, also in Docker, and [Hosting](docs/HOSTING.md) shows how to keep one running.

## Recommended IDE setup

[VS Code](https://code.visualstudio.com) + [Rattle](https://github.com/saadfikri/rattle-vscode), which colors the `.rt` files.

## Good to know

- **The encryption is its own.** The library brings a TLS 1.3 client in Rattle that no expert has reviewed. [TLS.md](docs/TLS.md) says how it is tested. Until an expert has looked at it, let [stunnel](docs/TUNNEL.md) do the encryption.
- **The proofs promise little about what a bot does.** The library is proved to have no undefined behavior, and only small parts are proved to do the right thing. [PROOFS.md](docs/PROOFS.md) says which.
- **Voice is new.** It has only been in a few short calls on the real Discord.

## Help out

[CONTRIBUTING.md](CONTRIBUTING.md) shows how to build the library and run its tests, and [STRUCTURE.md](docs/STRUCTURE.md) shows where things are. If you find a security problem, please read [SECURITY.md](SECURITY.md) and don't open a public issue.

More to read: [what is covered](docs/PARITY.md), [what can change between versions](docs/STABILITY.md), [the changelog](CHANGELOG.md), and [moving to a newer compiler](docs/UPGRADING_RATTLE.md).

<p align="center"><sub>An unofficial project under the Apache License 2.0. It has nothing to do with Discord Inc. or Anthropic.</sub></p>
