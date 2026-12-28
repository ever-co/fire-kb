---
id: engine.llama-cpp
type: engine
title: llama.cpp (llama-server)
brief: >-
  The GGUF engine that runs on every operating system Fire targets, on every GPU vendor and on the
  processor alone. One model file serves all of them, and a model larger than the graphics memory
  still runs: some layers, or the expert weights of a mixture-of-experts model, stay in system
  memory. The default choice for one user who wants the largest model that fits.
aliases: ["llama.cpp", "llama-server", "llama cpp", "GGUF engine", "ggml"]
slots: [text, embeddings, rerank, tts]
status: active
licence: { spdx: MIT, boundary: none }
upstream: { repo: ggml-org/llama.cpp, cadence: "several numbered builds a day" }
pin: { build: b12287, pinned: 2026-11-11 }
supply_chain: hashed-archive
# Fire takes a candidate's backend from the install variant the machine selects, which states it
# (K01, R-K01-4; DECISIONS.md K-24). This list is read only where no variant is selected: the first
# backend on it the best device can run. So it starts with what Fire installs, in the order it
# prefers there: Vulkan on a card, the processor build otherwise; Metal on Apple silicon. CUDA stays
# after Vulkan, so an NVIDIA card no variant applies to keeps the CUDA estimate it had. The HIP, SYCL
# and OpenVINO builds are not listed: no variant installs them and no prior describes them; the prose
# says why. specs/K01-m4-families/spec.md D-K01-6, DECISIONS.md K-21.
platforms:
  - { os: windows, arch: x86_64, backends: [vulkan, cuda13, cuda12, cpu] }
  - { os: windows, arch: arm64, backends: [cpu] }
  - { os: linux, arch: x86_64, backends: [vulkan, cuda13, cuda12, cpu] }
  - { os: linux, arch: arm64, backends: [vulkan, cuda13, cpu] }
  - { os: macos, arch: arm64, backends: [metal, cpu] }
  - { os: macos, arch: x86_64, backends: [cpu] }
formats: [gguf]
api:
  openai: [chat, completions, responses, embeddings, audio_speech, realtime, models]
  anthropic: [messages]
  other: [rerank, health, metrics]
capabilities:
  tools: true
  structured_output: true
  vision: projector
  batching: slots
  moe_offload: true
  multi_gpu: layer-split
lifecycle: managed
recipes: [install, serve, verify]
priority:
  - when: { fact: os.family, in: [windows, linux, macos] }
    intents: { fastest: 80, faster: 80, balanced: 85, smarter: 90, smartest: 90 }
# The register's entries about this engine's builds (DECISIONS.md K-38). An entry that applies to a
# machine does not make the engine unusable there: an install variant's condition keeps the bad
# build off it, and the entry says why.
known_bad:
  - fix.cuda12-build-on-newest-gpu
  - fix.model-block-unknown-to-build
  - fix.small-vram-card-restart-loop
  - fix.metal-mixed-kv-types
hardening: { self_update: off, usage_stats: off, cloud_features: off }
# What the pinned build holds beyond weights, cache and state. The memory planner adds every
# term to every plan for this engine; `guide.memory-planner` explains them, DECISIONS.md K-13
# records what was read for the first two, K-20 for the checkpoints and K-29 for the sliding
# batch. Reviewed whenever the pin moves.
buffers:
  - id: scratch
    gib: 0.5
    basis: proposal
    note: >-
      The working memory of one physical batch. The engine publishes no figure or formula for it:
      it sizes it when it loads a model and prints the size. Nothing measured stands behind this
      number; the first recorded load replaces it.
  - id: logits
    bytes_per_vocab_entry: 4
    rows_per_sequence: 1
    basis: published
    note: >-
      One four-byte value per vocabulary entry for each row that gets an output. The server caps
      those rows at one per slot unless it drafts tokens ahead, so one row per sequence.
  # Embeddings and reranking (K07, D-K07-21): the physical batch is the whole input there, so the batch's
  # working memory grows with it. Text's terms above carry no `slots` and count for every slot, the
  # safe side.
  - id: embedding_scratch
    gib: 1.0
    slots: [embeddings, rerank]
    basis: proposal
    note: >-
      The working memory of one physical batch as large as the input context (8,192 tokens for
      the entries of this release). The engine publishes no figure for it; replaced by the first
      recorded load.
  - id: checkpoints
    snapshots_per_sequence: 1
    basis: proposal
    note: >-
      The context checkpoints of a slot, one as the serve recipe starts the server, and a slot per
      sequence. Each holds the part of the sequence that cannot be cut back: a hybrid model's fixed
      state, a sliding model's window. The count is ours; what one copy holds is read in the
      engine's source.
  - id: sliding_batch
    tokens_per_sliding_cache: 512
    sliding_cache_multiple: 256
    basis: published
    note: >-
      Each sliding-window cache keeps one physical batch of cells (512, the server's default)
      beyond the windows of every sequence on the shared cache, and is rounded up to a multiple of
      256 cells.
sources:
  - { url: "https://api.github.com/repos/ggml-org/llama.cpp/releases/tags/b12287", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/README.md", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/tools/server/README.md", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/.github/workflows/release.yml", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/docs/build.md", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-arch.cpp", read: 2026-11-13 }
  # The buffers: how the worst-case graph is sized and what the server caps its outputs at.
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-context.cpp", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/include/llama.h", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/tools/server/server-context.cpp", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/tools/server/server.cpp", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/common/speculative.cpp", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/common/common.h", read: 2026-11-13 }
  # The first path: how the one processor archive serves every x86-64 processor, and what the
  # server holds in memory that no plan counts.
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/src/CMakeLists.txt", read: 2026-11-14 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/src/ggml-backend-reg.cpp", read: 2026-11-14 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/src/ggml-cpu/arch/x86/cpu-feats.cpp", read: 2026-11-14 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/common/common.cpp", read: 2026-11-14 }
  # The context checkpoints: what one copy holds, and when a turn can restore it.
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/common/arg.cpp", read: 2026-11-15 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-memory-recurrent.cpp", read: 2026-11-15 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-memory-hybrid.cpp", read: 2026-11-15 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-kv-cache.cpp", read: 2026-11-15 }
  # Every family: how each archive is built and packed, and what the server does with a card.
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/.github/workflows/release-publish.yml", read: 2026-11-15 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-model.cpp", read: 2026-11-15 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/include/ggml-vulkan.h", read: 2026-11-15 }
  # What the Vulkan build needs of the driver (K15, D-K15-10): Vulkan 1.2, 16-bit storage buffers.
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/src/ggml-vulkan/ggml-vulkan.cpp", read: 2026-11-20 }
  # The CUDA builds on Windows: what each archive holds, the code each build carries, and the driver
  # each needs.
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/src/ggml-cuda/CMakeLists.txt", read: 2026-11-15 }
  - { url: "https://docs.nvidia.com/deploy/cuda-compatibility/index.html", read: 2026-11-15 }
  # Cache types and flash attention per backend, context padding, CUDA graphs (specs/K02 D-K02-10).
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/src/ggml-metal/ggml-metal-device.m", read: 2026-11-15 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/src/ggml-cuda/fattn.cu", read: 2026-11-15 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/CMakeLists.txt", read: 2026-11-15 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/src/ggml-cuda/ggml-cuda.cu", read: 2026-11-15 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/src/ggml-cuda/graph.cuh", read: 2026-11-15 }
  # Sequences on one shared cache, and what a tool call needs (specs/K06 D-K06-1 to D-K06-3).
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-kv-cache-iswa.cpp", read: 2026-11-16 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/tools/server/server-common.cpp", read: 2026-11-16 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/common/chat.cpp", read: 2026-11-16 }
reviewed: 2026-11-16
---

