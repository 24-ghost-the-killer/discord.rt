# Cache, permissions, shards and presence

## Cache

`context.cache` has what the bot knows without asking Discord. It takes no requests, so it is fast and has no rate limit.

```rattle
if let Some(guild) = context.cache.guild(guild_id) {
    println!("{} has {} channels", guild.name, guild.channels.len());
}
```

| What | Which intent |
|---|---|
| Servers, channels, threads and roles | `GUILDS` |
| The bot itself in each server | `GUILDS` |
| Other members | `GUILD_MEMBERS`, and `context.load_members(guild_id)` to get all of them |
| Who is in voice | `GUILD_VOICE_STATES` |
| The newest messages | `GUILD_MESSAGES`, and `client.cached_messages(1000)` |

What the cache doesn't know is `None`. That doesn't mean that it doesn't exist, so ask `context.rest` then. After a new session, which `Event::Ready` announces, the cache forgets other members, since it may have missed changes.

It keeps at most 100000 members. `client.cached_members(5000)` changes that.

## Permissions

```rattle
use discord_rt::permissions::{self, MANAGE_MESSAGES};

let have = context.permissions(message.channel_id, author.id)?;
if !permissions::allows(have, MANAGE_MESSAGES) {
    context.rest.reply(message, &NewMessage::text("You can't do that."))?;
}
```

It counts roles, the channel's special permissions, threads and timeouts. It uses the cache, and asks Discord only for what is missing there. `cache.permissions` is the same with no requests, and gives `None` if something is missing. For a channel that the bot can't see, Discord hides the special permissions, so nobody else's are known there.

An interaction needs none of this: Discord sends what its user may do, as `member.permissions`.

Before a bot kicks or bans, `cache.is_above(guild_id, bot_id, user_id)` tells whether Discord will let it.

## Asking for more

`context.load_members(guild_id)` gets all members of a server. For fewer, there are two others, which don't need the intent `GUILD_MEMBERS`:

```rattle
let request = context.find_members(guild_id, "ann", 10)?;
println!("The answer to {request} comes as Event::MembersLoaded");
```

`context.ask_for_members(guild_id, &ids)` takes up to 100 ids. The events have the same `request`, and `not_found` has the ids that aren't in the server. `context.load_sounds(&[guild_id])` and `context.load_channel_info(guild_id)` bring an `Event::SoundsLoaded` and an `Event::ChannelInfo`.

## Shards

A shard is one connection, which gets the events of some of the servers. Discord wants more than one from a bot in more than 2500 servers. The bot asks Discord how many it should have, and starts them by itself, no faster than Discord allows. A small bot has one.

A bot can also run as several processes. Each has to have the same total, and the next one may start only when the one before has all its shards online:

```rattle
let client = Client::new(token, intents::GUILDS).shards(0..4, 8);
```

Each process has its own cache, and counts Discord's rate limits on its own.

## Presence

```rattle
let client = Client::new(token, intents::GUILDS).presence(Presence::online().watching("the logs"));
```

`context.set_presence(&Presence::idle().saying("Back at noon"))` changes it later.

What others do comes as `Event::PresenceChanged`. The cache only keeps it if you say how much, since presences change all the time:

```rattle
let wanted = intents::GUILDS | intents::GUILD_PRESENCES;
Client::new(token, wanted).cached_presences(5000).run(|context, event| {
    if let Event::PresenceChanged(new) = event {
        let was_online = context.old_presence().is_some();
        let count = context.cache.presences(new.guild_id.unwrap_or(0)).len();
        println!("{} was online before: {was_online}. Now {count} are.", new.user_id);
    }
})?;
```

`GUILD_PRESENCES` has to be turned on in the developer portal. Only those who are online are kept, so `None` means that somebody is offline, or that the bot doesn't know.
