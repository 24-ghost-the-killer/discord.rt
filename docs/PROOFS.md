# What is proved

Rattle's prover accepts these parts. `toolchain/run.sh bazel build //...` checks them again. The first time takes over an hour, since Rattle's own library is proved too.

| Part | What is proved |
|---|---|
| `gateway` | `step` only ever makes a transition that the table in `specs/Lib.antt` allows, and always returns. It does exactly what the second table there says for each event, so it identifies only after `HelloFresh`, and resumes only after `HelloAgain`. After a close code that Discord means for good, it never connects again, and the wait before a new try is exactly 1 s, 2 s, 4 s and so on up to 64 s |
| `rate_limit` | `count` never grants a request over the limit, and only refuses at the limit. `Window` never counts more than its limit, always lets a request through while there is room, never says to wait 0 ms, and always returns |
| `voice` | `step` for the connection to a voice server does exactly what its table says for each event. After a close code that means it, the bot stays away. Reading packets and Ogg files has no undefined behavior |
| `permissions` | Owners and administrators may do everything. A denied permission is gone unless something allows it, for each single bit. It never panics and always returns |
| `json` | Reading and printing never panic, on any text or value |
| `http`, `websocket` | No undefined behavior, whatever bytes come in. A panic isn't ruled out |
| `opus` | The same, whatever is in a packet. That it gives the right sound is only tested, against the reference and with the 12 official files |
| `mp3` | The same, whatever is in a file. That it gives the right sound is only tested, against Apple's decoder |
| `crypto`, `tls`, `mls`, `dave` | The same, also for the check of Discord's Ed25519 signatures and for messages and sound from strangers in a call. This doesn't mean that the encryption or the signatures are secure |
| `discord_rt`, `discord_voice`, `discord_mock` | No undefined behavior: no index outside a list, no sum that overflows without a word, no memory that is used after its end. That is all. A panic isn't ruled out, and nothing is proved about what they do. Their own tests are only run |
| Rattle's own `inflate`, for `Client::compressed` | It unpacks exactly what the zlib format says, and never panics. That proof comes with Rattle |

The two templates for new bots are proved the same way, with `NAME_proved` in their `BUILD.bazel`. The example bots and the programs that run the tests aren't proved. **Your own bot isn't either, until you prove it.** The scripts build it without a proof, which takes seconds and not over an hour. To check it, build a target without `proved = False`, as `NAME_proved` is.

The tools `codegen`, `doctest` and `website` have no undefined behavior. `bazel build //...` checks that with `codegen_proved` and the like. The ones that you run are the same code without the proof, since they would have to prove Rattle's whole library first.

## What the proofs don't say

- That stack or memory never run out. The JSON parser stops at 128 levels, which is tested and not proved.
- That JSON is read correctly. That is only tested.
- That the bot as a whole keeps to Discord's limits. The proof is about `count`, which counts for one window. That no second has more than 50 requests, wherever it starts, is only tested, with 20,000 random times. How `Limiter` puts windows together, and what it learns from Discord's answers, is only tested.
- That `in_channel` and `usable` follow all of Discord's rules. That is only tested, also against a second calculator.
- That the queue of events keeps to its limit, and tells of each loss. That is only tested.
- That shards keep to one Identify in 5 seconds. That is only tested.
- That `Session` does what each phase asks for, or that it reports the right event. The proof is about which phase may follow which, and after which `Hello`.
- That the encryption is secure, that certificates are judged rightly, or that timing gives nothing away. [TLS.md](TLS.md) says how it is tested.
- That the encryption of voice is secure or right, that sound never goes out unencrypted, or that packets go out in time. All of that is tested. [VOICE.md](VOICE.md) says what the risks are.
- That a forged request never reaches a bot. The check of the signature has no undefined behavior, and that is the proof. That it takes the right signatures and refuses others is tested, with Wycheproof's and Discord's cases.
- Anything about a bot that is built with `proved = False`, also if every library under it is proved. Rattle gives no guarantees for such a program.
- Which compiler checked the proofs. `MODULE.bazel` names a commit of Rattle, and `toolchain/run.sh` takes its own copy of that commit instead, with a compiler that somebody else built. `toolchain/install.sh` only takes it if its hash is the known one, and `toolchain/bootstrap.sh` builds the same file from the source.
