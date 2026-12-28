# K15 — Drivers and system prerequisites, minimum-driver facts, acceptance proofs

Fire has the mechanisms: steps that need an administrator, a restart, their undo, a build chosen by what the
installed driver supports. The knowledge base has engine builds that need a minimum driver, a CUDA version the
driver must support, or a Vulkan loader. This spec is what tells Fire, and a person, how a machine's driver gets
to what a build needs. And beside one-turn text, embeddings, speech and an image, the `coding` and `agent`
workloads need tool calls: this spec is their proof.

Decisions are `D-K15-n`; what Fire has to do before a piece of it is used is a request, `R-K15-n`. **Nothing
here has run on a machine.** Every recipe, check and figure is `derived`, written from the makers' own
documentation and the engines' own sources, each read on the day its source states. No driver is downloaded,
installed or run to write it.

## 1. Scope

In:

1. How a driver is modelled, and the rule that keeps a driver change off every default path (§2).
2. One article per maker and system, each with a check and, where no pinned recipe can be written, the instruction
   a person follows by hand (§3).
3. The minimum driver of every card build of every engine: what is stated, what is added, what no source states
   (§4).
4. A tool-call proof for the `coding` and `agent` workloads, and an account of which model types have an
   acceptance check (§5).
5. The laptop parts of the rated-bandwidth table (K14, D-K14-12) whose maker prints a bandwidth (§6).

Out: Fire's code (requests only, §7); any `verified` claim; the model entries and the candidates tier (spec K13);
a new engine.

## 2. How a driver is modelled

The schema has the shapes (design §4.3, `schema/1/article-driver.schema.json`): `drivers/<vendor>/<os>/`
holds `driver.<vendor>.<os>`, an article with `backend_gates`, `detect`, `never_when`, `prefer_keep_when`, a
declared `safety`, and recipes `update`, `verify`, `rollback`. This spec changes nothing in the schema.

**D-K15-1 — A driver is changed only by its own recipe.** A graphics driver is never a step of an engine's
recipe. The two system runtimes K06 puts on the path as twins (Microsoft's Visual C++ runtime, the Vulkan loader
of a distribution) are what K06 makes them: user-space libraries, reported by the verification gate (K10 rule 3)
until a run verifies them. K15 adds no twin of that kind for a driver: a kernel module or a display driver can
leave a machine without a screen, and an engine's install is not where a person expects that.

**D-K15-2 — A pin needs the maker's own digest.** A recipe downloads only a pin (`artifacts/`): an immutable
address on a listed host, the size, a SHA-256. For a driver the digest is the maker's, published beside the file
or by the host's API per file. No installer is downloaded to be hashed here: a digest computed from a download
says what one server sent once, not what the maker published. Where the maker publishes no SHA-256, there is no
pin, so there is no `update` recipe: the article carries a **check** (a `verify` recipe of probes, class S0) and
an **instruction** (what a person does by hand, in words; an article holds no command, `C08_COMMAND_IN_PROSE`).

**D-K15-3 — A pinned package version that the distribution moves is no pin.** A `pkg` step installs one stated
version from the system's own repositories (K04, D-K04-4). That holds for a package frozen at a release (the
Vulkan loader of K06). It does not hold for a driver: a distribution publishes driver updates in its updates
pocket, where the newest version replaces the one before it, and the kernel modules built for it follow every
kernel update. A stated version would stop resolving within weeks, or would resolve to a version older than the
one installed. So the distributions' driver packages are an instruction, with a request (§7, `R-K15-4`).

**D-K15-4 — Never a downgrade.** An `update` variant's condition holds the installed version below the pinned one
(`gpus[best].driver.version`, `ver_lt`), and no installer is passed a switch that overwrites a newer driver. A
machine whose driver is newer than the pin has no variant.

**D-K15-5 — Never a default, never under an automatic policy.** The verification gate of Fire's roadmap says a
derived driver or system recipe is offered only with the words "not yet tested on hardware like yours", is never
a default and never runs under a policy that approves without a click. What holds it:

- *The gate (K10).* A driver's recipes are in the coverage table with `default: false`: the path verbs are an
  engine's.
