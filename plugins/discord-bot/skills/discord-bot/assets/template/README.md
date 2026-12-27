# NAME

A Discord bot in [Rattle](https://github.com/anthropics/rattle), with [discord.rt](https://github.com/24-ghost-the-killer/discord.rt).

| Command | What it does |
|---|---|
| `./run.sh` | Starts the bot with the token in `.env`. Ctrl-C stops it |
| `./run.sh always` | Starts it in the background, and again after a crash. `docker stop NAME` ends it |
| `./run.sh test` | Runs the tests in `src/tests.rt`. They need no token |
| `./run.sh stop` | Stops the build container |

**`.env` has the bot's token, and whoever has that controls the bot.** Git ignores the file. Don't send it to anybody.
