# The tunnel

The library encrypts its connections itself, so you don't need this. But no expert has reviewed [that code](TLS.md). If you would rather trust a well-known program, [stunnel](https://www.stunnel.org) can do the encryption, beside the bot.

```
your bot  --plain, on this machine-->  stunnel  --TLS-->  Discord
```

On Debian or Ubuntu:

```
sudo apt install stunnel4 ca-certificates
stunnel docs/stunnel.conf
```

Then tell the bot to use it, and start it in the same machine or container:

```rattle
let client = Client::new(Token::from_env()?, intents::GUILD_MESSAGES).tunnel(Tunnel::new());
```

`Tunnel::new` means `127.0.0.1`, with port 4430 for `discord.com` and 4431 for `gateway.discord.gg`. `Tunnel::on_ports` sets others.

## What this means for the token

- The token is in the clear between the bot and stunnel. The library refuses a tunnel that isn't on a loopback address, so that never crosses a network.
- Root on that machine can read it there. So can a program that listens on those ports before stunnel does. Don't run the bot beside programs that you don't trust.
- Keep `verifyChain` and `checkHost`. Without them, anyone on the way to Discord could take the token.

## Limits

- Discord names a server of its own for resuming a session. A tunnel has a fixed target, so the library resumes at `gateway.discord.gg`. Discord says that this can cause more disconnects.