- *The validator.* `C03_DRIVER_OUTSIDE_ITS_RECIPE` (error): a recipe whose subject is not a driver may not
  run an `installer` or `fetch` step on a pin that a driver's recipe uses, nor a `pkg` step naming a package that
  a driver's recipe installs. And a failure alternative (`on_failure` … `switch_variant`) may not name a driver's
  recipe (`C02_BAD_ALTERNATIVE`): Fire carries out a switch without a new approval when the classes allow it,
  and a driver change is never reached that way. No step at all may name one, a step of the same driver's own
  recipes included: a check that fails does not turn into an update.
- *The validator.* `C10_DERIVED_DRIVER_CHANGE` (a notice, one per variant): a variant of a driver's recipe
  of class S3 or S4 whose provenance is `derived`. It fails nothing; it is what the reviewers read on the pull
  request, beside `C03_SECOND_REVIEWER`. It is a notice and not a warning, as the second-reviewer line is: it
  states what the variant is, and nothing about it is to be fixed.
- *Fire, requested.* Nothing in the knowledge base can stop a policy from approving a list: `R-K15-1` and
  `R-K15-2`.

**D-K15-6 — Where a driver is never touched, and where the installed one is kept.** `never_when`: inside WSL2
(the Windows host's driver is mapped in, and a Linux driver installed there hides it), inside a container, on a
virtual device, in a virtual machine. `prefer_keep_when`: a laptop (its maker's driver carries the switching
between two cards and its own power features; NVIDIA and Intel say so on pages read for this spec, and AMD's
page on it could not be read), a cloud machine (its image carries the provider's driver). Both are the tags of
`classes/rules.yaml`. A recipe's variants repeat them as conditions, with `plan.no_driver_changes` false. The
tags have no word for a cloud machine, so `prefer_keep_when` is the `laptop` tag or `os.is_cloud`; the two
Linux articles whose driver is the kernel's state none, because nothing there is updated.

**D-K15-7 — `backend_gates` is the driver at which a backend exists for the builds pinned here.** One row per
backend a source gives a figure for. A build's own condition says more where it needs more (a CUDA build asks
what CUDA version the driver supports, `gpus[best].driver.max_cuda`, which the driver itself reports). Where a
maker states no driver version for a backend there is no row, and the article says what is asked instead.

The schema asks every driver article for at least one row, and three of the six have no maker's figure for the
backends the builds here use. Each of the three states the one figure a source gives and says in a comment
what it is: for the two drivers that are part of the kernel, the kernel's version (6.2, from which Intel calls an
Arc A-series card fully supported; 6.8, the oldest kernel with upstream numbering in AMD's table for Radeon
cards with ROCm 10.2); for AMD on Windows, the driver the publisher of the one build with a ROCm runtime measured
on (26.10.1), which is evidence of one working driver and not a floor; for Intel on Windows, the host driver from
which Intel's inference toolkit reaches the graphics processor from WSL2 (30.0.100.9955), the only figure its
documentation ties to a backend. Fire reads no gate (`R-K15-1`); a Fire that does is to read these rows with
their comments.

