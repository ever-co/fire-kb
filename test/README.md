# test/ — the test catalogue

**Nothing here reaches a user.** This folder holds test entries: small models, their pins, and the few files that
stand in place of the catalogue's in a **test build**, the release the nightly run with real engines uses (spec
K16, `specs/K16-test-catalogue/`; Fire's `KR-F20-3`).

## What it holds

| Slot | Entry | File | Size |
|---|---|---|---|
| text | `model.test-smollm2-135m-instruct` | SmolLM2 135M Instruct, Q4_K_M | 105 MB |
| embeddings | `model.test-bge-small-en-v1-5` | bge-small-en-v1.5, Q8_0 | 37 MB |
| stt | `model.test-whisper-tiny` | Whisper tiny, the engine's own file | 78 MB |

And two files that stand in place of the catalogue's: `engines/llama-cpp/recipes/verify.yaml` (the text proof
checks that a short turn ends and counts its tokens, not what it says) and `policy/intents.yaml` (no speed
floor). The text model is planned for the intent `fastest` with the workload `chat`: its context, 8,192 tokens,
is less than every other intent and both tool workloads ask.

## How it is laid over the catalogue

A file here sits at the path it would have in the catalogue: `test/models/<family>/<model>.md`,
`test/artifacts/<group>.yaml`, `test/engines/<engine>/recipes/verify.yaml`. In a test build it is added to the
catalogue, or — where the catalogue has a file of that path — stands in its place. Every file that stands in
place of one is listed in `overlay.yaml` with its reason, and an edited copy with the digest of the catalogue's
file it was made from. Three files are never replaced: `policy/hosts.yaml`, `policy/licences.yaml` and
`policy/citable-sources.yaml`.

An article or a pin added here is named as a test entry: its name starts with `test-`. Nothing of the catalogue
may refer to it, or take such a name.

## A test build

```text
tools/target/debug/kb compile --test --channel edge --out <dir>
tools/target/debug/kb keygen --out-dir <keys> --name nightly          # a throw-away key, outside the checkout
tools/target/debug/kb sign --manifest <dir>/manifest.json --role dev --key-file <keys>/nightly.key
tools/target/debug/kb verify --manifest <dir>/manifest.json --key dev=<keys>/nightly.pub --channel edge --allow-test
fire kb sync --kb-source <dir> --kb-keys <folder holding dev-nightly.pub> --channel edge
```

A test build is an edge build. It carries this file in its bundle, as `files/test/README.md`: that is its mark.
`kb verify` refuses a release that carries it unless told `--allow-test`, the workflow that publishes a release
never passes `--test` or `--allow-test`, and a test build is signed with a throw-away development key that no
released Fire trusts. A public build walks past this folder and is the same bytes with it as without it.

A test build carries no candidate: the unverified tier is the public release's. It is not evidence about the
catalogue's own models either: its text proof is weaker than the catalogue's.

## What a runner needs

The speech engine's Linux build loads the system's C++ and OpenMP runtimes, `libstdc++.so.6` and `libgomp.so.1`,
which its archive does not hold (spec K16, D-K16-15). Its install asks for both (`scan.libstdcxx`,
`scan.libgomp`), so a runner without them gets no speech engine at all. A runner that sets the speech model up installs
both first; on Debian and Ubuntu they are the packages `libstdc++6` and `libgomp1`.
