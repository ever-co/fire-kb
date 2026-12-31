# K12 — The mainstream engines

Beside `llama-cpp`, `whisper-cpp`, `stable-diffusion-cpp` and `tensorfold`, the knowledge base describes the
engines of the other platforms and model types: Ollama, MLX, OpenVINO Model Server, vLLM, Kokoro, TEI,
faster-whisper and ComfyUI, and one experimental engine for AMD cards, hipfire. This spec covers them. Two came
later and follow its rules: SGLang (DECISIONS.md K-65) and ExLlamaV3 (K-66). Decisions
are `D-K12-n`; what an engine needs from Fire that Fire does not have is a request, `R-K12-n`.

Status: written. **Nothing here has run** (§6): every recipe variant is `derived`, every engine is
`status: experimental`, and every figure an engine does not publish is a proposal.

## 1. Scope

In: `engines/<engine>/` for the engines (article, adapter, and the service definitions and recipes §2
allows), `scan/` for Ollama, `artifacts/<engine>.yaml`. That is eight engine entries and one guide; two registry
hosts in `policy/hosts.yaml` (D-K12-11); one word in the engine article's schema (D-K12-12).

Out: Fire's code; model entries for these engines (§2, D-K12-2); a Python runtime article (§4); the `serve`
recipes of the engines that load a model as a folder (K18); the big-model engines and the known-bad register
(K11).

## 2. What is written for an engine, and what is not

**D-K12-1 — Experimental, derived, and read at the pinned release.** Each article pins the newest release that
was not a prerelease on the day it was read, and its sources are the publisher's files at that release's tag.
A fact read elsewhere says so. A release whose number carries a candidate suffix is a prerelease whatever the
publisher's flag says: the faster-whisper server is pinned at 0.8.3 and not at the three candidates after it.

**D-K12-2 — No model entry names one of these engines until its article declares `serve`.** The rule of
DECISIONS.md K-19 holds: a Fire plans the recipes an engine's article declares, so a model entry may name an
engine only once that article declares `serve`. No recipe of this spec is a `serve`, so none of these engines
is in a plan through it; the `serve` recipes of vLLM and TEI, and the models they serve, are spec K18's.

**D-K12-3 — A recipe is written only where Fire's built steps carry it out whole.** Three ways to put an engine
on a machine, and what each needs:

| Way | Steps | State |
|---|---|---|
| a release archive | `fetch`, `unpack`, `run` | written wherever the publisher ships one with a digest |
| a container image, Linux only (native first: Fire never installs a container runtime) | `fetch` of the image by digest, `container` | written wherever the publisher's registry states a digest, for a machine that already has a container runtime |
| a Python environment | `py_env` | **not written**: §4 |

**D-K12-4 — A pin is the hash the publisher states.** A release asset: the release API's `digest`, and the
publisher's checksum file where one exists; the two must agree. A container image: the registry's manifest
digest for one platform, `bytes` the sum of that manifest's layers and its configuration. An archive is not
downloaded to be hashed again or listed: its pin states no `unpacked_bytes` and no `entries`, and a path inside
it is written only where the publisher's own documentation or packaging script states it. Where no hash is
published, the variant is owed and the article says so.

**D-K12-5 — An S3 variant is labelled.** A variant whose computed class is S3 goes in a pull request labelled
`raises privilege`, with the reason here.

## 3. Ollama: an install that is already there

**D-K12-6 — `engine.ollama` is `lifecycle: external`.** An engine already installed with a service of its own
is adopted in place with the user's consent, and Fire installs a copy of its own only when asked. So the article
describes the install a person has: `adopt.scan` names two scan specs, `scan.ollama` (where the program is,
and the address its server answers on) and `scan.ollama-models` (its model store, read only).

**D-K12-7 — Two service definitions, one per scope.** The publisher's Linux installer makes a system service
under its own account; on Windows and macOS the server belongs to the signed-in user. A definition states one
`scope`, so there are two: `ollama` (user) and `ollama-system` (system).

**D-K12-8 — The `adopt` recipe registers the service and asks it two questions.** Its version, and the list of
models it holds. On Linux the registration is S3, because the service is the system's (D-K12-5): Fire taking a
system service under its care is an administrator's decision even before it changes a setting.

