# Plan: a Discord bot library for Rattle

Approved on 2026-12-26. Written before any Rattle code was compiled.

## Can this machine run Rattle?
- **Not natively.** Rattle targets only x86-64 Linux with AVX2. This is an arm64 Mac with 16 GB of memory.
- **Missing:** a Linux x86-64 environment, the `rattle` compiler (no official binaries exist) and Bazel 9.3.1 via Bazelisk.
- **Docker looks viable.** I checked that a `linux/amd64` container here has AVX2. Disk is fine: 243 GB free, about 20 GB needed.
- **Memory is the tight spot.** Docker has 7.7 GB. The README asks for 32 GB to bootstrap, but users report success with 10-12 GB and `JOBS=4 JOB_MEMORY=2`.
- **Time:** the README says 4-6 hours. User reports range from about 3 to 5, including 2 h 47 min on an M4 Pro with 35 GB for Docker.

## Architecture
- **`bridge/` (Rust):** TLS, HTTP, WebSocket, decompression, token. Starts the bot and removes `DISCORD_TOKEN` from its environment.
- **`library/` (Rattle), as small crates:** `json`, `ratelimit`, `gateway` (pure state machine), `protocol`, `models`, `rest`, `client` (public API).
- **Pure cores:** the three proved crates do no I/O. Time and random jitter are passed in, so tests are deterministic.
- **Threads in the bot:** one reads stdin, one owns gateway state and timers, and workers run handlers. A slow handler can't delay a heartbeat.
- **Two dialects:** proved cores use plain Rattle with contracts. The rest uses Rattle's Rust dialect, which often gets memory-safety proofs automatically.
- **`codegen/` (Rust):** reads a pinned copy of Discord's OpenAPI file (250 operations, 552 schemas) and writes several smaller crates, because very large crates hit the proof checker's limit.
- **Gateway events are handwritten** from the docs, since the OpenAPI file doesn't describe them. Flag values are missing from it too.

## Bridge protocol (`docs/PROTOCOL.md`)
- Newline-delimited JSON: version handshake, request IDs, typed errors, maximum line size, and shutdown with a deadline.
- **The token is never a text placeholder.** The bridge sets it only in typed `identify`, `resume` and REST commands, so message text can't make it leak.
- REST commands carry a path, not a URL. The bridge sends the token only to Discord hosts, or to a mock server when a test flag is set.
- File uploads travel as base64 chunks, so one large file can't exceed the line limit.
- If the bot aborts, the bridge reports it and exits with an error. Rattle panics can't be caught.

## Repo layout
- `bridge/`, `codegen/`: one Cargo workspace. `library/`, `examples/`: one Bazel module.
- `tests/mock-discord/` (Rust), `tests/e2e/`, `docs/` (`PROTOCOL.md`, `PROOFS.md`, guide)
- `toolchain/`: container recipe that pins Rattle to commit `3237c149`

## What the proofs will and won't say
- **JSON:** no panic and guaranteed termination for any input within the size limit, plus a nesting limit. Rattle cannot rule out stack overflow, and heap exhaustion needs extra work, so "never crashes" is backed by tests there.
- **Rate limiter:** never grants more than the limits it was given, assuming the clock never goes backwards. Discord changes limits, so 429s can still happen and are handled.
- **State machine:** every step is in a written table of allowed transitions.
- Each proved crate also gets a small verified program, because Rattle says library contracts are only reliable once linked into one.
- `docs/PROOFS.md` lists everything else as unproved, including the bridge.

## Milestones
- **0.0 (new):** build the toolchain, then compile a spike: stdin/stdout, a channel with timeout, and one small proof. Stop if any of it fails.
- **0.1 to 1.0:** as you specified. Each ends with a report and waits for your go-ahead. The mock server starts in 0.1.

## Risks
- Rattle is an unmaintained research preview, "not security audited", and says not to use it in production. The README should say so.
- Known compiler bugs include wrong results in unproved builds (issue #281, reported by a user). Proved builds are the default here.
- Bots will run only on x86-64 Linux. Rosetta and Docker's kernel are also outside what Rattle's proofs assume.
- Rattle has no package registry, so users need a local Rattle checkout and their own compiler build.
- Discord calls its OpenAPI file a preview that may change. Where it disagrees with the docs, the docs win.

## Open questions
1. **Toolchain:** bootstrap here in Docker (my recommendation), or on a rented x86-64 Linux machine with 32 GB?
2. **Name:** `LIBRARY_NAME` was never filled in. Is it `discord.rt`, like the folder?
3. **License:** Apache-2.0, to match Rattle?
4. **JSON proof:** is "no panic, always terminates, bounded nesting" enough, with stack and heap limits covered by tests?
5. **If a safe function can't get an automatic proof:** may I mark that module unproved and list it, or should I ask each time?
