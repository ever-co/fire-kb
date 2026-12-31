# K07 — Every model type: the engines, models, recipes and shapes the knowledge base adds (M6)

M6 ends when text, embeddings, reranking, speech in and out, images and video are served through one
endpoint (Fire's roadmap). Fire's side of the milestone (its F11 §11, F10 §11, F06 §16 and F09 §16) asks
the knowledge base twenty things, `R-F-M6-1` to `R-F-M6-20`: adapters for the other routes, a serving
block on the model entries of the other slots, five speed coefficients, a policy per slot, benchmark
profiles, a residency policy, and an engine, recipes and models for each slot the exit demo serves.
This spec takes every one of them, chooses the engines and the first models, and says which shapes
the schema has for them. Every shape is an optional addition or a validator rule: a file written
without them stays valid, and no recipe's class rises.

Status: the shapes and rules of §3 to §10 are built, and so is the path-test set of §15: the smallest
entry of `embeddings`, `stt`, `tts` and `image`, each with its engine, recipes, benchmark profile and
prior row. The reranker has its own entry, service, recipes and benchmark. Remaining work includes
the larger entries of D-K07-20, video, `guide.model-types` and multi-slot evaluations (D-K07-38).
Where §2 to §8 and §15 differ, §15 states what is written. Decisions are `D-K07-n`, what Fire must
supply is `R-K07-n`, acceptance is `A-K07-n`, open questions are `Q-K07-n`. Fire's requests keep their
own ids (`R-F-M6-n`); §12 maps them.

Sources, read 2026-11-16 unless said otherwise: llama.cpp's server documentation at the pinned
build `b12287` (`raw.githubusercontent.com/ggml-org/llama.cpp/b12287/tools/server/README.md`); the
release lists of whisper.cpp and stable-diffusion.cpp through the GitHub releases API
(`api.github.com/repos/ggml-org/whisper.cpp/releases`, `api.github.com/repos/leejet/stable-diffusion.cpp/releases`);
the schemas of `schema/1/`; Fire's `fire-types` for what an older Fire does with a field it does not
know. The model facts of §4 name candidates; an entry's facts are **read from its publisher's card at
the pinned revision** when the entry is written (§15).

## 1. Scope

**In.** Schema (`schema/1/`): `article-model`, `article-engine` (a buffer term's `slots`), `adapter`,
`service` (`exec.container`, an expectation on a body that is not JSON, a proof that sends a form),
`recipe` (a model's part as a parameter, the same expectation), `result-priors`, `policy-intents`,
`bench-profile`, `artifacts`, `result-row`, `eval-gate` (a case's slots). The validator
(`tools/src/checks/`), the repository walker (`tools/src/repo.rs`, which reads `services/*.yaml`), the
compiler's indexes (`tools/src/compile.rs`), fixtures and tests. Content: `engines/whisper-cpp/`,
`engines/stable-diffusion-cpp/`; `engines/llama-cpp/` (three more slots); model families and entries
for every slot but `realtime`; `artifacts/`; `results/priors.yaml` (five coefficients);
`policy/intents.yaml` (per slot), `policy/residency.yaml`; `bench/profiles/` and the pinned inputs
(`bench/clips/`); the class articles; one guide; `eval/` cases of several slots; `CONTRIBUTING.md`;
`DECISIONS.md` (K-32).

**Out.** Fire's code (the requests of §12). Engines that run from a Python environment or a container
(§2, D-K07-7). A realtime engine (D-K07-6). Model weights under a non-commercial, revenue-capped or
territorial licence (Q-K07-1). Fire's public shapes of the routes (F11's).

## 2. Which engine serves which slot

**D-K07-1 — This spec is K07.** K06 is another spec (`specs/K06-m4-workloads-serve`). Fire's references
to "the knowledge base's M6 release" mean a release that carries what this spec states.

**D-K07-2 — Three engines serve the seven slots of M6, each a prebuilt program Fire unpacks, with no
Python and no container.** The last column is the builds chosen of those each project publishes at
its pin; which of them have a variant is in each engine's `install` recipe (K-32, K-37).

| Slot | Engine | Its server | Routes (`adapter.schema.json`) | Builds chosen (systems, backends) |
|---|---|---|---|---|
| `text` | `engine.llama-cpp` | `llama-server` | `chat`, `completions` | spec K01 |
| `embeddings` | `engine.llama-cpp` | `llama-server --embedding` | `embeddings` | the same archives as text |
| `rerank` | `engine.llama-cpp` | `llama-server --rerank` | `rerank` | the same |
| `tts` | `engine.llama-cpp` | `llama-server` with a speech model | `audio_speech` | the same |
| `stt` | `engine.whisper-cpp` | `whisper-server` | `audio_transcriptions` | Windows x64 (processor, CUDA 12.4), Windows ARM64 (processor), Linux x64 (processor) |
| `image` | `engine.stable-diffusion-cpp` | `sd-server` | `images_generations`, `images_edits` | Windows x64 (processor, Vulkan, CUDA 12, ROCm), Linux x64 (processor, Vulkan, ROCm), macOS ARM64 (Metal) |
| `video` | `engine.stable-diffusion-cpp` | `sd-server`, a job | `videos` | the same, offered only beside a card (D-K07-32); not offered (D-K07-38) |
| `realtime` | none in M6 (D-K07-6) | — | — | — |

*Why these three.* Each is a single program per system and backend, under the MIT licence, built and
published by its project for Windows, Linux and macOS, run on the loopback address and supervised as
llama.cpp is — every rule Fire has for an engine holds as it is. llama.cpp is pinned and installed
for text, so three slots cost no new archive: at `b12287` its server serves
`/v1/embeddings`, `/v1/rerank` (with `--rerank`, or `--embedding --pooling rank`), and
`/v1/audio/speech` (WAV, or raw 16-bit samples, at the model's own rate; `speed` 1.0 only;
`stream_format: audio` streams) — read in its server documentation at the pin. whisper.cpp runs the
Whisper models on the same tensor library as llama.cpp, and its numbered builds publish
`whisper-server`. stable-diffusion.cpp publishes `sd-server`, which answers
`/v1/images/generations` and `/v1/images/edits` itself and runs video models as jobs.

*What is left for later, and why.* Servers that run on a Python runtime (an image server driven by
node graphs, speech servers of the common request shape, an embedding server built on a tensor
library) and container images cover more models and more cards, but each needs a Python environment
per vendor (`py_env`, Fire's D-F04-134, waiting on `KR-45`) or a container runtime (Linux only in M6,
Fire's D-F10-81). They come after what this spec proves (one endpoint, residency, the cost of each
slot) and are spec K12's. An engine is named in this repository only when Fire installs it (AGENTS.md
rule 4).

**D-K07-3 — llama.cpp serves embeddings, reranking and speech from the pinned build, one model per
process.** One process of `llama-server` holds one model and one mode: `--embedding` for an
embedding model, `--rerank` for a reranker, nothing extra for a speech model. The pooling is the
model file's own (the server's default when `--pooling` is not passed); an entry whose file states no
pooling is not offered (checked when the entry is written). The pinned server's router mode,
which loads several models in one process and unloads them itself, is not used (Fire's D-F11-56,
`R-F-M6-5`): `one_model_per_process: true` stays true.

**D-K07-4 — whisper.cpp serves speech to text, at the build that publishes a server for most
systems.** The project's version tags carry no files; its numbered builds do. Build `b5454`
(2026-10-06) publishes `whisper-bin-x64.zip` and `whisper-blas-bin-x64.zip` (Windows x64 processor),
`whisper-bin-win-cuda-12.4.0-x64.zip` (and 11.8), `whisper-bin-win-cpu-arm64.zip`,
`whisper-bin-win-cuda-13.4-arm64.zip`, `whisper-bin-ubuntu-x64.tar.gz`, `whisper-bin-ubuntu-arm64.tar.gz`
and an Apple framework (no server program). It is the pin. What each archive holds — that
`whisper-server` is in the Linux archives, the C library they need, the libraries beside it — is read
from the archives' listings before a variant is written, as K01 does for llama.cpp (D-K07-38, K-37).

- *Chosen:* `whisper-bin-x64.zip` (Windows x64 processor, backend `cpu`),
  `whisper-bin-win-cuda-12.4.0-x64.zip` (`cuda12`), `whisper-bin-win-cpu-arm64.zip` (`cpu`), the Linux
  x86-64 archive (`cpu`). *Published and not pinned in M6, each for its reason:* the Linux 64-bit ARM
  archive (its variant is not written, R-K11-8); the 32-bit Windows
  archives (Fire builds no 32-bit target); `whisper-blas-bin-x64.zip` (a second processor build, and
  no rule says when it is the better one); CUDA 11.8 (llama.cpp's pins start at CUDA 12, K-24, and a
  driver that runs only 11.8 has no text build either); `whisper-bin-win-cuda-13.4-arm64.zip` and
  `whisper-bin-win-opencl-adreno-arm64.zip` (Windows ARM64 has no card build of llama.cpp pinned, no
  backend value names Adreno OpenCL, and no test machine of that kind exists to try them). Each
  Windows archive is read for the Visual C++ runtime it imports; where it imports it, its install has
  the `-vcrt` twin that installs the runtime first, as llama.cpp's (K06, K-28).
- *Not on macOS in M6:* no archive with a server program is published for it, and Fire builds nothing
  from source. A Mac plans `stt` with `no_candidates` (Fire's D-F09-94), and says so.
- *No card on Linux in M6:* the Linux archives are processor builds; a Linux card plans the processor
  build, which the ranking weighs as such.
- *The route.* The server answers on a path its own option names (`--inference-path`); the definition
  sets it to `/v1/audio/transcriptions`, so the adapter is `passthrough` with no prefix (D-K07-11).
- *The input.* The server reads WAV unless it is given an external converter, which Fire does not
  install. The adapter asks Fire's helper `audio_to_wav_16k` (Fire's D-F11-46) for the `file` part, so
  a client may send any format Fire decodes.

**D-K07-5 — stable-diffusion.cpp serves images and video, at one build.** Its builds are named
`master-<n>-<commit>`. `master-1106-532d2c1` (2026-11-16) publishes Windows x64 builds for the processor,
Vulkan, CUDA 12 (with a second archive of the CUDA runtime, as llama.cpp's) and ROCm; Linux x64 builds
for the processor and Vulkan (built on Ubuntu 26.04) and ROCm (Ubuntu 24.04); macOS ARM64 (Metal). It is
the pin. The C library and macOS release each build needs are read from the binaries (K-24's method)
before a variant is written, and each Windows build's Visual C++ runtime import as for whisper.cpp
(the `-vcrt` twin, K-28). The
Linux processor and Vulkan builds are made on Ubuntu 26.04, so their C library floor is expected to be
higher than llama.cpp's; a machine below it gets no variant and its plan says so (K-24).

- *Not on ARM64 Windows or Linux, nor macOS x64, in M6:* no build is published for them.
- *Image* is `passthrough`: the server answers the two image routes itself, with the image as
  `b64_json`.
- *Video* is a job of the server's own (`/sdcpp/v1/vid_gen` answers a job id, `/sdcpp/v1/jobs/{id}`
  its state), which Fire's `submit_poll_fetch` drives (D-K07-12). **If the pinned build's job API
  cannot be written in that shape** — the result is not one file fetched by a path, or the state is
  not a value at a path — the `video` slot ships no engine in M6, its entries are not written, and
  a plan for it says `no_candidates`. D-K07-38 applies the rule at the pin: no video engine.

**D-K07-6 — No realtime engine in M6.** llama.cpp's server answers `/v1/realtime` at the pin
(transcription sessions for a streaming audio model, 16-bit samples), but no published figure shows
such a model keeping up with speech on a processor, Fire's benchmark has no test kind for a session
(its Q-F06-12), and the M6 path test runs a session through Fire's stand-in engine only (Fire's F11
§11.10, M6.8). The slot is named in every residency rule (D-K07-24) so that a realtime engine needs
no policy change.

**D-K07-7 — Engines that need a Python environment or a container wait for a later spec.** Stated
in D-K07-2; a decision of its own because it shapes M6's reach: on a machine whose card has
no build of the three engines (Linux with NVIDIA for speech, Intel cards for images), a slot can have
no candidate. The review says so per slot; it is never served by a lesser engine silently.

## 3. One engine, several slots

**D-K07-8 — One service definition per slot.** Each slot an engine serves has its own definition,
because the program's arguments, its routes, its readiness and its proof differ by slot.
`service.yaml` beside the article stays the text definition (`llama-server`); further definitions are
`services/<service-id>.yaml` beside it, each one `service:` document of `service.schema.json`:

| Engine | Definition | Slot | What differs |
|---|---|---|---|
| llama.cpp | `llama-server` (`service.yaml`) | `text` | the text definition, as spec K01 states it |
| llama.cpp | `llama-server-embeddings` | `embeddings` | `--embedding`; the context, physical batch and batch all at `{context}` (D-K07-21); no `--jinja`, no checkpoints |
| llama.cpp | `llama-server-rerank` | `rerank` | `--rerank`; the same batch rule |
| llama.cpp | `llama-server-speech` | `tts` | the speech model and its parts (D-K07-14); `--parallel 1`; the context a literal of the definition, the backbone's cache for one answer (1,024, D-K07-39), counted in the entry's working set (D-K07-22) — never the server's default, which is the model's whole trained context |
| whisper.cpp | `whisper-server` (`service.yaml`) | `stt` | `--inference-path /v1/audio/transcriptions`; threads from `cpu.cores.performance` |
| stable-diffusion.cpp | `sd-server-image` (`service.yaml`) | `image` | the model's parts by role (D-K07-14) |
| stable-diffusion.cpp | `sd-server-video` (not built, D-K07-38) | `video` | the same, a video model |

Every definition is `managed`, binds `127.0.0.1` on `{port}`, states `hardening.network: none` where
the server opens no connection (read at the pin for each; `C02_SERVICE_NETWORK` holds), and
`memory_claim: planner`. A file under `services/` is named by the definition's id
(`services/llama-server-embeddings.yaml` holds `id: llama-server-embeddings`; `C05_ID_PATH_MISMATCH`
reaches it). The compiler puts every definition in `index/services.json` beside its engine (the
index is a list of `{ engine, service }`, which holds two of one engine); Fire looks a definition up
by engine and id (`fire-recipe`, `class.rs` `definition`), so `R-K07-3` asks only for a test of two.

*Every definition of one engine states the engine's whole adapter in its `api`* — the adapter's
`kind` and every route of every slot the engine serves — not the routes of its own slot. Two rules
require it: the validator holds a definition's `api` equal to the engine's `adapter.yaml`
(`C05_ROUTES_DISAGREE`), and Fire refuses an instance whose `api` and adapter differ
(`ADAPTER_CONFLICT`, its D-F11-13, `fire-router` `adapter.rs`). Which route a model answers is its
slot's (Fire's D-F11-39, `MODEL_DOES_NOT_SERVE_ROUTE`), so a text instance that lists `embeddings` is
never asked for one. `C05_ROUTES_DISAGREE` holds for the definitions under `services/` as for
`service.yaml`.

