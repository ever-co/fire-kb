---
id: engine.hipfire
type: engine
title: hipfire
brief: >-
  An engine for AMD graphics cards only, written in Rust over AMD's HIP with kernels and model
  formats of its own, and tuned for three card families. It needs ROCm on the machine and reads
  no GGUF. Its publisher ships a prebuilt archive for each of the three families on Linux, which
  can be unpacked; nothing is served through it yet, and this project has not run it.
aliases: ["hipfire", "hipfire serve", "hipfire daemon"]
slots: [text]
status: experimental
# Apache-2.0 for the work as a whole; some files stay MIT under their own header, which the
# publisher's LICENSE and NOTICE say. Fire downloads it from the publisher and ships nothing.
licence: { spdx: Apache-2.0, boundary: none }
upstream: { repo: warpfront/hipfire, cadence: "a numbered release about every week" }
pin: { version: "0.4.7", pinned: 2026-11-19 }
supply_chain: hashed-archive
platforms:
  - { os: linux, arch: x86_64, backends: [rocm] }
# Its own quantisation formats, one file per model, with extensions such as `.mq4`. The shared
# list of formats has no word for them (specs/K12-mainstream-engines D-K12-12, `R-K12-16`).
formats: [own]
api:
  openai: [chat, responses, images]
  anthropic: [messages]
  other: [health, metrics]
capabilities:
  vision: native
  multi_gpu: tensor-parallel
lifecycle: managed
recipes: [install]
# A proposal: below the engine Fire serves on an AMD card today on every intent, because nothing
# of this one has been measured or run by this project. No model entry names it.
priority:
  - when:
      all:
        - { fact: os.family, eq: linux }
        - { fact: os.arch, eq: x86_64 }
        - { fact: summary.best_device_id, ne: cpu }
        - { fact: "gpus[best].vendor", eq: amd }
    intents: { fastest: 60, faster: 60, balanced: 50, smarter: 45, smartest: 45 }
hardening: { self_update: off }
sources:
  - { url: "https://api.github.com/repos/warpfront/hipfire/releases/tags/v0.4.7", read: 2026-11-19 }
  - { url: "https://api.github.com/repos/warpfront/hipfire/releases", read: 2026-11-19 }
  - { url: "https://github.com/warpfront/hipfire/blob/v0.4.7/README.md", read: 2026-11-19 }
  - { url: "https://github.com/warpfront/hipfire/blob/v0.4.7/LICENSE", read: 2026-11-19 }
  - { url: "https://github.com/warpfront/hipfire/blob/v0.4.7/docs/GETTING_STARTED.md", read: 2026-11-19 }
  - { url: "https://github.com/warpfront/hipfire/blob/v0.4.7/docs/MODELS.md", read: 2026-11-19 }
  - { url: "https://github.com/warpfront/hipfire/blob/v0.4.7/docs/SERVE.md", read: 2026-11-19 }
  - { url: "https://github.com/warpfront/hipfire/blob/v0.4.7/docs/CLI.md", read: 2026-11-19 }
  # How the prebuilt archives are built, what they hold, and which ROCm their kernels admit.
  - { url: "https://github.com/warpfront/hipfire/blob/v0.4.7/scripts/build-binary-archive.sh", read: 2026-11-19 }
  - { url: "https://github.com/warpfront/hipfire/blob/v0.4.7/.github/workflows/release.yml", read: 2026-11-19 }
  - { url: "https://github.com/warpfront/hipfire/releases/download/v0.4.7/hipfire-kernels-v0.4.7-gfx1201.manifest.json", read: 2026-11-19 }
reviewed: 2026-11-19
---

## When to use

On Linux with one of the three AMD card families it is tuned for and ships a build for: the
Radeon RX 7900 XTX generation (`gfx1100`), the Strix Halo processors (`gfx1151`) and the newest
Radeon generation (`gfx1201`), when the machine already has ROCm 10.1.

Its case is speed on those cards. It has its own kernels for each family, drafts tokens ahead with
a second model or a drafting head, and can split a model across several cards. Its publisher
publishes ready models for the families this knowledge base lists, one file each.

## When not to use

On a card ROCm does not support, or a machine without ROCm: it loads AMD's HIP runtime from the
machine and has no other path. `engine.llama-cpp` reaches the same cards through Vulkan with
nothing installed beside the driver.

On Windows. Its publisher says both Windows routes are untested on a card and ships no Windows
archive.

When the model exists only as a GGUF file. It reads its own formats, and a model has to be
published in one or converted from a safetensors checkpoint.

## Limits

Only `install` is written. Its model files are in formats Fire's model types have no word for, so
no model entry can name a build it loads, and nothing is planned or served on it. Its server also
takes its address and port as one joined argument, which a service definition cannot write.

The prebuilt archive is narrower than the engine. Its kernels are accepted with ROCm from 10.1 up
to, not including, 11.0; on another ROCm the engine compiles them on the machine, which Fire does
not do. Its programs need a C library as new as Ubuntu 26.04's. The install asks for that system
by name, and the profile does not report the ROCm version.

Only three families have a prebuilt archive. Every other AMD card is a build from source.

It publishes a release about every week, and defaults and results change between them.

## Notes

The archive holds the command-line program, the daemon and the kernels for one card family, and
not the HIP runtime. It finds ROCm in its usual places or where an environment value says.

Its server listens on the loopback address by default, takes an optional key from a file, and
answers the chat, responses and messages request shapes, with health and metrics routes.

Left to itself it keeps models and state in a folder in the user's home; a definition would point
it under Fire's own folder.

Nothing here has run. No machine of this project has an AMD card.
