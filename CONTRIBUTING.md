# Helping out

Thank you! Small changes are welcome right away. For a large one, please open an issue first.

## Setting up

You need Docker and some 20 GB of space. The compiler is made for x86-64 Linux, and also runs on a Mac. On Windows, work on the library in WSL: only the scripts for bots have a `.bat` file.

```sh
toolchain/install.sh                  # gets the compiler
toolchain/run.sh bazel test --build_tests_only //...     # runs the tests, and compiles each example in the docs
```

The first run takes a while. **No test needs a token or Discord.** A small Discord in `library/discord_rt/src/tests/mock.rt` plays the other side.

## Rules

- **Everything is written in Rattle.** It looks like Rust and isn't, so check the version in `toolchain/versions.env` instead of guessing.
- **A bot that compiles with 1.0 compiles with every 1.x.** [STABILITY.md](docs/STABILITY.md) says what that means.
- **Use Discord's official documentation** for each field, limit and event, and link to it in the pull request.
- **Never print a token**, and never commit one.
- **Messages ping nobody** unless the bot says so.
- **Only bots.** Nothing that signs in as a user.

## Code

- [STRUCTURE.md](docs/STRUCTURE.md) is a map of the files, and says where new code goes.
- Simple English, small functions, and comments that say why.
- Each public function has a comment with an example. `//doctest:examples_test` compiles it, from `doctest/examples.rt`. After a change to an example, write that file again:
  `toolchain/run.sh bash -c 'bazel build //doctest:write_examples && cp -f bazel-bin/doctest/written.txt doctest/examples.rt'`
- Each change has a test that fails without it.
- What a user can do belongs in `library/discord_mock` too, so that bots can test it.
- Don't edit `library/discord_rt/src/generated`. Change `codegen` and run it, as [codegen's own comments](codegen/src/main.rt) say.
- A line in `CHANGELOG.md` for what users of the library notice.

## Proofs

Everything in `library` is proved. If you change something there, check it again, which takes over an hour the first time and minutes after that:

```sh
toolchain/run.sh bazel build //library/json
```

Never weaken a contract, add an axiom or turn off a proof to make something build. If it doesn't work out, say so in the pull request. [PROOFS.md](docs/PROOFS.md) lists what isn't proved. A function that reads, writes, waits or looks at the clock needs `#[unconfined]`, and the prover says so if it is missing.
