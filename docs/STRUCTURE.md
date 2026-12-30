# Where things are

A map for those who change the library. For those who write bots, nothing here matters: every name is directly in `discord_rt`, as in `discord_rt::Client`, whatever file it is in.

## The repository

| Folder | What is in it |
|---|---|
| `library/discord_rt` | The library itself |
| `library/discord_voice` | Voice channels, for bots that use them |
| `library/discord_mock` | A pretend Discord, for testing bots |
| The other folders in `library` | One small job each, such as `json`, `tls` or `opus`. All are proved, see [PROOFS.md](PROOFS.md) |
| `codegen` | Writes `library/discord_rt/src/generated` from Discord's OpenAPI file |
| `examples` | Bots to start from. `examples/bot` uses every feature once, and tests them on the real Discord |
| `doctest` | Compiles each example in the comments and the docs. `examples.rt` has them all, and a test keeps it up to date |
| `tests` | Tests of the proved parts, and `tests/outside`, a bot in a project of its own |
| `toolchain` | The compiler, and scripts |
| `website` | Makes the website out of the comments and the docs |

## The library

These are in `library/discord_rt/src`. A folder belongs to the file with the same name beside it: `rest.rt` is the start of `rest/`.

| File and folder | What is in it |
|---|---|
| `client` | `Client`, what a handler gets (`context`), the bot's status (`presence`), and the threads that call handlers (`queue`, `workers`, `stopper`) |
| `connection` | The connection to the gateway: one over time (`session`), all of them (`shards`), and its bytes (`socket`, `unpack`) |
| `network` | What is under both HTTP and the gateway: TLS (`link`), or a tunnel (`tunnel`) |
| `rest` | `Rest`, how a request goes out (`send`), and the endpoints that bots use most, by topic |
| `generated` | All other endpoints and Discord's types. `codegen` writes most of it |
| `event` | `Event`, how it is read (`read`), and what only events have |
| `model` | What comes from Discord: users, servers, channels, messages |
| `message` | What goes to Discord: messages, embeds and polls |
| `component` | Buttons, menus, forms and blocks |
| `interaction` | What comes back from those and from commands, and the answers to it |
| `limits` | What Discord would refuse, checked before it is sent |
| `framework` | Commands with less code: options, checks, cooldowns and `/help` |
| `collector` | Waiting for the next messages, clicks or reactions |
| `cache` | What the bot knows without asking (`state`, `server`), and a copy of it elsewhere (`outside`) |
| `endpoint` | The bot's own server, for commands over HTTP and for browsers |
| `login` | Signing in with Discord, and linked roles |
| `format`, `time`, `permissions`, `intents` | Text, points in time, and bits |
| `token`, `log`, `error`, `random`, `shared` | Secrets, the log, errors, random bytes, and limits that several processes share |
| `types` | The public names of the types in `generated` |
| `tests` | The tests, by the same topics. `mock.rt` plays Discord, and `tests.rt` has what several tests use |

## Where new code goes

| What is new | Where it goes |
|---|---|
| An endpoint in Discord's OpenAPI file | A name for it in `codegen/names.json`, and then run [codegen](../codegen/README.md) |
| An endpoint that `codegen` can't write, or a shorter way to a common one | The file of its topic in `rest/` |
| An event | `event.rt` for its name, `event/read.rt` to read it, and a file in `event/` if it has a type of its own |
| A field of a user, a server or a message | Its file in `model/` |
| Something that a message can have | `message/new_message.rt`, or `component/` if a user can click it or it is a block |
| A kind of button, menu or field | `component/`, and its limits in `limits/component.rt` |
| Something new about commands | `interaction/command.rt` or `option.rt`, its limits in `limits/command.rt`, and `rest/compare.rt`, which sees whether a command changed |
| A way to answer | `interaction/reply.rt` |
| Something that the framework checks | `framework/check.rt` |
| Something that the bot should know without asking | `cache/state.rt`, or `cache/server.rt` if it belongs to one server. What bots call is in `cache.rt` |
| How the gateway's connection behaves | `connection/session.rt` |
| A public type | Its file, a `pub use` in the file beside the folder, and one in `lib.rt` |
| A test | The file of its topic in `tests/` |
| What a bot's own test should see | `library/discord_mock` |
| A check on the real Discord | `examples/bot/src/checks/` |

## Rules

- **A name in `lib.rt` keeps its path.** Files can move, and bots don't notice.
- **As private as possible.** A folder's files see what is private in the file beside it. The other way, `pub(super)` is enough. Use `pub(crate)` only for what another folder needs.
- **No module is called like a crate that the library uses:** `gateway`, `http`, `json`, `rate_limit`, `tls` or `websocket`.
- **One clear job for each file**, and under some 300 lines. What belongs together stays together, such as `connection/session.rt`.
- **No `utils`, `helpers`, `misc` or `common`**, and no folder for one tiny file.