**D-K07-9 — A serve and a verify recipe choose the slot's definition by a variant on `plan.slot`.**
The plan's slot is a fact of the profile's `plan` section (`machine-profile.schema.json`, `slot`).
An engine that serves several slots gives each slot other than `text` one variant in its `serve`
recipe and one in its `verify` recipe, whose `when` is `{ fact: plan.slot, eq: <slot> }`, at
priority 90, above every text variant (llama.cpp's use 50 to 70; slot variants of different
slots are exclusive by their `when`, so `C02_VARIANT_OVERLAP` holds), whose steps register and start
that slot's definition and whose checks ask that slot's route. The text variants are untouched: on a
plan for `embeddings` the
embedding variant applies at its higher priority, on a plan for `text` it does not apply at all.

- *Why not a variant per slot and per system.* llama.cpp's serve recipe has sixteen text variants, one
  per build and system; repeating them for three more slots would pass the 32 a recipe may hold. The
  variants per build exist to state the backend Fire selects a device with and ranks on, and that
  backend is the install variant's (K-24, "The backend is the variant's"). A slot variant states no
  `backend`, and Fire takes the one of the install variant selected for the same plan (`R-K07-2`).
  The definition's `exec.bin` per system and its `devices` per backend already carry what differs by
  system and backend.
- *Rule.* `C02_SLOT_VARIANT`: a variant whose `when` names `plan.slot` names one slot (`eq`), which
  the engine article's `slots` lists and of which the engine's adapter lists at least one route (F11's
  route table); in an engine's `serve` recipe, a variant without `backend` is accepted only when its
  `when` names `plan.slot`. `verify` recipes are not bound by the second half: a check selects no
  device, so a `verify` variant needs no `backend`.
- *The plan facts a slot's definition reads (amends `C02_PLAN_FACT_NOT_APPLIED`).* Every service a
  `serve` variant registers for `text`, `embeddings` or `rerank` must read `plan.context` and, unless
  the engine says `batching: none`, `plan.sequences`: Fire plans those slots with a context and
  sequences (its D-F06-65). A variant on `plan.slot` of `stt`, `tts`, `image` or `video` is not
  asked for either: Fire plans those as weights, buffers and a working set, with no context (its
  D-F06-64, D-F06-67), and a definition that fixes its own (the speech one) states it as a literal
  that the entry's working set counts.
- The two other engines are written the same way: each install recipe has a variant per build; each
  serve and verify recipe has variants on `plan.slot` only, with no `backend` (a variant per build
  would need one, and Windows x64 has two builds of each). Where the program's path or what it needs
  from the system differs by system, the slot has one variant per system (whisper.cpp's
  `stt-windows` and `stt-linux-x64`; stable-diffusion.cpp's `image-windows`, `image-linux` and
  `image-macos`), exclusive by `os.family`.

**D-K07-10 — One adapter per engine lists every route of every slot it serves; `passthrough` unless it
cannot be (`R-F-M6-1`, `R-F-M6-5`).** llama.cpp's adapter lists `routes: [chat, completions,
embeddings, rerank, audio_speech]`; whisper.cpp's
`routes: [audio_transcriptions]`; stable-diffusion.cpp's `routes: [images_generations, images_edits]`,
and `videos` with a video engine (D-K07-38). All three are `passthrough` with
`one_model_per_process: true`, and every definition of each engine repeats its list in `api` (D-K07-8).

- *Rule (`R-F-M6-1`).* An adapter whose `kind` is not `passthrough`, or that names a `request_pre` or a
  `response_fill`, states `why`: a sentence of what the engine lacks (an optional member, at most 300
  characters). Without it: `C05_ADAPTER_UNEXPLAINED`. whisper.cpp's states why it converts audio.
- *Rule.* `C05_ADAPTER_ROUTE_SLOT`: an adapter lists a route whose slot the engine article's `slots`
  does not list. llama.cpp's article states `slots: [text, embeddings, rerank, tts]`.

**D-K07-11 — What an adapter says per route (`R-F-M6-2`, `R-F-M6-3`).** Two optional members:

| Member | Shape | Meaning | Rule |
|---|---|---|---|
| `accepted_fields` | `{ <route>: [<member>, …] }` | the top-level request members the engine accepts on that route, for `strip_unknown_fields` | `C05_ADAPTER_FIELDS`: `strip_unknown_fields` without an entry for each `json` route listed |
| `media_parts` | `{ <route>: { <helper>: <form part> } }` | which part of a form a media helper converts on that route | `C05_ADAPTER_FIELDS`: a helper not in `request_pre`, a route whose body is not `multipart` |

Without `media_parts`, Fire converts the public shape's own part (`file`; `image` on `images_edits`),
its D-F11-46. whisper.cpp states `media_parts: { audio_transcriptions: { audio_to_wav_16k: file } }`.
No engine of M6 uses `strip_unknown_fields`.

**D-K07-12 — A job is stated as data (`R-F-M6-4`).** An adapter that lists `videos` states `jobs`:

```yaml
jobs:
  submit: /sdcpp/v1/vid_gen        # POST, the client's body as the adapter's maps give it
  status: /sdcpp/v1/jobs/{id}      # GET, where {id} is the engine's job id
  result: /sdcpp/v1/jobs/{id}/...  # GET, the output as bytes (read at the pin)
  cancel: /sdcpp/v1/jobs/{id}/cancel   # optional
  id_at: id                        # dotted path of the job id in the submit's answer
  done_when: { path: status, eq: completed }
  failed_when: { path: status, eq: failed }
  cancelled_when: { path: status, eq: cancelled }  # optional
