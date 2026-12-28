---
id: engine.vllm
type: engine
title: vLLM
brief: >-
  A serving engine built around decoding many requests together on one card, so the total
  throughput grows with the number of users. Linux only, on NVIDIA cards of compute capability 7.5
  or higher and on some AMD cards through ROCm. It loads a model as a folder of safetensors files
  and takes most of the card's memory when it starts. Its container image can be fetched; this
  project has not run it.
aliases: ["vLLM", "vllm", "vllm serve", "vllm-openai"]
slots: [text, embeddings]
status: experimental
licence: { spdx: Apache-2.0, boundary: none }
upstream: { repo: vllm-project/vllm, cadence: "a minor release about every two weeks" }
pin: { version: "0.34.0", pinned: 2026-11-19 }
supply_chain: image-digest
# The publisher's NVIDIA image is built with CUDA 13, for both processors; its AMD image carries ROCm
# 10. On 64-bit ARM the recipes describe the GB10 alone. Wheels for the processor alone and for Intel
# cards exist and are not described: no variant installs them.
platforms:
  - { os: linux, arch: x86_64, backends: [cuda13, rocm] }
  - { os: linux, arch: arm64, backends: [cuda13] }
formats: [safetensors]
api:
  openai: [chat, completions, responses, embeddings, audio_transcriptions, audio_translations, realtime, models]
  anthropic: [messages]
  other: [rerank, health, metrics]
capabilities:
  tools: true
  structured_output: true
  vision: native
  batching: continuous
  multi_gpu: tensor-parallel
lifecycle: managed
recipes: [install, serve]
# A proposal: below the engine Fire serves on the same machines today on every intent, because
# nothing of this one has been measured or run by this project. Which engine a plan for several
# users should prefer is a ranking Fire does not make yet (`plan.concurrency`), and no model entry
# names this engine.
priority:
  - when:
      all:
        - { fact: os.family, eq: linux }
        - { fact: os.arch, eq: x86_64 }
        - { fact: summary.best_device_id, ne: cpu }
        - { fact: "gpus[best].vendor", in: [nvidia, amd] }
    intents: { fastest: 55, faster: 55, balanced: 50, smarter: 40, smartest: 40 }
  - when:
      all:
        - { fact: os.family, eq: linux }
        - { fact: os.arch, eq: arm64 }
        - { fact: summary.best_device_id, ne: cpu }
        - { fact: "gpus[best].vendor", eq: nvidia }
        - { fact: "gpus[best].compute.cuda_cc", eq: "12.1" }
    intents: { fastest: 55, faster: 55, balanced: 50, smarter: 40, smartest: 40 }
