# K02 — The knowledge base reads what the probe writes (M4)

K01 keys the families on facts through a provisional fact table. Fire's probe writes the M4 facts
(Fire's F02 §7). This spec makes the knowledge base read what the probe writes, and states the
engine knowledge M4 needs beside it: how llama.cpp numbers and selects devices, a quality score per
model, and the engine facts a plan for a card or a Mac needs.

A spec of its own rather than an extension of K01: it keys on a different input (the probe as
built, not as asked for) and covers subjects K01 does not. Decisions are `D-K02-n`; requests are
`R-K02-n`. The engine's facts are from llama.cpp at the pinned tag `b12287` (commit `459ab1c`), read
as text (2026-11-15); nothing is built from the engine or run for them.

## 1. Scope

In: the provisional fact table (`schema/1/machine-profile.schema.json`); the class rules and priors
keyed on the probe's facts; `eval/profiles/` as Fire's fixtures have them; the device order of
llama.cpp per backend; quality scores for the catalogue; five claims about llama.cpp, each confirmed
or refuted at the tag; the post-install check, the workload floor and the margin rule as far as the
schema can say them.

Out: recipes (`engines/llama-cpp/recipes/`: specs K01 and K03); Fire's code; anything only a test
machine of its family can prove.

## 2. The fact table

**D-K02-1 — The provisional fact table follows the profile Fire writes, name for name.** Fire's own
`schemas/machine-profile.schema.json` (generated from `fire-types`) is the reference. The table takes
its names and its closed enumerations, keeping only the three arrangements Fire's adapter gives the
rules (`cpu.isa` as the list of flags present, `storage[<role>]`, `summary.warnings` as codes):

- the backend status is Fire's `BackendStatus`: `ok`, `blocked`, `missing`, `not_applicable`,
  `unknown`;
- the facts of Fire's F02 §7: `os.libc`, `os.libc_version` (a version: `ver_gte`), `os.version` as a
  version, `memory.pressure`, `memory.commit_limit_bytes`, `memory.commit_used_bytes`,
  `gpus[].backends.{vulkan,rocm,sycl,metal}` as above, `gpus[].compute.{apple_generation,
  core_count}`, `gpus[].recommended_working_set_bytes`, `gpus[].memory_heaps[]`, `gpus[].links[]`,
  `gpus[].driver.{vulkan_api,kernel_module,raw_version}`, `gpus[].processes[]`,
  `gpus[].{compute_mode,mig_enabled,mig_pending,luid,vulkan_uuid,uuid,power_limit_watts,partitioned}`,
  `measurements.entries[].kind` closed with `gpu_allocation` among its six values;
- every name is the probe's: `memory.kind` (not `memory.type`), `memory.swap_total_bytes`,
  `pci.address` (not `pci.bus_id`), `pcie` `gen_current`/`gen_max`/`width_current`/`width_max`,
  `os.distro` and `os.distro_version`, `os.container.runtime`, `storage[].filesystem`; and the
  enumerations of `cpu.vendor`, `power.form_factor`, `power.plan`, `power.thermal_state`,
  `gpus[].driver.model`, `storage[].bus` and `storage[].holds` are Fire's;
- a name with no counterpart in the probe is not in the table: no `os.wsl.version`, and the node
  count is `cpu.numa_nodes`, not `memory.numa_nodes`. No rule, recipe or article names a fact the
  probe does not write.

`$defs/memory_type` and `$defs/storage_bus` are not facts: they are a result row's vocabulary,
Fire's contract points `RowMemoryType` and `RowStorageBus`.

`memory.available_bytes` is filled on macOS too (Fire's F02 D-F02-49); `cpu.isa` `i8mm` on Windows on
ARM is listed only on a yes (Fire's F02 D-F02-47), which is exactly how a `has` reads it.

**D-K02-2 — `eval/profiles/` is a copy of Fire's fixtures.** Every profile, derivation and note is
kept the same file as under Fire's `crates/fire-eval/fixtures/eval/profiles/`, byte for byte; a
derived profile and its note are written by Fire's harness from the derivation, never by hand.
`eval/README.md` is the knowledge base's own, and Fire copies it (R-K02-8).

## 3. Classes and priors on the real facts

**D-K02-3 — The Apple chip is the graphics generation token and the core count.** The probe reads
the accelerator's registry class (`AGXAcceleratorG14X` → `g14x`) and its `gpu-core-count`. The token's
number is the graphics generation and its letter the die: the Linux kernel's device trees for Apple
silicon name the M1 family's GPUs `agx-g13g/s/c/d` and the M2 family's `agx-g14g/s/c/d`
(`arch/arm64/boot/dts/apple/t8103.dtsi`, `t600x`, `t8112.dtsi`, `t602x`). The registry class the
probe reads collapses the larger dies into `x` (one recorded M1 Max reads `AGXAcceleratorG13X`), so
Pro, Max and Ultra are told apart by core count: Apple publishes up to 16, 32 and 64 cores for the M1
Pro, Max and Ultra and up to 19, 38 and 76 for the M2's; the smaller configurations in the prior
rows' own source are 14, 24, 48 and 16, 30, 60. Boundaries: M1 under 20, 20 to under 40, 40 and up;
M2 under 25, 25 to under 50, 50 and up.

No source maps the M3 to M6 tokens to chips. Their rows keep the GPU's name, which is the name Metal
gives the device and a fact the probe reads; the M1 and M2 rows take the token **or** the name, so a
Mac whose registry reading failed still gets its row. R-K02-2 asks for a recording on each generation.

**D-K02-4 — An Apple GPU's budget is Metal's recommended working set, where the probe has it.** Rule
order in `usable_model_memory`: the user's wired limit (`apple-wired`), then `apple-working-set`:
`gpus[best].recommended_working_set_bytes` less 1 GiB, the same 1 GiB the wired rule keeps for what
the display holds; then `apple-unified` (shared memory less 4 GiB) where neither is reported.
Proposal. Metal documents the figure as the working set the device can use without hurting
performance, which is the budget `apple-unified` alone overstates (K-21; Fire's Q-F02-12).

**D-K02-5 — AMD's target on Windows comes from the PCI device id.** On Linux the family rule reads
`compute.amd_gfx` (the kernel's topology). On Windows the probe leaves it `null` and says the
knowledge base maps the PCI id (F02 D-F02-40). The `amd-rocm` family takes either: the target, or the
device id in a table of the consumer targets of its list (gfx1030, gfx1100 to gfx1103, gfx1150 to
gfx1153, gfx1200, gfx1201), from AMD's own device table (GPUOpen `device_info`), cross-checked with the
kernel's `amdgpu` id list and the PCI id repository. Ids two sources disagree on are left out
(`73a8`, `73c4`) and so are a chip's USB functions. Datacentre targets keep the `amd_gfx` path only.
What is installed does not change: every Windows card gets the Vulkan build (D-K01-3); the family
decides which class article and tier name apply.

**D-K02-6 — Two tags for what the probe says about Vulkan and memory.** `vulkan-missing`: the best
device is a card and its Vulkan loader is `missing` (installing the loader is an elevated step on
Linux, R-K01-6). `memory-pressed`: macOS reports `warning` or `critical` pressure. A tag routes
articles and changes no plan.

**D-K02-7 — `cpu-total` stays, as a fallback.** macOS reports available memory (Fire's D-F02-49),
so the processor path reads it like every other system; the total-memory rule is reached only where
the reading is missing.

**Where the archives' minimums are stated.** The glibc and macOS minimums of the archives (K01 §2:
glibc 2.34 on x64 and 2.38 on arm64, macOS 13.3) are conditions of the install variants (K01 §9);
R-K02-W1 names the facts they key on.

## 4. How llama.cpp numbers and selects devices

**D-K02-8 — The device order is a guide, and a field where Fire reads one.** Fire's F02 D-F02-53
says Fire never assumes an engine's device number: it maps the plan's stable id to the engine's
selector, from knowledge-base data, and refuses when nothing matches. The engine article's
frontmatter is a closed object Fire compares field for field, so the knowledge is in
`guide.llama-cpp-devices`, and R-K02-3 asks for the field: it is the service definition's `devices`
(spec K03, D-K03-1). At `b12287`:

| Backend | Order the engine numbers devices in | Name | Stable identifier the engine exposes | How one device is selected |
|---|---|---|---|---|
| Vulkan | the Vulkan loader's order, after dropping devices without 16-bit storage and duplicates of one GPU seen by two drivers (`ggml/src/ggml-vulkan/ggml-vulkan.cpp:5365-5499`) | `Vulkan<n>`, n in that filtered list (`:16469`) | the bus address, from `VK_EXT_pci_bus_info`, else none (`:15555-15591`, `:15630`) | `--device Vulkan<n>`; or `GGML_VK_VISIBLE_DEVICES=<i>`, an index into the loader's raw list that skips the filter (`:5368-5383`) |
| CUDA | the CUDA runtime's own order (`ggml-cuda.cu:256`, `:6792-6797`); `CUDA_DEVICE_ORDER` is not set by the engine, so it is fastest first (NVIDIA) | `CUDA<n>` | the bus address (`cudaDeviceGetPCIBusId`, `:6800-6809`) | `CUDA_VISIBLE_DEVICES=GPU-<uuid>` (NVIDIA: a UUID in place of an index), then `CUDA0` |
| ROCm (HIP) | the HIP runtime's order, same code (`ggml/include/ggml-cuda.h:10-11`) | `ROCm<n>` | the bus address (`hipDeviceGetPCIBusId`, `vendors/hip.h:56`) | `ROCR_VISIBLE_DEVICES=<uuid>` on Linux, `HIP_VISIBLE_DEVICES=<index>` on Windows (AMD) |
| SYCL | the default device first, then the preferred platform's GPUs, Level Zero first, by compute units, largest first (`ggml/src/ggml-sycl/dpct/helper.hpp:1007-1089`) | `SYCL<n>` (`ggml-sycl.cpp:8275`) | none (`ggml-sycl.cpp:7291-7310`) | `--device SYCL<n>`; `ONEAPI_DEVICE_SELECTOR` picks the platform (`helper.hpp:911-982`) |
| Metal | one device, the system default (`ggml-metal-device.m:1118-1133`) | `MTL0` | none (`ggml-metal.cpp:758-778`) | nothing to select |

Common to all: without `--device` the engine uses every card and drops processor graphics when a card
with memory of its own exists (`src/llama.cpp:235-285`); `--device` takes names, comma-separated
(`common/arg.cpp:1127-1146`), and `--main-gpu` and `--tensor-split` count in the list it leaves
(`src/llama.cpp:289-300`). `--list-devices` prints name, description and memory, **not** the bus
address (`common/arg.cpp:1149-1171`), so Fire cannot read the mapping from the listing; on a machine
with one card of the backend there is nothing to map. R-K02-3 says what Fire needs for more than one.

## 5. Quality scores

**D-K02-9 — One published benchmark per task, the same for every model, in percent.** Fire's ranker
compares quality only when every candidate has a score for the task on one metric
(`fire-estimate` `quality_terms`). Of the benchmarks the publishers report, only one is reported for
all ten entries:

- `chat`: **GPQA Diamond**, accuracy in percent, as each publisher's own card states it with
  reasoning on and no tools (gpt-oss at high reasoning effort).
- `coding`: **LiveCodeBench v6**, pass@1 in percent: nine of ten. Qwen3.5 2B has none, so the term is
  left out whenever it is a candidate; the gpt-oss figures are the ones Qwen's cards report.
- `agent`: none. No tool-use benchmark is reported for eight or more entries in comparable settings.

The scale is the benchmark's own, 0 to 100, and needs no conversion: the score is a factor of a
weighted geometric mean, so a common scale factor does not change the order. A score is the model's,
as published (its publisher's precision). Builds of one model differ by quantisation, which is the
fidelity term's; a build row (`quant`, `metric`, `value`) is written only where a primary source
states the build's figure: gpt-oss's MXFP4 is the build the publisher evaluated (retention 1.0), and
Google says its four-bit QAT builds keep quality close to the unquantised model without a number
(value `null`). Evidence level: **proposal**, every row cited to the card at the pinned revision.

The two `aa_intelligence_index` rows in two entries come second for `chat`: the ranker reads the
first row per task, so the published benchmark leads and those rows are kept, unread; their figures
are not checked against a primary source.

A quality term is compared only where the rank request names a task (R-K02-4; spec K05).

## 6. llama.cpp facts, checked at the tag

**D-K02-10 — Only what the source confirms is recorded, and the refuted ones are recorded as refuted.**

| Claim | At `b12287` | Where it is recorded |
|---|---|---|
| CUDA graphs are off on compute capability 12.0 under Linux | **refuted**: the only rule is below Volta (`ggml-cuda.cu:5290-5303`); `GGML_CUDA_DISABLE_GRAPHS` turns them off by hand (`ggml-cuda/graph.cuh:35-37`) | engine article, Notes |
| Mixed K and V cache types are slow on Metal | **confirmed, and why**: Metal's flash attention takes only matching types (`ggml-metal-device.m:1805-1806`); a quantised V forces flash attention on (`src/llama-context.cpp:4573-4577`), so the operation runs on the processor | `fix.metal-mixed-kv-types`; class `apple` |
| A mixed quantised cache needs a CUDA build with every pair | **partly**: the default build compiles q4_0/q4_0, q8_0/q8_0, f16, bf16, f8 pairs (`ggml/CMakeLists.txt:208`); another pair is converted to f16 on the card with a warning, not run on the processor (`ggml-cuda/fattn.cu:546-556`); the release builds set no other pairs (`.github/workflows/release.yml:413-421`, `:1248-1253`) | engine article, Limits; class `nvidia` |
| The context is padded to a multiple of 256 | **confirmed**: `GGML_PAD(n_ctx, 256)` always, and per sequence when the cache is not unified (`src/llama-context.cpp:426-441`); `/props` reports the per-slot figure | engine article, Notes |
| Fewer context checkpoints on Macs | **refuted** as an engine fact: 32 per slot on every system (`common/common.h:654`), nothing Apple-specific | engine article, Notes (K-20 keeps one) |

## 7. The post-install check, the workload floor, the margin rule

**D-K02-11 — The served context is checked; the rest needs Fire.** The verify recipe compares
`/props` `default_generation_settings.n_ctx` with the plan's context (`gte`), which is the per-slot
figure after padding. A matcher that compares one member with a literal or a parameter cannot judge
an answer's content across `content` and `reasoning_content`, case-insensitively: R-K02-5 asks for
one that can, and spec K03 (D-K03-3) writes the check with it. The health wait does not count
restarts: R-K02-6.

**D-K02-12 — The workload floor and the margin rule need a shape in the policy.**
`policy/intents.yaml` is a closed object on both sides, so neither fits without one. What R-K02-7
asks for: workload `agent` and `coding`: `min_context` 65,536, two sequences sharing one cache, the
model's `capabilities.tools: true`; workload `chat`: the intent's floor. The ranker applies the
larger of the intent's and the workload's floor. An engine that keeps expert weights in system
memory or on disk wins over the best candidate that runs entirely on the device only when its quality
score is higher by a set margin, and never under `fastest`. The shape is the intents policy's
`workloads` and `offload_margin` (spec K05).

## 8. Requests

| Id | To | What |
|---|---|---|
| R-K02-1 | Fire (F03, drift test) | Contract points for the machine profile in `kb_schema_drift`: `BackendStatus` at `machine-profile.schema.json` `/$defs/backend_state/enum`, and the closed enumerations of §2 at their paths, so the fact table cannot drift. A test that checks only `RowMemoryType` and `RowStorageBus` there passes whatever the table says. |
| R-K02-2 | Fire (the probe, F02) | One recorded probe on an M3, M4, M5 and M6 Mac: the registry token and core count, to complete the chip table. Each waits for a test machine of that generation. |
| R-K02-3 | Fire (F10, F02), schema | A `devices` field on the engine article, per backend: `order` (`loader`, `runtime`, `platform`, `single`), `name` (`Vulkan{n}`), `identifier` (`pci_address`, `uuid`, `none`) and `select` (an option or an environment variable, with which identifier it takes). And, for Vulkan with more than one card, the loader's enumeration index per device from the probe (or the engine's load log, which prints the bus address, `src/llama.cpp:306-309`), since `--list-devices` does not print it. |
| R-K02-4 | Fire (F06, F09) | Name a task in the rank request (`chat` for the text slot where no workload names one), so quality is compared at all. Read build rows (`quant`, `metric`, `value`) for the fidelity term. A `basis` field on a quality row. |
| R-K02-5 | Fire (F04 matcher); the verify recipe here | `contains_any` over several members, case-insensitive (`choices[0].message.content`, `choices[0].message.reasoning_content`), with a stated token budget in the proof body. |
| R-K02-6 | Fire (F10, F04) | The readiness wait reads the crash-loop count and fails at a set number of restarts. |
| R-K02-7 | Fire (F06), schema | A `workloads` block in the intents policy (§7) and the margin rule for engines that keep experts off the device. |
| R-K02-8 | Fire | Re-copy `eval/README.md` from the knowledge base. |
| R-K02-W1 | the install recipes here (K01 §9) | Linux install variants: `{ fact: os.libc, eq: glibc }` and `{ fact: os.libc_version, ver_gte: "2.34" }` (x64) or `"2.38"` (arm64); macOS: `{ fact: os.version, ver_gte: "13.3" }`. |
| R-K02-W2 | the serve and verify recipes here (K03) | Serve variants for a card: never mix K and V cache types on Metal; on CUDA only the compiled pairs. Verify: with R-K02-5, a proof body with a token budget of a few hundred and a known one-word answer. |

## 9. Tests that prove it

1. `kb validate . --base origin/develop --denylist <list>`: no error, no class rise; tools tests.
2. `kb compile`, `kb sign` with a throw-away key, `kb verify`.
3. Fire's drift test, `FIRE_KB_SCHEMA_DIR` at this checkout: every contract point agrees.
4. Fire's planner, `fire plan --intent fastest|balanced --brain none` on every profile of
   `eval/profiles/`, each plan compared with the plan of a release without these rules.

## 10. Not proved on hardware

The chip table, the PCI table, the working-set rule and every device-order fact are read, not run:
each waits for a test machine (a Mac, an AMD or Intel card, a machine with two cards). The quality scores
are the publishers' own and were measured in settings that differ between publishers.
