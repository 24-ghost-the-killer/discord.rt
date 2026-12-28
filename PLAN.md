# Plan: complete discord.rt, 1.0.1 to 2.0

**The files have a new layout** since 28 December 2026: topics have folders, and nothing else changed. [docs/STRUCTURE.md](docs/STRUCTURE.md) is the map. All later work uses it, whichever version it is for. Versions 1.1 to 2.1 were finished before that, so older names of files below, such as `api.rt` or `build.rt`, are those of then.

**Status:** 1.0.1 is on `main` with the tags `v1.0.0` and `v1.0.1`. The release page on GitHub needs the user's click, since `gh` isn't installed.

**1.1 is done on `version-1.1`, and not released.** 109 library tests, all doctests and the examples pass, and `/testall` passes with 279 checks against the pretend Discord. On the real Discord, `/testall` passed with 207 checks at 230c554; `/datatest`, the 33 new events, old values, signals and compression haven't been tried there. The memory of a message is about 10 KB, half of it `raw`. Pushing and releasing wait for the user.

**1.2 is done on `version-1.2`, and not released.** 122 library tests pass, and `/testall` passes with 291 checks against the pretend Discord. On the real Discord, nothing of it was tried yet: `/testall`, `/vote`, `/cookie`, `/owner` and the moderator bot.

**1.3 is done on `version-1.3`, and not released.** 131 library tests pass, and `/testall` passes with 312 checks against the pretend Discord. On the real Discord, `/datatest` will also show whether the limits are right, such as how Discord counts emojis. An Activity and the presence cache can't be tested by the example bot, since they need an app with Activities and one more intent.

**1.4 is done on `version-1.4`, and not released.** 148 library tests, 4 of the mock, 3 of the website, Wycheproof, the fuzz tests and all doctests pass. AES-128-GCM is skipped, and `TLS.md` says why. Nobody has tried HTTP interactions, signing in, linked roles and webhook events with the real Discord. They need a public address with HTTPS and the app's secret. `toolchain/new_bot.sh` names the tag of the version in `MODULE.bazel`, so without `--local` it only works once that is released. The website is only made here. Putting it on GitHub Pages needs the user's yes.

**2.0 is in progress on `version-2.0`.** The user chose to build voice all in Rattle, after `docs/VOICE_PLAN.md` had recommended a helper program. The steps:

1. **Encryption**, done and proved: AES-128-GCM, XChaCha20-Poly1305, and secret keys on P-256, with Wycheproof's cases.
2. **MLS**, done and proved: `library/mls`, only what DAVE uses. `//tests/mls` runs the official cases of the MLS working group, which Bazel fetches because they have no license, and pretend calls in which members come and go.
3. **DAVE**, done and proved: `library/dave` has the frames, the keys, and which message comes when. `//tests/dave` runs whole calls with a pretend voice server.
4. **The voice gateway and UDP**, done: `library/voice` has the steps, the packets and the Ogg files, and is proved. `library/discord_voice` has the connections and threads, and isn't. `discord_mock` has a voice server, and `//tests/calls` runs whole calls with it.
5. **Playing files** in Opus, done, with a queue, pause, skip, stop and events. On 27 December 2026 the user ran `/voicetest` on the real Discord, and its 14 checks passed: the bot joined, the call was encrypted, and both tunes ran to their end. The user heard both tunes, and the privacy code in Discord's app was the same as the bot's. `/testall` passed there too, with 324 checks at 324abab.

**2.1 is in progress on `version-2.1`,** all in Rattle again. The user said go on 27 December 2026.

1. **Opus**, done and proved: `library/opus` unpacks all kinds of packets and packs those for music. The samples and the packets were compared with the fixed-point reference of RFC 6716 with RFC 8251, and are the same: 300 streams, 90 more with spare copies, with losses of three kinds, and 160 ways to pack. `//tests/opus` keeps small ones of these. The official test vectors (71 MB) weren't tried.
2. **Volume, mixing and sound from the bot's own code**, done. Files that need no change still go out as they are.
3. **Listening**, done, only to users whom the bot's code names. How to ask for one user's sound (opcode 15 with the number of that sound) isn't in Discord's documents, but it works there: `/listentest` of the example bot passed on the real Discord.
4. **MP3 files**, done and proved: `library/mp3` unpacks them and makes 48000 samples a second. The numbers of the standard's tables come from minimp3 (CC0), and the rest is written here. It was compared with Apple's `afconvert`: 32 real files, and 162 that a script made from chance numbers to use everything the format has. All real ones and 156 of the others are the same but for rounding. The other 6 have places between left and right for MPEG 2 that are extremely quiet on one side (an odd `scalefac_compress`, with places of 5 bits). There the formula of the standard is used, and Apple does something else. `//tests/mp3` keeps 34 of these files, with samples of Apple's. "Free format" is left out.

