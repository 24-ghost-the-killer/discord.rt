# Plan: discord.rt 1.0.1, 1.1, 1.2 and the voice plan

**Baseline:** all 10 test targets pass on `milestone-1.0` (059e61b), including the 62 tests of `discord_rt` and every example in the docs. No code has changed yet.

## What I found out first
- **A panic can't be caught in Rattle.** I tried it: one panic in a handler ends the whole bot (exit 132). No worker design fixes that. The guide will say so, and tell people to run the bot with automatic restarts.
- **A separate Bazel project works.** I built `ping` in one. It needs its own override for Rattle, and fails without it.
- **Rattle's zlib example works from another project.** It unpacked good data correctly, and refused data that was cut, changed or too large.
- **A waiting message takes about 9 KB,** so 10,000 of them take about 90 MB.

## Version 1.0.1: fixes (branch `version-1.0.1`)

**1. Main**
- `main` is an ancestor of `milestone-1.0`, so this merges with no conflict and no force push.
- I add `CHANGELOG.md` (1.0.0 and 1.0.1), set the version in `MODULE.bazel` and the User-Agent, and write the pull request and release texts. Pushing, merging, tagging and releasing each wait for your yes.

**2. Handler threads**
- Two queues, each with its own workers: interactions, and everything else.
- New options: `Client::workers(4)` and `Client::interaction_workers(16)`, with these defaults. 16, because slow commands would otherwise block each other in the same way. 0 gives a clear error.
- The library logs a warning when an interaction waited over 2 seconds for a worker.
- **Test:** block all normal workers, send a button click, and check that its answer arrives within 3 seconds. I run it on the old code first, where it has to fail.

**3. Event queue**
- **Limit:** 10,000 waiting events per shard. A shard has at most 2,500 servers, so the burst at the start fits. Interactions have their own limit of 1,000. `Client::queued_events(n)` changes the first.
- **When it is full:** the newest event isn't queued. The log says so, at most once every 10 seconds with a count, and the handler gets a new `Event::Lost { count }` once there is room. The cache still learns from every event.
- **Why not wait for room:** the shard would stop reading, so interactions behind it would come too late, and Discord could drop the connection.
- I write a small queue of our own, since Rattle's channel can't say how full it is.

**4. `toolchain/bootstrap.sh`**
- I write it: it runs Rattle's own bootstrap at the pinned commit in a separate Docker volume, compares the hash with `versions.env`, and only then installs the compiler. A failed build can't damage the one that works.
- Rattle says 4 to 6 hours on 12 cores with 32 GB. I test only the start and the hash check, and its comment says that nobody has run it to the end here.

**5. CI**
- **Tests:** on each push and pull request, with read-only rights and pinned actions. GitHub gives public repositories 4 CPUs and 16 GB, and private ones 2 CPUs and 8 GB. So `CPUS=0-3 MEMORY=14g`, or `0-1` and `7g`.
- **Proofs:** by hand and once a week. A job may run for 6 hours. If the proofs don't fit, I split them by crate.
- I can only see it run after a push, so I'll ask for that.

**6. Use from another repo**
- A chapter in `GUIDE.md` with a full `MODULE.bazel`: `git_override` for `discord_rt`, `local_path_override` for Rattle.
- `tests/outside` is such a project, and CI builds it.

**7. Encryption docs**
- `GUIDE.md` recommends stunnel as the default and shows `.tunnel(Tunnel::new())`. Without it, the library still uses its own TLS, since changing that would break 1.0 bots.
- `TLS.md` stays as it is until you answer question 1.

## Version 1.1: messages, events and helpers (branch `version-1.1`)
- **NewMessage:** `forward(channel, message)`, `sticker(id)` (up to 3), `silent()`, `no_previews()`, `spoken()`, `voice(ogg, seconds, waveform)`. The library refuses mixtures that Discord refuses, such as a voice message with text.
- **Embed:** `timestamp`, `footer_icon`, `author_icon`, `author_url`, in any order.
- **Events:** types for all 33 documented events that still come as `Event::Other`. `load_sounds` and `load_channel_info` ask for the two that only come as answers. The voice server's token is a `Secret`, so `{:?}` hides it.
- **Existing bots:** they still compile, but code that looks for these names in `Event::Other` no longer gets them. The changelog lists every one.
- **Helpers:** links to avatars, banners, icons and emojis, `created_at(id)`, all 9 timestamp styles, and `bold`, `code_block`, `spoiler` and `escape`.
- **Pagination:** `all_messages`, `all_members`, `all_bans`, `all_audit_log`, `all_reactions` and `all_archived_threads`. Each takes a maximum count and uses the same rate limiter.
- **Logger:** `Client::logger(|level, text| ...)` with Debug, Info, Warning and Error. The default stays stderr. A test checks that the token never gets there.
- **Latency:** `context.latency(shard)`, from heartbeat to answer.
- **Compression:** possible with Rattle's proved zlib example, but only for single payloads. `zlib-stream` needs state between messages, which the example lacks, so I skip it. It is off unless you call `Client::compressed()`, with a limit of 16 MB unpacked.

## Version 1.2: collectors and commands (branch `version-1.2`)

**Collectors**
- `context.collect(Collector::messages().in_channel(id).from(user).most(5).timeout(30 s), on_each, at_the_end)`, and the same for reactions, components and forms.
- They call functions instead of waiting, so they hold no worker. One timer thread ends them, with a reason: full, timed out or stopped. When the bot stops, all of them end and are removed.
- Messages and reactions go to the normal handler too. A button or form that a collector takes doesn't, since it can only be answered once.

**Commands**
- A `Framework` that you give to `client.run`, or call from your own handler. Nothing changes for bots without it.
- **Registering:** it reads Discord's list, compares it, and writes only if something differs. Writing replaces the whole list, and the docs say so.
- **Handlers** for commands, subcommands, autocomplete, buttons and forms. Rattle has no procedural macros, so typed options work as `call.get::<u64>("minutes")?`.
- **Cooldowns** per user, server and channel, in memory that is cleaned up. **Checks** for permissions, owner and server only. **Hooks** before and after, one error handler, and an automatic `/help` that is hidden from others.
- `examples/moderator` is rewritten with it. `examples/ping` stays as it is.

## Version 2.0: voice
- Only `docs/VOICE_PLAN.md`, then I stop. I found no UDP socket in Rattle's standard library, which speaks for a helper program. The document will check that properly.

## Tests and proofs
- Each feature gets tests with the mock server. `/selftest` or `/servertest` gets a check where it fits, and you run those.
- The proved crates stay as they are. New code in `discord_rt` is unproved, like the rest of it, and `PROOFS.md` will say so.
- After each version I report what works, what isn't tested and what I skipped, and wait for you.

## Questions for you
1. **Did you run `/selftest` without the tunnel?** The example bot's code uses none, so your 62 of 62 should have used our own TLS. If you confirm, `TLS.md` will say that it worked with the real Discord.
2. **Is the repository public or private on GitHub?** That decides the CI settings.
3. **Is losing the newest event, with a warning, right for a full queue?** I recommend it.
4. **Should I also tag 059e61b as `v1.0.0`?** I recommend it, so the changelog has something to compare with.
5. **Should I run the whole `bootstrap.sh`?** I recommend not here: it takes hours, and this Mac has 16 GB where Rattle asks for 32.
