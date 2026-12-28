---
id: model.qwen3-embedding-0-6b
type: model
title: Qwen3 Embedding 0.6B
brief: >-
  A text-embedding model of 0.6 billion parameters from Qwen, multilingual, as the publisher's own
  8-bit GGUF file of 0.64 GB. Planned with a fixed context of 8,192 tokens, the longest input it is
  given; its card allows 32,768.
aliases: ["Qwen3-Embedding-0.6B", "qwen3-embedding:0.6b"]
status: active
sources:
  - { url: "https://huggingface.co/api/models/Qwen/Qwen3-Embedding-0.6B", read: 2026-11-17 }
  - { url: "https://huggingface.co/Qwen/Qwen3-Embedding-0.6B/blob/97b0c614be4d77ee51c0cef4e5f07c00f9eb65b3/config.json", read: 2026-11-17 }
  - { url: "https://huggingface.co/api/models/Qwen/Qwen3-Embedding-0.6B-GGUF?expand[]=gguf", read: 2026-11-17 }
  - { url: "https://huggingface.co/Qwen/Qwen3-Embedding-0.6B-GGUF/blob/370f27d7550e0def9b39c1f16d3fbaa13aa67728/README.md", read: 2026-11-17 }
reviewed: 2026-11-17

family: family.qwen3-embedding
slot: embeddings
hub: { repo: Qwen/Qwen3-Embedding-0.6B, revision: "97b0c614be4d77ee51c0cef4e5f07c00f9eb65b3", created: 2025-06-03 }
licence: { spdx: Apache-2.0, commercial: yes, restricted: none, url: "https://huggingface.co/Qwen/Qwen3-Embedding-0.6B/blob/97b0c614be4d77ee51c0cef4e5f07c00f9eb65b3/LICENSE" }
gated: false
modalities: { input: [text], output: [embedding] }
params: { total_b: 0.596, active_b: 0.596, moe: false }
context: { native: 32768 }
architecture:
  layers: 28
  vocab: 151669
  attention:
    - { type: full, layers: 28, kv_heads: 8, head_dim: 128 }
serving:
  max_input_tokens: 8192
artifacts:
  - { artifact: qwen3-embedding-0-6b.gguf.q8-0, format: gguf, quant: Q8_0, bpw: 8.58, trust: vendor, engines: [engine.llama-cpp] }
quality:
  - { task: retrieval, metric: mteb_multilingual_mean, score: 64.33, source: "https://huggingface.co/Qwen/Qwen3-Embedding-0.6B-GGUF/blob/370f27d7550e0def9b39c1f16d3fbaa13aa67728/README.md", basis: publisher }
size_class: tiny
verified: 2026-11-17
---

## Strengths

It fits a processor and a small card alike: 0.64 GB of weights, 28 layers, eight key-value heads.
The publisher reports a mean of 64.33 over the tasks of its multilingual benchmark.

## Limits

Planned at 8,192 tokens, the longest input this release gives it, so a longer input is refused by
the engine rather than cut. The cache at that length is about 0.9 GiB at full precision.

## Notes

The GGUF file states last-token pooling, which the engine uses when no pooling is given. Its
parameter count, 595,776,512, is the file's own metadata.
