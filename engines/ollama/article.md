---
id: engine.ollama
type: engine
title: Ollama
brief: >-
  A model server many machines already have. It keeps models in a store of its own, loads one when a
  request names it and unloads it when idle, on NVIDIA, AMD and Intel cards, Apple silicon and the
  processor. Fire describes the install that is there, to adopt it in place; a copy of its own can
  be unpacked. This project has run neither.
aliases: ["Ollama", "ollama", "ollama serve"]
slots: [text, embeddings]
status: experimental
licence: { spdx: MIT, boundary: none }
upstream: { repo: ollama/ollama, cadence: "a release about every week" }
pin: { version: "0.40.16", pinned: 2026-11-19 }
supply_chain: hashed-archive
# Read only where no variant is selected, as for every engine. `ollama-cuda` is the NVIDIA libraries
# the publisher's archives carry, whatever toolkit they were built with; ROCm is a second archive
# on 64-bit x86 and needs AMD's ROCm 7 driver stack; Vulkan is on by default where its library is
# installed (docs/gpu.mdx). The 64-bit ARM Linux archive is packed with its NVIDIA libraries
# (scripts/build_linux.sh); nothing published says what the Windows on ARM archive runs on beyond
# the processor.
platforms:
  - { os: windows, arch: x86_64, backends: [ollama-cuda, rocm, vulkan, cpu] }
  - { os: windows, arch: arm64, backends: [cpu] }
  - { os: linux, arch: x86_64, backends: [ollama-cuda, rocm, vulkan, cpu] }
  - { os: linux, arch: arm64, backends: [ollama-cuda, cpu] }
  - { os: macos, arch: arm64, backends: [metal, cpu] }
  - { os: macos, arch: x86_64, backends: [cpu] }
formats: [gguf, safetensors]
api:
  openai: [chat, completions, responses, embeddings, audio_speech, audio_transcriptions, audio_translations, models]
  anthropic: [messages]
capabilities:
  tools: true
  structured_output: true
  vision: native
  batching: slots
  multi_gpu: layer-split
# An install a person made, which Fire did not start: adopted in place, with
# consent. The two scan specs say where the program and its store are found and which address
# the server answers on. specs/K12-mainstream-engines D-K12-6.
lifecycle: external
adopt: { scan: [scan.ollama, scan.ollama-models] }
recipes: [adopt, install]
# A proposal, as every figure here that the engine does not publish: below the engine Fire starts
# itself on every intent, because nothing of this one has been measured or run by this project and
# no plan can be served through it yet. No model entry names it, so the numbers rank nothing today.
priority:
  - when: { fact: os.family, in: [windows, linux, macos] }
    intents: { fastest: 40, faster: 40, balanced: 45, smarter: 45, smartest: 45 }
