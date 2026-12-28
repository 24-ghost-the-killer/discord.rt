# Building the bot

Contents: [The project](#the-project) · [Looking things up](#looking-things-up) · [Rattle isn't Rust](#rattle-isnt-rust) · [Rules for the bot's code](#rules-for-the-bots-code) · [Often needed](#often-needed) · [Tests](#tests) · [Intents](#intents) · [Permissions](#permissions) · [Voice](#voice) · [When a build fails](#when-a-build-fails)

## The project

| File | What it is |
|---|---|
| `src/lib.rt` | `INTENTS`, and `run`, which puts the parts together |
| `src/commands.rt`, `src/commands/` | The commands, with one file for each topic |
| `src/events.rt` | What the bot does without a command |
| `src/main.rt` | Reads the token and starts the bot. The tests can't see it, so keep it small |
| `src/tests.rt`, `src/tests/` | The tests, by the same topics |
| `MODULE.bazel` | Names the library and its version |
| `run.sh`, or `run.bat` on Windows | `./run.sh` or `.\run.bat` starts the bot, and `always`, `test`, `build` and `stop` do what they say |
| `data/` | What the bot keeps. The bot sees it as `/data` |
| `.env` | The token. Don't open it |

**[structure.md](structure.md) says where each piece of code goes.** Read it before the first line.

Keep `remove_old_commands` in `events.rt`: a bot whose token was used by another program otherwise shows that program's old commands too. Take it out only if the bot uses `Framework::in_guild`, since it would then remove the bot's own.

The first build takes about 5 minutes. A later one takes 10 to 20 seconds while the build container runs.

## Looking things up

**Never guess the name of a function, a field or a type.** Some seconds after the first `./run.sh build` or `test` has started, the library's source is in the build container, in exactly the version that the bot uses, with an example on every public function. Search it like this, with the bot's name for `NAME`:

```sh
docker exec NAME-build bash -c 'cd /root/.cache/bazel/_bazel_root/*/external/discord_rt+ && grep -rn "pub fn .*ban" library/discord_rt/src | head -20'
```

| Where | What |
|---|---|
| `docs/FRAMEWORK.md` | Commands, options, checks, cooldowns, collectors. **Read this one first** |
| `docs/GUIDE.md` | Events, errors, pings, the token |
| `docs/COMPONENTS.md` | Blocks, buttons, menus and forms |
| `docs/API.md` | Channels, roles, webhooks, polls, and the rest of Discord |
| `docs/CACHE.md` | What the bot knows without asking, and the status |
| `docs/TESTING.md` | The pretend Discord |
| `docs/VOICE.md` | Joining calls and playing files |
| `library/discord_rt/src/framework/`, `message/`, `interaction/`, `component/` | `Call` and `Action`, `NewMessage` and `Embed`, `Command` and `Reply`, `Button` and the other parts |
| `docs/STRUCTURE.md` | A map of the library's files, to find anything else |
| `library/discord_rt/src/generated/` | One function for each endpoint, and its types |
| `examples/moderator/src/main.rt` | A whole bot for moderators |
| `examples/bot/src/` | Every feature, used once |

Rattle's own documentation is beside it, in `external/rattle+/docs`, and its standard library in `external/rattle+/library/std/src`. Before the first build, the same files are at `https://raw.githubusercontent.com/24-ghost-the-killer/discord.rt/v2.1.1/docs/FRAMEWORK.md` and so on.

## Rattle isn't Rust

Most ordinary Rust works. What differs, or surprises:

- **Only the standard library and discord.rt.** There are no crates, no `async`, and no macros such as `serde`'s. Threads do the waiting.
- **A panic ends the whole bot,** and nothing can catch it. So no `unwrap`, `expect` or `panic!` outside of tests. Use `?`, `match` and `unwrap_or`.
- **`list[i]` isn't checked while the bot runs**, since the bot isn't proved. A wrong place reads garbage. Use `.get(i)`, `.first()` and iterators.
- **Arithmetic isn't checked either.** `a - b` below zero wraps to a huge number, and dividing by zero ends the bot. Use `saturating_sub`, `checked_mul` and the like for numbers from users, and look at a divisor first.
- **`mutex.lock()` gives the value at once**, without a `Result`.
- **A struct of your own needs `#[derive(Drop)]`** if it is ever dropped, and a generic function that takes a closure often needs `+ Drop` on it.
- **A string is often wanted as `&str`:** `text.as_str()` helps where the compiler complains about a `String`.
- `#![targets("x86_64-linux")]` belongs at the top of `lib.rt` and `main.rt`, and in no other file.

## Rules for the bot's code

- **Answer within 3 seconds.** For anything that asks Discord first, call `call.later(is_hidden)?` at the start, and then `call.say`.
- **What a user should see as an error is `Err(Error::Say(text))`.** Only they see it. Any other error only says that it didn't work, and the terminal has the reason.
- **Let the framework check who may use a command:** `needs`, `bot_needs`, `server_only`, `owner_only` and `cooldown`. Buttons and forms have no such checks, so check inside their functions.
- **Compare roles yourself.** Discord checks the bot's role and not that of the one who asked. `context.cache.is_above(guild_id, moderator, target)` does it. It needs `intents::GUILD_MEMBERS` and `context.load_members(guild_id)` at `Event::Guild`.
- **Nobody is pinged by default,** also not with `<@id>` in the text. `allow_user` and `allow_role` turn it on for one message. Keep `allow_everyone` for when the user asked for it.
- **Text from users can have formatting in it.** `escape` shows it as typed.
- **Handlers run at the same time on several threads.** Shared data needs a `Mutex`.
- **`Event::Ready` comes again** after a lost connection. Start a clock or anything else only once.
- **Ignore bots** in `Event::Message`, with `message.is_from_bot()`, so that two don't answer each other forever.
- **Never print the token or `to_json` of data from Discord.** `{:?}` hides secrets.

## Often needed

| What | How |
|---|---|
| A member that somebody chose | `call.get::<User>("who")?`, or `Member` for nickname and roles. `Option<User>` if it may be left out |
| A user's name | `user.name()`, inside `escape(...)` in a text |
| What the one who asked may do | `call.interaction.member`, then `permissions` |
| A card | `NewMessage::new().embed(Embed::new().title("..").description("..").color(0x5865f2))`, with `.hidden()` if only they see it. Its text has 4096 letters at most, and a plain message 2000 |
| Write to a user in private | `rest.direct_channel(user_id)?`, then `send_message(channel.id, ..)`. Many don't allow it, so expect an error |
| A time that everybody sees in their own time zone | `timestamp(seconds, TimeStyle::Relative)` |
| A reason in the audit log | `call.rest().because("..")`, and then the call |
| The status | `client.presence(Presence::online().playing("chess"))` |

## Tests

Each test starts its own `Discord::start()`. `use_command`, `click`, `choose` and `submit` wait for the bot's answer and give it, with `text()`, `is_hidden`, `message` and `form`. `next_message(channel_id)` waits for what the bot writes by itself. [recipes.md](recipes.md#tests) has an example.

A user in the tests can't use a command without the permissions for it, as on the real Discord. Give them a role with `add_role` and `give_role`. [recipes.md](recipes.md#tests) shows how to test that somebody may not use it. An option for a member is `Value::from_id(id)`, and others are `Value::from_text`, `Value::from_u64` and so on.

The pretend Discord **doesn't check what the bot may do**, has no rate limits and no files, and takes numbers and texts outside of `between` and `length`. So passing tests don't show that the bot's permissions are right. Tell the user that.

## Intents

Ask for no more than the bot needs. `intents::GUILDS` is always there.

| The bot wants to | It needs | Switch in the portal |
|---|---|---|
| Answer commands, buttons and forms | Nothing more | |
| See members join, leave and change, or compare roles | `GUILD_MEMBERS` | Server Members Intent |
| See that messages are written, changed or deleted | `GUILD_MESSAGES` | |
| Read what they say | `GUILD_MESSAGES` and `MESSAGE_CONTENT` | Message Content Intent |
| See reactions | `GUILD_MESSAGE_REACTIONS` | |
| See bans and the audit log | `GUILD_MODERATION` | |
| Join calls, or see who is in one | `GUILD_VOICE_STATES` | |
| Get direct messages | `DIRECT_MESSAGES` | |
| See who is online | `GUILD_PRESENCES` | Presence Intent |

If a switch is missing, Discord refuses the bot at the start. To know a deleted message's text, the bot also needs `client.cached_messages(1000)`.

## Permissions

Add up the numbers of those that the bot needs, and put the sum in the link. Don't use Administrator: whoever gets the token would then own the server.

| Permission | Number |
|---|---|
| See channels (`VIEW_CHANNEL`) | 1024 |
| Write messages (`SEND_MESSAGES`) | 2048 |
| Write in threads (`SEND_MESSAGES_IN_THREADS`) | 274877906944 |
| Show cards (embeds) (`EMBED_LINKS`) | 16384 |
| Send files (`ATTACH_FILES`) | 32768 |
| Read old messages (`READ_MESSAGE_HISTORY`) | 65536 |
| React (`ADD_REACTIONS`) | 64 |
| Use emojis of other servers (`USE_EXTERNAL_EMOJIS`) | 262144 |
| Delete messages of others (`MANAGE_MESSAGES`) | 8192 |
| Pin messages (`PIN_MESSAGES`) | 2251799813685248 |
| Ping everyone and all roles (`MENTION_EVERYONE`) | 131072 |
| Time out members (`MODERATE_MEMBERS`) | 1099511627776 |
| Kick (`KICK_MEMBERS`) | 2 |
| Ban (`BAN_MEMBERS`) | 4 |
| Give and take roles below its own (`MANAGE_ROLES`) | 268435456 |
| Make and change channels (`MANAGE_CHANNELS`) | 16 |
| Open threads (`CREATE_PUBLIC_THREADS`) | 34359738368 |
| Open private threads (`CREATE_PRIVATE_THREADS`) | 68719476736 |
| Close and delete threads (`MANAGE_THREADS`) | 17179869184 |
| Change nicknames (`MANAGE_NICKNAMES`) | 134217728 |
| Read the audit log (`VIEW_AUDIT_LOG`) | 128 |
| Make webhooks (`MANAGE_WEBHOOKS`) | 536870912 |
| Make polls (`SEND_POLLS`) | 562949953421312 |
| Plan events (`MANAGE_EVENTS`) | 8589934592 |
| Join calls (`CONNECT`) | 1048576 |
| Speak in calls (`SPEAK`) | 2097152 |
| Move members between calls (`MOVE_MEMBERS`) | 16777216 |
| Mute members in calls (`MUTE_MEMBERS`) | 4194304 |

```sh
python3 -c 'print(1024 + 2048 + 16384)'   # see channels, write, and show cards: 19456
```

## Voice

[music.md](music.md) has a tested piece with `/play`, `/skip` and `/stop`, and says what the project needs for it. `docs/VOICE.md` of the library has the rest.

## When a build fails

- Read the first `error:`. The ones after it often come from that one.
- "no method" or "no visible field": the name is wrong. [Look it up](#looking-things-up).
- "Rattle's compiler is missing": https://github.com/24-ghost-the-killer/discord.rt/blob/main/docs/SETUP.md, step 1. It installs a compiler from the internet, so let the user do it, or ask first.
- A test only says "panicked": a failed `assert!` names no line. Print what you compare with `eprintln!` before it.
- A test ends with a line that starts with `discord_mock:`. It says what a real user couldn't have done, or that the bot didn't answer.
- After three tries at the same error without progress, tell the user what doesn't work, and offer another way. Never leave a part of the plan out silently.
