# Voice

The library `discord_voice` joins voice channels, plays files there, and can listen to users who agree to it. It is written in Rattle like the rest, with no other program and no library in C.

**It is new.** On the real Discord it has only been in a few short calls so far, with `/voicetest` and `/listentest` of the example bot. Files, volume, a sound over another, MP3 and listening all passed there. In the first calls, the sound was heard and the privacy code was the same as in Discord's app. Long calls, and many people who come and go, have only been tried on one computer: with the pretend Discord of its tests, and with [davey](https://github.com/Snazzah/davey), the library behind discord.js.

## Before you use it

Discord wants every call to be encrypted from end to end, with a protocol called DAVE. Each user in the call relies on all others to do that right, and a bot is one of them.

- **No expert has reviewed the encryption here.** It passes the official cases for MLS and Wycheproof's for AES and P-256, and its frames match those of Discord's own `libdave`. It also stayed in calls with `davey` over 1,000 changes of who is there, and both could hear each other and showed the same privacy code. Tests like these find mistakes, but not all of them.
- **It may give away keys through timing.** The code avoids branches and tables that depend on secrets, and a check of the finished program found none, but Rattle doesn't promise that. Somebody who can measure very exactly how long the bot takes could learn something.

If a call has to stay secret, don't bring this bot into it. For music in a server of friends, the risk is small.

## The first sound

The bot needs one more library in its `BUILD.bazel`, next to `discord_rt`:

```python
"@discord_rt//:discord_voice",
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

`Track::file` plays two kinds of files. It looks at what is in the file, so the name doesn't matter.

- **Opus in Ogg,** with one or two channels. Discord takes sound that is packed with Opus, so what is in the file goes out as it is. That sounds best and needs the least work.
- **MP3,** with any usual rate and one or two channels. The library unpacks it, and packs it again for Discord with 128 kbit/s. That takes about a tenth of a processor core for each call. It can't read MP3 in "free format", MP2, or MP1.

For other kinds, or to save the work, `ffmpeg` makes Opus from nearly anything:

```sh
ffmpeg -i song.wav -c:a libopus -ar 48000 -ac 2 -b:a 96k -frame_duration 20 song.ogg
```

`Track::file` reads the file while it plays, so a long one takes no memory. `Track::bytes` plays from memory, `Track::read` from anything else that can be read, and `Track::packets` takes packets of Opus from your own code.

`Track::samples` takes sound that your own code makes, as numbers: 48000 a second for each of the two channels.

## Volume, and several sounds at once

```rattle
fn with_a_bell(call: &VoiceCall) -> Result<(), Error> {
    // Music in the background, with a bell over it.
    let _ = call.play(Track::file("song.ogg")?.volume(30))?;
    let _ = call.play_over(Track::file("bell.ogg")?)?;
    // Everything in this call, a bit louder.
    call.set_volume(120);
    Ok(())
}
```

- **`Track::volume` is for one sound, and `call.set_volume` for all in the call.** Both are in percent, from 0 to 200, and both count. The second one also works while something plays, and glides there so that nothing clicks.
- **`call.play_over` starts at once, over what plays.** That goes on meanwhile. Up to 16 sounds can play over another. If all of them together are too loud, all get quieter for that moment.
- **Opus that needs no change goes out as it is in the file.** Only while a volume isn't 100, or while sounds play over each other, the library unpacks them and packs them again, with 128 kbit/s. That loses a little quality, and takes about a tenth of a processor core for each call.

## While it plays

| Function of `VoiceCall` | What it does |
|---|---|
| `play` | Plays a track once those before it are over, and gives its number |
| `pause`, `resume`, `is_paused` | Hold the track, and go on |
| `play_over` | Plays a track at once, over the one that plays |
| `set_volume`, `volume` | How loud everything is, in percent |
| `skip` | Ends this track. The next one starts, and those from `play_over` go on |
| `stop` | Ends all tracks, and forgets those that wait |
| `listen_to`, `stop_listening_to`, `listening_to` | Whom the bot hears. [Listening](#listening) says more |
| `playing`, `waiting` | Which track plays, how far it is, and how many wait |
| `users`, `channel_id`, `guild_id` | Who is there, and where |
| `leave` | Ends the call |
| `is_over` | Whether it has ended |

`voice.call(guild_id)` gives the call of a server again, so you don't have to keep it. `voice.join` with another channel of the same server moves the bot, and the track goes on there.

```rattle
use discord_voice::{TrackEnd, Voice, VoiceEvent};

