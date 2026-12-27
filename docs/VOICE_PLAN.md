# The plan for voice

**The decision, on 27 December 2026: way A, all in Rattle.** This page compared two ways to build voice before there was any code. It recommended the other one, and the reasons still hold: no expert has reviewed the encryption here, and Rattle promises nothing about timing. [VOICE.md](VOICE.md) has what came of it.

## In short

- **Voice without end-to-end encryption is over.** Discord says that since 1 March 2026 it only supports calls with DAVE, its end-to-end encryption. So DAVE isn't an extra for later. Without it, a bot can't take part at all.
- **DAVE is the hard part.** It needs group encryption with MLS, AES-128-GCM and secret keys on the curve P-256. This library has none of these, and Rattle can't promise that such code keeps its secrets.
- **I recommend a small helper program** for DAVE and Opus, which uses Discord's own `libdave` and the usual `libopus`. All the rest is in Rattle.
- **The price:** the helper isn't written in Rattle, and it is one more program to run. If "only Rattle" matters more than that, the other way is possible, but it takes much longer, and I would call it an experiment.

## What voice needs

| Part | What it does | What is there |
|---|---|---|
| Main gateway | Asks to join, and gets the address, a session and a token | Nearly all. `Event::VoiceServer` and `VoiceChanged` exist, and only the request to join is missing |
| Voice gateway, version 8 | A second WebSocket with opcodes of its own, some of them binary, and its own heartbeat and resume | WebSocket and TLS. The steps would be a table that is proved, as in `gateway` |
| UDP | Finds out the bot's own address, then carries the sound | `UdpSocket` in Rattle |
| Transport encryption | Encrypts each packet up to Discord's server | Close. Every server takes `aead_xchacha20_poly1305_rtpsize`, and that needs a small step more than our ChaCha20-Poly1305. AES-256-GCM is only preferred |
| Opus | Packs the sound, 48 kHz in stereo | Nothing |
| DAVE | Encrypts each frame from one user to all others, so that Discord can't listen | Nothing but SHA-256, HMAC and HKDF |
| Timing | A packet at an even pace, usually every 20 ms, for as long as the sound lasts | A thread for each call could do it. Nobody has measured how even it is |

**Playing files doesn't need Opus code.** A file that is in Opus already can go out as it is, and `ffmpeg` makes such files. Code for Opus is only needed to make sound in the program, to change its volume, to mix, or to understand what users say.

## DAVE

All who are in a call form a group with MLS (RFC 9420). Discord's server passes the messages on, and tells the group whom to add and remove, but doesn't have the keys.

- **Joining:** the client sends a key package, and gets a welcome or takes part in a commit.
- **Keys:** each time somebody comes or goes, the group has new keys. Each speaker has one of their own, which also moves on by itself.
- **Frames:** each frame of Opus is encrypted with AES-128-GCM, and a few bytes after it say how to open it.
- **Changes:** old and new keys are both valid for some seconds. A client that can't follow says so, and starts anew.

The cipher suite is fixed: P-256, AES-128-GCM and SHA-256. Unlike for TLS, ChaCha20 is no way out here.

## Way A: all in Rattle

To write: MLS with its tree of keys, HPKE, AES-128-GCM, key exchange and signing on P-256, DAVE's frames, and Opus for those who need it.

**For it**
- One program and one language, as this project set out to be.
- Rattle can prove that the reading of all these messages has no undefined behavior. With data from strangers in a call, that is worth something.

**Against it**
- **Secrets may leak through timing.** AES and P-256 with secret keys have to take the same time for every key. Rattle has no AES instructions, and promises nothing about timing. That is why 1.4 left out AES for TLS. Our code for P-256 has branches that depend on its numbers, which is fine for checking signatures and wrong for secret keys, so it would have to be new.
- **Nobody would review it.** MLS is large and easy to get wrong in ways that still seem to work. A mistake breaks the promise to everybody in the call, and not only to the bot.
- **Opus is a large codec.** A decoder can be compared with the official test files. An encoder that sounds good is a project of its own.
- **Discord goes on changing DAVE,** and each new version would be work here.

## Way B: a helper program

A small program with `libdave` and `libopus`. The bot sends it the messages of the group and the frames, and gets back what goes to Discord.

| In Rattle | In the helper |
|---|---|
| Joining, the voice gateway, resuming | The group and its keys (`libdave`) |
| UDP, the pace, the transport encryption | Encrypting and opening each frame (`libdave`) |
| Reading files with Opus in them | Making and reading Opus, only if the bot asks (`libopus`) |
| The queue, pause, stop, who speaks | |

