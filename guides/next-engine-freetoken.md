---
id: guide.next-engine-freetoken
type: guide
title: FreeToken, a Linux + NVIDIA MoE server that stays "next"
brief: >-
  FreeToken serves mixture-of-experts models on one NVIDIA card with the experts held in pinned RAM and
  a cache of them on the card, with batching and an operations API. Linux x86-64 and CUDA 13 only, and
  the model must fit RAM plus card memory. Fire does not offer it in v1; this guide holds what a later
  engine article needs.
aliases: ["FreeToken", "freetoken", "ft serve", "engine.freetoken", "expert offload server"]
slots: [text]
status: active
applies_to:
  all:
    - { fact: os.family, eq: linux }
    - { fact: os.arch, eq: x86_64 }
sources:
  - { url: "https://api.github.com/repos/FlashML-org/FreeToken", read: 2026-11-18 }
  - { url: "https://api.github.com/repos/FlashML-org/FreeToken/releases/tags/v0.2.2", read: 2026-11-18 }
  - { url: "https://github.com/FlashML-org/FreeToken/blob/main/docs/install.md", read: 2026-11-18 }
  - { url: "https://github.com/FlashML-org/FreeToken/blob/main/LICENSE", read: 2026-11-11 }
  - { url: "https://github.com/FlashML-org/FreeToken/blob/main/docs/models.md", read: 2026-11-11 }
  - { url: "https://github.com/FlashML-org/FreeToken/blob/main/docs/performance/decode.md", read: 2026-11-11 }
  - { url: "https://github.com/FlashML-org/FreeToken/blob/main/docs/cli.md", read: 2026-11-11 }
reviewed: 2026-11-18
---

## Summary

FreeToken is a Python serving engine for mixture-of-experts models on consumer and workstation
NVIDIA cards. Every expert sits in pinned system memory; a cache of experts lives on the card, and a
miss is either copied over PCIe or computed by the processor, a split it calibrates once per machine
and model. It batches requests, answers OpenAI chat and Responses and Anthropic messages, and has
operations routes for health, statistics and resizing the cache while it runs. Apache-2.0; v0.2.2
on 2026-11-09.

## When it applies

Linux x86-64 with an NVIDIA card from the RTX 30 series on, driver 580 or newer (CUDA 13), and enough
RAM to hold the whole model beside what the card holds. It reads Hugging Face checkpoints as shipped
(FP8, NVFP4, MXFP4, BF16) and GGUF, so a native low-precision release runs without conversion.

Its own measurements on one workstation card give 63 to 234 tokens a second for a 35B model with
3B active, depending on how much of the expert set the cache holds (single request).

## How it works

Install is a set of wheels: the runtime per Python version and a kernel-cache wheel built for CUDA
13, all attached to each release with their size and SHA-256 in the release data. Without a matching
kernel cache, kernels compile on first use and need a CUDA 13 toolkit with `nvcc`. A rolling nightly
release is rebuilt every night and is never a pin.

## Rules

- Fire offers it nowhere until a status in Fire lists an engine without offering it (K10, R-K10-1),
  and until its Linux + NVIDIA path has a recipe verified on a machine of the test matrix.
- Its own install script edits the user's session environment and fetches a package manager through
  a pipe to a shell; a Fire recipe would install the hashed wheels into its own environment instead.
- Its launcher can install other agent programs; nothing Fire runs would use that.

## Limits

- No tier on disk for experts: a model larger than RAM plus card memory does not run.
- Linux only; AMD support is experimental inside a container image, Apple and Intel are requests.
- Compute capability 7.x is not supported.

## Notes

Pinned memory is capped near half of RAM under WSL2; the engine then falls back to locked pages.