## When to use

It is the first engine to consider on any machine with one user. A single model file runs on the
processor, on NVIDIA, AMD and Intel graphics and on Apple silicon, so the choice of model does not
depend on the choice of backend.

It is also the engine for a model that does not fit the graphics memory. It can keep some layers in
system memory, and for a mixture-of-experts model it can keep the routed expert weights there while
attention, the shared tensors and the cache stay on the card. That second placement is how a card
far smaller than the model can still serve a very large mixture-of-experts model.

Its server fits a model to free memory by itself, quantises the cache on request, and answers in
the common chat, completion and embedding request shapes, so one adapter covers it.

Each additional slot runs in its own process under `services/`. Embeddings and reranking use
one physical batch for the whole input. Reranking accepts a query and candidate passages at
`/v1/rerank`. Speech uses the model's codec as the projector file.

## When not to use

When several users share one GPU and total throughput matters more than the speed of one stream.
Its server handles parallel requests through a fixed number of slots, and an engine built around
batching many requests together serves a crowd better on the same card.

When the model exists only in a format it does not read. It loads GGUF files and nothing else, so a
model published only as safetensors, or only in a vendor-specific low-precision tensor format, needs
a conversion first or another engine.

On an Apple machine with an Intel processor there is no GPU path at all: the published build for
that platform has the GPU backend switched off, so it runs on the processor only.

## Limits

Image, audio and video input need a second file, a projector, loaded beside the model. No projector
is pinned here yet, so every model in this knowledge base is served as text in and text out.

Parallel slots share one cache of the context the server was started with: each may reach all of
it, together they never hold more, and when they fill it an idle slot's cache is dropped.

An NVIDIA card on Windows gets the CUDA build with its runtime archive beside it; other cards, and
NVIDIA on Linux (whose runtime archive keeps its own folder), get Vulkan. The HIP and SYCL builds
need libraries on a search path Fire does not give, and are not installed.

Upstream publishes several numbered builds a day and renames options between them. A build is
pinned, and nothing written for one build is assumed to hold for the next.

Mixed K and V cache types are slow: Metal runs their attention on the processor
(`fix.metal-mixed-kv-types`); CUDA converts them to f16.

## Notes

The pinned build lists the architecture of every model family in this knowledge base in its own
source. The first build that loaded each was not established, so no family article has a "since".

The server listens on loopback, has no updater and reports no usage. Its health route answers
without a key and tells loading from ready.

A card gets every layer unless the plan splits the model. One context checkpoint per sequence is
kept and counted; coding and agent plans serve two sequences. Tool calls are parsed with the chat
template inside each pinned model file, which the pinned build recognises for all three families.

Windows builds need the Visual C++ runtime and Linux Vulkan builds the system's Vulkan loader;
where either is missing the install puts it in place first, as an administrator.

None of this has run on Linux, on macOS or on a card yet, and no tool call through Fire.

The context is padded to a multiple of 256. Devices: `guide.llama-cpp-devices`.
