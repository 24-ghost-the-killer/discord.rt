# Set up your first bot

From nothing to a bot that answers `/ping`, in a folder of its own. The library is a dependency there, as with Cargo in Rust: you name it in a file, and the build downloads it from GitHub.

## What you need

- A Mac, x86-64 Linux, or Windows 10 or 11. **On Windows,** do [this](#on-windows) in place of steps 1, 3 and 4.
- [Docker](https://docs.docker.com/get-started/get-docker/), and it has to run. The compiler and the bot run in it, since Rattle only makes programs for x86-64 Linux.
- Git, and an account at Discord.

## 1. Install the compiler

You do this once on each computer, like `rustup` for Rust:

```sh
git clone --depth 1 --branch v2.5.0 https://github.com/discord-rt/discord.rt.git
discord.rt/toolchain/install.sh
```

It says `The compiler is ready` at the end. The compiler is in Docker now, in the volume `rattle-toolchain` and the image `discord-rt-toolchain`. Keep those two. Your bot doesn't need the folder `discord.rt`, so you can delete it.

Anthropic publishes no finished compiler, so this is a copy that somebody else built. The script only installs it if its hash is the one in [versions.env](../toolchain/versions.env).

## 2. Make the bot at Discord

1. Open the [developer portal](https://discord.com/developers/applications) and press **New Application**.
2. On the page **Bot**, press **Reset Token** and copy the token. **Whoever has it controls the bot**, so show it to nobody.
3. On the page **OAuth2**, under **URL Generator**, tick `bot` and `applications.commands`.
4. Open the link that it makes, and add the bot to your server.

## 3. Make the project

Make a new folder anywhere, with a folder `src` in it:

```sh
mkdir -p my_bot/src
cd my_bot
```

Then put these seven files in it. For another name, change `my_bot` in all of them. It can have small letters, numbers and `_`.

**`MODULE.bazel`** names what the bot needs, like `Cargo.toml`:

```
module(name = "my_bot")

bazel_dep(name = "discord_rt")
git_override(
    module_name = "discord_rt",
    remote = "https://github.com/discord-rt/discord.rt.git",
    tag = "v2.5.0",
)

bazel_dep(name = "rattle")
local_path_override(
    module_name = "rattle",
    path = "/rattle/rattle",
)
```

A tag can be moved to other code later, and a commit can't. To be sure of what you get, run `git ls-remote https://github.com/discord-rt/discord.rt.git 'refs/tags/v2.5.0^{}'`, and write `commit = "..."` with what it shows in place of the `tag`. `toolchain/new_bot.sh` does this by itself.

**`BUILD.bazel`** says how to build it:

```
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "my_bot",
    proved = False,
    deps = [
        "@discord_rt",
        "@rattle//library/std",
    ],
)
```

**`.bazelversion`** is the version of the build tool:

```
9.3.1
```

**`.env`** has your token, with no quotes and no spaces:

```
DISCORD_TOKEN=your-token
```

**`.gitignore`** keeps the token out of Git:

```
.env
/build/
```

**`src/main.rt`** is the bot:

```rattle
#![targets("x86_64-linux")]

use discord_rt::{Action, Client, Command, Error, Framework, Token, intents};

fn run() -> Result<(), Error> {
    let commands = Framework::new()
        .add(Action::new(Command::slash("ping", "Says pong"), |call| call.say("Pong!")))
        .add(Action::new(Command::slash("hello", "Says hello"), |call| call.say("Hello there!")));
    Client::new(Token::from_env()?, intents::GUILDS).stops_on_signals()?.run_framework(commands)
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

**`run.sh`** builds the bot and starts it, like `cargo run`:

```bash
#!/bin/bash
# Builds the bot if something changed, and starts it. Ctrl-C stops it.
set -e
cd "$(dirname "$0")"
mkdir -p build

if [ ! -e build/built ] || [ -n "$(find MODULE.bazel BUILD.bazel .bazelversion src -newer build/built)" ]; then
  touch build/started
  # This container stays, so that the next build is quick. To stop it: docker stop my_bot-build
  if [ -z "$(docker ps --quiet --filter 'name=^my_bot-build$')" ]; then
    docker run --detach --rm --init --name my_bot-build --platform linux/amd64 \
      -v rattle-toolchain:/rattle:ro -v my_bot-cache:/root/.cache -v "$PWD:/work" discord-rt-toolchain sleep infinity > /dev/null
  fi
  docker exec my_bot-build bash -c 'bazel build --experimental_convenience_symlinks=ignore //:my_bot &&
    cp -fL "$(bazel info bazel-bin 2> /dev/null)/my_bot" build/my_bot'
  mv build/started build/built
fi

echo "The bot is running. Ctrl-C stops it."
docker run --rm --init -it --platform linux/amd64 --env-file .env -v "$PWD/build/my_bot:/bot:ro" discord-rt-toolchain /bot
```

**Is that too much to copy?** `discord.rt/toolchain/new_bot.sh my_bot` makes such a project for you, with a test as well. Its commands are in `src/lib.rt`, and `./bot.sh run` starts it.

## 4. Start it

```sh
bash run.sh
```

The first build takes some minutes, since it compiles the library and Rattle's own library too. When it says `The bot is running`, type `/ping` in Discord, and the bot says "Pong!". Ctrl-C stops it.

After that, the bot starts at once if nothing changed, and a change takes some seconds to build. For that, the build tool stays on in the container `my_bot-build`, which takes some memory. `docker stop my_bot-build` stops it, and the next build is slow once. Do that too after you move the folder.

## On Windows

The compiler and the bot run in Docker there too, so you need no Linux of your own. **This is new, and was only tested with Wine so far, and not on a real Windows.** Please [open an issue](https://github.com/discord-rt/discord.rt/issues) if something doesn't work.

**First,** install [Docker Desktop](https://docs.docker.com/desktop/setup/install/windows-install/) and [Git](https://git-scm.com/download/win), and start Docker Desktop.

**Then** open PowerShell or the command prompt in the folder where the bot's folder should go. This installs the compiler, and makes a project with two commands and a test:

```bat
git clone --depth 1 --branch v2.5.0 https://github.com/discord-rt/discord.rt.git
discord.rt\toolchain\install.bat
discord.rt\toolchain\new_bot.bat my_bot
cd my_bot
```

You can delete the folder `discord.rt` after that. The compiler stays in Docker.

**Now** do [step 2](#2-make-the-bot-at-discord), if you haven't yet, and write the token in the file `.env`, such as with `notepad .env`. Then start the bot. The first time takes some minutes:

```bat
.\bot.bat run
```

Ctrl-C stops it, `.\bot.bat test` runs the tests, and `.\bot.bat clean` stops the container that builds. The commands are in `src\lib.rt`, and not in `src\main.rt` as in step 5. Where this page says `bash run.sh`, use `.\bot.bat run`.

## 5. Add a command

Each `.add(...)` in `src/main.rt` is a command. This one takes a user:

```rattle
let whom = CommandOption::new(OptionKind::User, "whom", "Whom to greet");
let commands = Framework::new().add(Action::new(Command::slash("greet", "Greets somebody").option(whom), |call| {
    let whom: Option<User> = call.get("whom")?;
    call.say(format!("Hello {}!", whom.unwrap_or(call.interaction.user.clone()).name()).as_str())
}));
```

It needs `CommandOption`, `OptionKind` and `User` in the line with `use discord_rt::` too. Stop the bot and run `bash run.sh` again to see it.

## If something goes wrong

| What you see | What to do |
|---|---|
| `Cannot connect to the Docker daemon`, or `Docker isn't running` | Start Docker |
| `Unable to find image 'discord-rt-toolchain:latest'`, or an error about `/rattle/rattle` | Do step 1 |
| `DISCORD_TOKEN isn't set, or is no token` | Look at `.env`: no quotes, no spaces, and the whole token |
| The bot runs, but its commands don't show up | Restart Discord with Ctrl-R, or Cmd-R on a Mac. If that doesn't help, open the link from step 2 again, with `applications.commands` ticked |

## A newer version

Change the `tag` or the `commit` in `MODULE.bazel`, and run `bash run.sh`. [The changelog](../CHANGELOG.md) says what is new. If it names a new compiler, run `docker stop my_bot-build`, and do step 1 again with that tag.

## What next

| You want | Read |
|---|---|
| Events, messages and errors | [GUIDE.md](GUIDE.md) |
| Options, checks and cooldowns | [FRAMEWORK.md](FRAMEWORK.md) |
| Buttons, menus and forms | [COMPONENTS.md](COMPONENTS.md) |
| Tests without a token | [TESTING.md](TESTING.md) |
| Voice and music | [VOICE.md](VOICE.md) |
| A bot that is always on | [HOSTING.md](HOSTING.md) |

**Nobody has reviewed the security of this library or of Rattle,** so don't use them for anything that matters.
