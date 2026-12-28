# K16 — A test catalogue for runs with real engines

Fire's nightly run does what a person does, with real engines, on a Linux machine with a processor and no card:
it sets a model up, serves it, asks each model type for an answer, and undoes it all. The public catalogue
cannot carry that run by itself: its smallest text model is 1.28 GB, its only embedding model 639 MB, its text
proof asks a model what the capital of France is, a benchmark that requires a reading of mains power is not met
by a server, and a model that exists only to be tested with has no place in it. Fire asks seven things for the
run, its `KR-F20-3` (Fire's F20, §9.12).

This spec is the answer. Decisions are `D-K16-n`; what Fire has to do is a request, `R-K16-n`. No weights are
downloaded to write an entry: every size and digest is what the model hub's API or a release's API states for a
file at a pinned revision, read on the day its source says. The evidence that it works is Fire's nightly run
(§9).

## 1. Scope

In:

1. A place for test entries that no public release carries: the folder `test/`, a switch of `kb compile`, and
   the checks that keep the two apart (§2).
2. Three test models, each pinned: text, embeddings, speech to text (§3).
3. A proof a model of 135 million parameters passes, and no speed floor, in a test build only (§4).
4. What a benchmark asks of a machine that states no power supply — for every release, not only a test build
   (§5).
5. The processor build of llama.cpp for Linux x86-64 pinned under the engine's own name, and what the speech
   engine's Linux build loads from the system (§6).

Out: Fire's code and the nightly's workflow (requests only, §7); any `verified` claim; a change to what a public
release offers anyone — §5 and §6 change two requirements and one pin's name, and nothing else of the public
catalogue moves.

## 2. The test catalogue

**D-K16-1 — `test/` is laid over the catalogue.** `test/` at the repository's root holds files at the paths they
would have in the catalogue: `test/models/<family>/<model>.md`, `test/artifacts/<group>.yaml`,
`test/engines/<engine>/recipes/verify.yaml`. The **test tree** is the catalogue with `test/` laid over it: a file
of `test/` is added to the catalogue, or — where the catalogue has a file of that path — stands in its place.
Two files are the overlay's own and are laid over nothing: `test/README.md`, which says what a test build is and
how one is made, and `test/overlay.yaml`, the list of D-K16-4.

*Why an overlay and not a tier of marked entries.* A mark on an entry (a status, a field) is a new word in a list
Fire reads closed, and would have to reach Fire before the first test model could be written (`DECISIONS.md`
K-52). A file that is simply not there needs nothing of Fire: a test build is an ordinary release that holds a
few more entries and two other files, in the shapes Fire reads.

**D-K16-2 — A public build never reads it.** `kb compile` without the switch, and every other verb that reads the
catalogue (`gate`, `results`, `candidates`), walks past `test/`. A checkout compiles to the same bytes with the
folder as without it; a test holds that.

**D-K16-3 — Both trees are validated, each whole.** `kb validate` checks the catalogue with `test/` out of
sight. So a reference from the catalogue into the test catalogue is an unresolved reference like any other, a
test pin is no pin of the catalogue, and nothing public can come to depend on a test entry without the check
of references failing. Then it checks the test tree, under every rule: a test pin is used (by a
test model), a test model's `quant` is on the ladder, its sources have dates, the naming rule reads its files. A
finding in a file of `test/` is reported at that file's real path. One check is not repeated for the test tree:
the unverified tier's. A test pin may be the same file as a build of a candidate — the first test model is — and
the two tiers of a *public* release still never hold one file twice.

**D-K16-4 — What stands in place of a catalogue file is listed, with its reason.** `test/overlay.yaml` names every
file of `test/` that replaces one: its path, why, and — for a replacement that is an edited copy — the SHA-256 of
the catalogue's file it was made from (`made_from`). A replacement that is not listed is refused; so is a listed
one that replaces nothing. When the catalogue's file changes, a stated `made_from` stops matching and
validation fails until the change is carried over: an edited copy cannot fall behind unseen. Three files are
never replaced: `policy/hosts.yaml`, `policy/licences.yaml` and `policy/citable-sources.yaml`. A test build
downloads only from the hosts a public release allows, under its licence policy, and the naming rule's one
exception stays the catalogue's.

**D-K16-5 — What `test/` adds is named as a test entry.** An article or a pin that `test/` adds has an id whose
name starts with `test-` (`model.test-…`, `family.test-…`, a pin `test-….gguf.q4-k-m`), and nothing of the
catalogue may take such an id. A plan, a log and an index then show at a glance what is a test entry, and no
later catalogue entry can collide with one.

**D-K16-6 — `kb compile --test` makes a test build, and the build says what it is.** The switch compiles the test
tree. It is accepted for the `edge` channel only. The bundle of a test build also carries the overlay's own
`test/README.md` (as `files/test/README.md`): that file is the mark. `kb verify` refuses a release that carries
it unless it is told `--allow-test`, and the workflow that publishes a release passes neither switch. So three
things stand between a test entry and a user: the default of the compiler, the publishing workflow's own
verification, and the signature — a test build is signed with a development key that no released Fire trusts
(`fire kb sync --kb-keys`).

*What a test build is not.* It is not a channel, not a release anyone is offered, and not evidence about the
catalogue's own models: its text proof is weaker (§4), so a model of the catalogue that passes in a test build
has not passed its proof. It carries no candidate either: the unverified tier is the public release's, and a
test build is read without it.

## 3. The test models

Three, the smallest that exercise a slot through the engine a public release would use. Each is pinned as every
model is: repository and revision, file, size and SHA-256 as the hub's API states them at that revision (the
large-file store's object id is the file's SHA-256).

