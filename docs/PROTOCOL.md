# Bridge protocol, version 1

The bridge starts the bot as a child process and owns TLS, HTTP, WebSocket, compression and the bot token. The bot owns all decisions: heartbeats, identify, resume, reconnects and rate limits.

## Lines

- The bot reads messages on stdin and writes them on stdout. Logs go to stderr.
- A message is one JSON object in UTF-8 on one line, ended by `\n`. Its `type` names it.
- A line has at most 16,777,216 bytes (16 MiB), with its `\n`. The bridge states this number in `hello`.
- Both sides ignore fields that they don't know. The bot ignores message types that it doesn't know. The bridge answers them with an error.
- The bot has to keep reading stdin, even while it is busy. The bridge waits when the bot doesn't read.

## Start

The bridge speaks first. The bot answers within 10 seconds, before any other message.

```json
{"type":"hello","protocol":1,"max_line_bytes":16777216,"bridge":"0.1.0"}
{"type":"hello","protocol":1,"library":"discord.rt 0.1.0"}
```

If the versions differ, or the bot's first line is anything else, the bridge says so on stderr, ends the bot and exits with status 65.

## Requests and replies

Each request has an `id`, an integer from 0 to 2^53 - 1 that the bot doesn't use twice. Each gets exactly one `reply` with the same `id`, unless the bridge ends first. Replies may come in another order than the requests.

```json
{"type":"reply","id":7,"ok":true,"result":{}}
{"type":"reply","id":8,"ok":false,"error":{"code":"unknown_connection","message":"connection 3 is not open"}}
```

| Error code | Meaning |
|---|---|
| `bad_request` | A field is missing or has a wrong value |
| `unknown_type` | There is no such request |
| `forbidden_url` | The URL isn't one of Discord's |
| `connection_in_use` | `conn` isn't higher than every one before it |
| `unknown_connection` | No such connection is open |
| `too_large` | A gateway payload over 4096 bytes, or an HTTP response over the line limit |
| `connect_failed` | The WebSocket couldn't be opened |
| `send_failed` | The connection failed while sending |
| `http_failed` | No HTTP response came. The request may still have reached Discord. |
| `timeout` | It took over 30 seconds |

If a line isn't valid JSON, is too long, or has no usable `id`, the bridge sends `{"type":"protocol_error","message":".."}` and goes on with the next line.

## Requests

### `ws_open`

```json
{"type":"ws_open","id":1,"conn":1,"url":"wss://gateway.discord.gg"}
```

Opens a gateway connection. The bot picks `conn`, and each has to be higher than the last, so a late event is never mistaken for one of a newer connection. The bridge sets the query (`v=10`, `encoding=json`, `compress=zlib-stream`) and refuses any host but `discord.gg` and those below it. The reply comes before the connection's first `ws_message`.

### `ws_send`, `ws_identify`, `ws_resume`

```json
{"type":"ws_send","id":2,"conn":1,"payload":{"op":1,"d":null}}
{"type":"ws_identify","id":3,"conn":1,"d":{"intents":33280,"properties":{"os":"linux","browser":"discord.rt","device":"discord.rt"}}}
{"type":"ws_resume","id":4,"conn":1,"d":{"session_id":"..","seq":42}}
```

`ws_send` sends `payload` as it is, and refuses opcodes 2 and 6. The other two send those opcodes, and the bridge sets `d.token`. The reply says that the payload was written, and not that Discord received it.

### `ws_close`

```json
{"type":"ws_close","id":5,"conn":1,"code":4000}
```

`code` is 1000, 1001 or from 3000 to 4999. Discord ends the session on 1000 and 1001, so use another to resume. `ws_closed` follows, after at most 2 seconds.

### `http`

```json
{"type":"http","id":6,"method":"POST","path":"/channels/1/messages","query":[["wait","true"]],"body":{"content":"hi"},"reason":"audit log text"}
{"type":"reply","id":6,"ok":true,"result":{"status":200,"headers":{"x-ratelimit-remaining":"4"},"body":{"id":"2"}}}
```

`path` is relative to `https://discord.com/api/v10`, and is already percent-encoded. `query`, `body` and `reason` are optional. The bridge adds the token, follows no redirects and never retries. Any HTTP status is an `ok` reply. `headers` has `retry-after` and those that start with `x-ratelimit-`. `body` is `null` if the response has none or isn't JSON.

File uploads come with milestone 0.2.

## Events

| Message | Meaning |
|---|---|
| `{"type":"ws_message","conn":1,"data":{..}}` | One gateway payload, decompressed |
| `{"type":"ws_dropped","conn":1,"reason":"too_large","bytes":17000000}` | A payload that couldn't be passed on. `reason` is `too_large` or `invalid_json`. The connection goes on. |
| `{"type":"ws_closed","conn":1,"code":4009,"reason":".."}` | The connection is over, and nothing more comes from it. `code` is `null` if there was no close frame. |
| `{"type":"shutdown","deadline_ms":10000}` | The bot has to stop. See below. |

## Shutdown

1. On SIGINT or SIGTERM, the bridge sends `shutdown`. It still serves requests.
2. The bot closes its connections, and then exits or closes stdout.
3. After the deadline, or on a second signal, the bridge kills the bot.

A bot may also stop by itself in the same way. If the bridge ends first, the bot reads the end of stdin and has to exit. The bridge exits with the bot's status, or with 128 plus the signal that ended the bot. A Rattle panic is SIGILL, so that gives 132.

## The token

- The bridge reads `DISCORD_TOKEN`, and removes it from the bot's environment. No message contains it.
- It is only set in the three places above: `ws_identify`, `ws_resume` and the `Authorization` header. It is never a placeholder in text, so a message's text can't make it appear.
- This keeps the token from a bot's mistakes. It is no sandbox: the bot runs as the same user, so hostile code in a bot could still get at it.
- With `--test-server http://127.0.0.1:PORT`, the bridge only talks to that address, without TLS, and uses the token `mock-token`. It doesn't read `DISCORD_TOKEN`.
