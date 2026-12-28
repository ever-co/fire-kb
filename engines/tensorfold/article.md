---
id: engine.tensorfold
type: engine
title: TensorFold
brief: >-
  A native server written in Zig that runs checkpoints directly on the graphics card: Metal on
  Apple silicon and CUDA 13 on recent NVIDIA cards, with no processor path. It loads model folders
  in the MLX and other safetensors layouts, one implemented model family at a time, and no GGUF.
  Its pinned build can be installed and started on a model folder; this project has not run it.
aliases: ["TensorFold", "tensorfold", "tensorfold-native"]
slots: [text]
status: experimental
licence: { spdx: Apache-2.0, boundary: none }
upstream: { repo: ashhart/TensorFold, cadence: "a numbered release most days" }
pin: { version: "1.4.2", pinned: 2026-12-13 }
supply_chain: hashed-archive
platforms:
  - { os: macos, arch: arm64, backends: [metal] }
  - { os: linux, arch: x86_64, backends: [cuda13] }
  - { os: linux, arch: arm64, backends: [cuda13] }
# The conditions of the install's three variants. Without them the engine would be ranked on a machine where
# nothing of it can be installed, and refused only after it was picked.
applies_to:
  any:
    - all:
        - { fact: os.family, eq: linux }
        - { fact: os.arch, in: [x86_64, arm64] }
        - { fact: summary.best_device_id, ne: cpu }
        - { fact: "gpus[best].vendor", eq: nvidia }
        - { fact: "gpus[best].compute.cuda_cc", in: ["8.0", "8.6", "12.0", "12.1"] }
        - { fact: "gpus[best].driver.version", ver_gte: "580" }
    - all:
        - { fact: os.family, eq: macos }
        - { fact: os.arch, eq: arm64 }
        - { fact: summary.best_device_id, ne: cpu }
        - { fact: "gpus[best].vendor", eq: apple }
formats: [mlx, safetensors]
api:
  openai: [chat, completions, responses, embeddings, audio_speech, models]
  anthropic: [messages]
  other: [rerank, health, metrics]
capabilities:
  tools: true
  structured_output: true
  vision: native
  # As Fire starts it: one request at a time, the next one waits (K-70). The engine itself batches.
  batching: none
  moe_offload: false
  multi_gpu: tensor-parallel
lifecycle: managed
recipes: [install, serve]
# A proposal, as every figure here is that the engine does not publish: below the other engine on
# every intent, because nothing of this one has been measured or run by this project. DECISIONS.md
# K-19 says why the speed intents sit a little higher than the rest.
priority:
  - when:
      all:
        - { fact: os.family, in: [linux, macos] }
        - { fact: summary.best_device_id, ne: cpu }
    intents: { fastest: 60, faster: 60, balanced: 50, smarter: 50, smartest: 50 }
hardening: { self_update: off, usage_stats: off, cloud_features: off }
# What the pinned build holds beyond weights, cache and state. It publishes no figure or formula
# for its working memory, so the one term is a proposal; DECISIONS.md K-19 lists what was read.
buffers:
  - id: scratch
    gib: 1.0
    basis: proposal
    note: >-
      Prompt-chunk activations, draft rows, and the driver context and kernels on the card. The
      engine prices these itself when it loads a model and publishes no size. Twice the other
      engine's proposal because it always runs on a card. Nothing measured stands behind it.
  # THE SAME NUMBER AS `--prompt-cache-gib` in the three service definitions.
  - id: prompt_cache
    gib: 4.0
    basis: proposal
    note: >-
      The cache of earlier turns, at the size the server is started with. For the 27B model it holds
      about 62,000 tokens at 64 KiB each. Beside a card of its own it stands in system memory, and is
      counted on the card all the same.
