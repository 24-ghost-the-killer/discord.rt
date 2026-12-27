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
