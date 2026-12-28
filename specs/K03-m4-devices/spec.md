# K03 — One card named, a check that reads the answer, the Linux CUDA build (M4)

Fire has three shapes the knowledge base asks for (Fire's F10 §10.2, F04 §12a): a service definition's
`devices` (R-K02-3), a check that finds a word in the answer **or** its reasoning (R-K02-5), and a further
archive's one folder unpacked into a folder of the destination (R-K01-7). This spec says what the knowledge
base states with them.

A spec of its own rather than an extension of K01 or K02: K01 owns the families and K02 the facts the probe
writes; this is the engine knowledge that uses the three shapes, and keys on neither. Decisions are `D-K03-n`;
requests are `R-K03-n`. The facts are from llama.cpp at the pinned tag `b12287` (commit `459ab1c`), read as
text (2026-11-15), from the release API for the same tag, and from Fire's specs; nothing is downloaded, built
or run for them.

## 1. Scope

In: the `devices` field of the first engine's service definition and the `backend` of its serve variants;
the verify recipe's answer check and its request body; the Linux CUDA builds (pins, install, serve, verify);
the class articles' notes on what Fire installs; a check of the result with Fire's planner.

Out: Fire's code; the HIP and SYCL builds (no variant installs them); a plan across two cards (Fire's
D-F06-43); anything only a test machine of its family can prove.

## 2. One card, named to the engine

**D-K03-1 — The device field is the service definition's, not the engine article's.** Fire maps the plan's
device when it starts the engine, and what it starts from is the service definition (Fire's D-F10-63); the
engine article's frontmatter is a closed object Fire compares field for field, and the planner reads none of
this. So `service.devices` states, per backend of the builds this knowledge base installs, at `b12287`
(`guide.llama-cpp-devices`, which this field turns into data):

| Backend | `order` | `identifier` | `env` | Why |
|---|---|---|---|---|
| `cuda13`, `cuda12` | `runtime` | `uuid` | `CUDA_VISIBLE_DEVICES` | the CUDA runtime numbers devices fastest first unless told otherwise (`ggml-cuda.cu:6792-6797`); the variable takes a device's UUID in place of an index (NVIDIA, CUDA environment variables), and the one device left is `CUDA0` |
| `vulkan` | `loader` | `vulkan_index` | `GGML_VK_VISIBLE_DEVICES` | the engine numbers the loader's list after its own filter; the variable is an index into the loader's raw list (`ggml-vulkan.cpp:5368-5383`), which Fire reads at the start and matches by the device's Vulkan UUID |
| `metal` | `single` | — | — | one device, the system default (`ggml-metal-device.m:1118-1133`) |

The processor build has no device to select and is not listed. HIP (`ROCR_VISIBLE_DEVICES`, a UUID, on Linux)
and SYCL (no identifier) are left out: no variant installs them, and the guide states both.

**D-K03-2 — Every serve variant states its backend**, the one its install variant states (`cpu`, `vulkan`,
`metal`, `cuda13`, `cuda12`): the serve starts the build the install unpacked, and Fire reads the serve
variant's backend to choose the selector (Fire's D-F04-117). On a machine with more than one card a serve
variant whose backend the definition does not list is refused, never started on every card.

## 3. A check that reads the answer

**D-K03-3 — The verify recipe asks a question with a known one-word answer and finds the word in the answer
or the reasoning.** Its last step posts `proof/capital.json`: one user turn asking for the capital of France
in one word, temperature 0, at most 256 tokens. It holds when `choices[0].message.content` or
`choices[0].message.reasoning_content` contains `paris`, in any letter case. The pinned server puts a thinking
model's thoughts in `reasoning_content` by default (`--reasoning-format`, default `auto`, tools/server/README.md),
so a model that spends its turn thinking passes when its thinking names the city, and a model that loads and
answers nonsense fails before anyone uses it. 256 tokens is a proposal: enough for a short thought and the word,
and at the slowest speed a plan accepts still inside the check's time. The step replaces `generates` (at least
one token), which it implies; the serve recipe keeps `generates` as its own quick proof. The served context at
least the plan's is a step of its own (`context-applied`, `gte`). Restarts during the wait are Fire's (its
D-F10-64): a run never restarts an engine, and a check fails on a process that ended.

## 4. The Linux CUDA build

**D-K03-4 — Six archives, pinned by the release API's size and digest, none downloaded for it.** The release builds
the CUDA backend on Ubuntu 24.04 in NVIDIA's CUDA image, for CUDA 12.8 and 13.5 on x86-64 and 13.5 on 64-bit
ARM, with the run path `$ORIGIN` (`release.yml`, `ubuntu-cuda`). Each engine archive holds one folder,
`llama-<build>/`, as every Linux archive does. Each runtime archive holds one folder named after itself,
`cudart-llama-<build>-bin-ubuntu-cuda-<v>-<arch>/`, with three plain files the workflow copies from the
toolkit (`libcudart.so.<major>`, `libcublas.so.<major>`, `libcublasLt.so.<major>`), dereferenced, so no
links. `entries` and `unpacked_bytes` are not stated: the archives are not read. The engine archive is
under the engine's MIT licence; the runtime archive is NVIDIA's redistributable runtime under the CUDA
Toolkit's licence, named as a custom licence as K-24 names the Windows one.

