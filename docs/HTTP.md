# Without the gateway, and signing in

A bot usually keeps a connection to Discord's gateway, and Discord sends everything over it. There is another way: Discord calls the bot over HTTP, at an address of its own. That fits

- a bot with only commands, buttons and forms, since it needs no lasting connection
- news that only come this way, such as that somebody added the bot to their account
- users who sign in with Discord on a website of the bot, also for linked roles

## Interactions over HTTP

```rattle
fn main() {
    if let Err(problem) = start() {
        eprintln!("{problem}");
        std::process::exit(1);
    }
}

fn start() -> Result<(), discord_rt::Error> {
    use discord_rt::*;

    let endpoint = Endpoint::new("127.0.0.1:8080")?.signed_by(PublicKey::from_env()?);
    let ping = Action::new(Command::slash("ping", "Says pong"), |call| call.say("Pong!"));
    Client::new(Token::from_env()?, 0)
        .endpoint(endpoint)
        .without_gateway()
        .run_framework(Framework::new().add(ping))
}
```

Handlers, the `Framework` and collectors for clicks work as they do over the gateway. What is missing is everything that Discord only sends there: messages, members, the cache, and showing as online.

1. Set `DISCORD_PUBLIC_KEY` to the "Public Key" on the page "General Information" of the [developer portal](https://discord.com/developers/applications). It isn't secret.
2. Put a reverse proxy before the bot, as below.
3. Start the bot, and only then write the address into "Interactions Endpoint URL" on the same page. Discord calls it at once, and saves it only if the bot answers rightly.

From then on, **Discord sends no interactions over the gateway any more**, until you empty that field.

### Is it really Discord?

Anybody can call a public address. So Discord signs each request, and the library checks that before anything else. A request that is forged or changed gets the status 401, and no handler sees it. The same goes for one that is older than 10 minutes, so the machine's clock has to be right. A copy of a request that came already isn't handled again. None of this can be turned off.

Discord sends wrong signatures on purpose now and then, to see whether a bot checks them. With `LogLevel::Debug`, the log shows those.

If your bot has another web server already, `PublicKey::verify` checks one request.

## The reverse proxy

Discord only calls addresses with HTTPS. The bot's server has none, so another program does that and passes the requests on. With [Caddy](https://caddyserver.com), this is the whole `Caddyfile`, and it gets the certificate by itself:

```
bot.example.com {
    reverse_proxy 127.0.0.1:8080 {
        request_buffers 1MB
    }
}
```

`request_buffers` lets Caddy wait until it has the whole request, as nginx does anyway. Without it, 200 visitors who each send half a request can keep Discord's from the bot.

With nginx, within a `server` that has its certificate:

```
location / {
    proxy_pass http://127.0.0.1:8080;
}
```

The proxy must not change the body, or the signature is wrong.

- `127.0.0.1` means that only programs on the same machine reach the bot. If it runs in a container of its own, listen at `0.0.0.0:8080`, and don't publish that port to the internet.
- The bot takes 200 requests at once, gives each 5 seconds to come in, and takes bodies of up to 1 MB. Of requests over 64 KB, it reads 8 at once, and the others get the status 503. It ends the connection after each. Limits for single visitors are the proxy's work.

## Webhook events

Discord can tell the bot of a few things over HTTP that it doesn't say over the gateway:

```rattle
let endpoint = Endpoint::new("127.0.0.1:8080")?.signed_by(PublicKey::from_env()?);
client.endpoint(endpoint).run(|_, event| match event {
    Event::AppAuthorized { user, scopes, .. } => println!("{} added the bot: {scopes:?}", user.username),
    Event::AppDeauthorized { user } => println!("{} removed it", user.username),
    _ => {}
})?;
```

This bot uses the gateway too. On the page "Webhooks" of the portal, write the address into "Endpoint URL", turn on "Events", and choose which. The same address can take interactions. The other events that Discord offers there are purchases, which come as `Event::EntitlementCreated` and so on, and those of its Social SDK, which come as `Event::Other`.

If the handlers have too much to do, the bot says so, and Discord sends the event again later.

## Signing in with Discord

`Login` lets a user show who they are, and allow the bot more than its own token can do.

```rattle
use std::sync::Arc;

let secret = Secret::from_env("DISCORD_CLIENT_SECRET")?;
let login = Arc::new(Login::new(application_id, secret, "https://bot.example.com/done", &["identify", "guilds"])?);
let second = login.clone();
let endpoint = Endpoint::new("127.0.0.1:8080")?
    .page("/login", move |_, _| login.start().unwrap_or(Page::text("That didn't work.").status(500)))
    .page("/done", move |context, visit| {
        let token = match second.finish(&context.rest, visit) {
            Ok(token) => token,
            Err(error) => return Page::text(error.to_string().as_str()).status(400),
        };
        match context.rest.for_user(&token).me() {
            Ok(user) => Page::html(format!("<h1>Hello {}</h1>", escape_html(user.username.as_str())).as_str()),
            Err(_) => Page::text("Discord didn't say who you are.").status(502),
        }
    });
```

The portal's page "OAuth2" has the secret, and there `https://bot.example.com/done` has to be under "Redirects", written just like in the code. **The secret is one.** Keep it like the token, outside of the code.

- **State:** `start` leaves a random text in a cookie, and sends the same text through Discord. `finish` refuses an answer if they differ. So nobody can make somebody else's browser sign in with a foreign account.
- **PKCE:** The cookie has a second random text, and Discord only gets its hash. A code that somebody steals on its way is useless without it. Discord doesn't allow this with the scope `role_connections.write`, so the library leaves it out there.
- **The user's token** works for a week. `has_ended` says when it is time for `refresh`, and `to_json` and `from_json` let you keep it. Whoever reads that file can act for the user, within what they allowed. When they take it back, Discord sends `Event::AppDeauthorized`.

The bot has no memory of who is signed in at its website. For more than a page or two, a real web framework is the better choice. `Visit::new` lets `Login` work there too.

## Linked roles

A server can have roles that members get by themselves, when an account somewhere else has certain values. The bot tells Discord these values.

Once, say which there are. That needs the bot's token only, and there can be five:

```rattle
rest.set_role_connections(application_id, &[
    types::NewRoleConnection::new(types::RoleConnectionKind::IntegerGreaterThanEqual, "wins", "Wins", "Games won at least"),
    types::NewRoleConnection::new(types::RoleConnectionKind::BooleanEqual, "verified", "Verified", "Has a checked account"),
])?;
```

Then, for each user who signs in with the scopes `identify` and `role_connections.write`:

```rattle
fn link(context: &Context, login: &Login, visit: &Visit, application_id: u64) -> Result<(), Error> {
    let token = login.finish(&context.rest, visit)?;
    let account = LinkedAccount::new("Chess club", "ann").number("wins", 12).flag("verified", true);
    context.rest.for_user(&token).set_linked_account(application_id, &account)
}
```

On the page "General Information", write the address of your first page, such as `https://bot.example.com/login`, into "Linked Roles Verification URL". Servers can then choose the bot under the role's "Links". To change the values later, keep the user's token.

## What isn't tested

All of this runs against a pretend Discord in the library's tests, with forged, changed, old and repeated requests. **It hasn't run with the real Discord yet.**
