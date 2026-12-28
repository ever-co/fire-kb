---
id: engine.strata
type: engine
title: Strata
brief: >-
  An engine in C++ for a mixture-of-experts model far larger than one card's memory: the card
  computes what every token needs and keeps the most used experts, system memory holds all of
  them, and the processor computes the rest. One prebuilt package per kind of card, the vendor's
  compute libraries inside. Its pinned packages can be installed; this project has not run it.
aliases: ["Strata", "strata", "strata-engine", "expert cache on the card", "GPU and RAM tiering"]
slots: [text]
status: experimental
licence: { spdx: MIT, boundary: none }
upstream: { repo: Niko1221/Strata, cadence: "a release every two to three days; the engines carry a version of their own" }
pin: { version: "0.1.62", pinned: 2026-11-19 }
supply_chain: signed-feed
# What Fire installs, per system, in the order it prefers there (DECISIONS.md K-21): the engine
# package built for the card. `rocm` is the vendor compute path of an AMD card, which the packages
# carry whole. No package runs a model on the processor alone. DECISIONS.md K-36.
platforms:
  - { os: windows, arch: x86_64, backends: [cuda13, cuda12, rocm] }
  - { os: linux, arch: x86_64, backends: [cuda13, cuda12, rocm, sycl] }
  - { os: linux, arch: arm64, backends: [cuda13] }
  - { os: macos, arch: arm64, backends: [metal] }
formats: [gguf]
api:
  openai: [chat, models]
  anthropic: [messages]
  other: [health, metrics]
# Stated only where the documentation at the pinned tag was read for it.
capabilities:
  batching: slots
  moe_offload: true
lifecycle: managed
recipes: [install]
# A proposal: below the other engines on every intent, because nothing of this one has been
# measured or run by this project. Highest for the two speed intents, which is its publisher's
# case on a card too small for the model.
priority:
  - when:
      all:
        - { fact: os.family, in: [windows, linux, macos] }
        - { fact: summary.best_device_id, ne: cpu }
    intents: { fastest: 45, faster: 45, balanced: 40, smarter: 40, smartest: 40 }
sources:
  - { url: "https://api.github.com/repos/Niko1221/Strata", read: 2026-11-19 }
  - { url: "https://api.github.com/repos/Niko1221/Strata/releases?per_page=8", read: 2026-11-19 }
  - { url: "https://api.github.com/repos/Niko1221/Strata/releases/tags/v0.2.16", read: 2026-11-19 }
  - { url: "https://api.github.com/repos/Niko1221/Strata/git/ref/tags/v0.2.16", read: 2026-11-19 }
  # The signed feed, its signature, the public key it was checked against, and the checksum file.
  - { url: "https://github.com/Niko1221/Strata/releases/download/v0.2.16/strata-feed.json", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/releases/download/v0.2.16/strata-feed.json.sig", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/releases/download/v0.2.16/strata-feed-linux-aarch64.json", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/releases/download/v0.2.16/strata-feed-linux-aarch64.json.sig", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/terminal/strata_control/update_keys.json", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/releases/download/v0.2.16/SHA256SUMS.txt", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/releases/download/v0.2.16/install-manifest.txt", read: 2026-11-19 }
  # Documentation at the release tag.
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/README.md", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/docs/INSTALL.md", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/docs/HOW_IT_WORKS.md", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/docs/CAPABILITIES.md", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/docs/AMD_HIP.md", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/docs/INTEL_ARC.md", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/docs/MAC.md", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/docs/MODELS.md", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/docs/SAFETY.md", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/docs/TERMINAL_LAUNCH.md", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/docs/LLAMA_SWAP.md", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/docs/DETAILS.md", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/tools/packaging/ENGINE-COMPONENT.md", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/tools/packaging/UPDATES.md", read: 2026-11-19 }
  # The archives: the macOS one read whole in memory; of the others the first megabyte, which holds
  # the build record and the signed list of files. None was unpacked or run.
  - { url: "https://github.com/Niko1221/Strata/releases/download/v0.2.16/strata-engine-0.1.62-macos-arm64-metal.tar.gz", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/releases/download/v0.2.16/strata-engine-0.1.62-linux-x86_64-cuda-cuda13.tar.gz", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/releases/download/v0.2.16/strata-engine-0.1.62-linux-x86_64-cuda-cuda12.tar.gz", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/releases/download/v0.2.16/strata-engine-0.1.62-linux-x86_64-hip-rx9070.tar.gz", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/releases/download/v0.2.16/strata-engine-0.1.62-linux-x86_64-hip-rx7900.tar.gz", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/releases/download/v0.2.16/strata-engine-0.1.62-linux-x86_64-hip-halo.tar.gz", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/releases/download/v0.2.16/strata-engine-0.1.62-linux-x86_64-hip-rx6000.tar.gz", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/releases/download/v0.2.16/strata-engine-0.1.62-linux-x86_64-sycl.tar.gz", read: 2026-11-19 }
  - { url: "https://github.com/Niko1221/Strata/releases/download/v0.2.16/strata-engine-0.1.62-linux-aarch64-cuda-cuda13.tar.gz", read: 2026-11-19 }
reviewed: 2026-11-19
---

## When to use

When the wanted model is a mixture-of-experts model of a family it implements, the best device is
one card of 12 to 24 GiB, and system memory can hold every expert of the model. The card then
computes the part every token needs (attention, routers, shared experts, the output head) and
fills the rest of its memory with the experts asked for most often, learning which they are as it
is used. The processor computes the experts the card does not hold, at the same time as the card.
More graphics memory helps more than a faster card: each expert on the card is one the processor
does not compute.

It is built for NVIDIA cards (CUDA), AMD cards (the vendor's compute path, with no ROCm installed),
Intel Arc cards on Linux and Apple silicon, one package each.

## When not to use

When the best device is the processor: no package runs a model without a card.

When the model is not one of the few families it implements, or when the model fits the card
whole: another engine here then serves more families and has run on this project's machine.

When system memory cannot hold the model's experts. Its low-memory mode reads them from the files
instead and is much slower with a small card.

On a card no offered package has code for: NVIDIA compute capability 8.7 and 9.0, AMD cards before the
gfx1100 targets, Intel graphics without memory of their own, Intel Arc on Windows.

## Limits

Its HTTP server is a Python program in a second archive, the launcher, which also fetches engines
and models by itself. Fire installs the engine package alone and cannot serve from it yet: only
`install` is written, no model entry names this engine, and no plan lists it.

A model is several files: the model's GGUF files, a draft layer fetched apart from them, and for
one family a lookup table of about 28 GB read from the SSD. A build in this knowledge base is one
pinned file.

The publisher releases every two to three days, and the notes of the pinned release say the one
before it gave wrong results on some Macs with one quantisation. A package is pinned; nothing
written for one is assumed of the next. Nothing was measured here.

## Notes

Fire has not run this engine. Everything here is read from the publisher's signed feed, its
documentation at the release tag and the packages' own file lists, and every variant is `derived`.

Each engine package is flat: the program, a picture reader and the libraries its backend loads,
which it finds beside itself. The AMD packages carry the whole ROCm runtime, so the system needs
only the display driver on Windows and the kernel's `amdgpu` driver on Linux. The NVIDIA packages
carry NVIDIA's runtime libraries; the Intel one needs the system's Level Zero driver.

The feed is signed with an Ed25519 key the repository publishes; the signature was checked for
both feeds of this release. Each package also holds a signed list of its files with their digests.

Its server binds the loopback address and answers its health route only once the model is loaded.
The launcher checks for updates unless a switch turns that off; the engine itself sends nothing.
