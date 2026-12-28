# The generator

It writes the models, requests and endpoints in `library/discord_rt/src/generated` from Discord's OpenAPI file. It is written in Rattle too.

| File | What it is |
|---|---|
| `openapi.json` | [Discord's file](https://github.com/discord/discord-api-spec), as it was on 2026-12-27. Its license is in `LICENSE-openapi` |
| `names.json` | The name and description of each function, the names of types, and which endpoints have a function that is written by hand |
| `src` | The generator |

After a change to any of them:

```
toolchain/run.sh bazel run //codegen -- /work/codegen/openapi.json /work/codegen/names.json /work/library/discord_rt/src/generated
```

With `--check` at the end, it only says whether the files there are what it would write. Never change `enums.rt`, `models.rt`, `requests.rt` or `endpoints.rt` by hand. `read.rt` and `write.rt` are written by hand.

It stops at an endpoint that `names.json` doesn't have. So a newer file from Discord needs a decision about each new endpoint: a name under `operations`, or `by hand: ` and the function's name under `skipped`. It also stops if there is no such function in `src/rest` or `src/login`.

Where Discord's documentation and its file don't agree, the documentation is right. `required`, `optional` and `bits` in `names.json` list those places.
