---
id: engine.tei
type: engine
title: Text Embeddings Inference (TEI)
brief: >-
  A small server from Hugging Face for embedding and reranking models. It loads a model folder of
  safetensors or ONNX files, batches requests by token count, and answers the common embedding
  request shape and a rerank route. Published as container images for the processor and for
  NVIDIA cards. Its images can be fetched on Linux; this project has not run it.
aliases: ["TEI", "text-embeddings-inference", "text-embeddings-router", "Text Embeddings Inference"]
slots: [embeddings, rerank]
status: experimental
licence: { spdx: Apache-2.0, boundary: none }
upstream: { repo: huggingface/text-embeddings-inference, cadence: "a release every month or two" }
pin: { version: "1.9.4", pinned: 2026-11-19 }
supply_chain: image-digest
# The NVIDIA image is built on CUDA 12.9. A build for Apple silicon through Metal exists as a
# source build and through a package manager, and no variant installs it.
platforms:
  - { os: linux, arch: x86_64, backends: [cuda12, cpu] }
formats: [safetensors, onnx]
api:
  openai: [embeddings]
  other: [rerank, health, metrics]
capabilities:
  batching: continuous
  multi_gpu: none
lifecycle: managed
recipes: [install, serve]
# A proposal: below the engine Fire serves embeddings with today, because nothing of this one has
# been measured or run by this project, and no model entry names it.
priority:
  - when:
      all:
        - { fact: os.family, eq: linux }
        - { fact: os.arch, eq: x86_64 }
    intents: { fastest: 50, faster: 50, balanced: 45, smarter: 45, smartest: 45 }
hardening: { self_update: off }
sources:
  - { url: "https://api.github.com/repos/huggingface/text-embeddings-inference/releases/tags/v1.9.4", read: 2026-11-19 }
  - { url: "https://github.com/huggingface/text-embeddings-inference/blob/v1.9.4/README.md", read: 2026-11-19 }
  - { url: "https://github.com/huggingface/text-embeddings-inference/blob/v1.9.4/LICENSE", read: 2026-11-19 }
  - { url: "https://github.com/huggingface/text-embeddings-inference/blob/v1.9.4/Dockerfile", read: 2026-11-19 }
  - { url: "https://github.com/huggingface/text-embeddings-inference/blob/v1.9.4/Dockerfile-cuda-all", read: 2026-11-19 }
  # The two images, as the registry states them.
  - { url: "https://ghcr.io/v2/huggingface/text-embeddings-inference/manifests/cpu-1.9.4", read: 2026-11-19 }
  - { url: "https://ghcr.io/v2/huggingface/text-embeddings-inference/manifests/cuda-1.9.4", read: 2026-11-19 }
reviewed: 2026-11-19
---

## When to use

When embeddings or reranking are a workload of their own: a search index being built, or many
documents scored per question. It is written for those two model types and nothing else, starts
quickly, and batches waiting requests together by their token count.

When the embedding model is published as safetensors or ONNX and not as GGUF. It reads the folder
a model's publisher saved, with its pooling configuration, so no conversion is needed.

On Linux with an NVIDIA card from the RTX 20 generation on, or on the processor alone, where a
container runtime is already installed.

## When not to use

When one embedding model beside a chat model is all that is needed. `engine.llama-cpp` already
serves embeddings from a GGUF file on every system, with no container.

On Windows or macOS through Fire: it is offered as a container, and Fire starts containers on
Linux only. On AMD and Intel cards it has no path.

## Limits

Only `install` is written. A model here is a folder, and Fire stores a model as one file, so no
model entry can name a build it loads and nothing is served through it.

The NVIDIA image does not support cards older than compute capability 7.5, and its publisher
calls the builds for the oldest and the newest generations it covers experimental.

Left to itself the server fetches a model from the model host by name when it starts. Behind Fire
it is given a folder Fire pinned, and no network.

## Notes

Its own routes are `/embed` and `/rerank`; the common embedding shape is answered beside them.
Only that shape is in the adapter. Fire's rerank route and this server's differ in their bodies,
and the mapping is not written.

The processor image is about 240 MB and the NVIDIA image about 3.1 GB, each pinned by the
registry's digest for Linux on x86-64.

Nothing here has run. No machine of this project runs Linux with a container runtime.
