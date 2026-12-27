# Changelog

[docs/STABILITY.md](docs/STABILITY.md) says what can change between versions.

## 1.0.1

### Fixed

- **Interactions have workers of their own.** Before, four handlers that waited for a rate limit held up everything, so commands and buttons missed Discord's 3 seconds. Now 16 workers handle interactions, and 4 handle the other events. `Client::workers` and `Client::interaction_workers` change that.
- **The queue of events has a limit.** Before, slow handlers could fill the memory. Now 10000 events of each shard may wait, and 1000 interactions. `Client::queued_events` changes the first. If there is no room, the newest event is lost, the terminal says so, and the handler gets the new `Event::Lost`. The cache still learns from every event.
- `toolchain/bootstrap.sh`, which `install.sh` spoke of, exists now. It builds the compiler from its source.

### Added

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