On 27 December 2026 the user ran the example bot at d49cd5e on the real Discord: `/testall` passed with 324 checks, `/voicetest` with 21, and `/listentest` with 14. The user then approved the release: 2.1.0 went to `main` with the tag `v2.1.0`, and has 1.1 to 2.0 in it.

**Baseline:** 68 of 68 library tests pass here. Your push started the CI on GitHub, and all of it passed in under 3 minutes: tests, examples, bots, generated code and the outside project.

## Your 1.0.1 list, checked in the code
- **Done, nothing left:** 2 (own workers for interactions), 7 (`bootstrap.sh`), 8 (CI) and 9 (use from another project).
- **Done, please confirm the choice:** 3 (queue limit). A full queue loses the newest event, warns, and tells the handler with `Event::Lost`. The shard never waits for the queue, so heartbeats go on.
- **Partly done:** 1 (changelog is there, `main` can move forward), 10 (the guide explains panics, `HOSTING.md` is missing), 11 (stunnel is recommended, and `TLS.md` says that it works with the real Discord).
- **Confirmed and open:** 4, 5, 6 and 12.
- **One more that I found:** the count of refused requests has the same flaw as the global limit. Around a window's edge it allows up to 18,000 in 10 minutes, and Discord bans an address at 10,000.
- **A correction:** my last plan said that Rattle has no UDP. It does (`std::net::UdpSocket`). That matters for voice.

## Version 1.0.1: what is left

**Item 4: answers to interactions**
- `Rest::answer` tries again after a broken connection or a 5xx, until 3 seconds after the interaction arrived. Each try only gets the time that is left, not the usual 30 seconds.
- Code 40060 (already acknowledged) counts as success only on a retry, and only if an earlier try may have reached Discord. On a first try it stays an error.
- Follow-ups have no nonce in Discord's docs, so a retry could show them twice. I only retry when the connection never opened, since nothing was sent then. That is safe for every POST, so all of them get it.
- **Tests:** the mock cuts the connection before, during and after the answer.

**Item 5: rate limit**
- `Window` remembers when each of its last requests went out, and lets old ones go one by one. So no stretch of one second has more than 50. `count` still decides every request, and its proof stays as it is.
- The global window is 1.05 seconds long, because requests don't take equally long to leave.
- The count of refused requests uses the same code.
- New: `Client::requests_per_second(n)`, and the same on `Rest`, for bots that Discord gave more. The default is 50.
- **Test:** thousands of random times, and no second may have more than the limit.

**Item 6: secrets in `{:?}`**
- I fix it where values are printed, so it covers `Event::Other` and every `raw` too. Hidden: `token`, names that end with `_token`, `session_id`, `client_secret`, `secret_key`, and webhook links with a token in them. `to_json` still gives the real text.
- This touches the proved `json` crate, so I check its proof again.

**Items 1, 10, 11 and 12, and parity**
- `docs/HOSTING.md`: restart rules for Docker and systemd, with a limit on tries. Else a wrong token would log in again and again.
- `SECURITY.md` and `CONTRIBUTING.md`.
- `docs/PARITY.md`: Discord's OpenAPI file, the list of Gateway events and discord.js, each with what we have, what is planned for which version, and why something is skipped.
- `STABILITY.md` gets one more rule: end a struct pattern with `..`, since models get new fields.

## Version 1.1: messages, events and data

**Messages**
- `forward(channel, message)`, `sticker(id)`, `silent()`, `no_previews()`, `spoken()`, `voice(ogg, seconds, waveform)`, `no_embeds()` in an edit, and `ping_author()` in a reply. Mixtures that Discord refuses give an error before sending.
- **Embed:** `timestamp`, `footer_icon`, `author_icon`, `author_url`, in any order.

