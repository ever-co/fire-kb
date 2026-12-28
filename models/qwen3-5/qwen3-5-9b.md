---
id: model.qwen3-5-9b
type: model
title: Qwen3.5 9B
brief: >-
  The nine-billion-parameter member: thinking by default, tool calling, 5.7 GB at four bits and
  9.5 GB at eight. It has the same layer layout as the 4B model with wider layers, so its cache
  costs the same 32 KiB per token while its weights are twice the size.
aliases: ["Qwen3.5-9B", "qwen 3.5 9b", "qwen3.5:9b"]
status: active
sources:
  - { url: "https://huggingface.co/api/models/Qwen/Qwen3.5-9B", read: 2026-11-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.5-9B/blob/c202236235762e1c871ad0ccb60c8ee5ba337b9a/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.5-9B/blob/c202236235762e1c871ad0ccb60c8ee5ba337b9a/README.md", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/unsloth/Qwen3.5-9B-GGUF?blobs=true", read: 2026-11-13 }
reviewed: 2026-11-15

family: family.qwen3-5
slot: text
hub: { repo: Qwen/Qwen3.5-9B, revision: "c202236235762e1c871ad0ccb60c8ee5ba337b9a", created: 2026-02-27 }
licence: { spdx: Apache-2.0, commercial: yes, restricted: none, url: "https://huggingface.co/Qwen/Qwen3.5-9B/blob/main/LICENSE" }
gated: false
modalities: { input: [text], output: [text] }
capabilities: { tools: true, reasoning: toggle, vision: false }
params: { total_b: 9.65, active_b: 9.65, moe: false }
context: { native: 262144, extended: 1010000 }
architecture:
  layers: 32
  vocab: 248320
  attention:
    - { type: full, layers: 8, kv_heads: 4, head_dim: 256 }
    - { type: linear, layers: 24, state_bytes_per_seq: 50331648 }
artifacts:
  - { artifact: qwen3-5-9b.gguf.q8-0, format: gguf, quant: Q8_0, bpw: 8.51, trust: community, engines: [engine.llama-cpp] }
  - { artifact: qwen3-5-9b.gguf.q6-k, format: gguf, quant: Q6_K, bpw: 6.66, trust: community, engines: [engine.llama-cpp] }
  - { artifact: qwen3-5-9b.gguf.q5-k-m, format: gguf, quant: Q5_K_M, bpw: 5.88, trust: community, engines: [engine.llama-cpp] }
  - { artifact: qwen3-5-9b.gguf.q4-k-m, format: gguf, quant: Q4_K_M, bpw: 5.08, trust: community, engines: [engine.llama-cpp] }
quality:
  - { task: chat, metric: gpqa_diamond, score: 81.7, source: "https://huggingface.co/Qwen/Qwen3.5-9B/blob/c202236235762e1c871ad0ccb60c8ee5ba337b9a/README.md", basis: publisher }
  - { task: coding, metric: livecodebench_v6, score: 65.6, source: "https://huggingface.co/Qwen/Qwen3.5-9B/blob/c202236235762e1c871ad0ccb60c8ee5ba337b9a/README.md", basis: publisher }
size_class: small
intents_hint: [faster, balanced]
verified: 2026-11-13
---

## Strengths

It is the natural choice for a card of 12 GB and for a processor-only machine with 16 GB or more.
The four-bit file is 5.7 GB and the six-bit file 7.5 GB. On a card of 8 GB the four-bit weights
alone take 5.3 GiB, which leaves room for a short context at most.

Its cache is cheap for its size. Only eight of 32 layers keep one that grows, at 32 KiB per token,
so 32,768 tokens of context cost 1 GiB at full precision and about half that with the cache
quantised to eight bits.

It thinks before answering by default, the thinking can be switched off per request, and its
publisher lists tool calling among its abilities.

## Limits

No score from an independent index was available for it on the day this entry was written, so it
is ranked without one and its place among models of similar size from other families is not
settled here.

Its publisher advises at least 128,000 tokens of context for the thinking mode. On a small card
the planner will serve far less than that.

The publisher's model also reads images and video; no projector file is pinned, so this entry is
text only. The quantised files are a community conversion, and nothing below four bits is offered
for a model of this size.

## Notes

The layer counts, head sizes, vocabulary and both context limits are read from the publisher's
configuration and model card at the revision named above.

The parameter count is the tensor total the model host reports, vision encoder included; the text
weights in a quantised file count about 9.0 billion. The 48 MiB of fixed state for the 24
linear-attention layers is computed from the configuration, not published or measured. Bits per
weight are each file's size over the parameter count in its own metadata.
