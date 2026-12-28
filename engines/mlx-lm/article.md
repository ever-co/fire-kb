---
id: engine.mlx-lm
type: engine
title: MLX (mlx-lm)
brief: >-
  Apple's array framework for Apple silicon, with the Python package that runs language models on
  it and a small server that answers the common chat and completion request shapes. It loads a
  model as a folder in the MLX layout and decodes several requests together. A Python program: it
  has no release archive, so Fire cannot install it yet, and this project has not run it.
aliases: ["MLX", "mlx-lm", "mlx_lm", "mlx_lm.server", "MLX LM"]
slots: [text]
status: experimental
licence: { spdx: MIT, boundary: none }
upstream: { repo: ml-explore/mlx-lm, cadence: "a numbered release about every month" }
pin: { version: "0.32.2", pinned: 2026-11-19 }
supply_chain: locked-wheels
# The package also installs on Linux with a CUDA or a processor build of the framework (its
# optional `cuda12`, `cuda13` and `cpu` sets). Only the Apple path is described here: it is what
# the package is written and documented for.
platforms:
  - { os: macos, arch: arm64, backends: [metal] }
formats: [mlx, safetensors]
api:
  openai: [chat, completions, models]
  other: [health]
capabilities:
  tools: true
  vision: none
  batching: continuous
  multi_gpu: none
lifecycle: managed
# No recipe: installing it needs a Python environment, which Fire cannot build from a published
# tool today, and serving it needs a model stored as a folder (specs/K12-mainstream-engines §4,
# D-K12-10, `R-K12-5` to `R-K12-7`). No model entry may name this engine until `serve` is declared.
recipes: []
# A proposal: below the engine Fire serves on a Mac today, on every intent, because nothing of this
# one has been measured, installed or run by this project.
priority:
  - when:
      all:
        - { fact: os.family, eq: macos }
        - { fact: os.arch, eq: arm64 }
        - { fact: summary.best_device_id, ne: cpu }
    intents: { fastest: 60, faster: 60, balanced: 50, smarter: 50, smartest: 50 }
hardening: { self_update: off }
sources:
  - { url: "https://api.github.com/repos/ml-explore/mlx-lm/releases/tags/v0.32.2", read: 2026-11-19 }
  - { url: "https://github.com/ml-explore/mlx-lm/blob/v0.32.2/README.md", read: 2026-11-19 }
  - { url: "https://github.com/ml-explore/mlx-lm/blob/v0.32.2/pyproject.toml", read: 2026-11-19 }
  - { url: "https://github.com/ml-explore/mlx-lm/blob/v0.32.2/mlx_lm/SERVER.md", read: 2026-11-19 }
  - { url: "https://github.com/ml-explore/mlx-lm/blob/v0.32.2/mlx_lm/server.py", read: 2026-11-19 }
  - { url: "https://github.com/ml-explore/mlx-lm/blob/v0.32.2/examples/openai_tool_use.py", read: 2026-11-19 }
  - { url: "https://github.com/ml-explore/mlx-lm/blob/v0.32.2/LICENSE", read: 2026-11-19 }
  # A serving front that can stand before it, and what it ships.
  - { url: "https://api.github.com/repos/jundot/omlx/releases/tags/v0.8.0", read: 2026-11-19 }
  - { url: "https://github.com/jundot/omlx/blob/v0.8.0/README.md", read: 2026-11-19 }
reviewed: 2026-11-19
---

## When to use

On a Mac with Apple silicon, when the model is published in the MLX layout. The framework is
Apple's own and is written for the unified memory of these machines, so the model, its cache and
the graphics processor share one pool with no copy between them.

Its server decodes several requests together: by default up to 32 while generating and 8 while
reading prompts, so a few people or an agent with parallel calls are served from one loaded model.
It can draft tokens ahead with a second, smaller model, and it keeps a cache of earlier prompts.

## When not to use

On anything but Apple silicon. On an Intel Mac there is no path at all.

When the model exists only as a GGUF file: it loads folders in the MLX layout, and converting one
is a step of its own. `engine.llama-cpp` serves GGUF files on the same Mac through Metal.

When the cache has to be quantised to fit: with a quantised cache the server stops decoding
requests together and takes them one at a time.

## Limits

Fire cannot install it yet. It is a Python package with no release archive, and Fire's
environment step cannot be met by a published tool today; `specs/K12-mainstream-engines` §4 says
what is missing. It needs Python 3.11 or newer.

A model is a folder: configuration, tokenizer, chat template and weight files. Fire stores a model
as one file, so no model entry can name a build this engine loads.

The publisher says the server is not for production: it makes only basic security checks, takes
no key, and by default accepts requests from any web origin. A request may also name another
model or an adapter, which the server then loads. Behind Fire it would listen on the loopback
address only, where every program of the machine can still reach it.

A model large against the machine's memory is slow unless the system's limit on wired graphics
memory is raised, which is an administrator's setting; wiring needs macOS 15 or newer.

## Notes

MLX can also be served through a fuller server in front of this
one: oMLX, Apache-2.0, which adds a tiered cache, several models at once, and embedding
and reranking models. Its release 0.8.0 ships Python packages and disk images for macOS 15 and
newer, and no archive Fire can unpack, so it waits on the same requests.

The server's options include the number of requests decoded and read together, the size of the
prompt cache in entries and in bytes, cache quantisation and the position it starts at, and how
many tokens of a prompt are read per step.

Nothing here has run. No machine of this project is a Mac.