**D-K12-9 — Fire's own copy: `install` from the standalone archives, and no `serve`.** The archives are pinned
and unpacked into Fire's folder. No `serve` is written for that copy: the server takes its address as one
value, address and port joined (`R-K12-3`), and serves only models in its own store (`R-K12-4`).

## 4. The Python engines

MLX, vLLM, SGLang, ExLlamaV3, Kokoro's server, the faster-whisper server and ComfyUI are Python programs. Fire's `py_env` step
(Fire's F04, D-F04-160 to D-F04-165) requires three things that a published tool, as it ships, does not meet:

1. the tool's unpacked folder holds exactly one program, and the published archives of such a tool hold two;
2. the built folder holds no link, and on Linux and macOS an environment's interpreter is a link to an
   interpreter elsewhere;
3. the interpreter must be inside the folder Fire checks, and such a tool keeps it in a folder of its own.

Fire's answers to `R-K12-5` and `R-K12-6` (its D-F04-173 and D-F04-174) let a runtime article name the tool's
program and build an environment on an interpreter the release pins. The runtime article and the pins that use
them are not written (K18, D-K18-5).

**D-K12-10 — No Python runtime article and no `py_env` recipe.** An article whose `py_env.args` Fire would
start and then refuse is worse than none. Each Python engine has its article, and its adapter where its routes
can be stated; its `install` is a container variant where the publisher ships an image (Linux), and otherwise
owed. MLX has an article and an adapter; vLLM, SGLang and the faster-whisper server also an `install` by image;
ComfyUI an article only (`R-K12-12`), and ExLlamaV3 too, which is a library and has no server; Kokoro's server is
a guide (`R-K12-11`). `R-K12-5` to `R-K12-7` say what unblocks them.

**D-K12-11 — A registry host is added for the first image pinned from it, and it is a two-reviewer change.**
`policy/hosts.yaml` lists `docker.io` and `ghcr.io` with role `registry`: an image pin may name a registry only
when the policy lists it. CONTRIBUTING.md asks two reviewers for a new host. What limits the risk is stated
with the entries: an image is pinned by its manifest's digest, Fire refuses a runtime that holds another digest
after the pull, and an image is pulled only where a recipe says so and a runtime is on the machine. The pull
request that adds a host says so in its title and its description.

**D-K12-12 — An engine article may say its format is its own.** `formats` on an engine article is required
and takes the seven words of the shared `model_format` list. hipfire loads none of them: its model files are in
quantisation formats of its own. Writing a word that is not true is the alternative, so
`article-engine.schema.json` takes one more value there, `own`: a format of the engine's own, which the
article's body names. The shared `model_format` list does not have the word, so a model entry and a pin cannot
state it, and Fire reads an engine's `formats` through no type (its engine entry types `id` and `buffers`). An
engine that lists only `own` can be named by no model entry until Fire's model types and the shared list have
the word (`R-K12-16`).

**D-K12-13 — hipfire is an engine entry because it installs from prebuilt archives; install only.** Its
publisher ships a prebuilt Linux archive for each of three card families, each with a published digest. The
entry is experimental, for those three families, on the one system whose C library the archives were built
against, and its `install` proves the program and no more.

## 5. Requests to Fire

| Id | Request | Blocks |
|---|---|---|
| `R-K12-1` | **Adoption**: `external` services (which Fire's D-F10-82 defers): register one without starting it, find its address from the scan spec's `liveness`, record every setting changed and restore it on undo | every use of an adopted Ollama |
| `R-K12-2` | **Found engines and stores as facts**: what a scan spec finds (program, version, whether its server answers, the models in its store) as profile facts a variant's `when` can read; the profile has `installed.*` for what Fire installed and nothing for what it found | choosing `adopt` over `install` |
| `R-K12-3` | **An address and a port as one value**: a managed service's argument or environment value of the form `<address>:<port>` (K-14: a value is a literal or one whole parameter) | `serve` for Fire's own Ollama; any server that takes `--listen host:port` |
| `R-K12-4` | **A model named in another program's store**: a served model that is a name in the engine's own store, with the mapping from Fire's model id to that name | serving through Ollama at all |
| `R-K12-5` | **The tool's program by name**: a `py_env` tool whose archive holds more than one program (Fire's D-F04-163 refuses any number but one); the runtime article would name the one to start | every Python engine |
| `R-K12-6` | **An environment that holds its interpreter**: either links inside the built folder that stay inside it, or an interpreter Fire unpacks itself from a pinned archive, with the tool installing the lock's packages over it (D-F04-165 refuses any link, and a published tool leaves the interpreter outside the folder) | every Python engine on Linux and macOS |
| `R-K12-7` | **A model build stored as a folder** of several pinned files, and a parameter that hands an engine that folder (DECISIONS.md K-19's first request, seen from five more engines) | `serve` for MLX, vLLM, OpenVINO Model Server, TEI, the faster-whisper server |
| `R-K12-8` | **A program that carries its own interpreter**: an environment name Fire reserves (`PYTHONHOME`, `PYTHONPATH`; Fire's D-F10-80) set to a folder inside the engine's own unpacked folder, stated by the definition and checked by Fire to stay inside it | OpenVINO Model Server's archive with Python, and with it tools and system messages there |
| `R-K12-9` | **Whether the container runtime can give a container the cards**, as a profile fact (on NVIDIA, the toolkit installed beside the runtime); `os.container.installed` names the runtime and nothing more | refusing a container variant while planning, before a 10 GB image is pulled |
| `R-K12-10` | **A container's shared memory**: a size a definition states for a container service (the publisher starts vLLM with the host's, which Fire rightly never gives) | `serve` for vLLM as a container, with `R-K12-7` |
| `R-K12-11` | **A model that comes inside its engine's image**, and a word for a PyTorch checkpoint in the list of formats (which Fire never opens itself): a planned model is a pinned file handed to the engine, and the format list is closed | Kokoro's server as an engine; it is `guide.next-engine-kokoro-server` until then |
| `R-K12-12` | **A result fetched by a name the job's status states**: an adapter's job paths hold only the job's id, and ComfyUI hands out a finished picture by the file name its history gives | any adapter for ComfyUI |
| `R-K12-13` | **A model made of several files in named folders** (diffusion model, text encoders, image decoder), with the graph that uses them as a file of the release | serving through ComfyUI |
| `R-K12-14` | **An explicit `7z` archive pin**. The schema and the checks for every archive of an `unpack` accept it. Requires Fire F04 D-F04-179 for extraction. Use only unencrypted Copy, LZMA or LZMA2 data, optionally with an x86 or ARM64 branch filter. | Windows engine archives. A pin still needs a publisher's digest and a compatible reader. |
| `R-K12-15` | **Fire's rerank route mapped to an engine's own** (`/rerank` with its own body) | reranking through TEI |
| `R-K12-16` | **A format word for hipfire's model files** in Fire's model types and the shared list, so that a model entry can name such a build: one file per model on a host already allowed, pinned like any other | planning and serving on hipfire |
| `R-K12-17` | **The ROCm version and access to the compute device node as profile facts** | asking for ROCm 10.1 in hipfire's install; refusing vLLM's AMD image on a machine whose driver cannot serve it |
| `R-K12-18` | **A path under Fire's roots as an environment value or argument** of a `run` step and of a definition, resolved by Fire | hipfire's own preflight (it finds its daemon through one), its home folder under Fire's, and any engine told where a folder is |

Fire's answer to each request (taken, changed or declined, and the decision of Fire's that carries it) is in
Fire's `specs/README.md`, under "The knowledge base's requests (K11 … K14)".

## 6. Not proved on hardware

Everything. Each engine waits for a test machine of its kind: Ollama — any machine with it installed, one per
system; MLX — a Mac with Apple silicon; OpenVINO Model Server — an Intel card and an Intel NPU, Windows and
Linux; vLLM, SGLang, TEI, faster-whisper, Kokoro — Linux with an NVIDIA card and a container runtime that reaches
it, and for SGLang a GB10 too;
ComfyUI — a card of each vendor; hipfire — Linux with an AMD card and ROCm.
