# Voice

The library `discord_voice` joins voice channels and plays files there. It is written in Rattle like the rest, with no other program and no library in C.

**It is new.** On the real Discord it has only been in a few short calls so far, with `/voicetest` of the example bot. The sound was heard there, and the privacy code was the same as in Discord's app. Long calls, and many people who come and go, have only been tried with the pretend Discord of its tests.

## Before you use it

Discord wants every call to be encrypted from end to end, with a protocol called DAVE. Each user in the call relies on all others to do that right, and a bot is one of them.

- **No expert has reviewed the encryption here.** It passes the official cases for MLS and Wycheproof's for AES and P-256, and its frames match those of Discord's own `libdave`. Tests like these find mistakes, but not all of them.
- **It may give away keys through timing.** The code avoids branches and tables that depend on secrets, but Rattle doesn't promise that the finished program does so too. Somebody who can measure very exactly how long the bot takes could learn something.

If a call has to stay secret, don't bring this bot into it. For music in a server of friends, the risk is small.

## The first sound

The bot needs one more library in its `BUILD.bazel`, next to `discord_rt`:

```python
"@discord_rt//library/discord_voice",
```

It also needs the intent `GUILD_VOICE_STATES`, and the permissions to see the channel, to connect and to speak.

```rattle
use discord_rt::{Client, Context, Error, Event, Interaction, Reply, Token, intents};
use discord_voice::{Track, Voice};

fn play(voice: &Voice, context: &Context, interaction: &Interaction) -> Result<(), Error> {
    // Joining takes a second or so, and Discord wants an answer before that.
    context.rest.answer(interaction, &Reply::text("I'm coming."))?;
    let guild_id = interaction.guild_id.ok_or(Error::Invalid("this is for servers"))?;
    let state = context.cache.voice(guild_id, interaction.user.id);
    let channel_id = state.and_then(|it| it.channel_id).ok_or(Error::Invalid("join a voice channel first"))?;
    let call = voice.join(context, guild_id, channel_id)?;
    let _ = call.play(Track::file("song.ogg")?)?;
    Ok(())
}

fn run() -> Result<(), Error> {
    let voice = Voice::new();
    let client = Client::new(Token::from_env()?, intents::GUILDS | intents::GUILD_VOICE_STATES);
    voice.attach(client).run(move |context, event| {
        if let Event::Interaction(interaction) = event {
            if let Err(error) = play(&voice, context, interaction) {
                eprintln!("{error}");
            }
        }
    })
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
    }
}
```

`Voice::attach` lets the library hear what Discord says about voice. Without it, `join` can't work.

## Files

Discord takes sound that is packed with Opus. The library sends what is in the file as it is, so the file has to be Opus in Ogg, with one or two channels. `ffmpeg` makes that from nearly anything:

```sh
ffmpeg -i song.mp3 -c:a libopus -ar 48000 -ac 2 -b:a 96k -frame_duration 20 song.ogg
```

`Track::file` reads the file while it plays, so a long one takes no memory. `Track::bytes` plays from memory, `Track::read` from anything else that can be read, and `Track::packets` takes packets of Opus from your own code.

**Changing the volume, mixing and speech aren't possible yet.** They need sound that is unpacked, and the library has no code for that. Set the volume when you make the file, such as with `-filter:a volume=0.5`.

## While it plays

| Function of `VoiceCall` | What it does |
|---|---|
| `play` | Plays a track once those before it are over, and gives its number |
| `pause`, `resume`, `is_paused` | Hold the track, and go on |
| `skip` | Ends this track. The next one starts |
| `stop` | Ends this track, and forgets those that wait |
| `playing`, `waiting` | Which track plays, how far it is, and how many wait |
| `users`, `channel_id`, `guild_id` | Who is there, and where |
| `leave` | Ends the call |
| `is_over` | Whether it has ended |

`voice.call(guild_id)` gives the call of a server again, so you don't have to keep it. `voice.join` with another channel of the same server moves the bot, and the track goes on there.

```rattle
use discord_voice::{TrackEnd, Voice, VoiceEvent};

fn new_voice() -> Voice {
    Voice::new().on_event(|call, event| match event {
        VoiceEvent::Ended { track, why: TrackEnd::Failed(error) } => println!("Track {track} is broken: {error}"),
        // Nothing more to play, so the bot goes.
        VoiceEvent::Ended { .. } if call.waiting() == 0 => call.leave(),
        VoiceEvent::Over { why } => println!("The call in server {} is over: {why}", call.guild_id()),
        _ => {}
    })
}
```

If the connection breaks, the library comes back by itself, and the track goes on. It also follows when somebody moves the bot. When somebody disconnects the bot, the call is over.

## Encryption

- **Nobody hears a track before they have its key.** A track waits for that, up to 5 seconds.
- **The bot never sends sound that Discord could hear**, unless Discord itself runs the call without this encryption. Then `call.is_encrypted()` is `false`, and `VoiceEvent::Encryption` says when that changes. A bot that doesn't want it can leave.
- **`call.privacy_code()`** has the 30 digits that Discord's apps show for the call. If they are the same there, nobody is in between. On a computer, they are in the Privacy tab of the voice details, at the bottom left. They change whenever somebody comes or goes.
- The call's keys, the token for the voice server and the sound never get into the log.
- `Client::tunnel` doesn't lead to voice servers. The bot always connects to those itself, with its own TLS.

## Listening

The bot can't hear anybody. It joins as deafened, and asks Discord to send it no sound.

## The network

Voice needs UDP to the internet, to ports that Discord chooses. No port has to be open from outside. If a firewall blocks it, `join` says after a while that the voice server doesn't answer over UDP.

A call has three threads. Each packet has 20 ms of sound in most files, so a machine that is busy all the time makes it stutter.

## Tests

`discord_mock` has a voice server too, with real encryption. `Voice::for_tests` connects to it.

```rattle
use discord_mock::Discord;
use discord_voice::Voice;

fn plays_something(bot: fn(&Voice, Client)) {
    let discord = Discord::start();
    let guild_id = discord.add_guild("Home");
    let channel_id = discord.add_voice_channel(guild_id, "Music");
    let ann = discord.add_user("ann");
    discord.join(guild_id, ann);
    discord.enter_voice(channel_id, ann);

    let voice = Voice::for_tests();
    let client = voice.attach(discord.client(intents::GUILDS | intents::GUILD_VOICE_STATES));
    // Your bot, which joins the channel and plays.
    bot(&voice, client);

    discord.wait_until(move |it| !it.heard(channel_id).is_empty());
}
```

`heard` has the packets that the users in the channel could decrypt. The test fails if they couldn't, or if a packet wasn't encrypted. `break_voice`, `leave_voice` and `stop_encryption` show what your bot does when things go wrong.

On the real Discord, `/voicetest` of [the example bot](../examples/bot) joins your channel and plays a tune.

[VOICE_PLAN.md](VOICE_PLAN.md) has the plan from before, with the other way that it recommended.
