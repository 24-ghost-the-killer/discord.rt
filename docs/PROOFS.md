# What is proved

**Nothing yet.** The contracts below are written, but no proof of them has been checked to the end. This page changes when one has.

| Part | What its contracts claim | State |
|---|---|---|
| `gateway` | `step` only ever makes a transition that the table in `specs/Lib.antt` allows, and always returns | not checked yet |
| `rate_limit` | `count` never grants a request over the limit, and only refuses at the limit | not checked yet |
| `json` | No contract yet. The aim is that the parser never panics, on any text | not checked yet |
| `http`, `websocket` | No contract yet. The aim is that they have no undefined behavior | not checked yet |
| `crypto`, `tls` | No contract yet. Tests are all there is, see [TLS.md](TLS.md) | not checked yet |
| `discord_rt` | None. Its `BUILD.bazel` says `proved = False` | unproved |

## What the proofs won't say

- That stack or heap never run out. The parser's depth limit is tested, not proved.
- That `Limiter` as a whole keeps to Discord's limits. The contract is about `count`, which it uses for the global limit. The limits of single routes are only tested.
- Anything about the program that a bot becomes. It uses `discord_rt`, which is unproved, so Rattle gives no guarantees for it.
- That the encryption is secure. A proof that `crypto` and `tls` have no undefined behavior wouldn't show that, and nothing covers timing.
- Anything about stunnel, or about what Discord does.