# Usage statistics are ON by default in the publisher's builds: hardware, model architecture and
# settings are reported unless `VLLM_NO_USAGE_STATS` or `DO_NOT_TRACK` is set (docs/usage/
# usage_stats.md). A `serve` for this engine sets both.
hardening: { self_update: off, usage_stats: on, cloud_features: off }
sources:
  - { url: "https://api.github.com/repos/vllm-project/vllm/releases/tags/v0.34.0", read: 2026-11-19 }
  - { url: "https://github.com/vllm-project/vllm/blob/v0.34.0/LICENSE", read: 2026-11-19 }
  - { url: "https://github.com/vllm-project/vllm/blob/v0.34.0/docs/getting_started/installation/gpu.cuda.inc.md", read: 2026-11-19 }
  - { url: "https://github.com/vllm-project/vllm/blob/v0.34.0/docs/getting_started/installation/gpu.rocm.inc.md", read: 2026-11-19 }
  - { url: "https://github.com/vllm-project/vllm/blob/v0.34.0/docs/deployment/docker.md", read: 2026-11-19 }
  - { url: "https://github.com/vllm-project/vllm/blob/v0.34.0/docs/usage/usage_stats.md", read: 2026-11-19 }
  - { url: "https://github.com/vllm-project/vllm/blob/v0.34.0/docs/serving/online_serving/README.md", read: 2026-11-19 }
  - { url: "https://github.com/vllm-project/vllm/blob/v0.34.0/docker/Dockerfile", read: 2026-11-19 }
  - { url: "https://github.com/vllm-project/vllm/blob/v0.34.0/docs/configuration/conserving_memory.md", read: 2026-11-19 }
  - { url: "https://github.com/vllm-project/vllm/blob/v0.34.0/vllm/config/cache.py", read: 2026-11-19 }
  - { url: "https://github.com/vllm-project/vllm/blob/v0.34.0/docs/features/tool_calling.md", read: 2026-11-19 }
  - { url: "https://github.com/vllm-project/vllm/blob/v0.34.0/docs/features/structured_outputs.md", read: 2026-11-19 }
  - { url: "https://github.com/vllm-project/vllm/blob/v0.34.0/docs/features/multimodal_inputs.md", read: 2026-11-19 }
  # On a GB10: the share to set by hand, starts that used up the memory, and who runs this image there.
  - { url: "https://github.com/vllm-project/vllm/blob/v0.34.0/docs/configuration/optimization.md", read: 2026-12-13 }
  - { url: "https://github.com/vllm-project/vllm/issues/56824", read: 2026-12-13 }
  - { url: "https://github.com/NVIDIA/dgx-spark-playbooks/blob/8874c78db44843d7a94fd237f0e9e630294b845b/nvidia/vllm/README.md", read: 2026-12-13 }
  - { url: "https://github.com/vllm-project/recipes/blob/1bea2252c77e7e8effaad2f3d7242f8495391586/models/Qwen/Qwen3.6-35B-A3B.yaml", read: 2026-12-13 }
  # The two images, as the registry states them: the tag's platforms and each platform's manifest.
  - { url: "https://registry-1.docker.io/v2/vllm/vllm-openai/manifests/v0.34.0", read: 2026-11-19 }
  - { url: "https://registry-1.docker.io/v2/vllm/vllm-openai-rocm/manifests/v0.34.0", read: 2026-11-19 }
reviewed: 2026-11-19
---

## When to use

When several people, or an agent with many parallel calls, share one card. It decodes every
waiting request together, step by step, so the tokens produced per second across all of them rise
with the load, where an engine with a fixed number of slots levels off.

On Linux with an NVIDIA card of compute capability 7.5 or higher, the generation that began with
the RTX 20 series, or with one of the AMD cards its ROCm build names, when the model fits the
graphics memory whole.

When the model is published as safetensors. It answers the chat, completion, embedding and
messages request shapes, calls tools and constrains an answer to a schema.

## When not to use

For one user on a card smaller than the model. It is built for a model that fits the graphics
memory whole; `engine.llama-cpp` keeps part of a model in system memory, and reads the GGUF files
this knowledge base pins.

On Windows or macOS. It runs on Linux only.

When the card is shared with other programs. It reserves a set share of the graphics memory when
it starts, 92% of it or more unless told otherwise, whatever the model needs.

When a quick start matters more than speed: it compiles parts of the model on every start unless
its compile cache is kept.

## Limits

It runs as a container image, on a Linux machine that already has a container runtime. Fire installs
no runtime and no toolkit that gives a container the cards. On an AMD card it can be installed and not
served: a container service is not given the card's device nodes yet.

A model is a folder of files here. No curated model names one for this engine yet.

The NVIDIA image is about 10 GB, 11 on 64-bit ARM, and needs driver 580 or newer. The AMD image is
about 9 GB.

On a GB10 its share of the memory is set to 0.5, because the system lives in the same memory. The
share is no limit there: starts went far past it. So the recipe is offered only where 98 GiB are
available, which leaves out the 64 GB machine (`guide.gb10-memory`), and the engine does not try
out its largest image at the start.

It reports usage statistics unless told not to.

## Notes

The AMD cards its ROCm build names are Radeon RX 7900 and RX 9000 cards, Ryzen AI Max and AI 300
processors, and the Instinct MI200, MI300 and MI350.

A minor release appears about every two weeks. The release is pinned, and nothing written for
one is assumed to hold for the next.

A Python environment is the publisher's other way to install it, and is not written:
`specs/K12-mainstream-engines` §4.

Nothing here has run. No machine of this project runs Linux with a card.
