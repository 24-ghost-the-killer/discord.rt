# Music

Tested on the pretend Discord with `v2.1.0`. In real calls, voice is new and was only tried in short ones, and no expert has reviewed its encryption. The user has to know that before the plan is approved, so write it in the plan.

The bot plays MP3 and Opus files (`.ogg`, `.opus`) from the folder `data/music` of the project. Add `"@discord_rt//:discord_voice",` to the `deps` of `bot` **and** of the binary in `BUILD.bazel`, and `intents::GUILD_VOICE_STATES` to the intents. The bot needs the permissions `CONNECT` and `SPEAK`.

`main.rt` gives the bot `discord_voice::Voice::new()` and `"/data/music"`, and a test gives it `Voice::for_tests()` and a folder of its own. `run` in `lib.rt` takes both, and `music` is a `pub mod` in `commands.rt`:

```rattle
let voice = Arc::new(commands::music::voice(voice));
let client = voice.attach(client);
let framework = commands::framework(&voice, songs);
```

`commands.rt` gets one more line, `music::add_to(framework, voice, songs)`. `src/commands/music.rt`:

```rattle
//! Music from the bot's own files.

use discord_rt::{Action, Call, Command, CommandOption, Error, Framework, OptionKind, Reply, escape};
use discord_voice::{Track, TrackEnd, Voice, VoiceCall, VoiceEvent};
use std::fs;
use std::sync::Arc;

/// The files in this folder are the songs. A name is what a user chooses, so it never becomes a path by itself.
fn songs(folder: &str) -> Vec<String> {
    let mut all = Vec::new();
    if let Ok(files) = fs::read_dir(folder) {
        for file in files {
            let Ok(file) = file else { continue };
            let name = file.file_name().to_string_lossy().to_string();
            if [".mp3", ".ogg", ".opus"].iter().any(|end| name.to_lowercase().ends_with(*end)) {
                all.push(name);
            }
        }
    }
    all.sort();
    all
}

/// A voice that leaves when there is nothing more to play, also if the last file was broken.
pub fn voice(new: Voice) -> Voice {
    new.on_event(|call, event| {
        if let VoiceEvent::Ended { track, why } = event {
            if let TrackEnd::Failed(error) = why {
                eprintln!("Track {track} is broken: {error}");
            }
            // The next song may have started already, and then it doesn't wait any more. So look at both, in this order.
            if call.waiting() == 0 && call.playing().is_none() {
                call.leave();
            }
        }
    })
}

/// Adds the commands of this file. `Client` has to go through `voice.attach`.
pub fn add_to(framework: Framework, voice: &Arc<Voice>, folder: &str) -> Framework {
    let (for_play, for_skip, for_stop) = (voice.clone(), voice.clone(), voice.clone());
    let (folder, for_list) = (folder.to_string(), folder.to_string());
    let song = CommandOption::new(OptionKind::Text, "song", "Which one").required().autocomplete();
    framework
        .add(
            Action::new(Command::slash("play", "Plays a song in your channel").option(song), move |call| {
                play(call, &for_play, folder.as_str())
            })
            .suggest("song", move |_, typed| {
                let typed = typed.to_lowercase();
                let mut found = Vec::new();
                for name in songs(for_list.as_str()).iter() {
                    // Discord shows 25 at most, and a name has 100 letters at most.
                    if found.len() < 25 && name.len() <= 100 && name.to_lowercase().contains(typed.as_str()) {
                        found.push((name.clone(), name.clone()));
                    }
                }
                Ok(Reply::Suggestions(found))
            })
            .server_only(),
        )
        .add(
            Action::new(Command::slash("skip", "Goes on to the next song"), move |call| {
                current(call, &for_skip)?.skip();
                call.say("Skipped.")
            })
            .server_only(),
        )
        .add(
            Action::new(Command::slash("stop", "Stops the music"), move |call| {
                let now = current(call, &for_stop)?;
                now.stop();
                now.leave();
                call.say("Bye!")
            })
            .server_only(),
        )
}

/// The bot's call in this server, if the one who asked is in it too.
fn current(call: &Call, voice: &Voice) -> Result<VoiceCall, Error> {
    let now = voice.call(call.guild_id()?).ok_or(Error::Say("Nothing is playing.".to_string()))?;
    if !now.users().contains(&call.interaction.user.id) {
        return Err(Error::Say("Come to my channel first.".to_string()));
    }
    Ok(now)
}

fn play(call: &Call, voice: &Voice, folder: &str) -> Result<(), Error> {
    let wanted: String = call.get("song")?;
    // Only a name from the list, so that nobody can ask for another file of the computer.
    let Some(name) = songs(folder).into_iter().find(|it| *it == wanted) else {
        return Err(Error::Say("I don't have that song.".to_string()));
    };
    let guild_id = call.guild_id()?;
    let state = call.context.cache.voice(guild_id, call.interaction.user.id);
    let Some(channel_id) = state.and_then(|it| it.channel_id) else {
        return Err(Error::Say("Join a voice channel first.".to_string()));
    };
    let old = voice.call(guild_id);
    if old.as_ref().is_some_and(|it| it.channel_id() != channel_id) {
        return Err(Error::Say("I'm playing in another channel.".to_string()));
    }
    // Before the bot joins, or it would stay there with nothing to play if the file can't be opened.
    let track = Track::file(format!("{folder}/{name}").as_str())?;
    // Joining takes longer than Discord waits for an answer.
    call.later(false)?;
    let now = match old {
        Some(now) => now,
        None => match voice.join(call.context, guild_id, channel_id) {
            Ok(now) => now,
            Err(error) => {
                eprintln!("{error}");
                return Err(Error::Say("I can't come to your channel. May I be there?".to_string()));
            }
        },
    };
    // A song that was just added may not have started yet, so it also counts those that wait.
    let is_first = now.waiting() == 0 && now.playing().is_none();
    let _ = now.play(track)?;
    let what = if is_first { "Now playing" } else { "Next" };
    call.say(format!("{what}: {}", escape(name.as_str())).as_str())
}
```

`VoiceCall` also has `pause`, `resume`, `set_volume` and `play_over`, and `docs/VOICE.md` of the library shows them. In a test, `discord.enter_voice(channel_id, user)` puts somebody in a call, and `discord.wait_until(move |it| it.heard(channel_id).len() > 10)` waits for sound. Rattle has no `include_bytes!`, but silence is easy to make, and real enough to play:

```rattle
/// An MP3 file of silence, with 26 ms in each frame. Real enough to play.
fn silence(frames: usize) -> Vec<u8> {
    let mut all = Vec::new();
    for _ in 0..frames {
        let mut frame = vec![0xffu8, 0xfb, 0x90, 0x00];
        frame.resize(417, 0);
        all.extend(frame);
    }
    all
}
```

Test at least that the bot stays while a song waits, and that it leaves after the last one, also if that file is broken. Things happen at the same time here, so a test can pass by luck. Run them many times before you trust them:

```sh
docker exec NAME-build bash -c 'cd /work && bazel test --nocache_test_results --runs_per_test=20 --local_test_jobs=4 //:bot_test'
```

Make the folder `data/music` for the user, and say in the hand-over that songs go there and that voice is new.
