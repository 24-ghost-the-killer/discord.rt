# Changelog

[docs/STABILITY.md](docs/STABILITY.md) says what can change between versions.

## 1.1.0, not released yet

### Added

- **Messages:** `NewMessage::forward`, `NewMessage::voice`, `sticker`, `silent`, `no_previews`, `spoken`, `ping_author` for replies, and `no_embeds` for edits.
- **Embeds:** `timestamp`, `author_url`, `author_icon` and `footer_icon`.
- **Events:** every event that Discord documents has a type now. The 33 new ones are in the table below.
- **What was there before:** in a handler, `context.old_message()`, `old_messages()`, `old_member()`, `old_role()`, `old_channel()`, `old_guild()` and `old_voice()` give what the cache had before the event changed or removed it.
- **The example bot:** `/testall` runs all its tests and writes a report, and `/messagetest` tries the new messages.

### Fixed

- The example bot's `/survey` had 12 parts in one form, and Discord takes 5. It is three forms now.

### Changed

- **33 events no longer come as `Event::Other`.** A bot that looked for one of these names there still compiles, but has to look for the new type instead:

  | Discord's name | Now |
  |---|---|
  | `RESUMED` | `Event::Resumed` |
  | `USER_UPDATE` | `Event::MeChanged` |
  | `GUILD_EMOJIS_UPDATE` | `Event::EmojisChanged` |
  | `GUILD_STICKERS_UPDATE` | `Event::StickersChanged` |
  | `PRESENCE_UPDATE` | `Event::PresenceChanged` |
  | `THREAD_LIST_SYNC` | `Event::ThreadsSynced` |
  | `THREAD_MEMBER_UPDATE` | `Event::ThreadMemberChanged` |
  | `THREAD_MEMBERS_UPDATE` | `Event::ThreadMembersChanged` |
  | `GUILD_SCHEDULED_EVENT_USER_ADD` | `Event::ScheduledEventUserAdded` |
  | `GUILD_SCHEDULED_EVENT_USER_REMOVE` | `Event::ScheduledEventUserRemoved` |
  | `VOICE_CHANNEL_EFFECT_SEND` | `Event::VoiceEffect` |
  | `VOICE_CHANNEL_STATUS_UPDATE` | `Event::VoiceStatusChanged` |
  | `VOICE_CHANNEL_START_TIME_UPDATE` | `Event::VoiceStartChanged` |
  | `VOICE_SERVER_UPDATE` | `Event::VoiceServer` |
  | `CHANNEL_INFO` | `Event::ChannelInfo` |
  | `GUILD_SOUNDBOARD_SOUND_CREATE` | `Event::SoundCreated` |
  | `GUILD_SOUNDBOARD_SOUND_UPDATE` | `Event::SoundChanged` |
  | `GUILD_SOUNDBOARD_SOUND_DELETE` | `Event::SoundDeleted` |
  | `GUILD_SOUNDBOARD_SOUNDS_UPDATE` | `Event::SoundsChanged` |
  | `SOUNDBOARD_SOUNDS` | `Event::SoundsLoaded` |
  | `AUTO_MODERATION_RULE_CREATE` | `Event::AutoModRuleCreated` |
  | `AUTO_MODERATION_RULE_UPDATE` | `Event::AutoModRuleChanged` |
  | `AUTO_MODERATION_RULE_DELETE` | `Event::AutoModRuleDeleted` |
  | `WEBHOOKS_UPDATE` | `Event::WebhooksChanged` |
  | `GUILD_INTEGRATIONS_UPDATE` | `Event::IntegrationsChanged` |
  | `INTEGRATION_CREATE` | `Event::IntegrationCreated` |
  | `INTEGRATION_UPDATE` | `Event::IntegrationChanged` |
  | `INTEGRATION_DELETE` | `Event::IntegrationDeleted` |
  | `APPLICATION_COMMAND_PERMISSIONS_UPDATE` | `Event::CommandPermissionsChanged` |
  | `SUBSCRIPTION_CREATE` | `Event::SubscriptionCreated` |
  | `SUBSCRIPTION_UPDATE` | `Event::SubscriptionChanged` |
  | `SUBSCRIPTION_DELETE` | `Event::SubscriptionDeleted` |
  | `RATE_LIMITED` | `Event::RateLimited` |

- `Cache::me` follows changes to the bot's own user.
- The library refuses a form without parts, or with more than 5, before it sends it. Discord refused those anyway.
- The library refuses a message with both blocks and a poll before it sends it. Discord refused that anyway.

## 1.0.1

### Fixed

- **Interactions have workers of their own.** Before, four handlers that waited for a rate limit held up everything, so commands and buttons missed Discord's 3 seconds. Now 16 workers handle interactions, and 4 handle the other events. `Client::workers` and `Client::interaction_workers` change that.
- **The queue of events has a limit.** Before, slow handlers could fill the memory. Now 10000 events of each shard may wait, and 1000 interactions. `Client::queued_events` changes the first. If there is no room, the newest event is lost, the terminal says so, and the handler gets the new `Event::Lost`. The cache still learns from every event.
- **Answers to interactions are sent again** if the connection breaks or Discord has a problem, until the 3 seconds are over. If Discord then says that it has the answer already, that counts as success. Follow-ups aren't sent again, since they could show twice.
- **Never over 50 requests in any second.** Before, almost 100 could go out around the edge of a second. The same mistake was in the count of refused requests, for which Discord bans an address. A request also waits for its connection first now, and is counted after that.
- **`{:?}` hides secrets in data from Discord**, such as in `Event::Other` and `raw`: tokens, session ids and the addresses of webhooks. `to_json` still gives the real text.
- A request is sent again if no connection could be opened, whatever it does. Nothing was sent then, so that is safe.
- `toolchain/bootstrap.sh`, which `install.sh` spoke of, exists now. It builds the compiler from its source.

### Added

- `requests_per_second` on `Client` and `Rest`, for bots that Discord gave a higher limit.
- `Value::to_log`, which is `to_json` with the secrets hidden.
- [HOSTING.md](docs/HOSTING.md) shows how to restart a bot after a crash, with systemd and Docker.
- [PARITY.md](docs/PARITY.md) compares the library with everything that Discord offers.
- [SECURITY.md](SECURITY.md) and [CONTRIBUTING.md](CONTRIBUTING.md).
- A warning in the terminal if an interaction waited over 2 seconds for a worker.
- The guide says how to use the library from a project of its own, and `tests/outside` is one.
- GitHub runs the tests on each push and pull request, and the proofs once a week.

### Changed

- The guide recommends stunnel for the encryption, until an expert has reviewed this library's own. Nothing changes in the library.

### Good to know

- Up to 20 handlers run at once now, and not 4. That matters if they share something without a `Mutex`.
- A panic in a handler ends the whole bot, as before. The guide says so now.

## 1.0.0

The first stable version: the gateway, REST, slash commands and other interactions, Components V2, models and functions for the rest of the bot API, a cache, permissions and shards. There is no voice.
