# NAME

A Discord bot in [Rattle](https://github.com/anthropics/rattle), with [discord.rt](https://github.com/24-ghost-the-killer/discord.rt).

| Command | What it does |
|---|---|
| `./run.sh` | Starts the bot with the token in `.env`. Ctrl-C stops it |
| `./run.sh always` | Starts it in the background, and again after a crash. `docker stop NAME` ends it |
| `./run.sh test` | Runs the tests. They need no token |
| `./run.sh stop` | Stops the build container |

## Where things are

| File | What is in it |
|---|---|
| `src/commands/` | The commands, with one file for each topic. `src/commands.rt` puts them together |
| `src/events.rt` | What the bot does without a command |
| `src/lib.rt` | What the bot hears of, and how its parts come together |
| `src/main.rt` | Reads the token and starts the bot |
| `src/tests/` | The tests, by the same topics |

A new command goes in the file of its topic. A new topic is a new file in `src/commands/` with an `add_to`, two lines in `src/commands.rt`, and a file with its tests in `src/tests/`.

**`.env` has the bot's token, and whoever has that controls the bot.** Git ignores the file. Don't send it to anybody.
