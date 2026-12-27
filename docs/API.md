# Managing servers

Discord's API has some 250 endpoints. The ones that bots use most have functions written by hand, such as `send_message`. 155 more are made from Discord's own description of its API. They all work alike.

## Settings

What a function sends has a type with the same name. `new` takes what Discord requires, and the rest are functions:

```rattle
use discord_rt::types::{ChannelKind, CreateChannel, UpdateChannel};

let settings = CreateChannel::new("news").kind(ChannelKind::GuildText).topic("What is new");
let channel = rest.create_channel(guild_id, &settings)?;
```

An update only changes what it names. To clear something, set it to `Null`, by Discord's own name for it:

```rattle
rest.update_channel(channel.id, &UpdateChannel::new().set("topic", Value::Null))?;
```

What a function looks for has a type that ends with `Query`:

```rattle
let log = rest.audit_log(guild_id, &AuditLogQuery::new().action_type(AuditLogAction::MemberKick).limit(50))?;
```

## Reasons

`because` gives a reason that the server's audit log shows:

```rattle
rest.because("Spam").kick(guild_id, user_id)?;
```

## Long lists

Discord gives long lists in pages. These get one page after the other, up to a number that you give:

```rattle
let messages = rest.all_messages(channel_id, 500)?;
let members = rest.all_members(guild_id, 10000)?;
```

`all_bans`, `all_audit_log`, `all_reactions` and `all_archived_threads` are the others. Each page is a request, and counts toward Discord's limits.

## Pictures and dates

```rattle
let picture = user.avatar_link(256);
let made = timestamp(created_at(user.id), TimeStyle::Date);
```

`guild.icon_link`, `guild.banner_link`, `role.icon_link` and `emoji_link` work like the first. An id says when something was made, and `seconds_of` reads the other times that Discord sends, such as `message.sent_at`.

## Timeouts, polls, webhooks and forums

```rattle
let until = time_after(Duration::from_secs(600));
rest.update_member(guild_id, user_id, &UpdateMember::new().communication_disabled_until(until.as_str()))?;

let poll = NewPoll::new("Pizza or pasta?").answer("Pizza").answer("Pasta").hours(2);
rest.send_message(channel_id, &NewMessage::new().poll(poll))?;

let webhook = rest.create_webhook(channel_id, &CreateWebhook::new("Weather"))?;
if let Some(token) = &webhook.token {
    rest.run_webhook(webhook.id, token.as_str(), &NewMessage::text("Sunny."), &Sender::new())?;
}

rest.create_post(forum_id, "It crashes", &NewMessage::text("How to fix this?"), &[])?;
```

## Values that are new

Discord adds things all the time. An enum gives `Other(number)` for a number that it doesn't know, and an event without a type of its own comes as `Event::Other`.

## What has no function

These endpoints are left out. `Rest::call` reaches those that take JSON.

- What needs a user's own sign-in, or is for games with the Social SDK
- Changing the permissions of single commands, which a bot's token can't do. `command_permissions` reads them
- The widget of a server, for websites
- Lists of users for an invite as a CSV file. `add_invite_targets` does the same without one
- Webhooks in the formats of GitHub and Slack

`codegen/names.json` has the reason for each.