| Slot | Entry | File | Bytes | SHA-256 | Licence |
|---|---|---|---|---|---|
| text | `model.test-smollm2-135m-instruct` | `SmolLM2-135M-Instruct-Q4_K_M.gguf` of `bartowski/SmolLM2-135M-Instruct-GGUF` at `09816acd5d99df7be770d85ea30822623dab342c` | 105,454,432 | `2e8040ceae7815abe0dcb3540b9995eaa1fa0d2ca9e797d0a635ae4433c68c2d` | Apache-2.0 |
| embeddings | `model.test-bge-small-en-v1-5` | `bge-small-en-v1.5-q8_0.gguf` of `ggml-org/bge-small-en-v1.5-Q8_0-GGUF` at `f2068edd9b54f2a369549ccc71f70ed273a2a801` | 36,685,152 | `f046db1dc724cf4f6f0a0c5917e922823b73eb1d27b8f9a9c2797f7866974804` | MIT |
| stt | `model.test-whisper-tiny` | `ggml-tiny.bin` of `ggerganov/whisper.cpp` at `5359861c739e955e79d9a303bcbc70fb988958b1` | 77,691,713 | `be07e048e1e599ad46341c8d2a135645097a538221678b7acdd1b1919c6e1b21` | MIT |

Read 2026-11-21: `https://huggingface.co/api/models/<repository>?blobs=true` for the first two,
`https://huggingface.co/api/models/ggerganov/whisper.cpp/tree/<revision>` for the third. 220 MB in all, against
the 2.07 GB of the smallest three of the catalogue.

**D-K16-7 — Text: SmolLM2 135M Instruct, four bits.** 134,515,008 parameters; 30 layers, three key-value heads of
64, a vocabulary of 49,152 and a context of 8,192 tokens, from the publisher's configuration at
`12fd25f77366fa6b3b4b768ec3050bf629380bac`. Fire's `KR-F20-3` names it. Its context is exactly the least the
intent `fastest` plans, and below what every other intent and the two tool workloads ask, so it is planned for
`fastest` with the workload `chat` and for nothing else. The file is a community conversion, and a line of the
unverified tier too; the hub gives no GGUF repository of the publisher's own for this model (read 2026-11-21).
Q4_K_M is
the floor of every intent for a model of this size class, so a smaller file would be planned by none.

**D-K16-8 — Embeddings: bge-small-en-v1.5, eight bits, the conversion of the engine's maintainers.** 33,212,160
parameters in the file; a BERT encoder of 12 layers and 12 heads of 32, a vocabulary of 30,522, an input of at
most 512 tokens, the first token's vector as the embedding (the file states that pooling). It is planned at a
fixed context of 512, the entry's `serving.max_input_tokens`. Chosen over a smaller or more recent model because
its conversion is published by the organisation that maintains the engine, so the pair of engine and file is one
its makers put together.

**D-K16-9 — Speech to text: Whisper tiny.** 39 million parameters, multilingual, in the engine's own file format,
from the same repository and revision as the catalogue's `model.whisper-base`. The engine's documentation gives
about 273 MB of memory for it; the entry's working set is that less the file. The quantised files of the same
model are smaller still and are not pinned: the documentation's memory figure is for this one.

