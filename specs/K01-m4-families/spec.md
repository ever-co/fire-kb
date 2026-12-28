# K01 — Every hardware family, for text (M4)

Milestone M4 of Ever Fire is "every platform, for text": the path M3 proved on 64-bit Windows with the
processor alone must choose and install the right engine build on every hardware family. Fire's code
holds none of that choice. This spec says what the knowledge base states for it, what it cannot state
and why, and how the result is checked without the hardware.

Status: built, §9 included; what has not run on hardware is in §8. Decisions are numbered `D-K01-n`;
requests to Fire are `R-K01-n`. The facts about the archives are from the pinned build's release and
sources (read 2026-11-15).

## 1. Scope

In: llama.cpp at the pinned build, for Windows x64, Linux x64 and arm64, macOS arm64 and x64; the
hardware classes, the usable-memory rules and the prior figures each family needs to be planned; a
check of the result with Fire's planner on written and recorded machine profiles.

Out: Fire's code (the probe and the elevated steps are Fire's F02 and F04); the second engine; image,
audio and embedding slots; Windows on ARM beyond its processor build, and every platform the engine
article does not list.

## 2. The builds

**D-K01-1 — The pinned build stays `b12287`.** Its release ships an archive for every family below.
The release API marks it `prerelease`, as it marks every numbered build; the pin is a choice and
moving it is reviewed (K-17, K-19).