sources:
  - { url: "https://api.github.com/repos/ashhart/TensorFold", read: 2026-12-13 }
  - { url: "https://api.github.com/repos/ashhart/TensorFold/releases?per_page=4", read: 2026-12-13 }
  - { url: "https://api.github.com/repos/ashhart/TensorFold/releases/tags/v1.4.2", read: 2026-12-13 }
  - { url: "https://api.github.com/repos/ashhart/TensorFold/git/tags/67be0a4a561d30bd005807e0d94a49325c07acdc", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/README.md", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/RUNBOOK.md", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/NOTICE", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/packaging/README.md", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/docs/api.md", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/docs/run-guide.md", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/docs/environment.md", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/docs/supported-models.md", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/docs/evaluating.md", read: 2026-12-13 }
  # What the server keeps on the disk by default, and what turns it off.
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/zig/src/server/engines.zig", read: 2026-12-13 }
  # Which drafter a model gets, where it is looked for, and when a Mac refuses a cache named by size.
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/zig/src/server/drafter.zig", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/zig/src/server/hub.zig", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/zig/src/native/cache_fit.zig", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/docs/WINDOWS.md", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/docs/memory-diagnostics.md", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/docs/recipes/qwen3.5-2b-native.md", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/docs/recipes/qwen3.8-27b.md", read: 2026-12-13 }
  # The archives themselves, read in memory and never unpacked or run: their layout,
  # RUNTIME.md and their third-party notices.
  - { url: "https://github.com/ashhart/TensorFold/releases/download/v1.4.2/tensorfold-1.4.2-linux-x86_64.tar.gz", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/releases/download/v1.4.2/tensorfold-1.4.2-linux-aarch64.tar.gz", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/releases/download/v1.4.2/tensorfold-1.4.2-macos-arm64.tar.gz", read: 2026-12-13 }
reviewed: 2026-12-13
---

## When to use

On a Mac with Apple silicon, or a Linux machine whose best card is an NVIDIA card of a generation
its release carries code for, when the model is of a family it implements and a published build in
its layout exists. The publisher's case for it is speed on that hardware: tokens drafted ahead are
kept only where plain decoding would have produced the same, so drafting changes the speed and not
the answer, and parallel requests decode together in shared rounds.

It needs nothing installed beside it. A release is one program and a grammar library; on Linux the
NVIDIA driver supplies the rest, and on a Mac the system does.

## When not to use

On a machine whose best device is the processor: it has no processor backend at all. On Windows,
where it exists only as a source build, and Fire does not build engines. On AMD or Intel graphics,
which it reaches only through source builds the release does not ship.

When the model is not of a family it implements. Each family has its own loader, often for one
size and one quantisation layout: the loader of the smallest Qwen3.5 model accepts that size in its
four-bit MLX layout and nothing else. When the only build is a GGUF file: the pinned build refuses
GGUF for serving, although a reader for it is being written.

## Limits

A model it loads is a folder: configuration, tokenizer, chat template and one or more weight files.
It is a candidate in a plan only for a model whose entry names such a folder for it, and each
family has its own loader, so a folder of the same model in another layout may be refused.

It serves one request at a time here, and the next one waits. Each of its streams reserves the whole
context when it starts, and a plan counts the context once.

The Linux builds carry code for compute capability 8.0, 8.6, 12.0 and 12.1, and need driver R580 or
newer and C library 2.28 or newer. Most model families are checked on fewer cards than that.

Upstream publishes a release most days and changes defaults between them. A release is pinned,
and nothing written for one is assumed to hold for the next.

## Notes

Fire has not run this engine: no machine of this project has a card it supports. Everything here
is read from the publisher's release, documentation, sources and archive listings, and every
recipe variant is `derived`.

Its server answers the common chat and completion shapes and streams with the usage in a last event.
It listens on the loopback address with a key handed over in its environment; its health route
answers without one.

Its cache of earlier turns has one size, which the plan counts. By default it would take half the
room left. Nothing is written to the disk, where it would keep prompt states that hold a
conversation's tokens.

The 27B model drafts with a second model whose files stand in its own folder, so the plan counts and
fetches them. The others run undrafted here.

It leaves a tenth of a shared memory free by itself, and at least 4 GiB. On a GB10 that is less
than `guide.gb10-memory` keeps, and the plan's own reserve stands before it.
