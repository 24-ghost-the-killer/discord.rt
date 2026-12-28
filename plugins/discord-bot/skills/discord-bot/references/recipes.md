# Tested pieces

All of this compiled and passed tests on the pretend Discord with `v2.1.0`. Change it to fit, and keep what the comments say. [structure.md](structure.md) says in which file each piece goes. [moderating.md](moderating.md) has warnings, timeouts, private messages and filters, and [music.md](music.md) plays files in a call.

Contents: [An option, and a random number](#an-option-and-a-random-number) · [Data that stays](#data-that-stays) · [Something at a later time](#something-at-a-later-time) · [At fixed times](#at-fixed-times) · [A button](#a-button) · [Parts and a menu](#parts-and-a-menu) · [A poll](#a-poll) · [A new member](#a-new-member) · [Another language](#another-language) · [Tests](#tests)

## An option, and a random number

```rattle
let sides = CommandOption::new(OptionKind::Integer, "sides", "How many sides it has. 6 if you leave it out").between(2, 100);
let roll = Action::new(Command::slash("roll", "Rolls a die").option(sides), roll).cooldown(Cooldown::user(Duration::from_secs(60)).uses(3));
```

```rattle
use std::fs::File;
use std::io::Read;

/// A random number from 0 to one below `end`.
fn random_below(end: u64) -> Result<u64, Error> {
    let mut bytes = [0u8; 8];
    if File::open("/dev/urandom").and_then(|mut file| file.read_exact(&mut bytes)).is_err() {
        return Err(Error::Invalid("the system gives no random numbers"));
    }
    Ok(u64::from_le_bytes(bytes) % end.max(1))
}

fn roll(call: &Call) -> Result<(), Error> {
    let sides = call.get::<Option<u64>>("sides")?.unwrap_or(6);
    call.say(format!("You rolled {}.", random_below(sides)? + 1).as_str())
}
```

## Data that stays

Copy `assets/extras/store.rt` of this skill to `src/store.rt`, write `pub mod store;` in `src/lib.rt` (`main.rt` needs it too), and add `"@discord_rt//library/json",` to the `deps` of `bot` in `BUILD.bazel`. `run.sh` gives the bot the folder `data` as `/data`. So `src/main.rt` opens the file, and a test can take another:

```rattle
bot::run(client, bot::store::Store::open("/data/store.json")?)
```

Keep something for each server or member under a key with their ids. To count or add, use `change`, and not `get` and then `change`, or two uses at the same time lose one:

```rattle
fn point(call: &Call, store: &Store) -> Result<(), Error> {
    let user = &call.interaction.user;
    let key = format!("points:{}:{}", call.guild_id()?, user.id);
    let points = store.change(key.as_str(), |old| Value::from_u64(old.as_u64().unwrap_or(0) + 1))?;
    let embed = Embed::new()
        .title("Points")
        .description(format!("{} has {}.", escape(user.name()), points.as_u64().unwrap_or(0)).as_str())
        .color(0x5865f2);
    call.send(&NewMessage::new().embed(embed))
}
```

The commands and the clock share the store in an `Arc`:

```rattle
let for_points = store.clone();
let point = Action::new(Command::slash("point", "Gives you a point"), move |call| point(call, &for_points)).server_only();
```

## Something at a later time

Don't let a command sleep until then: a restart would forget it. Keep it in the store, and let a clock look for what is due. This is `commands/reminders.rt`:

```rattle
use crate::clock::now;

fn remind(call: &Call, store: &Store) -> Result<(), Error> {
    let at = now() + call.get::<u64>("minutes")? * 60;
    let text: String = call.get("text")?;
    let channel_id = call.interaction.channel_id.ok_or(Error::Invalid("there is no channel"))?;
    let new = Value::object()
        .with("at", Value::from_u64(at))
        .with("channel", Value::from_id(channel_id))
        .with("user", Value::from_id(call.interaction.user.id))
        .with("text", Value::from_text(text.as_str()));
    store.change("reminders", |old| {
        let mut all = old.items().to_vec();
        all.push(new);
        Value::Array(all)
    })?;
    call.whisper(format!("I'll remind you {}.", timestamp(at, TimeStyle::Relative)).as_str())
}

/// Sends each reminder whose time has come. A reminder goes from the file first, so that none comes twice.
pub fn send_due(rest: &Rest, store: &Store) -> Result<(), Error> {
    let now = now();
    let is_due = |it: &Value| it.get("at").as_u64().unwrap_or(0) <= now;
    let all = store.get("reminders");
    if !all.items().iter().any(is_due) {
        return Ok(());
    }
    let mut due = Vec::new();
    store.change("reminders", |old| {
        let mut later = Vec::new();
        for it in old.items().iter() {
            if is_due(it) { due.push(it.clone()) } else { later.push(it.clone()) }
        }
        Value::Array(later)
    })?;
    for it in due.iter() {
        let (Some(channel_id), Some(user_id)) = (it.get("channel").as_id(), it.get("user").as_id()) else { continue };
        let text = format!("<@{user_id}> {}", escape(it.get("text").as_text().unwrap_or("")));
        if let Err(error) = rest.send_message(channel_id, &NewMessage::text(text.as_str()).allow_user(user_id)) {
            eprintln!("A reminder didn't arrive: {error}");
        }
    }
    Ok(())
}
```

One thread is the clock, in `clock.rt`:

```rattle
//! What happens at a later time.

use crate::commands::reminders;
use crate::store::Store;
use discord_rt::{Error, Rest};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Seconds since 1970.
pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|it| it.as_secs()).unwrap_or(0)
}

/// Starts the thread that looks for what is due.
pub fn start(rest: Rest, store: Arc<Store>) {
    thread::spawn(move || {
        loop {
            if let Err(error) = tick(&rest, &store) {
                eprintln!("{error}");
            }
            // A test waits 10 seconds for a message, so look more often than that.
            thread::sleep(Duration::from_secs(5));
        }
    });
}

fn tick(rest: &Rest, store: &Store) -> Result<(), Error> {
    reminders::send_due(rest, store)
}
```

And in `lib.rt`:

```rattle
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub fn run(client: Client, store: Store) -> Result<(), Error> {
    let store = Arc::new(store);
    let framework = commands::framework(&store);
    let has_clock = AtomicBool::new(false);
    client.run(move |context, event| {
        // `Ready` comes again after a lost connection, and one clock is enough.
        if matches!(event, Event::Ready(_)) && !has_clock.swap(true, Ordering::SeqCst) {
            clock::start(context.rest.clone(), store.clone());
        }
        if framework.handle(context, event) {
            return;
        }
        if let Err(error) = events::handle(context, event) {
            eprintln!("{error}");
        }
    })
}
```

## At fixed times

The library has no time zones, and the bot's own clock is in UTC. `assets/extras/local_time.rt` of this skill has the local time for countries of the EU, with summer time, and `weekly`, which writes once a week. Copy it to `src/local_time.rt`, change the day, the hour and the text, and call it from the clock above:

```rattle
if let Err(error) = local_time::weekly(rest, store, channel_id, now()) {
    eprintln!("{error}");
}
```

Other parts of the world change to summer time on other days. If the user lives there, look up the rule and test it against `zoneinfo` of Python.

**"Twice a month" can't be a `Cooldown`,** since a restart forgets those. Keep the uses in the store, with the month.

## A button

```rattle
fn show_button(call: &Call) -> Result<(), Error> {
    let button = Component::Button(Button::new(ButtonStyle::Primary, "hello:7", "Press me"));
    call.send(&NewMessage::text("Here it is.").row(vec![button]))
}
```

`Framework::component` takes all buttons whose id starts with that word. What comes after the colon is `call.argument`:

```rattle
let framework = Framework::new()
    .component("hello", |call| call.whisper(format!("You pressed {}.", call.argument).as_str()));
```

**Anyone who sees a button can press it**, also long after. If only one user may, put their id in the button's id and compare it with `call.interaction.user.id`, or hide the message.

## Parts and a menu

`/quote add` and `/quote remove`, where one's own quotes come in a menu and an admin sees all. A command with parts can't be used alone, so there is no plain `/quote`. **Checks and cooldowns are for the whole command** with all its parts. For only one part, check inside its function with `may`.

```rattle
let action = Action::group(Command::slash("quote", "All about quotes"))
    .sub(add, move |call| add_quote(call, &for_add))
    .sub(remove, move |call| choose_quote(call, &for_remove))
    .server_only();
let framework = framework.add(action).component("remove_quote", move |call| remove_quote(call, &for_menu));
```

`add` and `remove` are options of the kind `OptionKind::Subcommand`, which have options of their own.

```rattle
use discord_rt::permissions::MANAGE_GUILD;

/// Whether the one who asked has one of these permissions in this channel.
fn may(call: &Call, permission: u64) -> bool {
    call.interaction.member.as_ref().and_then(|it| it.permissions).unwrap_or(0) & permission != 0
}

fn key(call: &Call) -> Result<String, Error> {
    Ok(format!("quotes:{}", call.guild_id()?))
}

fn add_quote(call: &Call, store: &Store) -> Result<(), Error> {
    let text: String = call.get("text")?;
    let by = Value::from_id(call.interaction.user.id);
    store.change(key(call)?.as_str(), |old| {
        let mut all = old.items().to_vec();
        // The number stays the same when others go.
        let number = all.iter().filter_map(|it| it.get("number").as_u64()).max().unwrap_or(0) + 1;
        all.push(Value::object().with("number", Value::from_u64(number)).with("by", by).with("text", Value::from_text(text.as_str())));
        Value::Array(all)
    })?;
    call.say("Saved.")
}

/// A menu with the quotes that this user may remove. Admins may remove all.
fn choose_quote(call: &Call, store: &Store) -> Result<(), Error> {
    let is_admin = may(call, MANAGE_GUILD);
    let mut menu = Select::texts("remove_quote").placeholder("Which one?");
    let mut count = 0;
    for it in store.get(key(call)?.as_str()).items().iter() {
        // A menu holds 25 at most, and a label 100 letters.
        if count < 25 && (is_admin || it.get("by").as_id() == Some(call.interaction.user.id)) {
            let label: String = it.get("text").as_text().unwrap_or("").chars().take(90).collect();
            menu = menu.option(it.get("number").as_u64().unwrap_or(0).to_string().as_str(), label.as_str());
            count += 1;
        }
    }
    if count == 0 {
        return Err(Error::Say("You have no quotes.".to_string()));
    }
    call.send(&NewMessage::text("Which quote should go?").row(vec![Component::Select(menu)]).hidden())
}

fn remove_quote(call: &Call, store: &Store) -> Result<(), Error> {
    let number = call.interaction.values.first().and_then(|it| it.parse::<u64>().ok());
    let (is_admin, user_id) = (may(call, MANAGE_GUILD), call.interaction.user.id);
    store.change(key(call)?.as_str(), |old| {
        // It checks again who may do it, since the menu came from outside.
        let goes = |it: &Value| it.get("number").as_u64() == number && (is_admin || it.get("by").as_id() == Some(user_id));
        Value::Array(old.items().iter().filter(|it| !goes(it)).cloned().collect())
    })?;
    // This changes the message with the menu, so that nobody chooses twice.
    call.answer(&Reply::Update(NewMessage::text("It's gone.").no_rows()))
}
```

## A poll

One of Discord's own. It has 1 to 10 answers of 55 letters at most.

```rattle
fn film(name: &str) -> CommandOption {
    // An answer of a poll has 55 letters at most.
    CommandOption::new(OptionKind::Text, name, "A film").length(1, 55)
}

/// One of Discord's own polls, which goes on for a day, also while the bot is off.
fn films(call: &Call) -> Result<(), Error> {
    let mut poll = NewPoll::new("Which film?").hours(24);
    for name in ["first", "second", "third"] {
        if let Some(title) = call.get::<Option<String>>(name)? {
            poll = poll.answer(title.as_str());
        }
    }
    call.send(&NewMessage::new().poll(poll))
}
```

## A new member

This needs `intents::GUILD_MEMBERS`, and the switch **Server Members Intent** in the developer portal.

```rattle
/// Greets a new member in the channel with this name, if there is one.
fn welcome(context: &Context, guild_id: u64, user: Option<&discord_rt::User>) -> Result<(), Error> {
    let Some(user) = user else { return Ok(()) };
    let channels = context.rest.guild_channels(guild_id)?;
    let Some(channel) = channels.iter().find(|it| it.name.as_deref() == Some("welcome")) else { return Ok(()) };
    let text = format!("Welcome, <@{}>!", user.id);
    context.rest.send_message(channel.id, &NewMessage::text(text.as_str()).allow_user(user.id))?;
    Ok(())
}
```

## Another language

The library's own texts for users are English, such as "That is too often." and "You need the permission". A bot in another language needs this around its framework. `/help` has its name from the library, and takes a description in any language.

```rattle
/// The library's own texts are English. This gives them in another language, and leaves the bot's own as they are.
pub fn in_danish(framework: Framework) -> Framework {
    framework.on_error(|call, error| {
        let text = match error {
            Error::Say(text) => translated(text.as_str()),
            error => {
                // The user can't do anything about it, so the reason only goes to the terminal.
                eprintln!("/{}: {error}", call.interaction.name);
                "Det gik galt. Prøv igen om lidt.".to_string()
            }
        };
        if let Err(error) = Call::whisper(call, text.as_str()) {
            eprintln!("{error}");
        }
    })
}

fn translated(text: &str) -> String {
    let danish = if text.starts_with("That is too often.") {
        "Det er lidt for tit. Vent et øjeblik."
    } else if text.starts_with("This only works in a server") {
        "Det virker kun på en server."
    } else if text.starts_with("Only the bot's owner") {
        "Det må kun bottens ejer."
    } else if text.starts_with("You need the permission") {
        "Det har du ikke lov til."
    } else if text.starts_with("I need the permission") {
        "Det har jeg ikke lov til. Spørg en admin."
    } else if text.starts_with("The option `") {
        "Du mangler at udfylde noget."
    } else {
        text
    };
    danish.to_string()
}
```

## Tests

```rattle
#[test]
fn everything() {
    let path = path("everything");
    let discord = Discord::start();
    let guild_id = discord.add_guild("Home");
    let channel_id = discord.add_channel(guild_id, "general");
    let door = discord.add_channel(guild_id, "welcome");
    let (ann, bob) = (discord.add_user("ann"), discord.add_user("bob"));
    discord.join(guild_id, ann);
    let (client, store) = (discord.client(INTENTS), Store::open(path.as_str()).unwrap());
    thread::spawn(move || run(client, store));

    let rolled = discord.use_command(channel_id, ann, "roll", &[("sides", Value::from_u64(2))]);
    assert!(["You rolled 1.", "You rolled 2."].contains(&rolled.text()));
    let _ = discord.use_command(channel_id, ann, "point", &[]);
    let _ = discord.use_command(channel_id, ann, "point", &[]);
    let kept = Store::open(path.as_str()).unwrap();
    assert!(kept.get(format!("points:{guild_id}:{ann}").as_str()).as_u64() == Some(2));

    let options = [("minutes", Value::from_u64(0)), ("text", Value::from_text("tea @everyone"))];
    assert!(discord.use_command(channel_id, ann, "remind", &options).is_hidden);
    let reminder = discord.next_message(channel_id);
    assert!(reminder.content.contains("tea"));
    assert!(Store::open(path.as_str()).unwrap().get("reminders").items().is_empty());

    let shown = discord.use_command(channel_id, ann, "role", &[]);
    assert!(discord.click(shown.message.unwrap().id, ann, "hello:7").text() == "You pressed 7.");

    discord.join(guild_id, bob);
    assert!(discord.next_message(door).content == format!("Welcome, <@{bob}>!"));
}
```

Bazel gives each run of the tests a folder of its own in `TEST_TMPDIR`, so keep the store there. To test a reminder with a real limit such as 1 to 10080 minutes, write one that is overdue to the store, and then start the bot. That tests a restart too. **That somebody may not use a command** ends the test, since Discord hides the command from them. So such a test is a `#[should_panic]`. It passes for any other panic too, so keep it short, and have the same steps in a test that works:

```rattle
/// How to test that somebody may not use a command: the pretend Discord ends the test, as Discord hides the command.
#[test]
#[should_panic]
fn members_may_not_use_quiet() {
    let discord = Discord::start();
    let guild_id = discord.add_guild("Home");
    let channel_id = discord.add_channel(guild_id, "general");
    let ann = discord.add_user("ann");
    discord.join(guild_id, ann);
    let (client, store) = (discord.client(INTENTS), Store::open(path("quiet").as_str()).unwrap());
    thread::spawn(move || run(client, store));
    let _ = discord.use_command(channel_id, ann, "quiet", &[("member", Value::from_id(ann))]);
}
```

**When Discord says no:**

```rattle
let body = Value::object().with("code", Value::from_u64(50013)).with("message", Value::from_text("Missing Permissions"));
discord.answer_once("PATCH", format!("/guilds/{guild_id}/members/{ann}").as_str(), 403, body);
```

| Function of `Discord` | What it is for |
|---|---|
| `private_channel(user)` | The channel for private messages, to read with `next_message` |
| `is_silent(channel, time)` | The bot writes nothing there |
| `wait_until(check)` | Anything that takes a moment |
| `member(guild, user)` | What Discord has about a member, such as a timeout |
| `message(id)` | A message, or `None` if it's deleted |
| `suggestions(...)` | What the bot suggests while somebody types |
| `requests()` | Everything that the bot asked Discord for |
| `add_role(guild, name, permissions)` | A role. Each new one is above those before |
