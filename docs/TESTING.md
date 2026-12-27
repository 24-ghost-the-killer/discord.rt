# Testing a bot

`discord_mock` is a pretend Discord. A test starts one, puts servers, channels and users on it, runs the bot there, and does what users do. It needs no token and no internet.

A project that `toolchain/new_bot.sh` made has it already, with a first test in `src/tests.rt`. In another one, add it to the crate with your bot:

```
rattle_library(
    name = "bot",
    ...
    test_deps = ["@discord_rt//library/discord_mock"],
)
```

## A test

```rattle
use discord_mock::Discord;

fn framework() -> Framework {
    Framework::new().add(Action::new(Command::slash("ping", "Says pong"), |call| call.say("Pong!")))
}

#[test]
fn says_pong() {
    let discord = Discord::start();
    let guild_id = discord.add_guild("Home");
    let channel_id = discord.add_channel(guild_id, "general");
    let ann = discord.add_user("ann");
    discord.join(guild_id, ann);
    let client = discord.client(intents::GUILDS);
    std::thread::spawn(move || client.run_framework(framework()));

    let answer = discord.use_command(channel_id, ann, "ping", &[]);
    assert!(answer.text() == "Pong!" && !answer.is_hidden);
}
```

So the bot has to take its `Client` from outside, or at least its commands or its handler, as `framework()` here.

## What users do

| Function | What happens |
|---|---|
| `say` | A user writes a message |
| `react` | A user reacts |
| `use_command`, `use_on_message`, `use_on_user` | A user uses a command, and the bot answers |
| `suggestions` | A user types, and the bot suggests |
| `click`, `choose` | A user presses a button or chooses in a menu |
| `add_voice_channel`, `enter_voice`, `heard` | Voice. [VOICE.md](VOICE.md#tests) shows it |
| `submit` | A user sends a form |
| `join`, `leave`, `give_role` | Members change |

Those for commands, clicks and forms wait for the bot's answer and give it. If the bot says first that it is thinking, they wait for what comes then. For all others, `next_message` waits for what the bot writes, `is_silent` checks that it writes nothing, and `wait_until` waits for anything else.

What a real user can't do ends the test, such as using a command without the permissions for it, leaving out an option that is needed, or clicking a disabled button. So does a bot that says nothing for 10 seconds. The test's output then has a line that starts with `discord_mock:` and says why.

## Errors and other endpoints

```rattle
use discord_mock::Discord;

fn check(discord: &Discord, guild_id: u64, channel_id: u64, ann: u64, bob: u64) {
    // The next ban fails.
    let body = Value::object().with("code", Value::from_u64(50013)).with("message", Value::from_text("Missing Permissions"));
    discord.answer_once("PUT", format!("/guilds/{guild_id}/bans/{bob}").as_str(), 403, body);
    let answer = discord.use_command(channel_id, ann, "ban", &[("who", Value::from_id(bob))]);
    assert!(answer.is_hidden && !discord.is_banned(guild_id, bob));
}
```

`answer_with` does the same from then on, also for endpoints that the mock doesn't know. `requests` has everything that the bot asked for, with `is_known` for whether there was an answer. `send_event` sends any event, and `break_connection` breaks the bot's connection.

## What it isn't

A test that passes here can still fail at Discord:

- It doesn't check what the **bot** may do. A bot without `BAN_MEMBERS` can ban here.
- Its checks of messages, commands and forms are few. The library checks most limits itself before it sends.
- There are no rate limits, and no files to download. A user can't give a file to a command.
- It sends events for what it knows, and nothing for what `answer_with` answers.

So try a new version of your bot in a server for tests too. For the same reason, this library is also tested against Discord's own description of its API, and the bot in [examples/bot](../examples/bot) tests it at the real one.