**D-K15-8 — Each article says what an undo is and what a restart means.** In `When not to update` and `Limits`:
a display driver is not undone by Fire (the makers document a device-manager rollback, a clean install or the
distribution's own package tool, and none of them a silent, exact return to the version before); a kernel module
is in use until the machine restarts, so new user-space libraries beside an old loaded module fail until then
(`fix.nvidia-driver-library-mismatch`); under Secure Boot a module nobody signed with an enrolled key does not
load at all.

**D-K15-9 — No host is added.** No pin of this spec names a host the policy does not list. Intel's download host
would be the first, with the Windows recipe that waits on `R-K15-3`; adding it is a pull request of its own with
a maintainer as second reviewer.

## 3. Per maker and system: what is written

Read 2026-11-20. "Instruction" means the article's body says what a person does; "check" is the `verify`
recipe, probes only.

| Subject | What its maker publishes | Written | Class |
|---|---|---|---|
| `driver.nvidia.windows` | The installer at a versioned address; **no digest**: the maker's driver lookup returns a version, a size and an address and no hash. Unattended switches and exit codes (0, 1 for "restart needed") in the data-centre guide, for the package's `setup.exe`; how to reach it inside the downloaded file is not documented. Standard and DCH packaging: DCH installs over Standard; only DCH is offered for current cards | check + instruction | S0 |
| `driver.nvidia.linux` | Ubuntu: packages in its own signed archive, chosen by its own driver tool, with modules built and signed for each kernel; DKMS modules are not signed with the distribution's key. Debian: in components that are off by default; its newest release carries a branch below what the CUDA 12.8 and 13 builds need. Fedora: not in its own repositories. RHEL 10.1 and later: modules built and signed by Red Hat, in a repository to be enabled. NVIDIA's own repository for each: an added repository | check + instruction per distribution (D-K15-3) | S0 |
| `driver.amd.windows` | The maker's driver pages could not be read by an automated reader on the day (every request timed out); no digest was seen in what a search index holds of them; its download host answers a request with no referring page with a redirect to a help page. Unattended switches are documented for the workstation package of 2019 only | check + instruction | S0 |
| `driver.amd.linux` | The kernel's `amdgpu` and Mesa's RADV: part of the system. Nothing to install: what must be true is a kernel that knows the card, the firmware files it loads, and Mesa's Vulkan driver package | check ("nothing to install") | S0 |
| `driver.intel.windows` | The installer at an address that carries a release id and the version, with a **SHA-512 and no SHA-256**; exit codes documented (0, 2 and 14 for a restart); one unattended example and no list of switches; the generic package replaces a computer maker's customised driver | check + instruction; a recipe waits on `R-K15-3` | S0 |
| `driver.intel.linux` | The kernel's `i915` or `xe` and Mesa's ANV: part of the system. The Level Zero driver a SYCL build needs is user-space: packages with a published SHA-256 per file on a listed host | check; the Level Zero packages are §3.1 | S0 |

Apple: Metal is part of macOS; there is no driver article and none is owed.

### 3.1 What could be a pinned recipe, and is not written blind

One artefact meets D-K15-2: **Intel's compute runtime for Linux** (the Level Zero driver), published as
package files with a checksum file beside them, on a host the policy lists, under the MIT licence. It is a
runtime (`runtimes/`), not a driver: user-space libraries, no kernel module, no restart. A recipe for it is
class S3 (a package for the whole machine), comes as a pull request labelled `raises privilege`, and is not
written: the release's own install procedure names companion packages of two other projects at exact versions,
built for one Ubuntu release, and one thing about them is in no document.

The release's procedure (read 2026-11-20) is for Ubuntu 26.04 and installs six package
files as one set: the compiler's core and its OpenCL front end from the compiler project's release 2.42.6, and
from the runtime's own release the Level Zero driver, the OpenCL driver, the offline compiler and the memory
library; its checksum file covers the runtime's four, and the host states a digest per file for the other two.
Fire carries out a package file with the system's package tool, which resolves what the file depends on from the
system's repositories (Fire's F04, D-F04-82), so six `installer` steps in the procedure's order would do. What
no document read says: whether the Level Zero **loader**, which a SYCL program opens first, is a dependency the
driver's package pulls in, and whether the loader Ubuntu 26.04 carries (1.28) is new enough for a driver built
against 1.34; the loader's project publishes package files for Ubuntu 24.04 and 22.04 and none for 26.04. A
recipe written without that would install a driver that nothing can open, and its check would say so only on a
machine. So the recipe waits for one run on an Intel card with Ubuntu 26.04, or for a reading of the driver
package's own control file.

The **Vulkan loader** where a distribution lacks it exists for llama.cpp (K06, D-K06-5). The Linux Vulkan builds
of stable-diffusion.cpp and Colibri have no such twin; it is owed, as a pull request labelled
`raises privilege`.

## 4. The minimum driver of every card build

Each engine's sources are read at its pinned tag. "Condition" is what the build's variant asks of the machine;
"Beside it" is what else states or holds the floor.

