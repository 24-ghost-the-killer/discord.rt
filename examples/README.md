# Example bots

| Bot | What it shows |
|---|---|
| [ping](ping/src/main.rt) | The smallest bot. It answers `!ping` |
| [moderator](moderator/src/main.rt) | The framework: slash commands for timeouts and kicks, with permissions, a cooldown, roles, reasons for the audit log and the cache |
| [bot](bot/README.md) | Every part of the library, with commands that test it on the real Discord |

[bot/README.md](bot/README.md) says how to make a bot at Discord and where its token goes. Then:

```
examples/run.sh ping
```

They all use the token in `bot/.env`, so only one can run at a time. The moderator needs `GUILD_ID` there too, and replaces the bot's commands in that server with its own. The next start of `bot` puts them back.