```

The paths and values above show the shape; no adapter of this release states `jobs` (no video
engine, D-K07-38). Rules (`C05_ADAPTER_JOBS`): `jobs` is required of an adapter that lists `videos` or whose `kind` is
`submit_poll_fetch` (Fire's D-F11-47: `videos` always, and any route of an adapter of that kind;
`R-F-M6-4`), and refused on any other. Conditions compare against literal values. Submission paths
have no placeholders. Status, result and cancel paths may each name `{id}` once.

An engine that reports cancellation separately can declare `cancelled_when` (Fire D-F11-105).
Check failure first, cancellation second and completion last, after any status id check.
An engine cancellation ends the job without a result download. It does not need a `cancel`
path, which describes a request in the other direction. Existing adapters may omit the condition.
Keep this field out of published adapters until the reader ships.

For a result named in a completed job's status (R-K12-12, Fire D-F11-119), pair
`result_at: data.outputs[0].name` with a result path such as `/jobs/{id}/{result}`. Only
`result` accepts `{result}`, exactly once as a complete path segment. A status path for this form
must include `{id}`. The reader accepts a single filename of 1 to 255 ASCII letters, digits or
`-._~`, excluding `.` and `..`. Keep this form out of published adapters until the reader ships.

An engine may take that same filename in one query parameter. Keep `result` a plain path
and set `result_param` to the parameter name, for example `filename`. Use 1 to 64 ASCII
letters, digits, underscores or hyphens, beginning with a letter. This form requires
`result_at`, `{id}` in `status` and `status_id_at`, the dotted path to the engine's job id
in each status response. Fire checks that id against the submit response before using any
status. A result uses either the parameter or the path segment. Raw queries are never paths.

*Kind.* `videos` is always a job in Fire, so `jobs` applies to the `videos` route
whatever the adapter's `kind`, and stable-diffusion.cpp stays `passthrough` for its image routes
(`R-K07-6`).

**D-K07-13 — Every definition of a slot other than `text` proves its start with a request of its own
route (`R-F-M6-10`).** The `proof` of each, a file of the release under `proof/`:

| Definition | Proof | Holds when |
|---|---|---|
| `llama-server-embeddings` | `POST /v1/embeddings`, a body file (`proof/embed.json`) | status 200, `usage.prompt_tokens` is at least 1 |
| `llama-server-rerank` | `POST /v1/rerank`, one query, two documents | `results[1].relevance_score` is present |
| `llama-server-speech` | `POST /v1/audio/speech`, one short sentence, `response_format: wav` | status 200, the body is `audio/wav` of at least 1,000 bytes (D-K07-15) |
| `whisper-server` | `POST /v1/audio/transcriptions`, a form: `file` the three-second cut of the fixture recording (D-K07-29, D-K07-38), `response_format: json` | `text` is present |
| `sd-server-image` | `POST /v1/images/generations`, a fixed body file of the definition: `n: 1`, `size: "256x256"`, and one sampling step, set inside the prompt in the engine's own block (D-K07-38) | `data[0].b64_json` is present |
| `sd-server-video` (not built) | none at start: a video takes minutes on any card; the verify recipe makes one of the fewest frames and steps | — |

*A proof that sends a form.* A definition's `proof` sends a body file of the release as it is
(`probe.http.body_ref`), which cannot be a form: a form's type names a boundary that the sender makes.
The probe's `http` has the recipe's own shape, `multipart` (a map of part name to a literal or
`{ artifact: <pin> }`, exactly `http_request.multipart` of `recipe.schema.json`), excluding `body_ref` as
there. Fire's probe reader refuses unknown members (`ProbeHttp`), so only a definition that uses it is
unreadable to an older Fire, and an older Fire never registers `whisper-server` (it plans no `stt`).
Fire reads it (`R-K07-5`). *A fixed size and step count* in the image proof, not the entry's: a proof
is a file of the definition, the same for every model the definition serves, and the smallest a model
of the slot is asked keeps the start short on a processor; `timeout_s` is a proposal until a recorded
start replaces it.

Rule `C02_SERVICE_PROOF_ROUTE`: a definition registered for a slot other than `text` whose `proof` asks
no route of its slot (`sd-server-video` excepted by name of its slot, `video`; Fire's `R-F-M6-10` asks a
proof of every such definition, and a video at every start would take minutes on any card). The
verify recipe of each slot asks the same request through Fire's endpoint, as the text one does, with
`http_check` and its `multipart`.

## 4. Models

**D-K07-14 — A build may be several files (`parts`).** A speech model may need a codec or vocoder
file beside its weights; an image or video model is a denoiser, a text encoder and an image decoder,
published as separate files and given to the server by separate options. A model entry's artifact
has an optional list:

```yaml
artifacts:
  - artifact: z-image-turbo.q4-k.gguf      # the main file
    format: gguf
    quant: Q4_K
    trust: maintainer-mirror
    engines: [engine.stable-diffusion-cpp]
    parts:                                 # optional
      - { role: text-encoder, artifact: qwen3-4b.q4-k-m.gguf }
      - { role: vae, artifact: z-image.ae.safetensors }