**D-K03-5 — The runtime archive's folder is unpacked into the engine's** (Fire's `also_into`, D-F04-120). The
backend library finds the runtime libraries by its run path, `$ORIGIN`, which is `llama-<build>/`; the
install unpacks both archives as one step with `also_into: "{engine_dir}/llama-{pin.build}"`, so the three
libraries land beside the program and the backend. The last verification step lists the devices and
requires a CUDA one (`CUDA[0-9]+: `), as on Windows: a backend that fails to load is skipped without an error.

**D-K03-6 — Three variants, and on Linux the CUDA 12 build serves every card it has code for.**

| Variant | Card | Driver | C library | Priority |
|---|---|---|---|---|
| `linux-x64-cuda13` | compute capability 7.5 and newer | CUDA 13.5 or newer | 2.39 or newer | 70 |
| `linux-x64-cuda12` | 5.0 up to, not including, 12.1 | CUDA 12.8 or newer | 2.39 or newer | 65 |
| `linux-arm64-cuda13` | 7.5 and newer | CUDA 13.5 or newer | 2.39 or newer | 70 |

Each also asks `os.family` linux, its `os.arch`, a card as the best device, `gpus[best].vendor` nvidia and
`gpus[best].backends.cuda` ok, as the Windows CUDA variants do.

- *Why CUDA 12 for new cards on Linux, unlike Windows.* The CUDA 12.8 build carries device code for 8.6, 8.9
  and 12.0 and code the driver compiles for 5.0, 6.1, 7.0, 7.5, 8.0 and 9.0 (`ggml/src/ggml-cuda/CMakeLists.txt`,
  the default list for a toolkit from 12.8); nothing for 12.1, which the list adds from 12.9. A machine whose
  driver supports CUDA 12.8 to 13.4 — the written Linux server's reports 13.0 — gets no CUDA 13.5 build, and
  without this variant would get nothing at all, since its Vulkan status is unknown. Priority 65 keeps the
  CUDA 13 build first wherever both apply. The Windows CUDA 12 build is 12.4, whose list ends at 9.0, so the
  Windows rule (below 7.5 only) stays.
- *Why C library 2.39.* The image is Ubuntu 24.04, whose C library is 2.39; the processor builds' archives
  are read and ask for 2.34 (x86-64, built on an older image) and 2.38 (ARM). These archives are not read,
  so the floor is the image's own; the first recorded install may lower it.
- *Drivers.* Code the driver compiles when it loads needs a driver as new as the toolkit (NVIDIA's
  compatibility guide), hence 13.5 and 12.8.

Serve and verify have the same three variants with the same conditions; the server is
`{engine_dir}/llama-{pin.build}/llama-server`, as for every Linux build.

**D-K03-7 — The class articles say what Fire installs.** `nvidia` and `nvidia-legacy`: on Linux the CUDA build
with its runtime archive in the same folder, where the conditions hold; otherwise the Vulkan build.

## 5. Tests that prove it

1. `kb validate . --base origin/develop --denylist <list>`: no error, no class rise; the tools' tests.
2. `kb compile`, `kb sign` with a throw-away key, `kb verify`.
3. Fire's drift test with `FIRE_KB_SCHEMA_DIR` at this checkout.
4. Fire's planner (`fire plan --intent fastest --brain none`) on a release compiled from this checkout: the
   written Linux NVIDIA server and two-card servers name the build `cuda12`, both archives with `also_into`,
   and the `register` names the best card and `CUDA_VISIBLE_DEVICES` with its UUID; a written two-card machine
   with a Vulkan status of `ok` names `GGML_VK_VISIBLE_DEVICES`; a one-card machine names no device.

## 6. Not proved on hardware

Nothing here has run on a card or on Linux with one: each waits for a test machine of that family. Whether
the runtime archives hold exactly what the workflow packs, whether the backend loads from the folder
`also_into` makes, the C library floor, the device selection on two cards and the order the Vulkan variable
takes, and whether a thinking model names the city inside 256 tokens wait for the first recorded install: a
Linux x64 machine with one and with two NVIDIA cards, and a machine with a card beside processor graphics.

## 7. Requests

| Id | To | What |
|---|---|---|
| R-K03-1 | Fire (the recipe engine, F04; engine supervision, F10) | Nothing new: KR-58 to KR-60 are this spec's shapes. |

Fire's three requests this spec answers, each a shape `schema/1/` holds:

**KR-58** (Fire's F04 §12a, D-F10-63). The service definition's `devices` and a serve variant's `backend`:
D-K03-1 and D-K03-2.

**KR-59** (Fire's F04 §12a). `contains_any` and `or_paths` in a check's `json_expect`: D-K03-3.

**KR-60** (Fire's F04 §12a, D-F04-120). `also_into` in `step_unpack`, a path of Fire's, only with `also`:
D-K03-5.
