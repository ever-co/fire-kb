---
id: guide.gb10-heat-and-drivers
type: guide
title: Heat, clocks, cores and drivers on a GB10 machine
brief: >-
  What keeps a GB10 (DGX Spark and the partner boxes) up and at speed during long runs: a cap on the GPU
  clock, with what it costs in speed and saves in power, which processor cores are fast and which are
  efficient, pausing prompts by temperature, and the driver and kernel versions known to work or to misbehave.
aliases: ["DGX Spark shuts down", "GB10 clock cap", "nvidia-smi -lgc", "DGX Spark driver 590", "GB10 efficiency cores", "Cortex-X925", "Cortex-A725", "heat bands", "kho=off", "DGX OS 7.6"]
applies_to:
  all:
    - { fact: "gpus[any].vendor", eq: nvidia }
    - any:
        - { fact: "gpus[any].pci.device_id", eq: "2e12" }
        - { fact: "gpus[any].name", matches: "^NVIDIA GB10" }
status: active
sources:
  - { url: "https://docs.nvidia.com/dgx/dgx-spark/hardware.html", read: 2026-12-13 }
  - { url: "https://docs.nvidia.com/dgx/dgx-spark/known-issues.html", read: 2026-12-13 }
  - { url: "https://docs.nvidia.com/dgx/dgx-spark/release-notes.html", read: 2026-12-13 }
  # The power-off, and the maker's moderator naming the clock cap as the workaround.
  - { url: "https://forums.developer.nvidia.com/t/hard-power-off-under-sustained-gpu-load-at-90w-persists-after-full-platform-firmware-update/378315", read: 2026-12-13 }
  # The cap, the cores and the heat bands, measured by contributors on linked machines.
  - { url: "https://github.com/ashhart/TensorFold/blob/548819cc81b3e4e21036cfe4a079ff9ac4510efd/RUNBOOK.md", read: 2026-12-13 }
  # The cap and the fast cores on one machine.
  - { url: "https://github.com/MiaAI-Lab/GLM-5.3-Flash-1210-DGX-Spark/blob/ccfc2be6681f76d3dcd9bc1e83865cccc8ec5a00/README.md", read: 2026-12-13 }
  - { url: "https://github.com/MiaAI-Lab/Qwen3.8-27B-SGLang-DGX-Spark/blob/9fb18edf8cfb3364e8aa89258e6d5ab1fe1fd11a/README.md", read: 2026-12-13 }
  # Drivers and the kernel.
  - { url: "https://forums.developer.nvidia.com/t/driver-590-48-01-regression-uma-memory-not-released-after-cuda-process-exit-works-on-580-126-09/359969", read: 2026-12-13 }
  - { url: "https://github.com/eugr/spark-vllm-docker/blob/cac2c3a92d1f2077976f5f7dfe9b4d97becb9337/README.md", read: 2026-12-13 }
  - { url: "https://github.com/vllm-project/vllm/issues/56824", read: 2026-12-13 }
  - { url: "https://github.com/hiceron/spark-nvfp4-lab/blob/dbb2aafd4683db6d65194e4ba1448410246a865f/README.md", read: 2026-12-13 }
  - { url: "https://github.com/christopherowen/spark-ds41f/blob/84f5a6092ffbad80125a11b8dd3639eaa3de914f/experiments/2026-09-25-kernel-7.0/README.md", read: 2026-12-13 }
reviewed: 2026-12-13
---

## Summary

A GB10 is a small box: a chip rated at 140 W on a 240 W adapter, and no supported way to set its
fans. Some machines switch off under long GPU load and leave nothing in a log. The maker calls that a known
issue and names a lower maximum GPU clock as the workaround.

Generation is bound by memory speed, so that cap costs little. Besides it, three things matter: which
processor cores the engine's threads run on, pausing long prompts by temperature, and staying on
the driver branch the maker ships.

## When it applies

To a GB10 that serves for hours or reads long prompts, to one that has switched itself off, and
before its driver or kernel is changed.

A machine that is slow with a cool GPU at 500 to 850 MHz has another fault:
`fix.gb10-gpu-clock-stuck-low`. Figures marked "linked" come from two or more GB10s serving one
model.

## How it works

**Cores.** Twenty, in two groups of ten. Numbers 5-9 and 15-19 are the fast ones (Cortex-X925), 0-4
and 10-14 the efficient ones (Cortex-A725). Each block of five has a temperature sensor of its
own, next to one for the GPU and one for the whole chip.

**Heat.** Too hot, the system lowers the clocks by itself, and at its limit it switches off. Under
load the hottest sensor was 8 to 11 °C above the GPU's own peak (linked), so the GPU's temperature
understates the chip's.

**The cap.** The driver's tool sets a range for the GPU clock, 300 to 2,200 MHz in the published
cases. It is an administrator's setting and is gone after a restart.

## Rules

1. Offer the cap at 2,200 MHz for long runs, and first of all on a machine that has switched off.
   It needs the person's consent, like any system setting.
2. The cap does not replace pausing. With a cap and no pauses, a prompt of a million tokens still
   took a machine to 97.7 °C (linked). TensorFold can hold each piece of a prompt while the hottest
   sensor is above 92 °C, until it is at 88: at most 93.0 °C, and the first token 10 per cent later.
3. Threads go to the fast cores for speed and to the efficient ones for heat. Not both: see the
   examples.
4. Stay on the 580 driver branch the maker ships. Not 590.
5. Use the adapter that came with the machine: another one can slow it, or switch it off.
6. On kernel 7.0.0-1019, look for `kho=off` in the kernel's command line before linking machines.

## Examples

Two linked GB10s, efficient cores, TensorFold:

| | No cap | 2,200 MHz |
|---|---|---|
| GPU peak | 89 to 92 W | about 60 W |
| Hottest sensor | 96.8 to 98.1 °C | 88.6 to 90.7 °C |
| Generation, drafted | | about 1% slower |
| Generation, not drafted | | about 1.5% slower |
| Cold prompts, 9,600 to 38,400 tokens | | 2 to 5% slower |

A recipe for one machine states 29 to 45 per cent less peak power on prompts, 9 to 18 °C less, cold
prompts 5 to 12 per cent slower, and next to nothing on generation.

Cores: on one machine the fast ones gave SGLang 2 to 7 per cent more generation speed. On two linked
ones the efficient cores cost 1.1 per cent of generation and 2.7 of prompt speed, and a run that
had stopped at 94.7 °C finished at a peak of 85.1.

## Limits

These are contributors' measurements on their own machines, each with one model. Nothing here was run
by this project. Nobody says which machines switch off and which do not.

The maker's version list is for its own box. Partner boxes get the same updates later, or with other
numbers.

The GPU's clock below its maximum is no proof of heat. The driver's tool lists the reasons it lowered
a clock, and only a thermal reason that is active while the machine is slow says so.

## Notes

Versions, as read on 2026-12-13:

- **580.178.04**, with DGX OS 7.6.0: what the maker ships. By its notes, the driver since July 2026
  handles running out of unified memory better.
- **590.48.01**: kept about 80 GB after a program ended, where 580.126.09 gave it back. A project that
  builds vLLM for these machines also reports a deadlock on 590 while CUDA graphs are captured.
- **595.71.05**: serves, and also kept memory after an engine ended.
- **Kernel 7.0.0-1019**: linked machines could not register memory for their link. The maker's fix is
  a package that adds `kho=off`.