# The switches of the install a person has, as the publisher's defaults leave them: the Windows
# and macOS applications download updates by themselves, and cloud models and web search are on
# until `OLLAMA_NO_CLOUD` or the server's own configuration file turns them off (docs/faq.mdx).
hardening: { self_update: on, cloud_features: on }
sources:
  - { url: "https://api.github.com/repos/ollama/ollama/releases/tags/v0.40.16", read: 2026-11-19 }
  - { url: "https://github.com/ollama/ollama/releases/download/v0.40.16/sha256sum.txt", read: 2026-11-19 }
  - { url: "https://github.com/ollama/ollama/blob/v0.40.16/LICENSE", read: 2026-11-19 }
  - { url: "https://github.com/ollama/ollama/blob/v0.40.16/LLAMA_CPP_VERSION", read: 2026-11-19 }
  - { url: "https://github.com/ollama/ollama/blob/v0.40.16/docs/faq.mdx", read: 2026-11-19 }
  - { url: "https://github.com/ollama/ollama/blob/v0.40.16/docs/gpu.mdx", read: 2026-11-19 }
  - { url: "https://github.com/ollama/ollama/blob/v0.40.16/docs/linux.mdx", read: 2026-11-19 }
  - { url: "https://github.com/ollama/ollama/blob/v0.40.16/docs/windows.mdx", read: 2026-11-19 }
  - { url: "https://github.com/ollama/ollama/blob/v0.40.16/docs/macos.mdx", read: 2026-11-19 }
  - { url: "https://github.com/ollama/ollama/blob/v0.40.16/docs/context-length.mdx", read: 2026-11-19 }
  - { url: "https://github.com/ollama/ollama/blob/v0.40.16/docs/import.mdx", read: 2026-11-19 }
  - { url: "https://github.com/ollama/ollama/blob/v0.40.16/docs/api.md", read: 2026-11-19 }
  - { url: "https://github.com/ollama/ollama/blob/v0.40.16/docs/api/openai-compatibility.mdx", read: 2026-11-19 }
  - { url: "https://github.com/ollama/ollama/blob/v0.40.16/docs/api/anthropic-compatibility.mdx", read: 2026-11-19 }
  # Where the server listens and where its store is, read in the source, and how each archive is
  # packed, read in the build scripts.
  - { url: "https://github.com/ollama/ollama/blob/v0.40.16/envconfig/config.go", read: 2026-11-19 }
  - { url: "https://github.com/ollama/ollama/blob/v0.40.16/manifest/paths.go", read: 2026-11-19 }
  - { url: "https://github.com/ollama/ollama/blob/v0.40.16/scripts/build_linux.sh", read: 2026-11-19 }
  - { url: "https://github.com/ollama/ollama/blob/v0.40.16/scripts/build_windows.ps1", read: 2026-11-19 }
  - { url: "https://github.com/ollama/ollama/blob/v0.40.16/scripts/build_darwin.sh", read: 2026-11-19 }
reviewed: 2026-11-19
---

## When to use

When the machine already has it. Many people who run models at home installed it first, and its
store may already hold the models they want: adopting the install saves the downloads and leaves
their own tools working.

Its server answers the common chat, completion and embedding request shapes on one loopback
address. It loads a model when a request names it and unloads it after five idle minutes, so
several models can be offered without holding them all in memory.

One install covers a card of any vendor with no choice of build: NVIDIA cards through libraries it
carries, AMD cards through ROCm or Vulkan, Intel cards through Vulkan, Apple silicon through Metal.

## When not to use

When a plan depends on exact settings. It passes on a few options of the engine underneath —
context length, parallel requests, cache type, flash attention — as environment values of the
whole server. The common request shapes cannot set a context: a model gets another context by
becoming a second entry in the store. `engine.llama-cpp`, which it runs for GGUF models, takes
every option at each start.

When several people share one card and total throughput matters: it serves parallel requests
through a fixed number of slots per model, one by default.

When nothing is installed and nobody asked for it. Fire's own engines are smaller downloads and
are served whole today.

## Limits

Fire cannot serve through it yet. An adopted install is a service Fire did not start, which Fire's
supervisor does not drive, and a model there is a name in its store, not a file Fire hands over.
`adopt` states what adoption checks. `install` unpacks Fire's own copy, which has no `serve`: the
server takes its address and port as one joined value, which a service definition cannot write.

Its default context follows the card: 4k tokens under 24 GiB of graphics memory, 32k up to 48 GiB,
256k from there. Memory grows with parallel requests times context.

An adopted install is not a pinned build. The Windows and macOS applications download updates by
themselves, so its version is read whenever it is used. Cloud models and web search are on until
they are switched off.

It needs Windows 10 22H2 or macOS 14 or newer. Its NVIDIA path needs driver 550 or newer.

## Notes

`scan.ollama` says where the program is found and that its server answers on port 11434 of the
loopback address unless `OLLAMA_HOST` says otherwise. `scan.ollama-models` describes the store:
manifests that name each model's files by digest, and the files themselves under those digests.

On Linux the publisher's installer makes a system service under an account of its own, and the
store belongs to that account; changing a setting there needs an administrator. On Windows and
macOS the server and the store are the signed-in user's.

The pinned release carries llama.cpp's server at build b12177 and runs GGUF models through it.

Nothing here has run: every recipe variant is `derived`. What Fire lacks to adopt an install is
listed in `specs/K12-mainstream-engines`.
