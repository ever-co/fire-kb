---
id: engine.sglang
type: engine
title: SGLang
brief: >-
  A serving engine that decodes many requests together and keeps the beginnings of earlier prompts, which
  suits agents that repeat a long one. Linux only here, on NVIDIA cards of compute capability 7.5 or higher
  and on the GB10. It loads a model as a folder of safetensors files. Its container image can be fetched and
  started; this project has not run it.
aliases: ["SGLang", "sglang", "sglang serve", "sglang.launch_server", "lmsysorg/sglang"]
slots: [text]
status: experimental
licence: { spdx: Apache-2.0, boundary: none }
upstream: { repo: sgl-project/sglang, cadence: "a release about every two weeks; 1.0.0 came a month after the last 0.5" }
pin: { version: "1.0.0", pinned: 2026-12-13 }
supply_chain: image-digest
# The pinned image is built with CUDA 13, for both processors. On 64-bit ARM the recipes describe the GB10
# alone. The publisher also supports AMD, Intel, Apple and other hardware, with other images or from source:
# not described, and no variant installs them.
platforms:
  - { os: linux, arch: x86_64, backends: [cuda13] }
  - { os: linux, arch: arm64, backends: [cuda13] }
formats: [safetensors]
api:
  openai: [chat, completions, responses, embeddings, audio_transcriptions, realtime, models]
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
# A proposal: nothing of this engine has been measured or run by this project. One step below the other engine
# that serves the same folders from a container. That was set while this one's port took no key; it takes one now
# (DECISIONS.md K-77), and a measured run decides the order. No model entry names it, so the numbers rank nothing today.
priority:
  - when:
      all:
        - { fact: os.family, eq: linux }
        - { fact: os.arch, eq: x86_64 }
        - { fact: summary.best_device_id, ne: cpu }
        - { fact: "gpus[best].vendor", eq: nvidia }
    intents: { fastest: 50, faster: 50, balanced: 45, smarter: 35, smartest: 35 }
  - when:
      all:
        - { fact: os.family, eq: linux }
        - { fact: os.arch, eq: arm64 }
        - { fact: summary.best_device_id, ne: cpu }
        - { fact: "gpus[best].vendor", eq: nvidia }
        - { fact: "gpus[best].compute.cuda_cc", eq: "12.1" }
    intents: { fastest: 50, faster: 50, balanced: 45, smarter: 35, smartest: 35 }
# No usage report was found in the source at the pin: what it can send is tracing, to an address it is given,
# and off unless `--enable-trace` is set.
hardening: { self_update: off, usage_stats: off, cloud_features: off }
sources:
  - { url: "https://api.github.com/repos/sgl-project/sglang/releases/tags/v1.0.0", read: 2026-12-13 }
  - { url: "https://api.github.com/repos/sgl-project/sglang/releases?per_page=12", read: 2026-12-13 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/LICENSE", read: 2026-12-13 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/README.md", read: 2026-12-13 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/docs/docs/get-started/install.mdx", read: 2026-12-13 }
  # The commit the image was built from: the tag's file has no runtime image yet.
  - { url: "https://github.com/sgl-project/sglang/blob/ab0e3e13a68280917f0611a4b17638de08155786/docker/Dockerfile", read: 2026-12-13 }
  # The image, as the registry states it: the tag's platforms and each platform's manifest.
  - { url: "https://registry-1.docker.io/v2/lmsysorg/sglang/manifests/v1.0.0-cu130-runtime", read: 2026-12-13 }
  # What starts the server, its flags and their defaults.
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/cli/serve.py", read: 2026-12-13 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/srt/arg_groups/fields/serving.py", read: 2026-12-13 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/srt/arg_groups/fields/schedule.py", read: 2026-12-13 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/srt/arg_groups/fields/observability.py", read: 2026-12-13 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/srt/server_args.py", read: 2026-12-13 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/srt/arg_groups/choices.py", read: 2026-12-13 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/srt/parser/template_detection.py", read: 2026-12-13 }
  # Its routes, what each asks for, and the health answer.
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/srt/entrypoints/http_server.py", read: 2026-12-13 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/srt/utils/auth.py", read: 2026-12-13 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/srt/utils/auth_levels.json", read: 2026-12-13 }
  # Its key: the settings file it is read from, and the line of the log that leaves it out.
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/srt/utils/server_args_config_parser.py", read: 2026-12-14 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/srt/entrypoints/engine.py", read: 2026-12-14 }
  # The memory: the share, what it is a share of, the two pools, and the longest request.
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/srt/arg_groups/memory_hook.py", read: 2026-12-13 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/srt/utils/device.py", read: 2026-12-13 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/srt/mem_cache/kv_cache_configurator.py", read: 2026-12-13 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/srt/managers/tp_worker.py", read: 2026-12-13 }
  # Its features.
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/docs/docs/advanced_features/structured_outputs.mdx", read: 2026-12-13 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/docs/docs/advanced_features/speculative_decoding.mdx", read: 2026-12-13 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/docs/docs/advanced_features/quantization.mdx", read: 2026-12-13 }
  # On a GB10: the publisher's 80 settings, and the machine's maker.
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/docs/cookbook/autoregressive/Qwen/Qwen3.8-27B.mdx", read: 2026-12-13 }
  - { url: "https://github.com/NVIDIA/dgx-spark-playbooks/blob/8874c78db44843d7a94fd237f0e9e630294b845b/nvidia/playbook-sglang/README.md", read: 2026-12-13 }
reviewed: 2026-12-14
---

## When to use

When one machine answers several people, or an agent that sends a long beginning again with every call. It
decodes waiting requests together, and keeps the cache of earlier prompts by their beginnings, so a repeated
beginning is not read twice. Both are on by default.

When the model is published as a folder of safetensors files, in 4-bit, 8-bit or 16-bit weights, and fits the
graphics memory whole.

On a GB10. Its publisher tests recipes on that machine, and the machine's maker has a playbook for it.

## When not to use

For a model larger than the graphics memory, or one that exists only as a GGUF file: `engine.llama-cpp` serves
both.

When a quick start matters. It prepares the model for the card at every start, for minutes.

On Windows, on a Mac, or with another vendor's card: nothing here installs it there.

## Limits

It needs Linux, a container runtime that can give a container the card, and driver 580 or newer. The image is
about 15 GB. Fire installs no runtime.

Its cache has the size of the plan's context, and the requests share it. Where its share of the memory holds
less, it starts and refuses the longer requests. A model with a recurrent state, such as Qwen3.8, also
keeps a pool for that state, which the plan does not count: about 34 GiB for the 27B model in 4 bits on a GB10.

On a GB10 its share is 0.75 of what is available, because the system lives in the same memory. The recipe is
offered there only where 96 GiB are available, so not on the 64 GB machine (`guide.gb10-memory`).

No curated model names a folder for it yet.

## Notes

Release 1.0.0 refuses settings that 0.5 took or ignored. Community recipes were written for 0.5: their
`--disable-cuda-graph`, `--enable-dp-attention` and the parser names `qwen25` and `glm45` stop the start with the name of
the replacement.

It can draft tokens ahead with a model's own head (MTP), with EAGLE-3, or with a separate DFlash or DSpark
folder. All are off here: each takes memory no plan counts, and pays only with a drafter made for the model.

Thinking and tool calls are told apart by the model's chat template. Where it cannot tell, they arrive as plain
text.

Its health route answers 503 until the model is warm, then asks for one token.

Nothing here has run. No machine of this project runs Linux with a card.