```

`role` is a slug; each `artifact` is a pin of kind `model-file`. A recipe reads a part through a
parameter, `type: ref, ref: model_part, part: <role>`: the stored file of that part of the model the
recipe is run for, stating no fact, as `ref: model` (`R-K07-4`). Rules: `C02_MODEL_PART` — a
`model_part` parameter's role that an artifact of a model the variant can serve does not have;
`C05_UNRESOLVED_REF` covers the pins. Fire downloads every part with the model, counts every
part in the weights and in the disk plan, and an adoption of a file it finds elsewhere covers the main
file only (`R-K07-4`). *In M6 no text entry has parts* (`C01_MODEL_PARTS_TEXT`, a warning): an older
Fire reading a text entry with parts would plan its main file alone.

**D-K07-15 — An answer that is not JSON can be checked.** A speech model answers audio bytes. Fire's
`http_check` and a definition's `proof` read JSON. Both have an optional expectation on the body:
`expect.body: { content_type: "audio/wav", min_bytes: 1000 }` (`content_type` compared on the type
and subtype only; `min_bytes` at least 1). Rule: in one expectation `body` and `json` exclude each other
(schema). Fire reads it (`R-K07-5`).

**D-K07-16 — The `serving` block (`R-F-M6-11`, `R-F-M6-6`).** An entry of a slot other than `text` states
what it is planned, benchmarked and documented at:

| Member | Slots | Meaning |
|---|---|---|
| `max_input_tokens` | `embeddings`, `rerank` | the longest input, in tokens, the plan's fixed context (Fire's D-F06-65) and the limit the docs show; at most `context.native` |
| `width`, `height`, `pixels` | `image`, `video` | the size planned and benchmarked by default; `pixels` = `width` × `height`, stated for Fire's arithmetic |
| `sizes` | `image`, `video` | optional: the other sizes the model is published for, as `"<w>x<h>"`, for the docs and the model card |
| `steps` | `image`, `video` | the sampling steps the publisher recommends, planned and benchmarked |
| `frames` | `video` | the frames of one clip at the default |
| `request` | any | members of the route's request the model needs and a client may not know (a speech model's `voice`; for `image` and `video`, the engine's own member for the sampling steps, set to `steps`, where its route has one — stable-diffusion.cpp's has none at the pin, D-K07-38), sent by the verify recipe and the benchmark (D-K07-28, `R-K07-7`) |
| `working_set` | `stt`, `tts`, `image`, `video` | what the model holds beyond its weights and its engine's buffers (D-K07-22) |

Rules: `C01_SERVING_MISSING` — an entry of a slot other than `text` without `serving` or without a
member its slot needs; `C01_SERVING_SIZE` — `pixels` not `width × height`, `max_input_tokens` above
`context.native`, a `sizes` entry not of the form. *Older Fire:* a model entry keeps a member it does
not know and never reads it (`ModelEntry.extra`), and an older Fire plans no slot but `text` (its
D-F06-18), so nothing it does changes.

**D-K07-17 — Embedding and reranking entries state their attention, as text entries do.** Fire plans
them with its text planner at a fixed context (its D-F06-65), which needs `context` and
`architecture`. The schema requires those of `text` only; a validator rule requires them of
`embeddings` and `rerank` too (`C01_EMBEDDING_ARCHITECTURE`), so the schema's contract points do not
move. They are read from the model file's metadata at the pinned revision, as for text.

**D-K07-18 — Two output modalities are added: `embedding` and `score`.** An embedding model's output is
a vector and a reranker's a score; neither is `text`. `modality_list` has both. *Older Fire:* its
`Modality` is a closed enumeration, so it cannot read those two entries; its catalog reports each
unreadable entry by itself and keeps the rest (`ModelEntry::from_meta`). Fire's M6 types read them
(`R-K07-1`).

**D-K07-19 — The parameters of an image or video model are its denoiser's.** `params.total_b` and
`active_b` are those of the network run at every step, which is what the speed coefficients scale by
(D-K07-23); the text encoder and the decoder run once per request, are counted in the weights through
their parts, and are named in the entry's notes. A speech-to-text model's parameters are the whole
model's (encoder and decoder run per window).

**D-K07-20 — The first entries.** Each is read at its pinned revision from the publisher's card (and
the files' metadata) before it is written; licences as each card states them, all permissive.
Written: Qwen3-Embedding 0.6B, Whisper base, and the speech and image entries D-K07-35 chooses
(Soprano 1.1 80M, Segmind-Vega). The other rows are not written yet:

| Slot | Entry | Family | Files (main + parts) | Licence | Size class |
|---|---|---|---|---|---|
| `embeddings` | Qwen3-Embedding 0.6B | `qwen3-embedding` | one GGUF (8-bit) | Apache-2.0 | tiny |
| `embeddings` | Qwen3-Embedding 4B | `qwen3-embedding` | one GGUF (4- or 8-bit) | Apache-2.0 | small |
| `rerank` | Qwen3-Reranker 0.6B | `qwen3-embedding` | one GGUF (8-bit) | Apache-2.0 | tiny |
| `stt` | Whisper base | `whisper` | one ggml file | MIT | tiny |
| `stt` | Whisper large-v3-turbo | `whisper` | one ggml file (5-bit) | MIT | small |
| `tts` | the smallest permissive speech model the pinned llama.cpp serves on `/v1/audio/speech` on a processor; candidates in order: Pocket TTS (CC-BY-4.0), Qwen3-TTS at its smallest size (Apache-2.0) | per publisher | GGUF, and its codec as a part where it has one | as stated | tiny |
| `image` | Z-Image-Turbo | `z-image` | denoiser GGUF; text encoder (Qwen3 4B GGUF) and decoder as parts | Apache-2.0 | medium |
| `video` | Wan 2.2 TI2V 5B (only if D-K07-5's job API is stated) | `wan` | denoiser GGUF; text encoder and decoder as parts | Apache-2.0 | small |

*Why these.* Each is the smallest model of its slot that a primary source documents for the engine
that serves it, so that the M6 path test can run every slot but video on a processor alone;
the larger ones give a card something to rank. A model whose files the engine's own documentation
does not name for it is not entered. *Quantised files* come from the engine project's own repository on
the model hub where it publishes one (`trust: maintainer-mirror`), else the publisher's
(`vendor`).

## 5. Memory and speed

**D-K07-21 — A buffer term may name the slots it is for (`R-F-M6-12`).** `buffer_term` has optional
`slots` (a list of slots); absent, every slot the engine serves. llama.cpp's text terms (`scratch`,
`logits`, `checkpoints`, `sliding_batch`) state none — they are text's, and over-counted for another
slot, the safe side (Fire's D-F06-65; D-K07-39). The embedding and rerank definitions start the server
with a physical batch as large as the context (`--ubatch-size {context} --batch-size {context}`): the
pinned server's documentation says a bidirectional reranker must fit a whole input in one physical
batch, an embedding is made in one physical batch too, and passing it always keeps one definition
with no branch (as `--kv-unified`, D-K06-1). Its scratch grows with that batch, so one term
`embedding_scratch`, `slots: [embeddings, rerank]`, a `gib`
**proposal** (its note: the batch's working memory at the embedding context, replaced by the first
recorded load). *Older Fire:* a buffer term with a member it does not read cannot be sized, and
the planner refuses the engine's candidates instead of planning less (`BufferTerm.extra`), so a term
with `slots` in llama.cpp's article stops every text plan on a Fire before M6's types. The
validator warns of every term that states `slots` (`C01_BUFFER_SLOTS`, as `C01_BUFFER_SNAPSHOTS`
does), and content that adds one merges only after a Fire that reads it is on the channel
(CONTRIBUTING.md, "The two repositories: Fire reads it first"; DECISIONS.md K-52).

**D-K07-22 — A working set is stated in two shapes, with a basis.** `serving.working_set[]`, each term
`{ id, gib | bytes_per_pixel, basis, rows?, note? }` — named `id`, as a buffer term is (Fire's F06 §16.1
calls it `term`; its types follow this shape, `R-K07-1`): exactly one of `gib` (a size) and
`bytes_per_pixel` (multiplied by `serving.pixels`, and by `serving.frames` for video — Fire's
D-F06-67); `basis` `published` (the engine's or the publisher's documentation states it, address in the
entry's sources), `proposal` (`note` required, saying what it rests on), `measured` (`rows` required).
The same rules as a buffer term, in the schema. First values:

- *Speech to text:* whisper.cpp's documentation states the memory each model size needs; the term is
  that figure less the model file, `basis: published`, one `gib` term per entry.
- *Text to speech:* a `gib` proposal per entry, for the codec's buffers and the audio of one answer.
- *Image and video:* a `bytes_per_pixel` proposal for the latents and activations of one step, and a
  `bytes_per_pixel` proposal for the decoder at the end, each with its note; stable-diffusion.cpp's own
  performance notes are read for what they publish (savings of an option, not totals).

Every proposal is replaced by Fire's observed working set (its D-F06-72) once a recorded load on the
class exists; the knowledge base then states it `measured`.

**D-K07-23 — Five speed coefficients, each with its reference (`R-F-M6-13`).** `coefficient` has five
members for them, and a row three optional references; which references a row must state is the
coefficient's definition, in the schema (so that what the figure is scaled by is the knowledge base's
statement, as Fire's D-F06-68 asks):

| Coefficient | The figure | Scaled by (the row must state) |
|---|---|---|
| `asr_rtf_reference` | seconds of work per second of audio, for a model of `reference_params_b` | active parameters (`reference_params_b`) |
| `tts_rtf_reference` | seconds of work per second of audio produced | active parameters |
| `tts_ttfa_reference_ms` | milliseconds to the first audio of an answer | active parameters |
| `img_s_reference` | seconds per image | active parameters, pixels (`reference_pixels`), steps (`reference_steps`) |
| `vid_s_reference` | seconds per clip | active parameters, pixels, steps, frames (`reference_frames`) |

`reference_params_b` is required of these five and of `pp_reference_tps` and refused on the others; each
of the three other references is required exactly where the table names it and refused elsewhere (all in
the schema's `allOf`, `C01_DATA_SCHEMA`). That the cost is proportional to each is a first
approximation, said in each definition; a model that is not is a new coefficient (Fire's Q-F06-11).

*Rows.* At least one per coefficient for the processor, `backends: [cpu]` — the backend the selected
install variant states, by which Fire matches a row (its D-F09-70, D-F06-14); one per coefficient for
each card backend whose build is pinned where a primary source states a figure (`derived`, with `low`,
`high`, `spread`, `rows`), else none — a card without a row is `NO_SPEED_PRIOR`, said, never borrowed
(Fire's D-F06-14). Every processor row is a `proposal` whose note says what it rests on (the engine's
own published timings where there are any, scaled to the reference), until recorded rows of the M6
path test replace it. `vid_s_reference` has no row: no video engine (D-K07-38).

*Embeddings and reranking* use the `pp_reference_tps` and `moe_pp_factor` coefficients (Fire's
D-F06-66). The processor row `prior.cpu.pp` is a proposal. On 2026-12-16 we added Metal estimates
from the [llama.cpp Apple silicon table](https://github.com/ggml-org/llama.cpp/discussions/4167)
(read 2026-12-16). Its Q8_0 prompt-processing column has 34 measurements across 20 named chips.
Each row uses the mean for that chip, the observed range and the same chip predicate as its
bandwidth row. The reference model has 6.74 billion parameters. A missing chip or backend still
gives `NO_SPEED_PRIOR`. A-K07-6 checks that the new estimates leave text choices unchanged.

*Older Fire:* `PriorCoefficient` is a closed enumeration; a prior table holding a member it does not
know is a table it cannot read. So a release that carries these rows is for a Fire with M6's types
(CONTRIBUTING.md, "The two repositories: Fire reads it first"; DECISIONS.md K-52).

## 6. Policy

**D-K07-24 — The residency policy (`R-F-M6-18`).** `policy/residency.yaml` follows
`policy-residency.schema.json`. Rules, the first that holds wins (Fire's D-F09-95), each naming all
eight slots:

| Rule | When | Resident | On demand | `idle_unload_s` |
|---|---|---|---|---|
| `large` | `summary.usable_model_memory_gib` ≥ 48 | `text`, `embeddings`, `rerank`, `stt` | `tts`, `image`, `video`, `realtime` | 900 |
| `medium` | ≥ 16 | `text`, `embeddings` | `rerank`, `stt`, `tts`, `image`, `video`, `realtime` | 600 |
| `small` | every machine (`memory.total_bytes` exists) | `text` | the seven others | 300 |

*Why.* Text and embeddings are asked for together (a question and the passages it is answered from),
so a machine with room keeps both; the others are asked for in bursts and are worth their cold load.
A smaller machine keeps only text. All figures are **proposals**, replaced by measured cold loads
(Fire's `load` rows) and by what people's machines report. The thresholds read the same fact the
planner sizes by. *By memory, not by class:* Fire's `R-F-M6-18` asks a rule per hardware class; a class
spans machines of 8 and of 128 GiB, and what can stay loaded is a question of room, so the rules read
the usable memory, and every class falls under one of them. Rules: `C05_RESIDENCY_SLOTS` — a rule whose
`resident` and `on_demand` overlap or do not together name all eight slots; `C05_RESIDENCY_LAST_RULE` —
the last rule's `when` is not exactly `{ fact: memory.total_bytes, exists: true }` (a fact the probe
always writes, so the last rule holds on every machine and no plan is left without a residency).
The file is under `policy/`: two reviewers (CONTRIBUTING.md).

**D-K07-25 — Floors, caps and a task per slot (`R-F-M6-14`).** An intent has optional `slots`, a map
from a slot other than `text` to `{ speed_floor?, speed_cap?, task? }`, each figure in the slot's own unit
and direction (Fire's D-F06-70): for a figure where less is better (`asr_rtf`, `tts_rtf`, `img_s`,
`vid_s`) the floor is the largest figure accepted and the cap the figure at which the speed term is
full. `text` keeps the intent's own `speed_floor_tps` and `speed_cap_tps`; `slots.text` is refused, so a
floor is never stated twice (`C05_SLOT_POLICY`, which also refuses a `task` not in
`quality.metrics`). Proposals, the same for every intent in M6 except the floors of `fastest` and
`smartest`:

| Slot | Unit | Floor (`fastest` · others · `smartest`) | Cap | Task |
|---|---|---|---|---|
| `embeddings` | tokens/s | 2,000 · 500 · 200 | 20,000 | `retrieval` (D-K07-26) |
| `rerank` | tokens/s | 2,000 · 500 · 200 | 20,000 | none in M6 |
| `stt` | s of work per s of audio | 0.25 · 0.5 · 1.0 | 0.05 | `transcription` |
| `tts` | s of work per s of audio | 0.5 · 1.0 · 1.0 | 0.1 | none in M6 |
| `image` | s per image | 30 · 120 · 600 | 2 | none in M6 |
| `video` | s per clip | 600 · 1,800 · 3,600 | 60 | none in M6 |

*Why these floors.* Speech must keep up with speech (a factor of one is real time; `fastest` asks for
four times faster); an image a person waits for at the screen is two minutes at most outside
`smartest`; the embedding floors keep a passage store of thousands of pages indexable in minutes.
Each is a proposal until people's machines report.

**D-K07-26 — Quality per slot: a score is always higher-is-better, and a task is set only where every
entry has a comparable score (`R-F-M6-15`).**

- *Direction.* `quality` in the intents policy has `metric_kinds`, a map from each metric named in
  `quality.metrics` to `higher` (the score is the published figure) or `complement_of_100` (the
  published figure is an error rate in percent, kept in the row's `value`, and the row's `score` is
  100 less it). Rules (`C05_METRIC_KIND`): a metric of `quality.metrics` not declared; a row of a
  `complement_of_100` metric without `value` or whose `score` is not 100 − `value` (to 0.01). The text
  metrics are declared `higher`. So every score Fire reads is higher-is-better, and an error
  rate cannot be stated as a score by mistake.
- *Which tasks.* K-23's rule: a task's metric is a benchmark that every entry of the slot reports from a
  primary source. `retrieval` for embeddings, on the publisher's multilingual benchmark mean
  (`mteb_multilingual_mean`; both Qwen3 sizes report it); `transcription` for speech to text, on the
  published word error rate of a common English test set as its complement
  (`librispeech_test_clean_wer`; both Whisper sizes report one). Rerank, speech, image and video have
  one entry each in M6, or no benchmark both report: no task, and the ranking uses what it uses
  without one (Fire's D-F06-23, D-F06-24). Quality rows are written where a card states a figure,
  with their `basis`, whether or not a task reads them.

**D-K07-27 — A workload may name its slot (`R-F-M6-20`).** A workload has optional `slot`; absent,
`text`. Check 5's "exactly one default" counts per slot. **No workload of another slot is written in
M6**: none has a floor that the slot's own policy does not already state, and an older Fire keeps an
unknown member unread — it would offer a workload written for `embeddings` as a text workload. A
workload with a `slot` other than `text` is refused by the validator until Fire reads the member
(`C05_WORKLOAD_SLOT`, lifted with the first such workload).

## 7. Benchmarks, fixtures, rows, containers

**D-K07-28 — A benchmark profile per slot, with the route's members (`R-F-M6-16`).** `bench/profiles/`
holds `embeddings-default`, `stt-default`, `tts-default` and `image-default` beside the text profile;
`rerank-default` covers reranking. Video awaits its entry. A profile has optional `request`:
members of the route's request the test sends as
they are (`response_format: wav` for speech, `n: 1` for an image); a model's own members
(`serving.request`) are added after the profile's, and a member stated in both is refused
(`C05_BENCH_REQUEST`, across every entry of the slot). The tests per profile are Fire's table
(D-F06-64): `emb_tps` and `load` for embeddings, and for rerank (`emb_tps` on the rerank route — the
profile's `slot` says which route); `asr_rtf`, `load`; `tts_rtf`, `tts_ttfa_ms`, `load`; `img_s`,
`load`; `vid_s`, `load`. Rule `C05_BENCH_PROFILE_SLOT`: a slot with a model entry and no profile, or a
test kind not of its profile's slot. Repetitions: 3 with 1 warm-up, as text; `img_s` 1 with 1 (an image
on a processor takes minutes); `vid_s` 1 with none (a clip takes minutes). `require` as text's.
*Older Fire:* a profile is read as a closed object (`BenchProfile`, unknown members refused), but each
profile is its own entry of the index, and the text profile does not change; the others are for a
Fire with M6's types.

**D-K07-29 — The fixtures state their length and size (`R-F-M6-7`, `R-F-M6-17`).** A pin has optional
`media: { seconds?, sample_rate?, width?, height? }`. Rule `C06_MEDIA_NOT_STATED`: a `bench-input` pin
of format `wav` or `flac` without `seconds` and `sample_rate`, or of format `png` without `width` and
`height`. Three fixtures, shipped in the bundle as files (`kb_file`, hashed):

| Pin | File | What | Licence |
|---|---|---|---|
| `bench-input.speech-en` | `bench/clips/speech-en.wav` | 11 seconds of English speech, 16 kHz, one channel: a text of this project read by a synthetic voice (D-K07-36) | Apache-2.0 |
| `bench-input.speech-en-3s` | `bench/clips/speech-en-3s.wav` | its first three seconds, one whole sentence, for the proof of `whisper-server` | Apache-2.0 |
| `bench-input.image-512` | `bench/clips/image-512.png` | 512 × 512, drawn by this project from shapes, for `images_edits` | Apache-2.0 |

The proof of `whisper-server` (D-K07-13) sends the first three seconds of the recording as its own
fixture: a one-second cut may decode to no text, and the proof asks for text (D-K07-38). The benchmark
of speech to text sends the whole recording.
*Older Fire:* an artifact pin keeps a member it does not read (`ArtifactPin.extra`).

**D-K07-30 — A result row says how many engines were beside it (`R-F-M6-8`).** `conditions` has
optional `engines_beside`, a whole number from 0: how many other engines were loaded while the row was
measured. Absent: not stated, never 0. Fire's M6 writes it. (Fire's row type refuses unknown members,
so a row with it is read only by a Fire that writes it.)

**D-K07-31 — A service may run as a container, as a shape only (`R-F-M6-9`).** `exec` has optional
`container: { image, port, gpus? }`: `image` a pin of kind `container-image`, `port` the port the server
listens on inside, `gpus` whether the runtime is asked for the cards (`all` or `none`). Exactly one of
`bin` and `container` (schema). A definition with `container` is offered on Linux only (Fire's
D-F10-81); the validator refuses a variant registering one whose `when` does not fix `os.family eq
linux` (`C02_CONTAINER_LINUX`). **No engine of M6 uses it** (D-K07-7).

## 8. Classes, articles, guides, evaluation

**D-K07-32 — Video is offered only beside a card large enough.** Each video entry's `applies_to`:
`summary.family` is not `cpu`, and the best card has at least 8 GiB (`gpus[best].vram_total_bytes`);
an Intel card is left out until a recorded run shows the build works there. *Why.* A processor makes
no clip in a person's patience, and the published video figures are all on cards of 8 GiB or more.
The predicate lives on the entry, not in Fire. The class articles (`classes/*.md`, "What runs well" and
"Limits") get one line per slot: what is offered on that family, from the table of D-K07-2 and this
rule (not written yet, D-K07-38). No class rule changes.

**D-K07-33 — Articles.** `engines/whisper-cpp/article.md` and `engines/stable-diffusion-cpp/article.md`
in the engine sections; llama.cpp's article states its other slots (`slots: [text, embeddings, rerank, tts]`; its `api` lists `embeddings`, `audio_speech` and `rerank`, so
`C05_ROUTE_NOT_OFFERED` holds for the adapter's routes), and its notes say what each mode is. One
guide, `guide.model-types` (not written yet, D-K07-38): which slot is served by what, how each is
planned (weights, buffers, working set; a fixed context for embeddings), what residency means, and what
is not offered where. Each article within the writing rules (CONTRIBUTING.md).

**D-K07-34 — The evaluation has cases of several slots (Fire's D-F09-102).** The cases are the
`expect[]` items of `eval/scenarios/gate.json` (`eval-gate.schema.json`), whose gate has a
`slots` list for every case (`[text]`). An item has optional `slots` (a list of slots; absent:
the gate's). Cases on the recorded profiles: `[text, embeddings, stt, tts, image]` on a profile the
`medium` rule of D-K07-24 selects (text and embeddings resident, the rest on demand) and on one the
`small` rule selects (text alone resident). *No case with `text` on demand:* Fire's D-F09-102 asks for
one, but no rule of D-K07-24 makes text on demand, and a case the policy cannot produce tests a plan
no machine gets (`R-K07-8` says so to Fire). *Older Fire:* its gate reader refuses unknown members
(`fire-eval` `Expectation`, `deny_unknown_fields`), and with them the whole gate, so the schema has
the member and the gate gets the cases only after a Fire that reads it is on the channel (`R-K07-8`;
not written yet, D-K07-38).

## 9. What an older Fire does with this release

| Addition | Optional | A Fire before M6's types | A release may carry it |
|---|---|---|---|
| `serving`, `parts` on non-text entries | yes | keeps them unread; plans no slot but text | with the entries |
| modalities `embedding`, `score` | — (members of a closed list) | cannot read those entries; the catalog reports each and keeps the rest | for a Fire with M6's types |
| buffer term `slots` | yes | cannot size the term: refuses every candidate of that engine | for a Fire that reads it |
| adapter `why`, `accepted_fields`, `media_parts`, `jobs` | yes | its `AdapterDefinition` refuses unknown members, and its reader then takes the engine as having no adapter and reads the instance's `api` instead (D-F11-13; `adapter_of` in `fire-cli`): no failure, the adapter's statement is lost in silence | llama.cpp's for a Fire with M6's types; the two other engines' with them (an older Fire plans neither slot) |
| routes of the other slots on llama.cpp's adapter and every definition's `api` (D-K07-8) | — (route values it knows) | reads them; serves only the routes of its own vocabulary | with llama.cpp's slots |
| `ref: model_part`, `expect.body`, a proof's `multipart` | yes | refuses the recipe or the definition that uses them (`deny_unknown_fields`) | llama.cpp's slot variants for a Fire with M6's types; the two other engines' with them |
| five coefficients, three references | members: no; fields: yes | cannot read the prior table | for a Fire with M6's types |
| `pp_reference_tps` rows for `cpu` and `metal` | — (a coefficient it knows) | reads them; the text estimate does not use them in M6 (Fire's D-F06-66) | with the five; A-K07-6 checks the text plans |
| gate case `slots` (`eval/scenarios/gate.json`) | yes | refuses the whole gate (`Expectation`, `deny_unknown_fields`) | the cases for a Fire that reads it (`R-K07-8`) |
| intents `slots`, `quality.metric_kinds` | yes | keeps them unread | any |
| workload `slot` | yes | keeps it unread, offers the workload as text's | none: refused by the validator in M6 (D-K07-27) |
| profile `request`; the other slots' profiles | yes | refuses those profiles, keeps the text one | for a Fire with M6's types |
| pin `media` | yes | keeps it unread | any |
| row `engines_beside` | yes | refuses such a row | no row before Fire writes it |
| `exec.container` | yes | unused | any |
| `policy/residency.yaml` | a file of its own | not read | any |

Rule of order (CONTRIBUTING.md, "The two repositories: Fire reads it first"; DECISIONS.md K-52): a
release that carries a member Fire does not read is published only after a Fire that reads it is on
the channel, checked by running that Fire's `fire plan` against the compiled release (no
`RECIPE_INVALID`, no unreadable index, every recorded profile's text plan unchanged), and names that
Fire in its manifest's `min_fire_version`.

## 10. Codes added

All `kb validate` findings, errors unless marked; no exit code of their own (`kb validate` exits on
these errors as on any other; warnings print).

| Code | Check | When |
|---|---|---|
| `C01_SERVING_MISSING` | 1 | an entry of a slot other than `text` without `serving` or a member its slot needs |
| `C01_SERVING_SIZE` | 1 | `pixels` ≠ `width` × `height`; `max_input_tokens` > `context.native`; a malformed `sizes` entry |
| `C01_EMBEDDING_ARCHITECTURE` | 1 | an `embeddings` or `rerank` entry without `context` or `architecture` |
| `C01_MODEL_PARTS_TEXT` (warning) | 1 | a `text` entry's artifact states `parts` |
| `C01_BUFFER_SLOTS` (warning) | 1 | a buffer term states `slots` |
| `C02_SLOT_VARIANT` | 2 | D-K07-9 |
| `C02_SERVICE_PROOF_ROUTE` | 2 | D-K07-13 |
| `C02_MODEL_PART` | 2 | D-K07-14 |
| `C02_CONTAINER_LINUX` | 2 | D-K07-31 |
| `C05_ADAPTER_UNEXPLAINED` | 5 | D-K07-10 |
| `C05_ADAPTER_ROUTE_SLOT` | 5 | D-K07-10 |
| `C05_ADAPTER_FIELDS` | 5 | D-K07-11 |
| `C05_ADAPTER_JOBS` | 5 | D-K07-12 |
| `C05_RESIDENCY_SLOTS`, `C05_RESIDENCY_LAST_RULE` | 5 | D-K07-24 |
| `C05_SLOT_POLICY` | 5 | D-K07-25 |
| `C05_METRIC_KIND` | 5 | D-K07-26 |
| `C05_WORKLOAD_SLOT` | 5 | D-K07-27 |
| `C05_BENCH_PROFILE_SLOT`, `C05_BENCH_REQUEST` | 5 | D-K07-28 |
| `C05_TEXT_REF_NOT_TEXT` | 5 | D-K07-41 |
| `C06_MEDIA_NOT_STATED` | 6 | D-K07-29 |

Codes of other specs whose reach this spec changes, with no code of its own: `C02_PLAN_FACT_NOT_APPLIED`
asks nothing of a variant on `plan.slot` of `stt`, `tts`, `image` or `video` (D-K07-9);
`C05_ID_PATH_MISMATCH` covers a definition under `services/` (D-K07-8); `C05_ROUTES_DISAGREE` covers
every definition of an engine, with the same meaning (D-K07-8). §15 adds `C05_KNOB_NOT_A_PARAMETER`,
`C05_KNOB_PLAN_PARAMETER`, `C05_KNOB_VALUES` (D-K07-37) and `C01_BUFFER_INPUTS_MISSING` (D-K07-39).

The schema shapes of D-K07-13 to D-K07-34 are checked by `C01_FRONTMATTER_SCHEMA` and
`C01_DATA_SCHEMA`. Fire's own codes for what it meets (`SERVING_NOT_STATED`, `WORKING_SET_UNKNOWN`,
`NO_SPEED_PRIOR`, `MODEL_DOES_NOT_SERVE_ROUTE`, …) are Fire's (F06 §16, F11 §11.3).

## 11. Per system and architecture

| Slot | Windows x64 | Windows ARM64 | Linux x64 | Linux ARM64 | macOS ARM64 | macOS x64 |
|---|---|---|---|---|---|---|
| `embeddings`, `rerank`, `tts` | every llama.cpp build | processor | every build | processor, Vulkan, CUDA | Metal | processor |
| `stt` | processor, CUDA 12.4 | processor | processor | processor | **none** (no server published) | **none** |
| `image` | processor, Vulkan, CUDA 12, ROCm | **none** (no build) | processor, Vulkan, ROCm | **none** | Metal | **none** |
| `video` | Vulkan, CUDA 12, ROCm, beside a card of 8 GiB | none | Vulkan, ROCm | none | Metal, if the job API is stated | none |

"None" is a stated decision with its reason (no build is published, D-K07-4, D-K07-5), and the plan says
`no_candidates` for that slot. The table lists the builds D-K07-4 and D-K07-5 choose; K-37 says which
of them have a variant, and why the others have none. **Not proved on hardware:** every slot on a
card and on macOS; on Linux, all but the processor variants of `embeddings` and `stt` (K-54); ARM64
everywhere; video at all. Each waits for a test machine of its kind. **What a Windows x64 machine
with a processor and no card proves:** `embeddings`, `stt`, `tts` and `image` installed, served,
measured and unloaded through Fire's endpoint (Fire's M6 path test, F11 §11.10, M6.1–M6.6), at the
smallest entries.

## 12. What Fire must supply

Fire's requests, and where this spec takes them:

| Fire's | Taken by |
|---|---|
| `R-F-M6-1` | D-K07-10 |
| `R-F-M6-2`, `R-F-M6-3` | D-K07-11 |
| `R-F-M6-4` | D-K07-12 |
| `R-F-M6-5` | D-K07-3, D-K07-10 |
| `R-F-M6-6` | D-K07-16 (`max_input_tokens`, `sizes`) |
| `R-F-M6-7` | D-K07-29 |
| `R-F-M6-8` | D-K07-30 |
| `R-F-M6-9` | D-K07-31 |
| `R-F-M6-10` | D-K07-13 |
| `R-F-M6-11` | D-K07-16, D-K07-22 |
| `R-F-M6-12` | D-K07-21 |
| `R-F-M6-13` | D-K07-23 |
| `R-F-M6-14` | D-K07-25 |
| `R-F-M6-15` | D-K07-26 |
| `R-F-M6-16` | D-K07-28 |
| `R-F-M6-17` | D-K07-29 |
| `R-F-M6-18` | D-K07-24 |
| `R-F-M6-19` | D-K07-2 to D-K07-9, D-K07-20 |
| `R-F-M6-20` | D-K07-27 |

What this spec asks of Fire:

- **R-K07-1 (F01, the types).** `fire-types` follows every shape of §9 (Fire's `AR-F01-M6-1`):
  `serving` (with `width`, `height`, `sizes`, `request`, `working_set` whose
  terms are named `id` and may be `basis: measured` with `rows`), `parts`, the modalities `embedding` and
  `score`, a buffer term's `slots`, the adapter's `why`, `accepted_fields`, `media_parts`, `jobs`,
  `ref: model_part`, `expect.body`, a proof's `multipart`, the five coefficients and three references,
  intents' `slots`, `metric_kinds`, a workload's `slot`, a profile's `request`, a pin's `media`,
  `engines_beside`, `exec.container`, a gate case's `slots`; the drift test's contract points for every
  enumeration added. The schema and Fire's types change together, each checked against the other.
- **R-K07-2 (F04, F09).** `plan.slot` is filled wherever a plan's facts are read: a variant's `when`
  and a parameter's `fact`, beside `plan.context`, `plan.sequences`, `plan.layers_on_device` and
  `plan.split` (Fire's D-F09-122). A `serve` variant that states no `backend` takes the backend of the
  install variant selected for the same plan for device selection, as the ranking does (D-F09-70);
  a variant for which no device is selected starts the engine, on a machine of two cards, on the
  engine's own default (D-K07-9).
- **R-K07-3 (F10).** `fire-recipe` finds a definition by engine and id (`class.rs`, `definition`).
  Asked: a test with two definitions of one engine in `index/services.json`, each registered by its
  own variant (D-K07-8).
- **R-K07-4 (F04, F05, F06).** `parts`: each part is fetched with the model as its own artifact,
  counted once per artifact (F09 D-F09-98), counted in the weights and the disk plan; `ref: model_part`
  with `part` resolves to the stored file of that part, and a plan whose model lacks the role is
  `PLANNING_FIELDS_MISSING` naming it; an adopted file stands for the main file only.
- **R-K07-5 (F04, F10).** `expect.body` in an `http_check` and in a definition's `proof`: the answer's
  content type (type and subtype) and its length, without reading it as JSON. A proof's `http.multipart`,
  sent as an `http_check`'s is (D-K07-13).
- **R-K07-6 (F11).** The adapter's `jobs` applies to the `videos` route whatever its `kind`; `media_parts`
  and `request_pre` apply under `passthrough` (a form rebuilt with one part converted is not a rewrite
  of members, D-F11-46). If F11 keeps media helpers to `rewrite` only, whisper.cpp's adapter becomes
  `rewrite` with no maps, and says why.
- **R-K07-7 (F06, F04).** A request built for a benchmark or for a verification of a model adds the
  model's `serving.request` after the profile's `request` (a proof is a fixed file of the definition and
  adds nothing); the benchmark of an image or a video sends `size` as `"<width>x<height>"` from
  `serving`. The steps travel in `serving.request` under the engine's own member name (D-K07-16), so no
  member of an engine is in Fire's code.
- **R-K07-8 (F09).** The evaluation reads `slots` of a gate case where it is stated (absent: the
  gate's), and its gate holds D-F09-102's checks for those cases (D-K07-34). No case has `text` on
  demand: no residency rule of this release makes it so.

## 13. Acceptance

- **A-K07-1** The shapes of this spec change no finding of a file written without them: none is
  added, no class rises (`kb validate . --base origin/develop`).
- **A-K07-2** One fixture per code of §10 under `tools/tests/fixtures/invalid/` gives that code and no
  other; the valid base has one entry per slot, one adapter with `jobs`, a definition under
  `services/` whose proof sends a form, a residency policy, a profile per slot, and validates clean.
  The amended reach of the other specs' codes (§10), one fixture each: a definition under `services/` whose
  `api` lists only its own slot's routes gives `C05_ROUTES_DISAGREE`; one whose file name is not its id
  gives `C05_ID_PATH_MISMATCH`; an `embeddings` slot variant whose definition reads no `plan.context`
  gives `C02_PLAN_FACT_NOT_APPLIED`, and an `stt` one does not; a `verify` variant without `backend`
  gives nothing.
- **A-K07-3** Schema tests: a working-set term and a buffer term with two shapes, a proposal without a
  note, a measured term without `rows`, each refused; each of the five coefficients without its
  references, and with a reference its definition does not name, refused; `bin` and `container`
  together refused; `expect` with `body` and `json` refused; a probe with `body_ref` and `multipart`
  refused; a pin `licence` of `custom:` with a character outside the pattern refused.
- **A-K07-4** The compiler: `index/services.json` lists both llama.cpp definitions of the valid base;
  `index/adapters.json` carries `jobs`; `index/models.json` carries `parts` and `serving`; the residency
  policy is in `index/policy.json`. `kb compile`, `kb sign` with a throw-away key, `kb verify`: green.
- **A-K07-5** Content: `kb validate .` clean except the expected warnings (`C01_BUFFER_SLOTS` on
  `embedding_scratch`) and `C03_SECOND_REVIEWER` notices; no download host is added.
- **A-K07-6** With a Fire that has M6's types: `fire plan --slots
  text,embeddings,rerank,stt,tts,image` on every profile of `eval/profiles/` against a compiled
  release — every slot planned or refused with Fire's stated reason, never an unreadable
  index; the text plan of every profile byte for byte what it is without this spec's content (Fire's
  A-F09-54); on a processor profile, `embeddings` and `rerank` estimated from the `cpu` row of
  `pp_reference_tps`, not `NO_SPEED_PRIOR`.
- **A-K07-7** On a Windows x64 machine with a processor and no card, through Fire's M6 path test
  (F11 §11.10): the five slots of M6.1–M6.6 answered by the real engines of this spec, with their rows
  recorded under `results/rows/` as `ours`.
- **A-K07-8** The naming check on every diff: clean.

## 14. Open questions

| # | Question | Default applied |
|---|---|---|
| **Q-K07-1** | May Fire offer model weights under a non-commercial, revenue-capped, use-restricted or territorial licence for speech, images or video, behind the licence consent Fire asks for? Several of the strongest speech and image models are. | No, in M6: every entry is permissive (D-K07-20). The schema and Fire's consent carry the others; adding one is a content change and a policy review. |
| **Q-K07-2** | Where does the speech fixture come from, and may it be shipped in the bundle? | Answered: it is made by this project (D-K07-36). Until 2026-12-13 it was a sample whose source did not state the recording's origin. |
| **Q-K07-3** | Pocket TTS is under CC-BY-4.0, which asks for attribution. | Naming the model and its licence is enough: the entry's licence block and the model card carry the name, the licence and its address. |
| **Q-K07-4** | Is proportional scaling by parameters, pixels, steps and frames close enough for a first estimate? | Yes for a proposal (Fire's Q-F06-11); calibration corrects it per machine, and a law that does not fit becomes a new coefficient. |
| **Q-K07-5** | Should a machine whose card no M6 engine supports for a slot get the processor build of that slot? | Yes, ranked as a processor build; video never (D-K07-32). |

## 15. Amendments: the path-test set and the tuning article

Each amends a decision above, says which, and why. Sources, read 2026-11-17 unless said otherwise:
the Hugging Face API (`/api/models/<repo>`, `/tree/<revision>`,
`?expand[]=gguf`) for every model file's size, its sha256 (the large-file store's object id) and its
card's licence; the GitHub releases API for every engine archive's size and digest; llama.cpp's
`tools/tts/README.md` and `common/arg.cpp` at `b12287`; stable-diffusion.cpp's `docs/` and
`examples/server/api.md` at `master-1106-532d2c1`; each engine's release workflow at its pin.
The entries are written from those sources alone: no model file or archive is downloaded for them
and none is run.

**D-K07-35 — The path-test set: the smallest permissive entry of each slot, from its publisher or
the engine's own project, and what it weighs (amends D-K07-20).** The M6 path test (Fire's F11 §11.10)
runs on one test machine — Windows 10 x64, an Intel Core i5-3570 (four cores, one kind, no second
thread per core; AVX and no AVX2), no card, about 25 GB of free disk. The set it downloads:

| Slot | Entry | Files (repository, revision) | Bytes | Licence |
|---|---|---|---|---|
| `embeddings` | Qwen3-Embedding 0.6B, 8-bit | `Qwen3-Embedding-0.6B-Q8_0.gguf` (`Qwen/Qwen3-Embedding-0.6B-GGUF`, `370f27d`) | 639,150,592 | Apache-2.0 |
| `stt` | Whisper base | `ggml-base.bin` (`ggerganov/whisper.cpp`, `5359861`) | 147,951,465 | MIT |
| `tts` | Soprano 1.1 80M, 8-bit | `Soprano-1.1-80M-Q8_0.gguf` and its codec `mmproj-Soprano-1.1-80M-F16.gguf` (`ggml-org/Soprano-1.1-80M-GGUF`, `29f9f7b`) | 145,742,432 | Apache-2.0 |
| `image` | Segmind-Vega | `segmind-vega.safetensors`, one file holding the denoiser, both text encoders and the decoder (`segmind/Segmind-Vega`, `7714c43`) | 3,293,395,670 | Apache-2.0 |
| | | **total** | **4,226,240,159** (3.94 GiB) | |

- *Over the 3 GB aimed for, by the image.* No permissive model that
  stable-diffusion.cpp's documentation names at the pin is smaller from its publisher: Z-Image-Turbo
  needs 4.0 GB at its smallest files (denoiser at two bits, a one-bit text encoder, the decoder) and
  FLUX.2 klein 4B 3.7 GB. Refused although smaller: a third party's 8-bit floating-point re-upload of
  SSD-1B (2.48 GB; not the publisher's, and whether the pinned loader reads that tensor type is not
  verified); every SD 1.x, 2.x and XL derivative, Tiny SD and SDXS (OpenRAIL: use restrictions, the
  `use-policy` class of `policy/licences.yaml`, kept out by Q-K07-1's default); SD-Turbo and SD 3.x
  (a revenue cap). Vega's card states Apache-2.0; that its SDXL-derived parts carry no other licence is
  the card's statement, not checked further. Z-Image-Turbo is the image entry for a card
  (D-K07-20), with its parts; it is not written yet.
- *Speech: another model than D-K07-20's candidates.* D-K07-20 names Pocket TTS or Qwen3-TTS. At
  `b12287` the speech tool's
  documentation also names Soprano; Pocket TTS has no GGUF from the engine's project and its own
  repository is gated, and the Qwen3-TTS GGUF's card states no licence. Soprano 1.1 80M (English, one
  voice) is the entry. Its codec is the `mmproj` file, given with `--mmproj` — the pinned
  server has no vocoder option — so the entry's artifact has `parts: [{ role: mmproj, … }]` and the
  speech definition passes `--mmproj {codec_path}`, a `model_part` parameter of role `mmproj`
  (D-K07-14). *Not verified:* the files were
  converted by a llama.cpp commit after `b12287` (their `convert.log`); whether `b12287` loads them is
  proven by the path test, and if it does not, the entry waits for the next llama.cpp pin.
- *Reranking* is not in the path test (F11 §11.10 plans no `rerank`). Its entry uses
  `qwen3-reranker-0.6b-q8_0.gguf` from `ggml-org/Qwen3-Reranker-0.6B-Q8_0-GGUF` (`a02f48b`,
  639,153,184 bytes, Apache-2.0): Qwen publishes no GGUF of it, so the engine's project's copy is the
  pin (`trust: maintainer-mirror`).
- *Whisper large-v3-turbo has no published memory figure.* whisper.cpp's README at the pin lists tiny
  (about 273 MB), base (about 388 MB) and large (about 3.9 GB), and no turbo row. Its working set is a
  `proposal` (amends D-K07-22's "basis: published" for that entry); base's is `published`.
- *A processor without AVX2.* The Windows x64 processor build of each of the three engines selects
  its processor code at run time (`GGML_BACKEND_DL` with `GGML_CPU_ALL_VARIANTS`, whose variants
  include one for AVX without AVX2), read in each project's release workflow at its pin, not in an
  archive's listing. Inferred; the path test proves it on the test machine (for whisper.cpp,
  D-K07-40).
- *Video and realtime stay off a processor* (D-K07-6, D-K07-32): the path test runs M6.7 and M6.8
  through Fire's stand-in engine only, as F11 §11.10 says.

**D-K07-36 — The fixture recording is made by this project (amends D-K07-29).** The first fixture was
a sample that whisper.cpp ships, whose repository does not say where the recording comes from. The
one that replaces it on 2026-12-13 is this project's own text, read by a synthetic voice, so nobody's
speech is in it and its licence is this repository's. The text is in two parts:

> This recording was made for a benchmark.
>
> A server on your computer listens to it, and writes down every word it hears. The shorter the wait,
> the faster it turns speech into text.

Each part is read by the `slt` voice of Flite through FFmpeg 9.0.2's `flite` source, at 16,000 Hz, one
channel, 16-bit. The first is filled with silence to 3.0 seconds and the second to 8.0, and the two
are joined: 11.0 seconds, the length of the sample it replaces, so that a rate per second of audio is
taken over the same length. The three-second cut is the first part, a whole sentence. A speech-to-text
figure measured on the former sample is not compared with one measured on this: the words differ.

**D-K07-37 — The tuning article lists only what Fire can vary, and says what each value rests on.**
Fire varies a knob only when it is a **parameter of the recipe that registers the slot's instance**
(Fire's D-F06-41). A knob that is no parameter of llama.cpp's `serve` recipe, a knob that names
bounds Fire does not compute (`plan.layers_min`, `plan.layers_max`), and a `threads` knob that lists
`profile.physical_core_options` — which on a processor of one kind is the plan's own count and
nothing else — each leave a tuning with `NOTHING_TO_TUNE`.

- *The article.* The knobs of `tuning/llama-cpp.md` are parameters of `engine.llama-cpp/serve` that a
  tuning can vary without changing what the plan's memory counts, or that state what they do to it:
  **`threads`** here, and the five that K-59 adds. `context`, `sequences`,
  `gpu_layers` and `split` are the plan's (a different value is a different plan, and the memory claim
  does not hold for it), `ctx_checkpoints` has one allowed value, and the path, model and name are not
  settings. A setting that is no parameter is described in the article's body, with what making it one
  takes (a parameter of the serve recipe and an argument of the definition, and for the cache
  type a planner that counts it).
- *Values.* `threads` takes `values_from: profile.thread_options` (`R-K07-9`). A Fire that does not
  compute that list reports the knob `VALUE_NOT_KNOWN`.
- *Basis (schema).* A knob states `basis`: `published` (the engine's documentation at the pin states
  the values or the default they vary from; the address in `sources`) or `proposal` (`note` required,
  what the values rest on). As a buffer term and the tuning box do (K-18).
- *Computed names (schema, Fire's D-F06-41 request).* `values_from` and a bound of `range` name
  either a list Fire computes — `profile.physical_core_options`: the counts of physical cores the probe
  states, those of the fastest kind and those of every kind, each once, smallest first — or a fact
  path holding one whole number (`cpu.cores.logical`, `plan.context`), which Fire reads as a fact. The
  schema's pattern takes `plan.*`, `profile.*` and the fact paths.
- **R-K07-9 (F06).** Fire computes `profile.thread_options`: the plan's thread count less
  one where that is at least one; then each count of `profile.physical_core_options`; then
  `cpu.cores.logical` where it exceeds every physical count — whole numbers, each once, in that order
  (the first is tried first, and the stop rule ends a tuning at the first value that gains too
  little). Fire's D-F06-79 answers it. *Why this order:* on a processor of one kind the only other
  count of whole cores is fewer, and one fewer leaves a core to the rest of the machine, so
  generation's threads, which wait for one
  another at every step, are less often held up by a preempted one; that it helps is a `proposal`
  until recorded tunings show it.
- *Rules.* `C05_KNOB_NOT_A_PARAMETER`: a knob whose id no `serve` recipe of the article's engine
  declares as a parameter. `C05_KNOB_PLAN_PARAMETER`: a knob on a parameter whose `from` is `plan`
  (a tuning would start the engine outside the plan its memory was counted for). `C05_KNOB_VALUES`: a
  `values` entry that the parameter's type or range cannot take. Fixtures for each.

**D-K07-38 — What the path-test content settles at the pins (amends D-K07-4, D-K07-5, D-K07-13,
D-K07-16, D-K07-20, D-K07-29).** Read 2026-11-17 in each engine's documentation and source at its
pin, and in each archive's central directory by range requests (no archive downloaded whole):

- *whisper.cpp `b5454`.* `whisper-bin-x64.zip` keeps every program under `Release/`
  (`Release/whisper-server.exe`), 41 entries, 23,147,520 bytes unpacked; the server answers
  `GET /health` (503 while loading) and imports the Visual C++ runtime. The definition's program is
  that path.
- *stable-diffusion.cpp `master-1106-532d2c1`.* The processor archive keeps `sd-server.exe` at its
  root, 22 entries, 49,531,473 bytes unpacked; it imports the Visual C++ runtime. Its OpenAI-style
  routes take `prompt`, `n`, `size` and output options: **the sampling steps are no member of them**
  (api.md at the pin) — a request sets them only inside the prompt, in the engine's own
  `<sd_cpp_extra_args>` block, and otherwise the server's start option or its default of 20 holds.
  So an image entry's `serving.steps` is the steps the engine runs as started (20 for Segmind-Vega,
  the default) and its `serving.request` carries none; the member D-K07-16 names for the steps does
  not exist at this pin. The proof, a body file, sets one step in that block.
- *Video stays off in this release.* The job API exists (`/sdcpp/v1/vid_gen`, `/sdcpp/v1/jobs/{id}`),
  but whether its result is one file fetched by a path is not established at the pin; D-K07-5's rule
  applies: no video engine, `no_candidates`, until it is.
- *The Visual C++ runtime twins* of both engines (the `-vcrt` variants) are administrator steps (S3),
  under the "raises privilege" review; a machine without the runtime takes the twin, which installs
  it first (K-37).
- *The proof of `whisper-server` sends three seconds* (`bench-input.speech-en-3s`): a
  one-second cut may decode to no text, and the proof asks for text. The fixtures live under
  `bench/clips/`, the layout's folder for pinned inputs.
- *Planned sizes.* Qwen3-Embedding 0.6B is planned at 8,192 input tokens (its card allows 32,768;
  the cache at 32,768 is 3.7 GiB); Segmind-Vega at 512 by 512 (trained at 1,024, four times the work).
- *Reranking (2026-12-16).* The `rerank` slot uses Qwen3 Reranker 0.6B, the same fixed input
  budget and batch sizes as embeddings, and a separate `--rerank` process. The service proof and
  the endpoint check each require a score for the second of two results. The benchmark measures
  input tokens per second on the rerank route with a query and two passages.
- *Still open.* The larger entries of D-K07-20, class articles, `guide.model-types` and evaluation cases.

**R-K07-10 (F04, F06).** A plan fact per image or video entry's `serving` value
(`plan.steps`, `plan.width`, `plan.height`, `plan.frames`), so that a definition can start the server
with the model's own defaults (`--steps`, `-W`, `-H`) where a route takes none. Not needed by this
release: the engine's default steps are what the entry states.

**R-K07-11 (F04).** A parameter with `ref: model_part` is resolved only when the selected variant's
steps or the service they register use it. llama.cpp's serve recipe declares `codec_path` (a speech
model's `mmproj`) beside the text parameters; if every parameter were resolved for every plan, every
text plan would lack the role and be refused (`PLANNING_FIELDS_MISSING`). Fire's D-F04-154 answers
it.

**D-K07-39 — A speech model served by llama.cpp states its backbone's architecture; llama.cpp's
buffer terms stay unscoped.** Without the entry's architecture Fire plans `tts` as
`BUFFERS_UNKNOWN`: llama.cpp's `logits` term is sized per vocabulary entry and its `checkpoints` and
`sliding_batch` terms by the attention groups. Those terms do
apply to a speech model: llama.cpp runs its backbone as it runs a text model, writing one token at a
time with logits over its vocabulary (8,192 audio and text tokens), and a backbone of full attention
only keeps no checkpoint and no sliding cells, so those two terms are nought for it, as for a text
model of the same shape. Scoping the terms to `text` with `slots` would hide the logits of a
speech or embedding model and lean on every older Fire that cannot read `slots`.

- *The entry.* Soprano 1.1 80M states `architecture` (17 layers, vocabulary 8,192, full attention, one
  key-value head of 128) and `context.native: 1024` from its publisher's `config.json` at the pinned
  revision, and its parameters (79,714,048) from the GGUF file's metadata.
- *The speech definition's context is 1,024*: the backbone is trained on 1,024 positions,
  and a cache past them is positions the model never saw. 1,024 is the one speech entry's trained
  context and holds a few sentences; a speech entry trained shorter needs its own definition.
- *Rule `C01_BUFFER_INPUTS_MISSING`* (check 1, error): a model entry whose artifact names an engine with
  a buffer term that counts for the entry's slot and reads `architecture.vocab` or
  `architecture.attention`, where the entry states no such field. Fixture `c01-buffer-inputs-missing`.
  Every entry passes it.

## 16. Amendment: whisper.cpp's options against the path test's speed

**D-K07-40 — whisper.cpp's options at `b5454`, checked against the path test's speed: the serve recipe and the
definition stay as they are.** A run of the path test on the test machine of D-K07-35 (release 160)
measured Whisper base at 2.29 seconds of work per second of audio (`asr_rtf`, the 11-second
fixture; the prior `prior.cpu.asr-rtf` is 0.15, a `proposal` with no rows), and an 11-second clip took 98
seconds through the endpoint, its cold load included. Read 2026-11-17: whisper.cpp's
`examples/server/server.cpp`, `src/whisper.cpp`, `ggml/src/CMakeLists.txt`,
`ggml/src/ggml-cpu/simd-mappings.h` and `.github/workflows/release.yml` at `d1be6fde`
(`https://github.com/ggml-org/whisper.cpp/blob/d1be6fde11ac6e0407606b4e42fe72d34add8037/<path>`); the
model repository's file list at `5359861` (`https://huggingface.co/api/models/ggerganov/whisper.cpp/tree/5359861`);
and the path test's own logs of the instance (`services/<id>/logs/engine.log` and `supervisor.log`). The
decision rests on that source text and those logs; nothing more is run for it.

- *What the definition passes.* `--threads {threads}`, from `cpu.cores.performance`, as llama.cpp's: 4 on the
  test machine (four cores of one kind, no second thread per core). The server's own default is the smaller of 4
  and the machine's hardware threads — the same 4 there; on a larger processor the recipe's count is the larger.
  The engine's log confirms `4 threads, 1 processors`.
- *What the server does by itself, at the pin.* One processor (`--processors 1`; more splits the audio into
  parts transcribed apart, each without the text before it); greedy decoding (`--beam-size` is -1, and the
  server searches with beams only above 1); `--best-of 2`, used only when a decode falls back to a higher
  temperature; flash attention on (`--flash-attn` defaults to true; the log says `flash attn = 1`); the whole
  audio context (`--audio-ctx 0`). `--no-fallback` is read and never handed to the decoder at this pin, so it
  changes nothing. None of these is a cost to remove.
- *AVX: used; F16C: not.* The Windows x64 archive is built with Microsoft's compiler, with
  `GGML_BACKEND_DL` and `GGML_CPU_ALL_VARIANTS` (release workflow). ggml's build at the pin adds the
  `sandybridge` variant (SSE4.2 and AVX) and, under that compiler, leaves out `ivybridge` (AVX and F16C) and
  `piledriver` (with FMA); the archive's `Release/` holds `ggml-cpu-{x64, sse42, sandybridge, haswell, skylakex,
  cannonlake, cascadelake, icelake, alderlake}.dll`. On the test machine the engine loaded
  `ggml-cpu-sandybridge.dll` and reports `AVX = 1` — D-K07-35's inference is proven for whisper.cpp. Its
  processor (an Ivy Bridge) has F16C, but no variant of the archive uses it; and the model file is 16-bit
  floats (`ftype = 1` in the log), so each 16-bit value is widened to 32 bits one at a time (the eight-wide load
  of `simd-mappings.h` without F16C loops over its elements).
- *Every request encodes thirty seconds.* whisper.cpp pads thirty seconds of silence after the audio and
  encodes the model's whole audio context (1,500 positions) unless `--audio-ctx` is set. A 3-second or an
  11-second clip pays for a full window. The supervisor's log shows it: the 3-second proof took about 25 to 30
  seconds at the setup's starts and the benchmark's, and each 11-second benchmark clip
  about 26 — the same, though the clip is almost four times longer. Per second of audio, the 11-second fixture
  costs about 30 / 11 ≈ 2.7 times what a full window would; `asr_rtf` on it carries that, and the prior does not
  say which length it is for.
- *Through the endpoint, twice as long.* At `fire serve`'s cold load the 3-second proof took about
  49 seconds and the 11-second clip about 48 — twice the same requests half an hour earlier, with the same
  build, threads, model and options. The test machine runs other work beside the test; the doubling points at
  the processor's other load at that moment. *Inferred*: no load reading was taken at each request.
- *Not made a default: `--audio-ctx`.* A smaller context makes a short clip cheaper, and is what the model was
  not trained on (1,500 positions); its effect on the words is not measured here. A recipe parameter for it
  would need that measurement first.
- *Not measured yet:* whisper.cpp's own 8-bit and 5-bit files of Whisper base at the same
  revision (`ggml-base-q8_0.bin`, 81,768,585 bytes; `ggml-base-q5_1.bin`, 59,707,625 bytes) avoid widening 16-bit
  weights on a processor library without F16C. Whether either is faster on such a processor, and what it does to
  the words, is a measurement, and neither file has an entry. The prior's note is to say the clip
  length it holds for when recorded rows replace the proposal.

## 17. Amendment: a form's part from a text file

**D-K07-41 — A form's part may be a text file of the subject, sent as a plain field; the edit check
asks one step (amends D-K07-13, D-K07-38; Fire's D-F04-167, D-F10-107).** An `edits` check of
stable-diffusion.cpp that asks the engine's default of 20 sampling steps runs out the 600 s a check
has on a processor with AVX and no AVX2, where a step at 256×256 takes about 38 s (Fire's M6 path
test, release 160). The `draws` check asks one step inside its prompt, in the engine's block,
from a body file. The edit route takes a form, and the server reads `prompt` only as a form field
(`req.form.get_field("prompt")`) and takes the block out of it with
`extract_and_remove_sd_cpp_extra_args` ([`examples/server/routes_openai.cpp`](https://github.com/leejet/stable-diffusion.cpp/blob/532d2c15c430a785a712b2d94281f04e733008a4/examples/server/routes_openai.cpp)
at the pin, read 2026-11-17); a form's literal part cannot hold the block's braces (`C02_UNTYPED_PARAM`
reads any `{…}` as a parameter).

- *The shape.* A part of `http_request.multipart` (and so of a proof's form) may be
  `{ text_ref: <file> }`: a file beside the subject, a `kb_file_ref` like `body_ref`. Fire sends its bytes
  as they are as a plain field (no file name), nothing substituted, braces and all. The compiler
  rewrites it to the file's path in the bundle and ships the file as it ships a `body_ref` (a
  byte-order mark and carriage returns removed, so a compile is the same on every system).
- *Rules.* The file resolves (`C05_UNRESOLVED_REF`, as any KB file) and is UTF-8 text with no NUL
  (`C05_TEXT_REF_NOT_TEXT`, check 5, error): a form's field is text. Fixture
  `c05-text-ref-not-text` (a NUL); a file that is not UTF-8 is written by its test, so that a diff of
  the repository stays text; the valid base sends one part from a file, in a check and in a proof.
- *The edit check.* `engines/stable-diffusion-cpp/proof/edit-256.txt` holds
  `make the square green <sd_cpp_extra_args>{"sample_params":{"sample_steps":1}}</sd_cpp_extra_args>`
  with no final line break (the server's pattern does not cross a line, and the prompt is sent as it is),
  and the `edits` check sends it as `prompt`. A check proves that the route answers, not how fast or how
  well the engine draws; the steps a person's request runs stay the engine's (D-K07-38).
- *A Fire that does not read `text_ref`* refuses the recipe (its form part reads as neither of the two
  shapes it knows), and with it every plan with an `image` slot: a release that carries the part is for
  a Fire that reads it (Fire's D-F04-167), checked with `fire plan` against the compiled release
  (CONTRIBUTING.md, "The two repositories: Fire reads it first").
