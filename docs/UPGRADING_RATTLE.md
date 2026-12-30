# Changing to a newer Rattle

Rattle is a research preview, and any commit of it may break code that worked before. So this library works with exactly one, and each release says which. This page is for whoever moves it to another. **If you write a bot, you need none of this:** take the compiler that the release names, with `toolchain/install.sh`.

## What names the version

| Where | What |
|---|---|
| `toolchain/versions.env` | The commit, the hash of its compiler, and where a finished one is |
| `.bazelversion` | The same as in Rattle's repository at that commit |
| `library/discord_rt/BUILD.bazel` | Parts of Rattle outside of its own library: `examples/zlib` and `third_party/adler2`. Rattle may move them at any time |

Nothing else does. `MODULE.bazel` only names the place where the compiler is.

## Is it worth it?

Good reasons are a bug in the compiler or in Rattle's library that hits bots, or something that this library needs. A newer number alone isn't one. Read what changed between the two commits first, above all in `rattle/library/std`, `rattle/bazel` and `rattle/docs`.

## 1. Get a compiler

Anthropic publishes none, so there are two ways:

- **Build it.** Change `RATTLE_COMMIT`, and take out the hash. `toolchain/bootstrap.sh` then takes hours, and wants more memory than most laptops have.
- **Take somebody's build.** Then the hash is all that protects you, since a compiler can put anything into a bot. Only take one that several people built by themselves with the same result, and see that at least one of them shows how. The comment in `versions.env` says how that was with the one now. A hash that stands next to the download proves nothing.

Write the commit, the hash and the address into `versions.env`. `install.sh` refuses a file with another hash.

Try this beside what you have. The scripts use the volume `rattle-toolchain`, so copy that first, and put it back if you give up:

```sh
docker volume create rattle-old
docker run --rm -v rattle-toolchain:/from:ro -v rattle-old:/to debian:trixie-slim cp -a /from/. /to/
```

## 2. Make it compile

From the bottom to the top, since each crate needs those before it:

```sh
docker rm -f discord-rt     # the container still has the old one
for crate in json permissions rate_limit gateway crypto http websocket tls mls dave voice discord_rt discord_voice discord_mock; do
  toolchain/run.sh bazel test --build_tests_only "//library/$crate/..." || break
done
toolchain/run.sh bazel test --build_tests_only //tests/...
```

`--build_tests_only` leaves the proofs out, so this is quick once Rattle's own library is built. What has changed before, or is likely to:

- **Names and types in `std`.** Rattle's follows Rust's, but isn't the same, and it fills gaps over time. Look into its source and not into Rust's documents.
- **What a closure or a trait object needs,** such as `Unconditional` and `Drop`. `framework/action.rt`, `endpoint.rt` and `cache/outside.rt` have the hard cases.
- **The rules for Bazel,** such as `proved` and `test_deps`.

If something became possible that this library works around, that is a change of its own, for later. The comments with "Rattle has no" show where.

## 3. Prove it again

```sh
toolchain/run.sh bazel build //library/...
```

The first time takes over an hour, as Rattle's own library is proved again too. If a proof of ours fails:

- **Never weaken what is proved, add an axiom, or set `proved = False` to get past it.** That would make [PROOFS.md](PROOFS.md) wrong without anybody seeing it.
- Look whether the code is wrong first. A stricter prover may have found something.
- Then help the prover: with an explicit check, `wrapping_`, `saturating_` or `.get()`, or with a proof in `proofs`.
- If nothing helps, stay with the old commit, and say so in an issue.

## 4. Test it

1. `toolchain/run.sh bazel test --build_tests_only //...` runs every test, and compiles every example.
2. The check of the generated code, as `.github/workflows/tests.yml` runs it.
3. `toolchain/new_bot.sh --local build/trial_bot && build/trial_bot/bot.sh test` for a project of its own.
4. The example bots at the real Discord: `/testall` in `examples/bot`, and a day of running. The tests don't see a slow leak, or a timer that is off.
5. The time that `//library/tls:tls_test` takes, before and after. A new compiler can make the encryption much slower.

**Timing needs eyes.** `crypto` avoids branches and table lookups that depend on secrets, but a compiler may put a branch back in. No test here sees that. So if the part of the compiler that writes machine code changed, look at what it makes of `same` in `library/crypto`.

## 5. Release it

A bot has to change its compiler together with the library, so a new Rattle is never in a release for small fixes. Say it at the top of the notes in [CHANGELOG.md](../CHANGELOG.md), with the new commit, and that `toolchain/install.sh` has to run again.
