# What the library covers

This compares version 1.0.1 with what Discord offers a bot. It was checked on 27 December 2026 against:

- Discord's [OpenAPI file](https://github.com/discord/discord-api-spec), which has the same 250 endpoints as our copy
- Discord's [list of Gateway events](https://discord.com/developers/docs/events/gateway-events)
- [discord.js](https://discord.js.org) 14.29.0

**Nothing is out of reach.** `rest.call` takes any endpoint, `Event::Other` brings any event, and `raw` has every field. This page is about what has a function or a type of its own.

## Endpoints

| How many | What |
|---|---|
| 197 | Have a function |
| 5 | Come in 1.1 |
| 48 | Are left out |

**In 1.1:**

- Reading the answer to an interaction. Until then, `edit_answer` gives it back too
- Reading one command, for all servers or for one. `commands` reads all of them
- Reading who may use a command, for one command or all

**Left out:**

| How many | What | Why |
|---|---|---|
| 20 | Lobbies, the Social SDK and accounts from games | For games, not for bots |
| 13 | Signing in users, linked roles, group messages, and changing who may use a command | They need a user's own sign-in, and not the bot's token. The code flow and linked roles are planned for 1.4 |
| 3 | The old endpoints for pins | Discord replaced them, and the library has the new ones |
| 2 | Webhooks in the format of GitHub and Slack | For those programs. `run_webhook` does the same |
| 2 | The widget of a server | For websites |
| 2 | Invites for certain users, as a CSV file | `add_invite_targets` takes a list |
| 2 | Reading and changing the application by its id | The same as `application` and `update_application` |
| 2 | The address of the gateway | The client asks for it by itself |
| 2 | Activities | A bot doesn't run one. The answer that launches an Activity is planned for 1.3 |

## Events

The library has a type for 46 events. These 33 come as `Event::Other` with all their data, and get types in 1.1:

- **AutoMod:** rules created, changed and deleted
- **Servers:** emojis, stickers, integrations and webhooks changed
- **Threads:** the list of threads, and who is in one
- **Planned events:** somebody is interested, or not any more
- **Sounds:** created, changed and deleted, and the list of them
- **Voice:** effects, a channel's status and start time, and the address of a voice server
- **People:** presence, and changes to the bot's own user
- **Integrations and subscriptions:** created, changed and deleted
- **The rest:** resumed, limited, channel info, and who may use a command

## What a bot can ask over the gateway

| Request | |
|---|---|
| Presence, and all members of a server | Yes |
| Members by name or id, sounds, channel info | 1.3 |
| Joining a voice channel | With voice, in 2.0 |

## Next to discord.js

| discord.js has | Here |
|---|---|
| Slash commands, menus, buttons, selects, forms, Components V2 | Yes |
| A cache for servers, channels, roles, members, voice states and messages | Yes |
| A cache for presences | 1.3 |
| The old value of something that changed | 1.1 |
| Permissions of a member in a channel | Yes |
| Shards in one process or several | Yes, but the bot starts its processes itself |
| Latency, events for each shard, and a way to replace the log | 1.1 |
| Forwarding, stickers in messages, silent messages, voice messages | 1.1 |
| Links to pictures, timestamps, markdown helpers | 1.1 |
| Collectors for messages, reactions and components | 1.2 |
| A check of limits before sending | In part. The rest comes in 1.3 |
| Voice | 2.0 |
| Commands in files that load themselves | No. discord.js only has a guide for it. A framework comes in 1.2 |

## Never

User accounts that act as bots. Discord forbids them.
