---
id: guide.usable-model-memory
type: guide
title: Usable model memory
brief: >-
  The one number that decides which models are candidates: how much memory a model may occupy on the
  machine's best device. It is computed per hardware family from free memory rather than installed
  memory, with a margin per family, and it is the input to the tier.
aliases: ["usable memory", "model memory", "VRAM budget", "memory budget", "fits", "DGX Spark memory budget"]
status: active
sources:
  - { url: "https://manpages.debian.org/unstable/llama.cpp-tools/llama-server.1.en.html", read: 2026-11-11 }
  - { url: "https://developer.apple.com/tutorials/data/documentation/metal/mtldevice/recommendedmaxworkingsetsize.md", read: 2026-11-11 }
  - { url: "https://llmconfigurator.com/en/guides/troubleshooting/increase-metal-vram-limit-apple-silicon", read: 2026-11-11 }
  - { url: "https://docs.kernel.org/gpu/amdgpu/driver-misc.html", read: 2026-11-11 }
  - { url: "https://learn.microsoft.com/en-us/windows/wsl/wsl-config", read: 2026-11-11 }
  - { url: "https://docs.rs/sysinfo/latest/sysinfo/", read: 2026-11-11 }
  # Which figure to read on a GB10. The evidence for its margin is in `guide.gb10-memory`.
  - { url: "https://docs.nvidia.com/dgx/dgx-spark/known-issues.html", read: 2026-12-13 }
reviewed: 2026-11-13
---

## Summary

Usable model memory is the amount of memory, in GiB, that a model's weights, its key-value cache and
the engine's compute buffers may occupy together on the best device. It is derived by
`classes/rules.yaml` from the probed facts, it sets the tier, and it is the first filter applied to
every model candidate.

It is deliberately smaller than the memory the machine has. It starts from free memory, not installed
memory, and each family subtracts a margin for what the operating system and the display already
hold.

## When it applies

Before any candidate is ranked, and again at the re-estimate checkpoint after the engine is installed
but before a model is downloaded. A model whose planned total exceeds this number is not offered,
except where an engine can place part of it in system memory, which the memory planner accounts for
separately.

## How it works

The first matching rule wins:

| Family | Starts from | Subtracts |
|---|---|---|
| no usable GPU | available system memory | the larger of 4 GiB and 15 per cent |
| unified memory, Mac | the GPU's recommended maximum working set | 1 GiB |
| unified memory, GB10 | available system memory | the larger of 8 GiB and 15 per cent |
| discrete GPU | free VRAM on the best device | 0.5 GiB |
| integrated GPU or APU | the GPU-addressable share of system memory | the larger of 4 GiB and 15 per cent |

The facts are read in bytes and the result is reported in GiB. On a machine with several GPUs, the
number describes the best device alone: summing across cards is a property of the engine that splits
layers, not of the machine.

## Rules

1. Free, never installed. A GPU that drives a display already holds roughly a gigabyte at idle, and a
   desktop session holds several.
2. On a card the engine's own margin is added on top by the planner, not inside this number: one
   mainstream engine keeps 1024 MiB per device, and a plan tighter than that fails to load. On shared
   memory and with no usable GPU nothing more is taken: the planner may fill this number.
3. On a Mac the GPU's share is a soft estimate. Raising it is a system setting that resets at reboot
   and needs consent; a community guide recommends leaving 8 to 16 GB to the system then.
4. On a GB10 (DGX Spark and partner boxes) a start that takes too much often stops the whole
   machine: see `guide.gb10-memory`.
5. Swap and page files never count. A model that only fits by swapping does not fit.
6. A model larger than memory, streamed from disk, is a separate case: only where the disk is fast
   and the user has accepted the speed.

## Examples

A 16 GiB laptop with no usable GPU reports 11 GiB available. The margin is the larger of 4 GiB and
15 per cent of 11, so 7 GiB are usable and the machine is tier `s`.

A Mac with 64 GiB reports a recommended working set near 48 GiB, which is about three quarters of
installed memory on large machines. Less 1 GiB for what the display holds, 47 GiB are usable and the
machine is tier `l`.

A desktop with an 8 GiB card that drives the display reports 6.9 GiB free. Less 0.5 GiB, 6.4 GiB are
usable, so the machine is tier `s` and a 4-bit 8B model fits only with a short context.

## Limits

Every margin above is a first proposal. None has been measured by this project, and those that
protect the operating system are the most likely to move once results arrive. The GB10's waits for a
probe that reports its GPU as sharing memory.

The addressable share an integrated GPU reports can be lower than what the machine would grant on
demand, because firmware and driver divide that pool, so some APU machines are tiered lower than they
deserve. The value is also a measurement of this moment: it changes with what the user has open, and
the profile field carries only the current value rather than a nominal one.

Inside a virtual machine or a container the guest's limit is the truth, including the memory limit of
a control group, and a Linux environment on Windows receives half of the host's memory by default.

## Notes

Asking the user to close applications is worth it only when it changes the outcome: when the gap
between the current value and the nominal one crosses a tier boundary, or when the chosen model would
fit with a little more memory. Otherwise the question is noise, and the better answer is a smaller
model or a shorter context.