Each test model has a family article of its own under `test/`, the speech model too: a family lists its sizes,
and the catalogue's family article may not list a test entry (D-K16-3).

**D-K16-10 — Each licence is read twice, at its source**, by two readers who do not see each other's verdict
(CONTRIBUTING.md). Read 2026-11-21:

| Model | Read at | First reader | Second reader |
|---|---|---|---|
| SmolLM2 135M Instruct | the publisher's card at the pinned revision (its header and its "License" section); the conversion's card | Apache-2.0; commercial use; no restriction; not gated | the same; notes that no sentence says the licence covers the weights apart from the card's own header |
| bge-small-en-v1.5 | the publisher's card at the pinned revision (its header and its "License" section); the licence file it links; the conversion's card | MIT; commercial use, which the card states in a sentence of its own; no restriction; not gated | the same verdict; notes that the linked file is the licence of the publisher's code repository and names another copyright holder, and that the sentence about commercial use is the card's, not the licence's |
| Whisper tiny | the publisher's README and LICENSE at the commit the catalogue cites; the card of the repository that hosts the file | MIT, "code and model weights" in the README's words; no restriction; not gated | the same |

Neither reader contests a row, and both verdicts are the stricter one. All three are `permissive`,
`restricted: none`.

## 4. A proof a tiny model passes, and no speed floor

**D-K16-11 — In a test build the text proof checks the mechanics.** The catalogue's
`engine.llama-cpp/verify` asks a model for the capital of France and looks for the word, and for a plan of two
sequences it asks for a tool call. A model of 135 million parameters is not entered for what it knows, and a run
that fails some nights on a question of geography tests nothing. `test/engines/llama-cpp/recipes/verify.yaml`
stands in place of that recipe in a test build (D-K16-4; its own writing, so no `made_from`). For the text slot
it keeps the three reads of the catalogue's recipe — the context, the sequences and the name the plan was
computed for are the ones the server reports — and replaces the question by two checks of one short turn: the
answer says how it ended (`choices[0].finish_reason`), and tokens were counted for it
(`usage.completion_tokens` of at least one). One variant for every system and device, as the catalogue's slot
variants are: the server's routes do not depend on either. The embeddings and speech variants are the
catalogue's, word for word: they check the shape of an answer and nothing a small model could get wrong.

The speech-to-text proof needs no stand-in: `engine.whisper-cpp/serve` sends the three-second recording and
asks that the text is not empty.

**D-K16-12 — In a test build no intent has a speed floor.** A missed floor ends a setup in review, which is right
for a person's machine and wrong for a runner that is there to prove the path. `test/policy/intents.yaml` stands
in place of the catalogue's (an edited copy: `made_from` holds it to the catalogue's file). It differs in one
thing: `speed_floor_tps` is null in every intent, and no slot states a `speed_floor`. Caps, weights, floors of
quantisation, contexts, workloads and the ladder are the catalogue's. A change under `policy/` takes two
reviewers; so does this copy.

## 5. Mains power on a machine that states no power supply

**D-K16-13 — A machine that reports no power supply at all is on mains.** Every benchmark profile requires
`power.ac_online` to be true, because a row measured on battery is not accepted. Fire's probe reads the power
supplies the system lists; a server, a virtual machine and a container list none, and the probe then states
neither `power.ac_online` nor `power.battery_present`. A requirement that reads an absent fact does not hold, so
under a plain requirement of mains power no benchmark row of such a machine counts — the nightly's runner, and
every server a person owns. So the five profiles' requirement is: mains power is stated, or no power reading is
stated at all (`{ fact: power.ac_online, exists: false }`). What is refused is what the rule is for: a machine
that says it is on battery.

