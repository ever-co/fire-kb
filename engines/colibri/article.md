---
id: engine.colibri
type: engine
title: Colibri
brief: >-
  An engine written in C for mixture-of-experts models larger than the machine's memory: the dense
  part stays in system memory and the routed experts are read from a fast disk as each token needs
  them, with the most used ones on a card. It runs on the processor, on any card through Vulkan and
  on Apple silicon. Its pinned release can be installed; this project has not run it.
aliases: ["Colibri", "colibri", "coli", "expert streaming", "model larger than RAM"]
slots: [text]
status: experimental
licence: { spdx: Apache-2.0, boundary: none }
upstream: { repo: JustVugg/colibri, cadence: "a numbered release every few weeks; the main branch moves daily" }
pin: { version: "2.1.0", pinned: 2026-11-19 }
supply_chain: hashed-archive
# What Fire installs, in the order it prefers there (the convention of `engine.llama-cpp`,
# DECISIONS.md K-21): the one archive of each system runs a model on a card through Vulkan or on
# the processor, and the macOS one on the Apple GPU through Metal for three of its thirteen
# programs. The CUDA build (Windows only, a second archive laid over the first) and the vendor
# compute build for AMD cards (a source build) are not listed: no variant installs them.
# DECISIONS.md K-35.
platforms:
  - { os: windows, arch: x86_64, backends: [vulkan, cpu] }
  - { os: linux, arch: x86_64, backends: [vulkan, cpu] }
  - { os: macos, arch: arm64, backends: [metal, cpu] }
formats: [gguf, safetensors]
api:
  openai: [chat, completions, models, images]
  anthropic: [messages]
  other: [health, metrics]
# Stated only where the pinned build's documentation states it. Structured output, picture input
# and the way several cards share a model are left out: the first is not in the server's
# documentation, the second needs Python packages the archive does not hold, and the third is
# none of the kinds this field names (each card holds a tier of experts).
capabilities:
  tools: true
  batching: slots
  moe_offload: true
lifecycle: managed
recipes: [install]
# A proposal, as every figure here is that the engine does not publish: below the other engines
# on every intent, because nothing of this one has been measured or run by this project, and
# highest where its case is, the largest model. Only where the model store is on an NVMe disk:
# anywhere else a streamed model is bounded by a disk too slow to serve from.
priority:
  - when:
      all:
        - { fact: os.family, in: [windows, linux, macos] }
        - { fact: "storage[model_store].bus", eq: nvme }
    intents: { fastest: 20, faster: 20, balanced: 30, smarter: 45, smartest: 55 }
# The register's entry about this engine's builds (DECISIONS.md K-38): its published programs do
# not run on such a processor at all, and the install variants ask for the same.
known_bad:
  - fix.colibri-processor-without-avx2
