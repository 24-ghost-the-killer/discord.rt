# Commands with less code, and collectors

Both are optional. [GUIDE.md](GUIDE.md) shows commands without them.

## The framework

```rattle
let sides = CommandOption::new(OptionKind::Integer, "sides", "How many sides it has").between(2, 100);
let roll = Action::new(Command::slash("roll", "Rolls a die").option(sides), |call| {
    let sides: u64 = call.get::<Option<u64>>("sides")?.unwrap_or(6);
    call.say(format!("I would roll a die with {sides} sides here.").as_str())
});
let framework = Framework::new().add(roll).help("Shows what I can do");
client.run_framework(framework)?;
```

At the start, it compares the commands with those that Discord has, and only writes them if something changed. **They replace all commands that the bot had.** `in_guild(id)` registers them for one server only. A bot with other commands too takes `registered_by_hand()`, and passes `framework.commands()` and its own to `rest.update_commands`.

A bot that also wants other events calls the framework from its own function:

```rattle
let framework = Framework::new().help("Shows what I can do");
client.run(move |context, event| {
    if framework.handle(context, event) {
        return;
    }
    if let Event::Message(message) = event {
        println!("{}", message.content);
    }
})?;
```

[The moderator bot](../examples/moderator/src/main.rt) is a whole bot like that.

### Answers

`call.say`, `call.whisper` and `call.send` answer. If there was an answer already, they send another message. For anything that takes longer than 3 seconds, call `call.later(is_hidden)` first. `call.answer` takes any `Reply`, such as a form. Don't mix these with `context.rest.answer`, since the call wouldn't know about it.

### Options

`call.get::<T>(name)` gives an option as a `String`, `u64`, `i64`, `f64`, `bool`, `User`, `Member`, `Role`, `Channel` or `Attachment`. If the user left it out, that is an error, but an `Option<T>` is `None`. `.suggest(option, function)` makes suggestions while the user types.

### Who may use it

```rattle
let purge = Action::new(Command::slash("purge", "Deletes messages"), |call| call.say("Done."))
    .needs(permissions::MANAGE_MESSAGES)
    .bot_needs(permissions::MANAGE_MESSAGES)
    .cooldown(Cooldown::user(Duration::from_secs(10)))
    .cooldown(Cooldown::server(Duration::from_secs(60)).uses(10));
```

| Check | What it wants |
|---|---|
| `server_only` | It is used in a server |
| `needs` | The member has these permissions, in a server |
| `bot_needs` | The bot has these permissions in the channel |
| `owner_only` | The user owns the bot, or is an admin or developer of its team. `Framework::owners` names others |
| `cooldown` | It wasn't used too often by a user, in a server or in a channel |

They run in this order, with `Framework::before` ahead of the cooldowns. Whoever may not use it sees why, and nobody else does. **Buttons and forms have no such checks**: anyone who sees a button can press it, so check in the function if that matters. Cooldowns are kept in memory, so a restart forgets them, and each process counts for itself.

### Subcommands, buttons and forms

```rattle
let user = CommandOption::new(OptionKind::User, "user", "For whom").required();
let give = CommandOption::new(OptionKind::Subcommand, "give", "Gives a cookie").option(user);
let framework = Framework::new()
    .add(Action::group(Command::slash("cookie", "All about cookies")).sub(give, |call| {
        let user: User = call.get("user")?;
        call.say(format!("A cookie for {}", user.name()).as_str())
    }))
    .component("eat", |call| call.whisper(format!("You ate cookie {}.", call.argument).as_str()))
    .form("recipe", |call| call.whisper("Thank you!"));
```

The button with the id `eat:7` calls the function for `eat`, and `call.argument` is `7`. `sub_in` adds a subcommand in a group.

### Errors

A function that gives `Err(Error::Say(text))` shows the text to the user, and to nobody else. For any other error, the user only sees that it didn't work, and [the log](GUIDE.md) has the reason. `on_error` takes all of them instead. `after` runs at the end, with the result.

## Collectors

A collector waits for messages, reactions, clicks or a form, without holding a thread. It calls one function for each, and another at the end.

```rattle
let question = rest.send_message(channel_id, &NewMessage::text("What is your favorite color?"))?;
let answers = Collector::messages(question.channel_id, Duration::from_secs(30))
    .filter(|message| message.content.len() < 30)
    .most(5);
context.collect(
    answers,
    |context, message| {
        let _ = context.rest.react(message.channel_id, message.id, &Emoji::unicode("\u{1f44d}"));
    },
    |_, all, reason| println!("{} answers, and it ended with {reason:?}", all.len()),
);
```

- **It ends** when its time is over, when there are enough, when you call `stop` on what `collect` gives, or when the bot stops. The function for the end runs once in each case, after all others are done.
- **Your handler gets the same events too.** `context.is_collected()` says that a collector took this one, and a framework then leaves clicks and forms alone.
- **`from(user_id)`** only takes what comes from one user. Without it, everyone's clicks count.
- Without `most`, it ends after 1000, since it keeps all that it collects.
- Clicks and forms need an answer within 3 seconds, so give it in the first function.
- It leaves out messages of bots and the bot's own reactions. `with_bots()` takes them too.
- The bot needs the intents for what it collects. Clicks and forms need none.
