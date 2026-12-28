---
id: class.cpu
type: class
title: CPU only
brief: >-
  Machines with no GPU worth using, or where the GPU is so small that the CPU path runs a better
  model. The tier follows available system memory, speed follows memory bandwidth, and the install is
  the simplest of all: a CPU engine archive is tens of megabytes and needs no driver or runtime.
aliases: ["CPU", "no GPU", "CPU-only", "server", "headless"]
applies_to: { fact: summary.family, eq: cpu }
status: active
family: cpu
slot_defaults: { text: on, embeddings: on, stt: "tier>=s", tts: "tier>=s", image: off, video: off }
sources:
  - { url: "https://github.com/ggml-org/llama.cpp/blob/master/.github/workflows/release.yml", read: 2026-11-11 }
  - { url: "https://www.liquid.ai/blog/introducing-lfm2-5-the-next-generation-of-on-device-ai", read: 2026-11-11 }
  - { url: "https://www.cs.virginia.edu/stream/ref.html", read: 2026-11-11 }
reviewed: 2026-11-15
---

## What defines it

The machine has no graphics card, or none that the `best_device` rules claimed: a card whose
dedicated memory is too small to hold a model, or processor graphics whose share of system RAM is
smaller than the share the processor path keeps back anyway, is not worth the split, and the
fallback device is the processor. Usable model memory is available system memory minus the larger of
4 GiB and 15 per cent, measured at probe time, so a machine with a browser open is tiered lower than
the same machine after the user closes it. Where the system reports no available memory (macOS,
today), it is total memory less the larger of 8 GiB and half.

Two further facts decide what happens: the measured memory bandwidth, because each generated token
reads every active weight once, and the instruction sets the CPU reports, because the prebuilt
engine archives are built per instruction-set level.

## What runs well

Small dense models, and mixture-of-experts models far above their file size, because only a fraction
of the weights is read per token. Published measurements on a 2024-class laptop CPU show a 1.2B
model at four bits generating 116 tokens per second and a 1.7B model at 62, with prompt processing
in the thousands of tokens per second, which is why this family is where the local setup brain runs.

Large-memory servers belong here too: a machine with 256 GiB of system memory reaches tier `xxl`
without a GPU, and runs a very large mixture-of-experts model slowly but usefully.

## Limits

Bandwidth, not size, is the ceiling, and it varies by more than a factor of five across machines in
one tier: single-channel memory, a power-saving profile or a virtual machine can halve the measured
value against the theoretical one. A tier derived from memory alone therefore says little about
speed here, which is what the bandwidth tags are for.

Models that only fit by swapping do not count as fitting. The image and video slots are off by
default in this family because time per image, not memory, is the obstacle.

## Notes

Memory bandwidth is measured rather than assumed, with repeated read-heavy passes over arrays larger
than the last-level cache, as the standard benchmark's own rules require. Whether the prebuilt CPU
archives still run on a CPU without the second generation of vector extensions is unverified.