Every archive of the table is read as data from one download, hashed (its listing, and what each
program and library asks the system's loader for); nothing in it is run for the reading. All digests
and sizes equal the release API's.

| Family | Asset | Self-contained under Fire | Installed |
|---|---|---|---|
| Windows x64, processor | `win-cpu-x64.zip` | yes | yes (M3) |
| Windows x64, any card with Vulkan | `win-vulkan-x64.zip` | yes: imports `vulkan-1.dll`, which the GPU driver installs in the system folder | **yes** |
| Windows x64, NVIDIA CUDA 13 / 12 | `win-cuda-13.5-x64.zip` / `win-cuda-12.4-x64.zip` | **no**: `ggml-cuda.dll` imports `cublas64_13.dll` and `cublasLt64_13.dll`, which are in a second archive meant to be unpacked beside it | **yes, with the second archive** (§9, D-K01-11) |
| Windows x64, AMD HIP | `win-rocm-10.0-x64.zip` | **no**: `ggml-hip.dll` imports `hipblas.dll`, which the archive does not hold and the release notes expect on the search path | no |
| Windows x64, Intel SYCL | `win-sycl-x64.zip` | **no**: `ggml-sycl.dll` imports `libimalloc.dll` and `mkl_intel_thread.3.dll`, which the archive does not hold | no |
| Windows arm64, processor | `win-cpu-arm64.zip` | yes; one processor library for ARMv8.7-A, so only a processor with `i8mm` | **yes** |
| Linux x64 / arm64, processor | `ubuntu-x64.tar.gz` / `ubuntu-arm64.tar.gz` | yes (`$ORIGIN` run path); holds 10 links | **yes** (§9) |
| Linux x64 / arm64, any card with Vulkan | `ubuntu-vulkan-x64.tar.gz` / `ubuntu-vulkan-arm64.tar.gz` | yes, beside the system's `libvulkan.so.1`; holds 10 links | **yes** (§9) |
| macOS arm64, Metal | `macos-arm64.tar.gz` | yes (`@loader_path`); holds 18 links | **yes** (§9) |
| macOS x64, processor | `macos-x64.tar.gz` (Metal off) | yes; holds 16 links | **yes** (§9) |

**D-K01-2 — Only a self-contained archive is installed.** Fire starts a program with an environment
built from nothing: no search path on Windows, `/usr/bin:/bin` on Linux and macOS, and no loader
variable anywhere. A backend library that imports a library which is neither in its own folder nor in
the system's folder cannot load; the engine then runs on the processor and says nothing. So an
archive is installed only when every library its backend imports is in the archive or is put in the
system folder by the GPU driver. That leaves, on Windows, the processor and Vulkan builds, and the
CUDA build once its second archive is unpacked beside it (§9, D-K01-11).

**D-K01-3 — Every Windows card gets the Vulkan build.** NVIDIA, AMD and Intel drivers all ship a Vulkan
driver and the loader. An NVIDIA card a CUDA variant accepts gets the CUDA build instead, its
libraries placed beside it (R-K01-2; §9, D-K01-11). The HIP and SYCL builds are not installed: no
archive holds the libraries they import. The class articles say so.

**Requirements every build has.** Windows: the Visual C++ 2015-2022 runtime in the system folder
(every program and library of every Windows archive imports `MSVCP140.dll` and `VCRUNTIME140.dll`).
Linux: the C library at 2.34 or newer on x64 and 2.38 on arm64 (the highest symbol version the
archives' libraries ask for), and for Vulkan the system's `libvulkan.so.1` with the GPU vendor's
Vulkan driver. macOS: 13.3 or newer (the minimum the binaries state). A machine without one would
fail the install's first verification step, before any model is fetched. R-K01-5 asks for the facts,
which the variants then ask (§9); R-K01-6 for the elevated step that installs the Windows runtime.

## 3. Recipe variants

One variant per family and verb, keyed on facts the probe states (D-K01-4); the CUDA variants are
§9's, and the twins that install a missing runtime or loader are spec K06's:

| Variant | `when` (all) | Priority |
|---|---|---|
| `windows-x64-cpu`, `windows-arm64-cpu` | `os.family` windows, `os.arch`, `summary.best_device_id` cpu; on arm64 also `cpu.isa` has `i8mm` | 50 |
| `windows-x64-vulkan` | `os.family` windows, `os.arch` x86_64, `summary.best_device_id` ne cpu, `gpus[best].vendor` in nvidia/amd/intel, `gpus[best].backends.vulkan` ok | 60 |
| `linux-x64-cpu`, `linux-arm64-cpu` | `os.family` linux, `os.arch`, best device cpu | 50 |
| `linux-x64-vulkan`, `linux-arm64-vulkan` | as the Windows Vulkan variant, on Linux | 60 |
| `macos-arm64-metal` | `os.family` macos, `os.arch` arm64, `summary.best_device_rule` unified, `gpus[best].vendor` apple | 60 |
| `macos-x64-cpu` | `os.family` macos, `os.arch` x86_64, best device cpu | 50 |

**D-K01-4 — A Vulkan variant asks for the probe's statement that Vulkan works.** `backends.vulkan: ok`
means the Vulkan loader enumerated the card. `unknown` is not taken for a yes, as Fire's own choice of
a backend does not take it. A machine whose best device is a card and whose profile does not state
the status has no variant and its plan says so; there is no silent fallback to the processor build,
which would run something other than the plan. Apple silicon needs no such fact: Metal is part of
the system.

**D-K01-5 — The install proves the backend loaded.** Its last verification step lists the engine's
devices and requires one of the build's backend (`Vulkan0:`, `MTL0:`). A build whose backend library
cannot load lists none and stops there, before any model is fetched.

**D-K01-6 — The article's backend list starts with what Fire installs.** Where no install variant is
selected, Fire takes a candidate's backend from the engine article's `platforms` list: the first one
the best device can run (where a variant is selected, the backend is the variant's: R-K01-4, §9
D-K01-13). Vulkan is listed first, so wherever the device can run it the estimate is a Vulkan
estimate. CUDA stays listed after it: where the probe does not report Vulkan no Vulkan variant
applies, and an NVIDIA card keeps a CUDA estimate, so no machine's ranking changes and the
evaluation gate's `decided` machines stay decided. HIP, SYCL and OpenVINO are not in the lists (no
prior and no variant names them); the prose says why. Windows and Linux x64 `[vulkan, cuda13, cuda12,
cpu]`, Linux arm64 `[vulkan, cuda13, cpu]`, Windows arm64 and macOS x64 `[cpu]`, macOS arm64
`[metal, cpu]`.

**D-K01-7 — Serving on a card is the processor's service, unchanged.** On Windows every archive holds
`llama-server.exe` at its root, so the one service definition serves the x64 processor and Vulkan
builds and the arm64 processor build. With `--fit off` and no layer count, the pinned build puts
every layer on the card (`n_gpu_layers` below zero is all layers, `src/llama-model.cpp`); flash
attention stays automatic, which the engine turns on where the backend supports it. That is the plan
exactly when the plan places the whole model on the card. A plan that splits a model between the card
and system memory is passed as the plan's layer count (R-K01-3; §9, D-K01-12): told to put every
layer on the card, the engine would fail to allocate and the start would fail before it serves.

**D-K01-8 — The Linux and macOS variants rest on two shapes of Fire.** The install variants name the
right archive, verified, with the program's path inside it. Fire carries them out because its unpack
accepts the links such an archive holds (R-K01-0) and the service definition names a program per
system (R-K01-1); serve and verify have a variant for each of these systems (§9). Without either
shape a plan there would list the build and stop at `serve: VARIANT_NONE`. The brain sidecar's Linux
and macOS install variants need R-K01-0 as well.

## 4. Classes and usable memory

The families of `classes/rules.yaml` separate every vendor and the unified and integrated kinds.

**D-K01-9 — Three rules for the families' usable memory.**

- **`cpu-total`**, after `cpu`: where available memory is not reported, the processor's share is
  total memory less the larger of 8 GiB and half. Proposal.
- **`apple-wired`**, before the other Apple rules: where the user has set the graphics wired-memory
  limit, the limit less 1 GiB. The probe reports it only when set, so at the default nothing changes;
  the fact is in the provisional fact table. Proposal.
- **No card on macOS but Apple's.** The `discrete`, `integrated` and `virtual` device rules do not
  claim a card on macOS: no build here drives one there (the x64 build has Metal off).

The class articles of the GPU families say what Fire installs and why.

## 5. Priors

**D-K01-10 — Every row says what it rests on.**

- **NVIDIA cards on Vulkan**, `derived`: the Vulkan table's flash-attention rows of NVIDIA cards with
  memory of their own (42 rows), pooled as the AMD and Intel rows are: generation and prompt speed.
- **Apple chips**, `derived`, one row per chip from M1 to M6: the Apple table's rows of that chip, as
  achieved bandwidth. They name no backend: on Apple silicon the GPU is reached through Metal and
  nothing else. They are keyed on the chip (its generation token and core count, or its name: spec
  K02), because no profile carries the rated bandwidth the fraction row needs (the chip table is
  knowledge, Fire's F02).
- **Integrated graphics on Vulkan**, `proposal`: the measured system-memory bandwidth, as is.

## 6. Requests

| Id | To | What |
|---|---|---|
| R-K01-0 | Fire (F04 unpack) | Accept a link entry whose target is a plain name in the same folder, on Linux and macOS. Every Linux and macOS archive of the engine holds 10 to 18 such links (library names), the sidecar's included; an unpack that refuses a link refuses them all. |
| R-K01-1 | Fire (F04/F10), schema | A program path per operating system for one service: `exec.bin` per `os.family`, or one definition per variant. |
| R-K01-2 | Fire (F04 unpack), schema | Several archives into one folder (an engine and its runtime libraries), for CUDA on Windows and Linux. |
| R-K01-3 | Fire (F06), schema | The plan's layer placement as a recipe fact (`plan.layers_on_device`, and the placement), so a serve can pass a split and refuse one it cannot pass. |
| R-K01-4 | Fire (F06/F09) | A candidate's backend taken from the install variant the machine selects, not the article's list. |
| R-K01-5 | Fire (the probe, F02) | `gpus[].backends.vulkan` set to `ok` when the Vulkan loader enumerates the card; the C library version; a comparable macOS version; available memory on macOS; the Apple chip as a fact a prior can key on (without one, the card's `name`). |
| R-K01-6 | Fire (the elevated steps, F04) | An elevated step for the Visual C++ runtime on Windows, and for the Vulkan loader on Linux, with the facts above as their conditions. |

## 7. Tests that prove it

1. `kb validate . --base <develop> --denylist <list>`: no error, no class rise.
2. `kb compile`, `kb sign` with a throw-away key, `kb verify`; the key deleted.
3. Fire's planner (read-only) with `kb sync --kb-source` and
   `plan --intent fastest --brain none --profile <p>` on a throw-away state root, for each family:
   the recorded Windows desktop; the written Windows laptop, Linux server and Apple laptops; and
   profiles derived from them for each family with no written profile (Windows with an NVIDIA, AMD or
   Intel card; Linux x64 and arm64 processor; Linux AMD, Intel and APU; macOS x64), with the Vulkan
   status `ok` and with `unknown`. Each plan is read for its family, variant and archive, model,
   placement and memory, speed and its prior.

## 8. Not proved on hardware

Nothing of this has run on a card or on macOS: each waits for a test machine of that family. On
Linux the processor build's install and serve on x86-64 are `verified` by recorded runs (K-54);
every other variant is `derived`. The first recorded install on each family replaces the reading of
the archives with a run.

## 9. Fire's four shapes, used

Fire carries R-K01-0 (links, its D-F04-98) and the four shapes this spec asks for (its specs F04
§12, F06 §12, F09 §11, F10 §10.1), and the schema holds them. This section is what the knowledge
base does with them. DECISIONS.md K-24 keeps what outlives it.

**D-K01-11 — On Windows an NVIDIA card gets the CUDA build, from two archives.** The release builds only
the CUDA backend library on Windows and merges it into the processor archive, so the server is at the
root as in every Windows archive; the toolkit's runtime libraries are a second archive, packed with no
folder of its own, meant to be unpacked beside the program (`release.yml`, `windows-cuda`). The
install unpacks both into one folder (`unpack.also`, R-K01-2). Two variants, priority 70 over Vulkan's
60: CUDA 13.5 for compute capability 7.5 and up with a driver for CUDA 13.5 or newer; CUDA 12.4 for 5.0
to below 7.5 with a driver for 12.4 or newer. Both builds carry, for the oldest capabilities they
serve, only code the driver compiles when it loads, which needs a driver as new as the toolkit (the
vendor's compatibility guide); the probe's own statement that CUDA enumerated the card is asked as
Vulkan's is. The four archives are pinned by the size and digest the release API publishes; none is
downloaded for it, so what the second holds is read from the release workflow, and `entries` and
`unpacked_bytes` are not stated. The runtime archive is NVIDIA's redistributable runtime under the
CUDA Toolkit's licence, named as a custom licence.

*Linux takes one more shape.* The Linux runtime archive keeps its files in a folder of its own name
(`cudart-llama-…/`), so unpacked into the engine's folder they would not be beside the program
(`llama-<build>/`). Placing an archive's folder inside another's is R-K01-7, and spec K03 writes the
Linux CUDA variants with it.

**D-K01-12 — A split is passed as the plan's layer count.** `serve` reads `plan.layers_on_device` and
`plan.split` (R-K01-3); the definition adds `--n-gpu-layers` and the count only in a split. The
pinned build counts the output layer among them and fills the card from the last layer down, so the
card holds the output layer and one block fewer than the plan's count; the plan sizes all layers
alike. A proposal until the first recorded split.

**D-K01-13 — Every install variant states its backend.** `cpu`, `vulkan`, `metal`, `cuda13`, `cuda12`
(R-K01-4): a candidate is estimated on the build the machine would get. The article's list is the
fallback only, and keeps D-K01-6's order for it.

**The system each build needs is asked**, because the probe states it (spec K02): the Linux variants
ask `os.libc_version` at 2.34 or newer on x86-64 and 2.38 on 64-bit ARM, the macOS variants
`os.version` at 13.3 or newer — the requirements §2 reads in the archives.

**Serve and verify** have a variant for every install variant, with the same conditions; the
definition names the server per system (R-K01-1): `{engine_dir}/llama-server.exe` on Windows, `{engine_dir}/llama-{pin.build}/llama-server`
on Linux and macOS.

| Id | To | What |
|---|---|---|
| R-K01-7 | Fire (F04 unpack), schema | Unpack a further archive's top folder into the first one's folder (or a `strip` of one leading component), for the Linux CUDA build's runtime archive. |

**Tests that prove it**, as §7 plus: `fire plan` on the families' profiles (written from the evaluation
profiles, each change stated): Linux x64 with the processor; Linux x64 with an AMD card whose Vulkan
status is `ok`; an Apple-silicon Mac; Windows x64 with an NVIDIA card whose CUDA and Vulkan status is
`ok` and a driver for CUDA 13.5. Each must list install, the model, serve and verify, with the build,
its backend and its archives.

**Not proved on hardware**: nothing has run on macOS or on a card (§8). Whether the CUDA runtime
archive holds exactly what the workflow packs, whether a split allocates as planned, and every speed,
wait for the first recorded install on each family.
