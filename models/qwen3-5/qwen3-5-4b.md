---
id: model.qwen3-5-4b
type: model
title: Qwen3.5 4B
brief: >-
  A four-billion-parameter model that thinks before it answers unless told not to, and calls tools.
  2.7 GB at four bits, 4.5 GB at eight. Its four-bit file is the one the default local setup brain
  already uses, so a machine that has that brain has this model without another download.
aliases: ["Qwen3.5-4B", "qwen 3.5 4b", "qwen3.5:4b"]
status: active
sources:
  - { url: "https://huggingface.co/api/models/Qwen/Qwen3.5-4B", read: 2026-11-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.5-4B/blob/851bf6e806efd8d0a36b00ddf55e13ccb7b8cd0a/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.5-4B/blob/851bf6e806efd8d0a36b00ddf55e13ccb7b8cd0a/README.md", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/unsloth/Qwen3.5-4B-GGUF?blobs=true", read: 2026-11-13 }
reviewed: 2026-11-15

family: family.qwen3-5
slot: text
hub: { repo: Qwen/Qwen3.5-4B, revision: "851bf6e806efd8d0a36b00ddf55e13ccb7b8cd0a", created: 2026-02-27 }
licence: { spdx: Apache-2.0, commercial: yes, restricted: none, url: "https://huggingface.co/Qwen/Qwen3.5-4B/blob/main/LICENSE" }
gated: false
modalities: { input: [text], output: [text] }
capabilities: { tools: true, reasoning: toggle, vision: false }
params: { total_b: 4.66, active_b: 4.66, moe: false }
context: { native: 262144, extended: 1010000 }
architecture:
  layers: 32
  vocab: 248320
  attention:
    - { type: full, layers: 8, kv_heads: 4, head_dim: 256 }
    - { type: linear, layers: 24, state_bytes_per_seq: 50331648 }
artifacts:
  - { artifact: qwen3-5-4b.gguf.q8-0, format: gguf, quant: Q8_0, bpw: 8.53, trust: community, engines: [engine.llama-cpp] }
  - { artifact: qwen3-5-4b.gguf.q6-k, format: gguf, quant: Q6_K, bpw: 6.71, trust: community, engines: [engine.llama-cpp] }
  - { artifact: qwen3-5-4b.gguf.q5-k-m, format: gguf, quant: Q5_K_M, bpw: 5.98, trust: community, engines: [engine.llama-cpp] }
  - { artifact: qwen3-5-4b.gguf.q4-k-m, format: gguf, quant: Q4_K_M, bpw: 5.21, trust: community, engines: [engine.llama-cpp] }
quality:
  - { task: chat, metric: gpqa_diamond, score: 76.2, source: "https://huggingface.co/Qwen/Qwen3.5-4B/blob/851bf6e806efd8d0a36b00ddf55e13ccb7b8cd0a/README.md", basis: publisher }
  - { task: coding, metric: livecodebench_v6, score: 55.8, source: "https://huggingface.co/Qwen/Qwen3.5-4B/blob/851bf6e806efd8d0a36b00ddf55e13ccb7b8cd0a/README.md", basis: publisher }
size_class: tiny
intents_hint: [fastest, faster]
verified: 2026-11-13
---

## Strengths

It is the small model worth having when the machine can afford one step above the smallest. The
four-bit file is 2.7 GB and the eight-bit file 4.5 GB, so even the eight-bit build fits a card of
8 GB with a working context.

Its four-bit build is the same file the default local setup brain runs on. Fire stores files by
their digest, so choosing this model on a machine that already has that brain downloads nothing.

It thinks before answering by default and the thinking can be switched off per request. Eight of
its 32 layers keep a growing cache, 32 KiB per token at full precision: 32,768 tokens of context
cost 1 GiB.

## Limits

It is still a small model. No score from an independent index was available for it on the day this
entry was written, so it is ranked without one.

Its publisher advises keeping at least 128,000 tokens of context for the thinking mode to work as
intended. The planner's minimum contexts are far below that, so on a tight machine this model may
be served with less context than its publisher recommends.

The publisher's model also reads images and video; no projector file is pinned, so this entry is
text only. The quantised files are a community conversion, and nothing below four bits is
offered.

## Notes

The layer counts, head sizes, vocabulary and both context limits are read from the publisher's
configuration and model card at the revision named above. The extended limit is reached by
changing the position scaling and is not what the engine serves by default.

The parameter count is the tensor total the model host reports, vision encoder included; the text
weights in a quantised file count about 4.2 billion. The 48 MiB of fixed state for the 24
linear-attention layers is computed from the configuration, not published or measured. Bits per
weight are each file's size over the parameter count in its own metadata, which is why a four-bit
label reads 5.2 here: the large vocabulary table is kept at higher precision.