**Events**
- Types for all 33 documented events that now come as `Event::Other`. The voice server's token is a `Secret`. The changelog lists every name that moves.

**Old values, without breaking a bot**
- New fields in events would break patterns in existing bots. So the old value comes with the `Context`, which each handler call gets for itself: `context.old_message()`, `old_messages()`, `old_member()`, `old_role()`, `old_channel()`, `old_guild()` and `old_voice()`.
- Each is `None` if the cache didn't know it. The cache hands them over while it learns, so they can't mix with a later event.
- Deleted messages also stay in the cache as they do now, since `examples/moderator` and maybe other bots use that.

**Data**
- **Interaction:** `raw` (with the token taken out, not only hidden), `entitlements`, `place`, `installed_by`, `server_language`, `channel` and `max_file_size`.
- **Models:** typed fields for what is now only in `raw`, such as times, flags, embeds, reactions and references of a message, a member's timeout, avatars, a channel's position and slowmode, a role's color, a server's features, and a file's type and size. I measure the memory per event again after that.
- `Command::installed_on(...)` for apps that users install for themselves.
- Five endpoints that `PARITY.md` found missing: reading an answer, reading one command, and reading who may use a command.

**Helpers**
- Links to pictures, `created_at(id)`, all 9 timestamp styles, `bold`, `code_block`, `spoiler`, `escape`.
- Pagination: `all_messages`, `all_members`, `all_bans`, `all_audit_log`, `all_reactions` and `all_archived_threads`, each with a maximum count.

**Running**
- `Client::logger(...)` with levels. The default stays stderr. A test checks that no token gets there.
- `context.latency(shard)`.
- **Clean stop:** Rattle allows it, if it is set up before the first thread starts. So it is an option, `Client::stops_on_signals()`, with a clear error if it comes too late. A second Ctrl-C ends the bot at once.
- **Compression:** possible for single payloads with Rattle's proved zlib example, which I tried. `zlib-stream` needs state between messages, which the example lacks, so I skip that. Off by default.

## Outline of the rest

**1.2 Collectors and commands**
- Collectors call functions instead of waiting, so they hold no worker. One timer thread ends them, with a reason.
- The framework is given to `client.run`, or called from a handler. It compares commands with Discord's list and only writes if they differ. Typed options work as `call.get::<u64>("minutes")?`, since Rattle has no procedural macros.

**1.3 Complete the API**
- New functions for decimal numbers beside the old ones, checks of Discord's limits that name the wrong part, more Gateway requests, a presence cache that is off by default, and the answer that launches an Activity.

**1.4 Security, large bots and tools**
- **AES-128-GCM:** Rattle's assembly has no AES instructions, and Rattle promises nothing about timing. It could work without secret lookups, but I couldn't show that it is constant time. By your rule I expect to skip it. Discord takes the ChaCha20 cipher that we have.
- **HTTP interactions:** we have SHA-512 but not Ed25519, so I write its check in Rattle, with Discord's and the RFC's cases.
- This version is large, so I'd split it: security first, then tools.

**2.0 Voice**
- At first only `docs/VOICE_PLAN.md`. Then the user chose all Rattle, and the steps are at the top.

## How it goes on
- On 27 December 2026 the user asked for 1.2, 1.3, 1.4 and 2.0 without a stop in between. Pushes, merges, tags and releases still need a yes each time. For 2.0, `docs/VOICE_PLAN.md` comes first, and the user chooses between all Rattle and a helper program before any voice code.
- Before that, the rule was: after 1.0.1 and after each later version I report and wait for you. This file keeps the status between sessions.
- The Mac was short of memory during my last tests. I run heavy checks one after another, and let GitHub do the full run when you allow a push.

## Questions for you
1. **Did you run `/selftest` without a tunnel?** Answered: yes, with no tunnel. `TLS.md` says so now.
2. **How should people report security problems?** I recommend GitHub's private reports. You would turn them on in the repository's settings, under Security.
3. **Should 059e61b get the tag `v1.0.0`?** I recommend it, so that the changelog has something to compare with.
4. **Is the `Context` right for old values?** The other way would be new events beside the old ones, but then handlers would get each change twice.
