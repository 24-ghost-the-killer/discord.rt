# NAME

A Discord bot in [Rattle](https://github.com/anthropics/rattle), with [discord.rt](https://github.com/24-ghost-the-killer/discord.rt).

| Command | What it does |
|---|---|
| `./bot.sh test` | Runs the tests in `src/tests.rt`. They need no token |
| `./bot.sh run` | Starts the bot with the token in `.env` |
| `./bot.sh build` | Makes the program `build/NAME` for x86-64 Linux |

**`.env` has the bot's token, and whoever has that controls the bot.** Git ignores the file. Don't send it to anybody.

The commands are in `src/lib.rt`. [The guide](https://github.com/24-ghost-the-killer/discord.rt/blob/main/docs/GUIDE.md) says what else there is.
