# Security

## Reporting a problem

**Please don't open a public issue.** Use [Report a vulnerability](https://github.com/discord-rt/discord.rt/security/advisories/new) on GitHub, which only the maintainers can read. If that page isn't there, open an issue that only asks for a private way to talk, with no details.

It helps to say which version it is, what an attacker could do, and how to see it happen. **Never send a real token**, not even in private.

## Which versions get fixes

The newest version. A fix may break a promise of [STABILITY.md](docs/STABILITY.md) if it has to, and the changelog says so then.

## What counts

- The token, or the secret of a webhook or an interaction, gets into a log, an error or the wrong server.
- Data from Discord or from the network ends the bot, or makes it use memory without a limit.
- A mistake in the encryption, or in how certificates are checked.
- Sound goes out without end-to-end encryption although Discord didn't move the call there, or somebody outside of the call can hear it.
- A message pings somebody although the bot didn't allow it.

## What you should know

- **No expert has reviewed the encryption.** [TLS.md](docs/TLS.md) says what it checks and how it is tested. Until then, we recommend [stunnel](docs/TUNNEL.md).
- **That is also true for the encryption of voice,** where the other people in the call rely on it. [VOICE.md](docs/VOICE.md) says more. No tunnel helps there.
- **The proofs mostly say that there is no undefined behavior, and nothing about timing.** [PROOFS.md](docs/PROOFS.md) says what is proved about which part.
- **`{:?}` hides secrets, and `to_json` doesn't.** Don't log `raw.to_json()`.
- **A token that got out** has to be reset at once, in the [developer portal](https://discord.com/developers/applications) under Bot.
