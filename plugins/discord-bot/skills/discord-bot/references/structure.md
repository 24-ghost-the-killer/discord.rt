# How the code is laid out

Every bot has the same layout, so that the user, and whoever works on the bot next, finds things at once. The template starts with it. Contents: [The files](#the-files) · [Where things go](#where-things-go) · [A topic](#a-topic) · [What topics share](#what-topics-share) · [Tests](#tests) · [Rules](#rules) · [A bot with another layout](#a-bot-with-another-layout)

## The files

A small bot has only the first few of these. This is a larger one:

```
src/
  main.rt             reads the token, opens the data, starts the bot
  lib.rt              INTENTS, and run, which puts the parts together
  commands.rt         framework(): all topics, one line for each
  commands/
    points.rt         /point and /top
    quotes.rt         /quote add and /quote remove, with its menu
    moderation.rt     /quiet and /warn
  events.rt           what the bot does without a command
  events/
    welcome.rt        greets new members
    invites.rt        deletes invitations to other servers
  clock.rt            what happens at a later time
  store.rt            data that stays
  tests.rt            starts the bot for a test
  tests/
    points.rt         the tests of commands/points.rt
    quotes.rt
```

## Where things go

| What | Where |
|---|---|
| A command | The file of its topic in `commands/`, together with its buttons, menus, forms and suggestions |
| A command of a new topic | A new file in `commands/`, with `mod` and one line in `commands.rt` |
| Something that the bot does by itself when something happens | One line in `events.rt`, and a file in `events/` once it is more than a short function |
| Something at a later or a fixed time | `clock.rt` has the thread. What it does belongs to its topic, such as `reminders::send_due` |
| Data that stays | `store.rt` reads and writes it. The topic alone knows the names of its keys |
| Texts in another language | `language.rt` has the library's own texts. The bot's texts stay with their command |
| Something that two topics need | A file named after what it does, such as `random.rt` |
| Something that a test needs | `tests.rt` if several do, or else the file of the topic in `tests/` |

**A topic is what a user would call one thing:** points, quotes, music, moderation. Two commands that work on the same data are one topic. A command that stands alone is a topic too. Name the file after it, and not after the kind of code in it, so no `buttons.rt` and no `embeds.rt`.

## A topic

`commands/points.rt`. Each topic starts with `add_to`, so its commands and their checks are seen first, and the functions that they call come below:

```rattle
//! Points that members collect.

use crate::store::Store;
use discord_rt::{Action, Call, Command, Error, Framework, Value, escape};
use std::sync::Arc;

/// Adds the commands of this file.
pub fn add_to(framework: Framework, store: &Arc<Store>) -> Framework {
    let store = store.clone();
    framework.add(Action::new(Command::slash("point", "Gives you a point"), move |call| point(call, &store)).server_only())
}

fn point(call: &Call, store: &Store) -> Result<(), Error> {
    let user = &call.interaction.user;
    let key = format!("points:{}:{}", call.guild_id()?, user.id);
    let points = store.change(key.as_str(), |old| Value::from_u64(old.as_u64().unwrap_or(0) + 1))?;
    call.say(format!("{} has {}.", escape(user.name()), points.as_u64().unwrap_or(0)).as_str())
}
```

And `commands.rt`:

```rattle
//! All commands. Each topic has a file of its own in `commands/`, with its buttons, menus and forms.

mod points;
pub mod reminders;

use crate::store::Store;
use discord_rt::Framework;
use std::sync::Arc;

pub fn framework(store: &Arc<Store>) -> Framework {
    let framework = Framework::new();
    let framework = points::add_to(framework, store);
    let framework = reminders::add_to(framework, store);
    framework.help("Shows what I can do")
}
```

`reminders` is `pub` there since the clock needs it too. The others stay private.

## What topics share

`run` in `lib.rt` gets what comes from outside, and hands it on. So a test can give the bot a file of its own:

```rattle
pub fn run(client: Client, store: Store) -> Result<(), Error> {
    let store = Arc::new(store);
    let framework = commands::framework(&store);
```

A topic gets only what it uses. No global variables, and no struct with everything in it.

## Tests

Each topic has a file with the same name in `tests/`, and a `mod` line in `tests.rt`. `home()` in `tests.rt` starts the bot in a server with a channel and a member. Give it more there when several topics need it. With a store, it takes a name, so that no two tests share a file:

```rattle
/// Starts the bot. Each test has a Discord and a file of its own.
fn home(test: &str) -> Home {
    let discord = Discord::start();
    let guild_id = discord.add_guild("Home");
    let channel_id = discord.add_channel(guild_id, "general");
    let ann = discord.add_user("ann");
    discord.join(guild_id, ann);
    let client = discord.client(INTENTS);
    // Bazel gives each run of the tests a folder of its own.
    let path = format!("{}/{test}.json", std::env::var("TEST_TMPDIR").unwrap());
    let store = Store::open(path.as_str()).unwrap();
    thread::spawn(move || run(client, store));
    // Commands wait for the bot by themselves, but it would miss an event that comes before that.
    discord.wait_until_online();
    Home { discord, guild_id, channel_id, ann }
}
```

## Rules

- **`main.rt` stays small,** since the tests can't see it.
- **Private unless another file needs it.** Of a topic, that is mostly `add_to`.
- **One topic for each file.** Over some 300 lines, a file has usually become two topics, so look for the second one. Don't cut what belongs together only to reach a number.
- **No files called `utils`, `helpers`, `misc` or `common`.** They become a drawer for everything.
- **No empty files for later,** and no folder before there is something in it.
- **The first line of a file says what it is for,** as `//! ...`.

## A bot with another layout

**Follow the layout that the bot has.** A new command isn't a reason to move the user's files.

If all of it is in one file, and that file is over some 300 lines or gets a third topic, offer once to sort it into this layout. If the user wants that, do it as a step of its own before the new command: move the code without changing what it does, run all old tests, and only then go on. Put it in the plan under **What changes**.