**For it**
- Discord wrote `libdave` itself (MIT license, C++), and Trail of Bits reviewed the work on DAVE. `libopus` is what nearly everybody uses (BSD license).
- New versions of DAVE mostly mean a new `libdave`.
- **The helper never sees the bot's token,** nor the token for the voice server. If somebody breaks into it with a bad frame, they get the sound and the keys of the calls, but not the bot.
- If it crashes, the bot goes on and the call starts anew.

**Against it**
- It isn't Rattle, and Rattle proves nothing about it.
- One more program to build, start and keep up to date. **Rattle can't start other programs**, so a script, systemd or Docker has to start both.
- Each frame takes a way to the helper and back, 50 times a second for each voice. On one machine that should be far below a millisecond, and I would measure it first.

**How they would talk:** over `127.0.0.1`, since Rattle has no named local sockets, with a random key that both get at the start, as `LimitServer` does. Anybody else on that machine is then kept out. Each message has a length with a limit, and both sides end the connection at the first wrong one.

### Why not call the libraries directly?

Rattle can call C, and `libdave` has functions for C. That saves the second program. But then C++ code that reads strangers' data runs in the same memory as the bot's token, and a mistake there takes the whole bot down. It would also have no more Rattle in it than the helper way. So I don't recommend it.

## Side by side

| | A: all in Rattle | B: helper |
|---|---|---|
| Only Rattle | Yes | No. The helper is a small program in C++ |
| Safe encryption | Can't be shown | As good as Discord's own |
| Plays files in Opus | Yes | Yes |
| Changes volume, mixes, makes sound | Only after an encoder is written | Yes |
| Understands what users say | Only after a decoder is written | Yes, as far as Discord sends it |
| Programs to run | 1 | 2 |
| Work | By far the most, and most of it is encryption | The gateway, UDP and a thin helper |
| When DAVE changes | Work here | Mostly a new version of `libdave` |

## The recommendation

**Way B**, in these steps, each with tests before the next:

1. **The connection, in Rattle:** joining, the voice gateway with its proved steps, UDP and the transport encryption. The mock plays the voice server.
2. **The helper with DAVE,** and the first real call. Everything else depends on this, so it comes before any comfort.
3. **Playing files** that are in Opus, with pause, stop, a queue and an event at the end.
4. **Opus in the helper:** volume and sound that the program makes.
5. **Listening,** as the last part and marked as uncertain, since Discord's page doesn't promise it. A bot that listens needs the users' consent, and the documents have to say so.

It would be a crate of its own, `discord_voice`, so that bots without voice get nothing new. The voice server's token stays a `Secret`, and neither keys nor sound are ever logged. If the helper is missing or DAVE fails, joining gives an error. **It never falls back to sound that isn't encrypted**, unless Discord itself moves the call there.

**Tests without a token:** the mock voice server, the examples in the RFCs for MLS and XChaCha20, broken packets of every kind, and calls between two helpers. Only a real call shows whether Discord takes it, and that needs your yes and your bot.

## Risks

| Risk | What helps |
|---|---|
| Discord's page leaves out details, such as what exactly the transport encryption covers | A real call early, in step 2 |
| `libdave` doesn't build easily, since it needs an MLS library and OpenSSL | Build it in Docker with fixed versions and hashes, as the compiler here |
| Users don't want a second program | `new_bot.sh` and the documents set up both. Bots without voice don't need it |
| The pace isn't even, and the sound stutters | Measure it before step 3. Discord's clients even out small gaps |
| A mistake in `libdave` or `libopus` | The helper has no token, no access to files and no other network, as far as Docker or systemd can arrange that |
| Calls with DAVE need something that bots can't do | Step 2 shows it before the rest is built |

## What I couldn't find out

- Whether `libdave` comes ready to use for Linux. Its page lists 7 files for version 1.3.0, but they didn't load.
- What exactly happens to a bot without DAVE now. There is a close code for it, 4017 (E2EE/DAVE protocol required), and Discord's announcement speaks of all clients and applications.
- Which versions of DAVE Discord still takes. The document describes 1.1.
- Whether Discord promises that bots can hear. It says that the server sends the sound of all users, and no more.
- Some details of DAVE come from summaries of its document. Before building, each has to be checked against the text itself.

## The sources

- [Discord's page about voice](https://docs.discord.com/developers/topics/voice-connections)
- [The document about DAVE](https://daveprotocol.com)
- [libdave](https://github.com/discord/libdave), and [davey](https://github.com/Snazzah/davey), another one in Rust
- [Opus](https://opus-codec.org)

## The decision

A, for the sake of only Rattle. What this page says about its risks stays true, and the documents for voice have to repeat it.
