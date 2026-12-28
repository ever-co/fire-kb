---
id: engine.exllamav3
type: engine
title: ExLlamaV3
brief: >-
  A Python library that runs language models on one or a few consumer graphics cards, with a weight format of
  its own, EXL3, whose average number of bits per weight is chosen freely. Linux and Windows on x86-64, NVIDIA
  and AMD. It is a library and no server, and has no prebuilt package for 64-bit ARM: Fire cannot install or
  serve it yet, and this project has not run it.
aliases: ["ExLlamaV3", "exllamav3", "ExLlama", "EXL3", "exl3"]
slots: [text]
status: experimental
licence: { spdx: MIT, boundary: none }
upstream: { repo: turboderp-org/exllamav3, cadence: "a release every few days to two weeks" }
pin: { version: "1.7.3", pinned: 2026-12-13 }
supply_chain: locked-wheels
# What the release's wheels are built for: CUDA 12.8 and 13.2 on both systems, ROCm 10.0 on Linux. There is none
# for 64-bit ARM. A package without its compiled part exists for any system and compiles it at the first import,
# which is a source build: not counted as a platform.
platforms:
  - { os: linux, arch: x86_64, backends: [cuda13, cuda12, rocm] }
  - { os: windows, arch: x86_64, backends: [cuda13, cuda12] }
# EXL3 is the format of its own: a folder of safetensors files with weights this library packs. It also loads
# the ordinary 16-bit folders.
formats: [own, safetensors]
capabilities:
  structured_output: true
  vision: native
  batching: continuous
  moe_offload: true
  multi_gpu: tensor-parallel
lifecycle: managed
# No recipe, no adapter, no pins: DECISIONS.md K-66. It has no routes of its own to state, so no `api` either.
recipes: []
# A proposal. No model entry names this engine, so the numbers rank nothing today.
priority:
  - when:
      all:
        - { fact: os.family, in: [windows, linux] }
        - { fact: os.arch, eq: x86_64 }
        - { fact: summary.best_device_id, ne: cpu }
        - { fact: "gpus[best].vendor", in: [nvidia, amd] }
    intents: { fastest: 40, faster: 40, balanced: 40, smarter: 40, smartest: 40 }
hardening: { self_update: off }
sources:
  - { url: "https://api.github.com/repos/turboderp-org/exllamav3/releases/tags/v1.7.3", read: 2026-12-13 }
  - { url: "https://api.github.com/repos/turboderp-org/exllamav3/releases?per_page=12", read: 2026-12-13 }
  - { url: "https://github.com/turboderp-org/exllamav3/blob/cfb17699ac7a32108e6c60dd87b1c8b38c35e6e2/LICENSE", read: 2026-12-13 }
  - { url: "https://github.com/turboderp-org/exllamav3/blob/cfb17699ac7a32108e6c60dd87b1c8b38c35e6e2/README.md", read: 2026-12-13 }
  - { url: "https://github.com/turboderp-org/exllamav3/blob/cfb17699ac7a32108e6c60dd87b1c8b38c35e6e2/pyproject.toml", read: 2026-12-13 }
  - { url: "https://github.com/turboderp-org/exllamav3/blob/cfb17699ac7a32108e6c60dd87b1c8b38c35e6e2/.github/workflows/build.yml", read: 2026-12-13 }
  # The compiled part, built at the first import where no wheel brings it.
  - { url: "https://github.com/turboderp-org/exllamav3/blob/cfb17699ac7a32108e6c60dd87b1c8b38c35e6e2/exllamav3/ext.py", read: 2026-12-13 }
  # What it loads, and what a conversion makes.
  - { url: "https://github.com/turboderp-org/exllamav3/blob/cfb17699ac7a32108e6c60dd87b1c8b38c35e6e2/exllamav3/modules/linear.py", read: 2026-12-13 }
  - { url: "https://github.com/turboderp-org/exllamav3/blob/cfb17699ac7a32108e6c60dd87b1c8b38c35e6e2/doc/convert.md", read: 2026-12-13 }
  # The licence of the server its publisher recommends. One fact, and nothing else is taken from it.
  - { url: "https://api.github.com/repos/theroyallab/tabbyAPI/license", read: 2026-12-13 }
  # The other engine that reads a model in this format.
  - { url: "https://github.com/ashhart/TensorFold/blob/4781e2836f6fe6b01ac423480585fc4cad151317/docs/supported-models.md", read: 2026-12-13 }
reviewed: 2026-12-13
---

## When to use

Not through Fire yet. This entry is here so that a question about EXL3 models has an answer.

The library's case is a model that fits one consumer card only at an unusual size. EXL3 takes an average number
of bits per weight, whole or not, so a build can be made to fill the card. It also decodes requests together,
reads images with many models, splits a model over cards, and can keep a mixture of experts partly in system
memory.

## When not to use

When a model has to be served today: `engine.llama-cpp` serves GGUF files at many sizes on the same cards, and
`engine.vllm` and `engine.sglang` load folders.

On a GB10 or any other 64-bit ARM machine: no prebuilt package exists. `engine.tensorfold` lists one model in
this format, as an experiment and over two linked machines.

On a Mac, on the processor alone, on NVIDIA cards older than compute capability 7.5, and on AMD's data-centre
cards: it has no path there.

## Limits

Fire cannot install it. It is a Python package beside a PyTorch build that has to match the wheel by version and
by CUDA or ROCm. Fire builds no Python environment yet (`specs/K12-mainstream-engines` §4), and there is no
container image of the publisher's to use in its place.

Fire could not serve through it either. The library has no server. The one its publisher recommends is a
separate project under AGPL-3.0, which this knowledge base does not bundle.

On 64-bit ARM its compiled part would be built on the machine with a compiler and the CUDA toolkit. Fire builds
no engine from source.

No model entry can name an EXL3 build: neither the list of formats nor the quantisation ladder has a word for it.

## Notes

It needs Python 3.10 or newer, PyTorch 2.6 or newer, and CUDA 12.4 or ROCm 10. The release carries wheels of 138
to 190 MB for CUDA and about 98 MB for ROCm, each for one Python and one PyTorch version. All have a published
digest.

What would change this entry: a Python environment built from a lock, a server under a licence that can be
shipped, and for a GB10 a published ARM wheel.

Nothing here has run. No machine of this project has a card it supports.