sources:
  - { url: "https://api.github.com/repos/JustVugg/colibri", read: 2026-11-19 }
  - { url: "https://api.github.com/repos/JustVugg/colibri/releases?per_page=5", read: 2026-11-19 }
  - { url: "https://api.github.com/repos/JustVugg/colibri/releases/tags/v2.1.0", read: 2026-11-19 }
  # What the Vulkan build needs of the driver (K15, D-K15-10).
  - { url: "https://github.com/JustVugg/colibri/blob/v2.1.0/docs/vulkan.md", read: 2026-11-20 }
  - { url: "https://api.github.com/repos/JustVugg/colibri/git/tags/8579957378ca922ad4340a6392513485cbc50c2c", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/releases/download/v2.1.0/SHA256SUMS.txt", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/blob/v2.1.0/README.md", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/blob/v2.1.0/.github/workflows/release.yml", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/blob/v2.1.0/docs/quickstart.md", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/blob/v2.1.0/docs/windows.md", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/blob/v2.1.0/docs/SETTINGS.md", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/blob/v2.1.0/docs/api.md", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/blob/v2.1.0/docs/gguf.md", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/blob/v2.1.0/GPU_BACKENDS.md", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/blob/v2.1.0/THIRD_PARTY_NOTICES.md", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/blob/v2.1.0/pyproject.toml", read: 2026-11-19 }
  # What a program does when it is started with no model, and what it checks of the processor.
  - { url: "https://github.com/JustVugg/colibri/blob/v2.1.0/c/colibri.c", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/blob/v2.1.0/c/compat.h", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/blob/v2.1.0/c/cpu_check.h", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/blob/v2.1.0/c/Makefile", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/blob/v2.1.0/c/coli", read: 2026-11-19 }
  # The archives themselves, read in memory and never unpacked or run: their listing, and what
  # their programs ask of the system (libraries, C library version, minimum macOS).
  - { url: "https://github.com/JustVugg/colibri/releases/download/v2.1.0/colibri-v2.1.0-windows-x86_64.zip", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/releases/download/v2.1.0/colibri-v2.1.0-windows-x86_64-cuda.zip", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/releases/download/v2.1.0/colibri-v2.1.0-linux-x86_64.tar.gz", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/releases/download/v2.1.0/colibri-v2.1.0-macos-arm64.tar.gz", read: 2026-11-19 }
reviewed: 2026-11-19
---

## When to use

When the wanted model is a mixture-of-experts model larger than system and graphics memory
together, and the model store is on a fast NVMe disk. It keeps the dense part of the model
(attention, shared weights, embeddings) in system memory and reads the routed experts from the
disk as each token needs them, through a cache that learns which experts this user's work calls
most. A card, where there is one, holds the most used experts, and a card with memory of its own
the dense layers too. Where a part is placed changes the speed and not the answer.

It runs on the processor alone, on any card with a Vulkan driver (NVIDIA, AMD without the vendor's
compute stack, Intel) and on Apple silicon. It reads GGUF files as published, without converting
them, for the model families it implements.

## When not to use

When the model fits in graphics memory or in system memory: another engine here then serves more
model families, and has run on this project's machine.

When the model is not of a family it implements. Each family is a program of its own, and a file
of another architecture is refused when it is imported.

When the model store is a hard disk, a network share or a slow SSD: for a streamed model the
disk's read speed bounds every token.

On an x86-64 processor without AVX2 and FMA: the published programs are built for them and stop
with one line that says so. On 64-bit ARM Linux or Windows and on an Intel Mac no archive is
published, and Fire does not build engines.

## Limits

Its HTTP server is a Python program and no release archive carries Python, so Fire installs the
engine and cannot serve from it yet: only `install` is written. A model it loads is a folder, which
a GGUF file becomes through an import step of the same launcher. No model entry names this engine,
so no plan lists it.

The Linux archive needs C library 2.43 and the system's OpenMP runtime, `libgomp.so.1`. The macOS
archive needs macOS 26 and the OpenMP runtime of the Homebrew package manager in that manager's own
folder. No archive holds either.

Its CUDA build is for Windows only: a second archive that replaces three programs of the first,
which Fire's unpack refuses. An NVIDIA card gets the Vulkan build. The vendor compute build for AMD
cards is a source build.

For streamed models its publisher reports from a fraction of a token to a few tokens a second.
Nothing was measured here.

## Notes

Fire has not run this engine. Everything here is read from the publisher's release, its
documentation at the release tag and the archives' own listings, and every variant is `derived`.

Its server answers the common chat and completion request shapes, binds the loopback address, takes
its key from an environment variable and answers its health route with 503 while a model loads
again. It starts a model process again when one dies, and serves up to 16 conversations as slots
decoded together.

It keeps state in the model's folder: the record of which experts were used and, for one family,
the conversation cache. Replacing that folder loses what the cache learned.

The release is checked against a published checksum file; nothing is signed. Each archive holds
thirteen programs, one per model family, and the launcher picks one from the model's
configuration.
