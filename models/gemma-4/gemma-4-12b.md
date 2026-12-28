---
id: model.gemma-4-12b
type: model
title: Gemma 4 12B
brief: >-
  A dense model of about 12 billion parameters whose publisher ships its own four-bit build,
  trained to be run at four bits: 7.0 GB. Most of its layers look at the last 1,024 tokens only, so
  its cache barely grows with context. Thinking on request, tool calling.
aliases: ["gemma-4-12B-it", "Gemma 4 12B Unified", "gemma4:12b"]
status: active
sources:
  - { url: "https://huggingface.co/api/models/google/gemma-4-12B-it", read: 2026-11-13 }
  - { url: "https://huggingface.co/google/gemma-4-12B-it/blob/43c9d014b231474fa7212dbb48a762566c2b255d/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/google/gemma-4-12B-it/blob/43c9d014b231474fa7212dbb48a762566c2b255d/README.md", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/google/gemma-4-12B-it-qat-q4_0-gguf?blobs=true", read: 2026-11-13 }
  - { url: "https://huggingface.co/google/gemma-4-12B-it-qat-q4_0-gguf/blob/29d097773436b69ff9feafd636ab4cf873786537/README.md", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/ggml-org/gemma-4-12B-it-GGUF?blobs=true", read: 2026-11-13 }
reviewed: 2026-11-15

family: family.gemma-4
slot: text
hub: { repo: google/gemma-4-12B-it, revision: "43c9d014b231474fa7212dbb48a762566c2b255d", created: 2026-05-23 }
licence: { spdx: Apache-2.0, commercial: yes, restricted: none, url: "https://ai.google.dev/gemma/docs/gemma_4_license" }
gated: false
modalities: { input: [text], output: [text] }
capabilities: { tools: true, reasoning: toggle, vision: false, audio: false }
params: { total_b: 11.96, active_b: 11.96, moe: false }
context: { native: 262144 }
architecture:
  layers: 48
  vocab: 262144
  attention:
    - { type: sliding, layers: 40, kv_heads: 8, head_dim: 256, window: 1024 }
    - { type: full, layers: 8, kv_heads: 1, head_dim: 512 }
artifacts:
  - { artifact: gemma-4-12b.gguf.q8-0, format: gguf, quant: Q8_0, bpw: 8.51, trust: maintainer-mirror, engines: [engine.llama-cpp] }
  - { artifact: gemma-4-12b.gguf.qat-q4-0, format: gguf, quant: QAT-Q4_0, bpw: 4.69, trust: vendor, engines: [engine.llama-cpp] }
quality:
  - { task: chat, metric: gpqa_diamond, score: 78.8, source: "https://huggingface.co/google/gemma-4-12B-it/blob/43c9d014b231474fa7212dbb48a762566c2b255d/README.md", basis: publisher }
  - { task: coding, metric: livecodebench_v6, score: 72.0, source: "https://huggingface.co/google/gemma-4-12B-it/blob/43c9d014b231474fa7212dbb48a762566c2b255d/README.md", basis: publisher }
  - { quant: QAT-Q4_0, metric: published_score_retention, value: null, source: "https://huggingface.co/google/gemma-4-12B-it-qat-q4_0-gguf/blob/29d097773436b69ff9feafd636ab4cf873786537/README.md", basis: publisher }
size_class: small
intents_hint: [balanced, smarter]
verified: 2026-11-13
---

## Strengths

Its four-bit build comes from the publisher and was trained for four bits, which the publisher
says keeps quality close to the unquantised model. It is the build to prefer. At 7.0 GB it fits a
card of 12 GB with a long context and is a little too large for a card of 8 GB once this knowledge
base's margins are taken off.

Forty of its 48 layers attend only to the last 1,024 tokens, so their cache stops growing after
that: about 0.3 GiB in total at full precision. Only eight layers keep a cache for the whole
context, and each of those keeps a single head.

The publisher lists tool calling among its abilities, and thinking is switched on per
conversation rather than being the default.

## Limits

Only two rungs are pinned: the publisher's four-bit build and an eight-bit build of 12.7 GB from
the engine maintainers' conversions. There is nothing in between and nothing below.

The publisher's model also takes images and audio. That needs a projector file, none is pinned,
and so this entry is text only.

The eight full-attention layers store keys and values as one tensor, by the publisher's account.
A layer entry cannot say that, so the planner counts them as two and over-states the growing part
of this model's cache by up to a factor of two: about 0.25 GiB too much at 32,768 tokens. No score
from an independent index was available on the day this entry was written.

## Notes

The layer counts, head sizes, window, vocabulary and context limit are read from the publisher's
configuration at the revision named above; the card rounds the context to 256K tokens. The
parameter count is the tensor total the model host reports.

The label `QAT-Q4_0` is this knowledge base's name for the publisher's build: the file is stored
in the plain four-bit type, and the prefix records that the weights were trained for it. A plain
four-bit conversion of the ordinary weights is a different, weaker thing and is not pinned.

The eight-bit build is converted from the ordinary weights, not from the four-bit-trained ones.