| Build | Needs | Condition | Beside it |
|---|---|---|---|
| llama.cpp, CUDA 13.5 (Windows, Linux) | a driver whose CUDA is 13.5 or newer, compute capability 7.5 | `driver.max_cuda` ≥ 13.5, `cuda_cc` ≥ 7.5 | the driver articles give the branch (R620) |
| llama.cpp, CUDA 12.4 (Windows) | the archive carries the runtime of 12.4 Update 1: driver 551.78 | `driver.max_cuda` ≥ 12.4 | NVIDIA's table is cited |
| llama.cpp, CUDA 12.8 (Linux) | driver 570.26 (12.8 GA; no row is printed for 12.8.2) | `driver.max_cuda` ≥ 12.8 | — |
| llama.cpp, Vulkan | a Vulkan 1.2 instance, and a device with 16-bit storage buffers; a device without is dropped without a word, an older instance logs and the backend does not register | `backends.vulkan eq ok`, and `driver.vulkan_api` ≥ 1.2 (D-K15-10) | the article and the recipe state the floor; the install's device listing holds the storage buffers and the loader twins |
| stable-diffusion.cpp, Vulkan | the same code (its own copy of the library): Vulkan 1.2, 16-bit storage | `backends.vulkan eq ok` | the article and the recipe state the floor; the install's device listing holds it (D-K15-10) |
| Colibri, Vulkan | Vulkan 1.2 with subgroup arithmetic in shaders; the loader is opened at run time and is not in the archive | `backends.vulkan eq ok` | the article and the recipe state the floor; no condition asks the version |
| whisper.cpp, CUDA 12 (Windows) | 12.4 Update 1: driver 551.78 | `driver.max_cuda` ≥ 12.4 | NVIDIA's table is cited |
| Strata, CUDA 13 / CUDA 12 | the publisher's feed: 580.65; 576.02 on Windows, 575.51 on Linux, which are NVIDIA's rows for 13.0 and 12.9 | `driver.version` at those figures | — |
| Strata, HIP on Windows | "a current driver"; the feed states no minimum. The archive carries a ROCm 10.2 runtime, for which AMD lists one Adrenalin version as supported, not as a floor | none | none: **no source states a floor** |
| Strata, HIP on Linux | the kernel's `amdgpu`, the compute device node, the groups `render` and `video`; kernel 6.8 for the RX 9070 family | the `render` group; `os.kernel` ≥ 6.8 on the RX 9070 variant | no condition names the `video` group (`R-K15-6`) |
| Strata, SYCL (Linux) | the kernel driver and the system's Level Zero driver; the SYCL runtime is in the archive; no version is stated | `backends.sycl eq ok`, the `render` group | none: no source states a floor |
| hipfire, ROCm | ROCm 10.1 up to, not including, 11.0 for the prebuilt kernels | `backends.rocm eq ok` | none: no condition names the ROCm version (K12's `R-K12-17`) |

**D-K15-10 — A Vulkan build's floor is the driver's Vulkan version, and a condition asks it only where the
probe states the fact.** The floor is real and read in the sources. The fact that holds it is
`gpus[best].driver.vulkan_api`. Fire's predicates are three-valued and unknown is not true, so a condition on a
fact that profiles do not state takes every Vulkan build off every machine. The condition is safe because
Fire's probe states `gpus[].driver.vulkan_api` wherever it states `backends.vulkan: ok` (`R-K15-5`), and tests
it as an invariant over every profile it writes or keeps (Fire's D-F02-78); the evaluation machines with a
Vulkan card that is `ok` state it too. Where no condition asks it, an install whose last step lists the
engine's devices and requires a Vulkan one holds the floor before any model is fetched: llama.cpp's and
stable-diffusion.cpp's do, and Colibri's install has no such step. The engines' articles say what the floor is.

*Where the floor is written.* Where each recipe says what a variant asks, with the source lines (llama.cpp's
and stable-diffusion.cpp's copy of the Vulkan backend: the instance version against Vulkan 1.2, the device's
16-bit storage buffers; Colibri's own document), and each engine's article cites the file. One condition stands
beside it: `os.kernel` at 6.8 or newer on Strata's RX 9070 build for Linux, from the publisher's table of what
each build needs on the computer; the release string compares as a version. whisper.cpp's CUDA 12 variants cite
NVIDIA's table.

*llama.cpp: the floor is a condition.* The four variants of `engine.llama-cpp/install` that ask for the status
`ok` ask for the version as well: `gpus[best].driver.vulkan_api` at 1.2 or newer. The pinned backend needs
Vulkan 1.2 (`ggml-vulkan.cpp` at `b12287`): an instance below it ends the start with "Vulkan 1.2 required", and
it reads the device's Vulkan 1.2 features, so a device whose driver offers less cannot run it. The condition is
on the device's version, the one the probe states for the card. The instance's version is the loader's
(`os.runtimes.vulkan_loader.version`) and is not asked: where an older loader stands before a newer driver, the
device listing holds the floor. A machine under the condition is not offered the Vulkan build, and nothing is
downloaded for it. Fire's reason is `VARIANT_NONE`, and it names the nearest variant and its first unmet
condition (`R-K15-11`). The loader twins cannot ask the version, since the probe states none before the loader
is in place, and the 16-bit storage buffers have no fact: for both, the listing holds the floor. For
stable-diffusion.cpp and Colibri the floor is not a condition yet.

*stable-diffusion.cpp: the device listing holds the floor* (DECISIONS.md K-51). The pinned server's listing
prints one device to a line, a name and a description, and the library names a Vulkan device `Vulkan` and a
number. The three Vulkan variants of `engine.stable-diffusion-cpp/install` end their verification with that
listing and require such a device, so a loader below Vulkan 1.2, or a card without 16-bit storage buffers,
stops the install before a model is fetched; without the step such a machine gets a server that draws on the
processor. The step has the class of the step before it: a `run` step of the engine's own program.

*A pattern both repositories read.* The listing step's pattern is the name and a class holding a tab, not `\s`:
Fire's matcher has no class written with a letter, and a pattern it refuses makes the whole recipe invalid
(`RECIPE_INVALID`) on every machine, the processor's included, which `kb validate` alone does not show. The
validator holds the two rules of that matcher that can be told without its parser (`C02_CAPTURE`): a searched
pattern does not start with `^`, and a `\` is followed by no letter and no digit. The rest of the grammar is
held only by the cross-repository check (`tools/fire-reads-it.sh`); `R-K15-10` asks for more.

**D-K15-11 — A CUDA build asks the driver what it supports, not its number.** `driver.max_cuda` is the driver's
own answer and holds on a driver no table lists. The driver article's `backend_gates` gives the number a
person reads: the branch a toolkit belongs to, and for the 12.x toolkits the row NVIDIA prints.

## 5. Acceptance proofs

**What exists.** `engine.llama-cpp`: one turn (`serve`), a one-word answer, embeddings, speech (`verify`).
`engine.stable-diffusion-cpp`: an image and an edit (`serve`). `engine.whisper-cpp`: a transcription (`serve`).

**D-K15-12 — The tool-call proof is two requests.** In `engine.llama-cpp/verify`, a variant `tools`:

1. `proof/tool-call.json`: one user turn, one declared function, `tool_choice: required`. The answer must hold
   a call of that function: `choices[0].message.tool_calls[0].function.name` equals its name. A second step
   sends the same request and requires the argument the turn names inside
   `choices[0].message.tool_calls[0].function.arguments`.
2. `proof/tool-result.json`: the conversation as a client would send it back: the user turn, an assistant turn
   holding that call, a `tool` turn holding a result with a word no model could guess. The answer must hold the
   word, in its text or its reasoning.

The second request does not carry the first answer's call: a recipe compares what a step captured in that step
and never passes it on (design §5.2), and that is right. So the proof is a recorded exchange, and what it proves
is that the engine's template takes a call and a result back and the model reads the result.

**D-K15-13 — Selected by the plan's two sequences, until the plan states its workload.** A plan states no
workload. The two workloads that require tools are the two that serve two sequences (`policy/intents.yaml`), so
the variant's condition is `plan.slot eq text` and `plan.sequences eq 2`, at a priority above every platform
variant and below the slots'. The validator holds the stand-in: `C05_TOOLS_STAND_IN` (error) where a workload
has `requires_tools` without two sequences or two sequences without `requires_tools`, while a recipe variant
reads `plan.sequences` in its condition. `R-K15-7` asks for the fact that ends it.

The check holds each workload against the variant's own terms on the count, not against "two or more": a
workload is selected when every such term holds for its count (one, where it states none), and it must be
selected exactly when it requires tools. So a workload with three sequences that requires tools fails the tree
while the condition says two. A count read under `any` or `not` is refused, because what it selects cannot be
told from the terms.

The variant `tools` of `engine.llama-cpp/verify` has priority 80: the four reads of every variant, then
`calls-the-tool`, `call-names-the-city` and `reads-the-result`. The function is `find_station`, the word in the
result is a station's name. Each answer has 512 tokens at most, at temperature 0: proposals. The assistant turn
of the second request holds an empty text beside its call. In a Fire's plan with the `coding` workload the
verify step is this variant, and with no workload it is the platform's.

**D-K15-14 — Model types with no acceptance check, and why.**

| Type | Engine with a route | Check | Owed |
|---|---|---|---|
| text, tools | llama.cpp | this spec | vLLM: its `serve` recipe (K18) proves one turn and no tool call. TensorFold and SGLang: their `serve` recipes (DECISIONS.md K-64, K-65) the same. Ollama, OpenVINO Model Server, Strata, Colibri, hipfire: none has a `serve` recipe (K11, K12) |
| embeddings | llama.cpp; the embedding server (K18) | `proof/embed.json` | the count of dimensions is not compared: an entry states none Fire could hand a recipe |
| rerank | the embedding server (K12), llama.cpp's route | none | no model entry of the slot, and the server's `serve` recipe (K18) has no rerank variant; the check is a query and two passages whose order is known |
| speech to text | whisper.cpp | a transcription | the text is not compared with the clip's words (`R-K15-8`) |
| text to speech | llama.cpp | audio of a least size | nothing says the audio is speech |
| image | stable-diffusion.cpp | an image, an edit | — |
| video, realtime | none with a recipe | none | an engine first |

**What the matcher cannot say** (each a request, §7): several things about one answer in one step; an argument
string read as JSON; a workload as a fact; a transcription's words.

## 6. Laptop parts of the rated-bandwidth table

NVIDIA's comparison page prints a bus width for its laptop parts and no data rate (K14, D-K14-12). What each
maker prints elsewhere (read 2026-11-20):

| Parts | What the maker prints | Result |
|---|---|---|
| NVIDIA GeForce RTX 50 laptop (six names) | the series page prints the memory bandwidth of each; the comparison page the type and the width | rows, `basis: published`, `form: laptop` |
| NVIDIA professional laptop parts (RTX PRO Blackwell, RTX Ada, RTX A, Quadro RTX, T series) | the comparison page and two line cards print the width and a peak bandwidth | rows where one device id is one memory size |
| NVIDIA GeForce RTX 40 and RTX 30 laptop | size, type and width; **no data rate and no bandwidth** on any page of the maker's | no row. A memory maker's catalogue cannot stand in: the laptop's builder chooses the memory part, the maker's own line card says the peak varies by system, and it prints 256-bit parts of one memory type at four different bandwidths |
| NVIDIA GeForce RTX 20 and GTX 16 laptop | figures only on one regional site of the maker's, as "up to"; the other regions' pages are gone | no row: one page of one region, and the GTX 1650's ids do not tell its two memory types apart |
| AMD Radeon RX 7000M/S and 6000M/S | the maker's part pages exist and could not be read by an automated reader on the day; a search index's extract of them is not a reading. Two press releases, which were read, give some widths | no row; owed with this reason. Most parts share a device id with a desktop card, which `form: laptop` handles |
| AMD RX 9000 laptop parts | none is listed by the maker or in the PCI ID repository | nothing to state |

**D-K15-15 — A laptop row states the maker's printed bandwidth and nothing computed from a sibling.** Where one
device id names two memory sizes with one printed figure, one row serves both. Where a name's two sizes have two
figures and one id, there is no row.

The table holds 19 such rows, each `form: laptop`, `basis: published`, with the type and the bus width and no
data rate, because none is printed. Six GeForce RTX 50 laptop parts, two device ids each (the RTX 5070's two
memory sizes share its ids and one printed figure). Thirteen professional laptop parts, an id each but the
RTX 500 Ada's two: six of the RTX PRO Blackwell generation, whose bandwidth cells are bare numbers in a row
whose other cells carry the unit, and seven of the RTX Ada generation. Every id was read in the PCI ID
repository at the commit the file cites, and none names a desktop card. The older professional parts (RTX A,
Quadro RTX, T series) are not rows: their figures are in two line cards, and the repository's names do not say
which memory size three of their ids are.

*What a row changes:* the fact `summary.best_device_rated_bandwidth_gbps` is stated on a laptop with such
a part. No estimate moves: the one prior that reads the fact is kept off laptops by its own condition (K14),
since its constant is derived on desktop cards. A fraction for laptop parts needs measured rows on them.

## 7. Requests to Fire

| Id | Request | Until then |
|---|---|---|
| `R-K15-1` | **A driver's `update` recipe is offered, never planned.** Where a build is kept off a machine by its driver (`blocked_backends`, a variant's driver condition), the review names the driver article and, where it has an `update` variant for the machine, offers it as a step of its own that a person adds; with a `derived` variant, the words "not yet tested on hardware like yours". Where there is no variant, the article's instruction is shown | the articles and checks are read by a brain's search and by a person; no recipe of a driver is in any plan |
| `R-K15-2` | **A policy does not approve a derived driver or system change.** `risky_steps: auto` grants S3 and S4 to a reviewed list; a step of a variant of class S3 or S4 whose provenance is `derived` and whose subject is a driver (and, by the roadmap's sentence, any S3 or S4 variant not `verified`) stops at the review with the reason | nothing in a bundle can hold it; K10's gate reports such variants on a default path |
| `R-K15-3` | **A pin by the digest the maker prints.** Intel prints a SHA-512 for its Windows driver and no SHA-256. Either a pin may state `sha512` and Fire checks it, or the pin stays impossible. Also for NVIDIA and AMD, which print none: a pin checked by the publisher's code signature and the file's size is a larger question, put here and not proposed | those drivers are instructions |
| `R-K15-4` | **A distribution's driver, by its own tool.** Either a step that runs the distribution's driver tool (Ubuntu's), or a `pkg` shape that takes the newest version of a named branch the repository holds and never an older one than installed | Linux NVIDIA drivers are instructions |
| `R-K15-5` | **`gpus[].driver.vulkan_api` wherever `backends.vulkan` is `ok`**, on Windows and Linux; the probe enumerates the device through the loader. Fire's probe states it (Fire's D-F02-78) | where no condition asks the fact, the install's device listing holds a Vulkan build's floor (D-K15-10); for llama.cpp it is a condition |
| `R-K15-6` | **Facts for device access and the kernel driver's reach:** membership of the `video` group beside `render`; whether the compute device node can be opened; the kernel version as a comparable version (`os.kernel` holds the release string). Fire's probe writes the two access facts, and `os.kernel` compares as a version (DECISIONS.md K-55) | beside the kernel condition of §4, no condition names one; the articles say the rest |
| `R-K15-7` | **`plan.workload`** (or `plan.requires_tools`) as a plan fact | the stand-in of D-K15-13 |
| `R-K15-8` | **More than one comparison on one answer** in an `http_check` (a list under `expect.json`), **a string member read as JSON** with a path into it, and for a transcription **words compared after folding case and punctuation** | one step per comparison; arguments compared as text; a transcription checked for being there |
| `R-K15-10` | **The pattern subset where the knowledge base can hold it.** Fire's matcher reads a subset of regular expressions (a recipe's `capture`, a predicate's `matches`, a host's paths), and a pattern outside it makes a recipe invalid, or a release unreadable, on every machine. The knowledge base's validator holds other dialects' rules for two of the three, and two rules of the subset for a capture (`C02_CAPTURE`). Either a list of patterns the matcher accepts and refuses that both repositories test, or the grammar stated where the schema can cite it | the cross-repository check on every pull request that writes a pattern |
| `R-K15-9` | **The driver's packaging and origin on Windows** as facts: DCH or Standard, the provider (the card's maker or the computer's), so that `prefer_keep_when` can name a computer maker's driver and not every laptop. Fire's probe writes both (DECISIONS.md K-55) | no article names them, and every laptop is treated as keeping its driver |
| `R-K15-11` | **`VARIANT_NONE` names the first unmet condition of the nearest variant.** Where no variant of a recipe applies, the reason says which variant came closest and the first of its conditions the machine does not meet, with the fact's value and what was asked: `engine.llama-cpp/install: VARIANT_NONE: windows-x64-vulkan: gpus[best].driver.vulkan_api 1.1.130 < 1.2`. Without it the reason says only "No variant of the recipe applies to this machine", and a person under the Vulkan floor is not told it is the driver. Fire's reason says it (Fire's D-F04-186) | the articles state each build's floor; the person reads them |

## 8. Not proved on hardware, and where it would be proved

Everything. By cell of the test matrix (`gates/release.yaml`):

- **Cell 2** (Windows, NVIDIA, may be restarted): the check of `driver.nvidia.windows` on an old and a current
  driver; the instruction followed by a person; the tool-call proof through a CUDA build.
- **Cell 3 and 4** (Linux, NVIDIA): the check; the instruction on Ubuntu with and without Secure Boot; the
  mismatch state after an update with no restart.
- **Cell 7** (AMD on Linux and Windows): both checks; whether a HIP build of Strata runs on the oldest driver
  still installed anywhere, which is the floor no source states.
- **Cell 9** (Intel on Windows and Linux): both checks; the Level Zero packages (§3.1).
- **Cell 6** (a processor alone): the tool-call proof, with the smallest model that states tools. It needs a
  run of Fire with the `coding` workload, not a card.
- **Cell 1** (a laptop with two cards and its maker's driver): that nothing offers to change its driver.
