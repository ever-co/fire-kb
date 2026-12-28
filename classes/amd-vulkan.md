---
id: class.amd-vulkan
type: class
title: AMD GPU on Vulkan
brief: >-
  Machines whose best device is an AMD GPU that the current compute release does not list, or that
  runs an operating system it does not support. Vulkan is then the whole GPU path: it needs nothing
  but the display driver, works on every recent AMD card, and is slower at reading long prompts.
aliases: ["AMD Vulkan", "Radeon Vulkan", "RDNA2", "unsupported gfx"]
applies_to: { fact: summary.family, eq: amd-vulkan }
status: active
family: amd-vulkan
slot_defaults: { text: on, embeddings: on, stt: on, tts: "tier>=s", image: "tier>=m", video: off }
sources:
  - { url: "https://github.com/ollama/ollama/blob/main/docs/gpu.mdx", read: 2026-11-11 }
  - { url: "https://rocm.docs.amd.com/en/latest/compatibility/compatibility-matrix.html", read: 2026-11-11 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/master/.github/workflows/release.yml", read: 2026-11-11 }
reviewed: 2026-11-13
---

## What defines it

The best device is an AMD GPU that did not match the compute family: its gfx target is not in the
current support list, or the machine runs an operating system that release does not cover. Most
previous-generation desktop cards on Windows land here. Usable model memory is free VRAM minus
0.5 GiB on a discrete card.

The display driver carries the Vulkan driver, so this family needs no separate install to use the
GPU. One mainstream engine enables Vulkan by default on Windows and Linux for exactly that reason,
and reads the GPU's memory budget through the driver.

## What runs well

Dense models at four bits up to the card's memory, and small mixture-of-experts models with their
routed experts in system RAM. Prebuilt Vulkan archives exist for every desktop platform, which makes
this the shortest install path of any GPU family.

For a user whose card is one generation behind the compute support list, this is not a degraded
option but the normal one: it is the configuration the engine tests on these cards.

## Limits

Prompt processing is where Vulkan loses: measured prompt throughput on this backend is a fraction of
the vendor compute path on comparable hardware, so a long document costs noticeably more time than
the generation speed suggests. Reading the GPU memory budget can also need a permission on Linux,
without which an engine estimates the budget instead of reading it, and estimates too low.

Flash attention and other recent kernels arrive later on this backend than on the vendor one.

## Notes

A card can move from this family to the compute family when a new compute release adds its gfx
target, which changes the class of a machine without anything changing on the machine. That is
expected: the family is a statement about the current software, not about the card. The slot defaults
above are proposals, not measured.
