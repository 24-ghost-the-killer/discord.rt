# A skill that makes Discord bots

For [Claude Code](https://code.claude.com). It asks what your bot should do, command by command, writes a plan, and builds and tests the bot once you approve. The bot is written in Rattle with [discord.rt](../../README.md), in a project of its own.

## Install it

In Claude Code:

```
/plugin marketplace add 24-ghost-the-killer/discord.rt
/plugin install discord-bot@discord-rt
/reload-plugins
```

Then write `/discord-bot:discord-bot`, or just "make me a Discord bot". It speaks your language.

For a newer version: `/plugin marketplace update discord-rt`.

**Without a plugin,** copy the folder [skills/discord-bot](skills/discord-bot) to `~/.claude/skills/discord-bot`. It is `/discord-bot` then.

## What you need

- A Mac, x86-64 Linux, or Windows 10 or 11, with Docker. Windows is new, and nobody has tried it on a real one yet.
- Rattle's compiler. [Step 1 of the tutorial](../../docs/SETUP.md#1-install-the-compiler) installs it, once for each computer. On Windows, [`install.bat`](../../docs/SETUP.md#on-windows) does.
- A bot in Discord's developer portal. The skill says how to make one.

## How the code is laid out

Every bot gets the same layout, with one file for each topic, such as points, quotes or music:

```
src/
  main.rt        reads the token and starts the bot
  lib.rt         what the bot hears of, and how its parts come together
  commands.rt    all topics
  commands/      one file for each topic
  events.rt      what the bot does without a command
  tests/         the tests, by the same topics
```

The plan shows the files before anything is built. In a bot that exists already, the skill follows the layout that is there.

## Good to know

- **It never asks for your token.** You write it in the file `.env` of your bot yourself. Don't paste it in the chat.
- **It can't make everything:** no music from YouTube or Spotify, and nothing ready for the data of other websites. It says so while it asks.
- Try a new bot in a server for tests first. Its own tests use a pretend Discord.
- This is an unofficial project. It has nothing to do with Discord Inc. or Anthropic.
