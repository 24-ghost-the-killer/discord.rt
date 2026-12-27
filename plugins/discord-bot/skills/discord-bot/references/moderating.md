# Moderating

Tested on the pretend Discord with `v2.1.0`. The library also has a whole bot like this in `examples/moderator/src/main.rt`, with the reason of a moderator in the audit log. That one uses `in_guild`, so don't mix it with `remove_old_commands`.

## Who may do it to whom

Discord hides a command from those without the permission in `needs`, and the framework checks it again. But **nobody checks whether the member has a higher role than the moderator**, so do that yourself:

```rattle
match call.context.cache.is_above(call.guild_id()?, call.interaction.user.id, user_id) {
    Some(true) => Ok(()),
    Some(false) => Err(Error::Say("Your highest role isn't above theirs.".to_string())),
    None => Err(Error::Say("I don't know them, or not yet. Try again in a moment.".to_string())),
}
```

It needs `intents::GUILD_MEMBERS`, and `context.load_members(guild.id)?` at `Event::Guild`.

The framework has no check for a role. This is one, and permissions are better where they fit, since Discord can hide the command then:

```rattle
/// Whether the one who asked has a role with this name. The framework only checks permissions.
fn has_role(call: &Call, name: &str) -> Result<bool, Error> {
    let guild_id = call.guild_id()?;
    let roles = call.interaction.member.as_ref().map(|it| it.roles.clone()).unwrap_or(Vec::new());
    Ok(roles.iter().any(|id| call.context.cache.role(guild_id, *id).is_some_and(|role| role.name.as_str() == name)))
}
```

```rattle
fn party(call: &Call) -> Result<(), Error> {
    if !has_role(call, "Party")? {
        return Err(Error::Say("Only those with the role Party may do that.".to_string()));
    }
    call.say("Party!")
}
```

## A timeout, and a private message

The bot needs the permission `MODERATE_MEMBERS`, and its own role has to be above the member's. Discord allows 28 days at most.

```rattle
use discord_rt::types::UpdateMember;

/// Writes to a user in private, and says whether it arrived. Many people don't allow it.
fn tell(rest: &Rest, user_id: u64, text: &str) -> bool {
    let sent = rest.direct_channel(user_id).and_then(|channel| rest.send_message(channel.id, &NewMessage::text(text)));
    sent.is_ok()
}

fn quiet(call: &Call) -> Result<(), Error> {
    call.later(true)?;
    let user: User = call.get("member")?;
    let until = time_after(Duration::from_secs(60 * 60));
    let settings = UpdateMember::new().communication_disabled_until(until.as_str());
    // The audit log shows this as the reason.
    let rest = call.rest().because(format!("Asked for by {}", call.interaction.user.username).as_str());
    if let Err(error) = rest.update_member(call.guild_id()?, user.id, &settings) {
        eprintln!("{error}");
        return Err(Error::Say("I may not do that. Is my role above theirs?".to_string()));
    }
    let arrived = tell(call.rest(), user.id, "You can't write for an hour.");
    let more = if arrived { "" } else { " I couldn't write to them." };
    call.say(format!("{} is quiet for an hour.{more}", escape(user.name())).as_str())
}
```

`call.rest().kick(guild_id, user_id)` and `call.rest().ban(guild_id, user_id, 0)` go the same way. Write to the member **before** a kick or a ban, since the bot can't reach them after it.

## A log channel

Find it by its name as [a new member](recipes.md#a-new-member) does, or let admins choose it with a command and keep its id in the store. If writing there fails, what the moderator did still counts, so don't stop with `?`. Say it in the answer.

## Slow mode

```rattle
use discord_rt::types::UpdateChannel;

fn slowmode(call: &Call) -> Result<(), Error> {
    let seconds: u64 = call.get("seconds")?;
    let channel_id = call.interaction.channel_id.ok_or(Error::Invalid("there is no channel"))?;
    call.rest().update_channel(channel_id, &UpdateChannel::new().rate_limit_per_user(seconds))?;
    call.say(format!("One message every {seconds} seconds.").as_str())
}
```

The bot needs `MANAGE_CHANNELS` for it. Turning it off by itself later is [something at a later time](recipes.md#something-at-a-later-time).

## Words and links

For `Event::Message` and `Event::MessageEdited`, or people get around it by editing. It needs `intents::GUILD_MESSAGES` and `intents::MESSAGE_CONTENT` with its switch, and the permission `MANAGE_MESSAGES`.

```rattle
/// Deletes a message with an invitation to another server, unless a moderator wrote it. Call it for `Event::Message` and
/// `Event::MessageEdited`.
pub fn check_invites(context: &Context, message: &Message) -> Result<(), Error> {
    let (Some(guild_id), Some(author)) = (message.guild_id, message.author.as_ref()) else { return Ok(()) };
    let text = message.content.to_lowercase();
    let has_invite = ["discord.gg/", "discord.com/invite/", "discordapp.com/invite/"].iter().any(|it| text.contains(*it));
    if message.is_from_bot() || !has_invite {
        return Ok(());
    }
    let member = context.rest.member(guild_id, author.id)?;
    let may = context.cache.permissions_of(message.channel_id, author.id, &member).unwrap_or(0);
    if may & MANAGE_MESSAGES != 0 {
        return Ok(());
    }
    context.rest.delete_message(message.channel_id, message.id)?;
    let text = format!("<@{}>, no invitations here, please.", author.id);
    context.rest.send_message(message.channel_id, &NewMessage::text(text.as_str()).allow_user(author.id))?;
    Ok(())
}
```
