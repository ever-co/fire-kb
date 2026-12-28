---
id: class.apple
type: class
title: Apple silicon
brief: >-
  Macs with an Apple chip, where the GPU and the CPU share one pool of memory. The tier follows the
  GPU's share of that pool rather than a separate card, nothing has to be installed to use the GPU,
  and memory bandwidth varies by a factor of five between the base and the largest chips.
aliases: ["Mac", "M-series", "Apple GPU", "Metal", "unified memory"]
applies_to: { fact: summary.family, eq: apple }
status: active
family: apple
slot_defaults: { text: on, embeddings: on, stt: on, tts: on, image: "tier>=s", video: "tier>=xl" }
sources:
  - { url: "https://developer.apple.com/tutorials/data/documentation/metal/mtldevice/recommendedmaxworkingsetsize.md", read: 2026-11-11 }
  - { url: "https://ml-explore.github.io/mlx/build/html/install.html", read: 2026-11-11 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/master/.github/workflows/release.yml", read: 2026-11-11 }
  - { url: "https://github.com/ever-co/fire/blob/fd98078b96a428d07c513e6a767848d84b836af6/specs/F02-machine-probe/spec.md", read: 2026-12-27 }
reviewed: 2026-11-15
---

## What defines it

The best device is an Apple GPU and `memory.unified` is true. Usable model memory is, in order: the
wired-memory limit the user set, less 1 GiB; else the GPU's recommended maximum working set as Metal
reports it, less 1 GiB; else the GPU's share of memory less 4 GiB. Apple documents the working set
as an estimate of how much can be allocated without hurting performance, not as a hard limit, and on
large Macs it is near three quarters of installed memory.

The chip is read from the GPU's generation and core count where a source maps them (M1, M2), and
from its name otherwise; the speed prior is that chip's row.

The limit can be raised with a system setting, which is a change outside Fire's own folders: it needs
the user's explicit consent, resets on reboot, and a community guide recommends leaving 8 to 16 GB
to the system when it is raised. Fire plans with the default share unless the user agrees otherwise.

## What runs well

Everything that runs on a GPU of the same memory size, and more than that in tier `xl` and `xxl`,
because unified memory is cheaper to buy in large amounts than VRAM. Prebuilt engine archives for
arm64 macOS exist, nothing is compiled on the machine, and no driver or runtime has to be installed.

The native Apple path and the portable one coexist: both read the same model files for most families,
so Fire can install either without changing the plan's shape.

## Limits

Bandwidth, not size, sets the speed. The base, Pro, Max and Ultra chips of one generation differ by
several times in memory bandwidth, so two machines in tier `l` can generate at very different
speeds; the bandwidth tags carry that and the estimator uses the measured value.

A model that fits the pool can still be refused by the GPU budget, because the budget is a share of
memory and not all of it. Intel Macs are a different family: they have no Apple GPU, and current
engines treat them as CPU-only machines.

## Notes

The minimum macOS version is set by the engine, not by the hardware: the native path needs macOS 14
or newer, while the portable builds target an older release. Both are recorded in the engine
articles. The slot defaults above are proposals, not measured.

A quantised cache on this family keeps K and V at one type: a mixed pair runs attention on the
processor (`fix.metal-mixed-kv-types`).