*Why one fact and not two.* Fire judges a benchmark's requirement over the facts of that measurement: the `load`
facts and `power.ac_online`, and nothing else of the profile (Fire's `fire-bench`, `record.rs`, read 2026-11-21).
A term on `power.battery_present` would never be known there, and an unknown term makes the whole requirement
unknown — a battery machine's rows would be left unjudged, not refused.

*The cost.* A machine with a battery whose power reading failed would count as on mains. On Linux the probe
states `power.ac_online` whenever the system lists a mains supply, so that is a machine that lists a battery and
no mains supply at all — a fault worth a row's doubt, and rarer than a server.

The other requirement stays: less than a fifth of the processor busy with other work. A runner shared with other
jobs may miss it, and a row measured beside a build is not a figure of the machine. Whether a missed requirement
of a benchmark may end a setup anywhere but `DONE` is Fire's to say (`R-K16-3`), and Fire says it: the figures
count for nothing, and the setup is not held (Fire's D-F06-104).

## 6. The processor build for Linux, and the speech engine's libraries

**D-K16-14 — The processor build of llama.cpp for Linux x86-64 has a pin under the engine's name.** K-04 and K-17
keep one pin for one file: the processor builds are pinned for the setup brain's sidecar, and the engine's
install names those pins. Fire's nightly run is the evidence that the Linux build installs and serves, and
evidence is recorded against a variant and the pin it fetched. So `llama-cpp.b12287.linux-x64.cpu` is a pin of
`artifacts/llama-cpp.yaml`, with the address, size and digest of the sidecar's pin, and
`engine.llama-cpp/install#linux-x64-cpu` fetches and unpacks it. The sidecar's pin stays, for the sidecar. The
other processor builds keep their one pin until evidence is wanted for them too.

*Why a second pin is not a second file.* K-04 keeps one pin for one file so that a store does not hold the file
twice, and K-17 does not rename a pin other things name. Fire's store keeps a download by its digest, with the
ids of the pins that name it (Fire's `fire-store`, `store.rs`, read 2026-11-21): two pins of the same bytes are
one file on disk. So the engine's pin costs nothing on a machine that also has the sidecar, and no id is
renamed.

**D-K16-15 — What the speech engine's Linux build loads from the system is written where a person preparing a
machine reads it, and the install asks for it.** The archive of `engine.whisper-cpp` for Linux x86-64 needs the
C library at 2.34, which a fact states and the variant asks for, and the system's C++ and OpenMP runtimes,
`libstdc++.so.6` and `libgomp.so.1`, which the archive does not hold. The recipe's comment, the article's notes
and the article's "When not to use" say so. A fact states a library's presence only when a scan specification
of the release names the library (Fire's answer to `R-K11-5`). The order of K-43 holds for its shape: the schema
states the kind `shared-library` first, Fire reads it and writes `found.libraries`, and then a specification and
a condition are written (`R-K16-2`, DECISIONS.md K-56). The two specifications are `scan.libstdcxx` and
`scan.libgomp`, and `engine.whisper-cpp/install#linux-x64-cpu` asks `found.libraries` for both: a machine
without one is not offered the build, which would download and then fail its last step. The nightly's runner
brings the two libraries itself; `test/README.md` names them.

## 7. Requests to Fire

| Id | Request |
|---|---|
| `R-K16-1` | **Name the model of a slot other than text.** `fire plan --slots text,embeddings,stt` plans the three, and the ranking chooses the three test models at the intent `fastest` (§8). That is the ranking's choice, not the nightly's: on a machine where the catalogue's models rank first, a run would download 639 MB and 148 MB more. A `--model` that picks for the text slot only is not enough; a way to name the model of each slot makes the run's downloads its own decision. Fire's answer: D-F09-146 and D-F15-62, `--model [<slot>=]<name>` |
| `R-K16-2` | **The shape of a scan specification that names a shared library** (Fire's answer to `R-K11-5`, Fire's F02 D-F02-75): the kind's name and members, and the fact it gives a predicate, so that `engine.whisper-cpp/install#linux-x64-cpu` can ask for `libstdc++.so.6` and `libgomp.so.1` instead of failing at its last step. Stated in the schema here first, then read by Fire, then used. Fire's answer: D-F02-83 (D-K16-15, DECISIONS.md K-56) |
| `R-K16-3` | **Say what a benchmark's unmet requirement does to a setup.** A profile's `require` says whether a run's rows count. If a run whose rows do not count also cannot end `DONE`, a busy runner fails a setup that worked; the knowledge base holds that the two are different questions. Fire's answer: D-F06-104, the figures count for nothing and the setup is not held |
| `R-K16-4` | **Keep each leg's run log.** The nightly run is the evidence for `engine.llama-cpp/install#linux-x64-cpu`, its `serve` and `verify`, and for the speech engine's Linux variants. The gate cell `c6-linux` takes a run by its id (`run:<id>`), and the document has to reach `results/runs/` — as an artifact of the job that a person or the daily job brings in. The job prints each log as a `KB-RUN-LOG` line and keeps them as files; the seven of one run are in `results/runs/` (§9) |
| `R-K16-5` | **A test build is refused by default.** A release whose manifest lists `files/test/README.md` is a test build (D-K16-6). `kb verify` refuses one unless told otherwise; Fire reading one without `--kb-keys` cannot happen, because no released key signs it, but a Fire that says "this is a test build" in `fire kb status` makes a mistake visible. Fire's answer: D-F03-61 and D-F15-63, it names a test build and does not refuse one |

## 8. What the nightly runs

With §2, the text model of §3, §4 and §5: `fire setup` for `model.test-smollm2-135m-instruct` under the intent
`fastest` and the workload `chat` — the engine's archive and the model fetched and checked against their pins
(129 MB together), the engine started, the proof of D-K16-11, the benchmark measured with rows that count on a
machine with no power supply — then `fire serve`, a completion, and `fire undo`. The embedding leg and the speech
leg have their models, proofs and floors; the speech leg also needs the two libraries on the runner, and both are
chosen by the ranking unless the run names its models (`R-K16-1`).

**What a Fire plan of the test build says.** A test build, synced by Fire `0.2.0-dev` and planned with
`fire plan --profile <a Linux server profile> --device cpu --intent fastest --workload chat
--slots text,embeddings,stt --brain none`: `planned`, with `model.test-smollm2-135m-instruct`,
`model.test-bge-small-en-v1-5` and `model.test-whisper-tiny`, five downloads (the three models and the two Linux
processor archives, `llama-cpp.b12287.linux-x64.cpu` among them: 253 MB in all), and the steps the nightly
runs — `engine.llama-cpp/install#linux-x64-cpu`, `serve#embeddings` and `verify#embeddings`,
`engine.whisper-cpp/install#linux-x64-cpu` and `serve#stt-linux-x64`, `engine.llama-cpp/serve#linux-x64-cpu` and
the stand-in's `verify#text`. The profile is the repository's own synthetic one with a measured memory
bandwidth added: without one, every text candidate is kept out as `BANDWIDTH_UNKNOWN`, which a full probe on
the runner measures.

The commands of a test build, which `test/README.md` repeats:

```text
tools/target/debug/kb compile --test --channel edge --out <dir>
tools/target/debug/kb keygen --out-dir <keys> --name nightly          # a throw-away key, outside the checkout
tools/target/debug/kb sign --manifest <dir>/manifest.json --role dev --key-file <keys>/nightly.key
tools/target/debug/kb verify --manifest <dir>/manifest.json --key dev=<keys>/nightly.pub --channel edge --allow-test
fire kb sync --kb-source <dir> --kb-keys <folder holding dev-nightly.pub> --channel edge
```

## 9. What has run, and what is not proved

What Fire's nightly run shows is a finding about the catalogue as much as about the test catalogue: the
engines, recipes and services are the public ones. It is what shows that the pinned llama.cpp build loads a
BERT file of this conversion and answers on the embedding route, that the 135M model's template gives the
one-turn request a `finish_reason`, and that the Linux archives unpack and start on the runner's distribution.

**What has run.** The nightly's engines job: Fire `0.2.0-dev`, a test build of the edge channel
(`kb compile --test`, a key made for the night), a runner of Ubuntu 24.04 on twelve x86-64 cores with no card,
class `cpu.xl`. The plan chooses the three test models, the setup ends `DONE` in 1 min 43 s, each slot answers
(embeddings with a vector, speech with the clip's words, text with `finish_reason: stop`), and
`fire undo --all --models` takes back all 14 actions. The run's seven logs (`ever-fire/run@1`, every step `ok`)
are in `results/runs/`, and six catalogue variants cite them as `verified`:
`engine.llama-cpp/install#linux-x64-cpu`, `serve#linux-x64-cpu`, `serve#embeddings` and `verify#embeddings`;
`engine.whisper-cpp/install#linux-x64-cpu` and `serve#stt-linux-x64`.

**What is not proved.** The seventh log, `verify#text`, is the stand-in's (D-K16-11): it proves the mechanics of
a turn and cites nothing in the catalogue, so the catalogue's own text verification on Linux
(`verify#linux-x64-cpu`, the question with a known answer) stays `derived`. In the release gate (`kb gate`),
embeddings and speech on a processor are met on `c6-linux`; the processor family's text path there lacks only
that `verify`. That Whisper tiny's memory is what the documentation says on the pinned build is not measured by
the run. Every variant the run does not carry out is `derived`, as its recipe states.
