# Keeping a bot running

A bot is one program for x86-64 Linux with nothing beside it. It only needs the token and a way out to the internet. This page starts it again after a crash, and stops it cleanly.

## How a bot ends

| What happened | Status | Does a restart help? |
|---|---|---|
| `client.run` returned an error, as with a wrong token or a missing intent | What your `main` returns, 1 in the examples | No. Somebody has to fix it |
| A panic, or no more memory | 132 for a panic, 137 if the system killed it | Yes |
| The bot was stopped | 0 with `client.stops_on_signals()`, or after `stopper.stop()`. Otherwise 143 | It isn't wanted |

A lost connection isn't in the table, since the library connects again by itself.

**Don't restart without a pause or a limit.** Discord allows a bot 1000 logins a day, and resets its token if it goes over that. Both setups below keep far away from it.

## systemd

This suits a server of your own. Put the program in `/usr/local/bin/my-bot`, and the token in `/etc/my-bot.env`, which only root may read:

```sh
sudo install -m 600 /dev/null /etc/my-bot.env
sudo nano /etc/my-bot.env     # DISCORD_TOKEN=...
```

Then write `/etc/systemd/system/my-bot.service`:

```ini
[Unit]
Description=My Discord bot
Wants=network-online.target
After=network-online.target
# After 5 crashes in 10 minutes, it stays off.
StartLimitIntervalSec=600
StartLimitBurst=5

[Service]
ExecStart=/usr/local/bin/my-bot
EnvironmentFile=/etc/my-bot.env
# Only after a crash. An error that the bot reports itself comes again anyway.
Restart=on-abnormal
RestartSec=10

DynamicUser=yes
NoNewPrivileges=yes
ProtectSystem=strict
ProtectHome=yes
# A picture of the memory after a crash would have the token in it.
LimitCORE=0

[Install]
WantedBy=multi-user.target
```

```sh
sudo systemctl daemon-reload
sudo systemctl enable --now my-bot
journalctl -u my-bot -f       # what it writes
```

If the bot uses [a tunnel](TUNNEL.md), that has to start by itself too. On Debian and Ubuntu:

```sh
sudo cp docs/stunnel.conf /etc/stunnel/discord.conf
sudo systemctl enable --now stunnel@discord
```

Then add `Wants=stunnel@discord.service` under `[Unit]`, and write `After=network-online.target stunnel@discord.service`.

## Docker

```dockerfile
FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY my-bot /usr/local/bin/my-bot
USER nobody
CMD ["my-bot"]
```

```sh
docker build --platform linux/amd64 -t my-bot .
docker run --detach --name my-bot --platform linux/amd64 \
  --init --restart on-failure:10 --ulimit core=0 --env-file my-bot.env my-bot
docker logs --follow my-bot
```

- **`--init` is needed.** Without it, `docker stop` only reaches a bot with `client.stops_on_signals()`. Docker kills any other after a while.
- **`on-failure:10`** allows 10 restarts in all, however long the bot ran between them. Docker waits longer before each. After the tenth, look at the logs, and `docker start my-bot` begins again.
- **`my-bot.env`** has the line `DISCORD_TOKEN=...`. Keep it out of Git and out of the image. Anyone who may use Docker on that machine can read it.
- **A tunnel** has to run in the same container or share its network, since the library only accepts one on `127.0.0.1`.

## What gets lost

- **While the bot is off**, events are lost. Discord only sends them again if the same program connects again. Commands show an error to those who use them.
- **After a restart**, the cache is empty until Discord has sent each server. Keep what matters in a file or a database.
- **When it is stopped** by a signal, the bot ends at once, in the middle of what its handlers do. With `client.stops_on_signals()` they finish first. Docker waits 10 seconds for that before it kills the bot, and `docker stop --time 60` gives it longer.