fn new_voice() -> Voice {
    Voice::new().on_event(|call, event| match event {
        VoiceEvent::Ended { track, why } => {
            if let TrackEnd::Failed(error) = why {
                println!("Track {track} is broken: {error}");
            }
            // Nothing more to play, so the bot goes. The next track may have started already, and then it doesn't wait any
            // more. So look at both, in this order.
            if call.waiting() == 0 && call.playing().is_none() {
                call.leave();
            }
        }
        VoiceEvent::Over { why } => println!("The call in server {} is over: {why}", call.guild_id()),
        _ => {}
    })
}
```

If the connection breaks, the library comes back by itself, and the track goes on. It also follows when somebody moves the bot. When somebody disconnects the bot, the call is over.

## Encryption

- **Nobody hears a track before they have its key.** A track waits for that, up to 5 seconds.
- **The bot never sends sound that Discord could hear**, unless you allow it. If Discord turns the encryption of a call off, the bot is silent at once and hears nobody. It stays in the call, its track waits, and both go on when the encryption is back. `call.is_encrypted()` is `false` meanwhile, and `VoiceEvent::Encryption` says when that changes.
- **`Voice::new().allow_unencrypted()`** lets the bot go on without the encryption.
- **Stage channels never have this encryption**, so Discord can hear what is said there. The bot plays in them without `allow_unencrypted`. It needs the intent `GUILDS` to know which channels they are.
- **Who has left can't go on listening.** Only Discord's server can take somebody out of the group that has the key. If it doesn't within 10 seconds, the bot is silent until there is a key without them.
- **A made-up user can only be found with the privacy code.** If Discord's server says that somebody is in the call, the bot believes it.
- **`call.privacy_code()`** has the 30 digits that Discord's apps show for the call. If they are the same there, nobody is in between. On a computer, they are in the Privacy tab of the voice details, at the bottom left. They change whenever somebody comes or goes.
- The call's keys, the token for the voice server and the sound never get into the log.
- `Client::tunnel` doesn't lead to voice servers. The bot always connects to those itself, with its own TLS.

## Listening

**The bot hears nobody unless your code names them.** It joins as deafened, and asks Discord to send it no sound. `call.listen_to(user_id)` changes that for one user, and is only for somebody who has agreed. In many countries it is a crime to record people who don't know of it, and Discord's terms want them to agree too.

```rattle
use discord_voice::{Voice, VoiceCall};

/// `on_sound` gets 48000 samples a second for each channel, the left and the right in turn.
fn new_voice() -> Voice {
    Voice::new().on_sound(|call, sound| {
        if sound.is_start {
            println!("User {} starts to talk in server {}", sound.user_id, call.guild_id());
        }
        let loudest = sound.samples.iter().map(|it| it.unsigned_abs()).max().unwrap_or(0);
        println!("{loudest} of 32768");
    })
}

/// For a button that says "You may listen to me".
fn agreed(call: &VoiceCall, interaction: &Interaction) -> Result<(), Error> {
    call.listen_to(interaction.user.id)
}
```

- **Packets of everybody else are thrown away, still encrypted.** That also holds if Discord sends them without being asked.
- **It ends by itself** when the user leaves the channel, or when the bot goes to another one. Then they have to agree again. `call.stop_listening_to` ends it at once.
- **Everybody can see it:** while the bot listens to somebody, Discord doesn't show it as deafened.
- Say what you do with the sound, and don't keep it longer than you need it. The library keeps nothing.
- The first 20 ms or so of each user can be missing. Lost packets are filled in, as Opus does it.
- **It is uncertain.** Discord doesn't promise that bots can hear, and doesn't describe how a bot asks for one user's sound. It worked in a real call on 27 December 2026, with one user. It may stop working.

## The network

Voice needs UDP to the internet, to ports that Discord chooses. No port has to be open from outside. If a firewall blocks it, `join` says after a while that the voice server doesn't answer over UDP.

A call has three threads, and one more if there is an `on_sound`. Each packet has 20 ms of sound in most files, so a machine that is busy all the time makes it stutter.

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

`heard` has the packets that the users in the channel could decrypt. The test fails if they couldn't, or if a packet wasn't encrypted. `speak` lets a user say something, and `is_listened_to` tells whether the bot asked for it. `break_voice`, `leave_voice`, `leave_voice_with_key`, `stop_encryption` and `start_encryption` show what your bot does when things go wrong. `add_stage_channel` makes a channel without the encryption.

On the real Discord, `/voicetest` of [the example bot](../examples/bot) joins your channel and plays a tune. `/listentest` listens to you for 5 seconds, and plays that back.

[VOICE_PLAN.md](VOICE_PLAN.md) has the plan from before, with the other way that it recommended.
