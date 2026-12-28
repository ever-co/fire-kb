---
id: model.gemma-4-26b-a4b
type: model
title: Gemma 4 26B-A4B
brief: >-
  A mixture-of-experts model of 25.2 billion parameters that reads 3.8 billion per token. Its
  publisher ships a four-bit build trained for four bits, 14.4 GB, which a card of 24 GB holds
  with a long context. Most layers look at the last 1,024 tokens only. Thinking on request, tool
  calling.
aliases: ["gemma-4-26B-A4B-it", "Gemma 4 26B A4B", "gemma4:26b"]
status: active
sources:
  - { url: "https://huggingface.co/api/models/google/gemma-4-26B-A4B-it", read: 2026-11-13 }
  - { url: "https://huggingface.co/google/gemma-4-26B-A4B-it/blob/4d7ae4984b7db7de8f8457170b3f1a419ee76d52/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/google/gemma-4-26B-A4B-it/blob/4d7ae4984b7db7de8f8457170b3f1a419ee76d52/README.md", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/google/gemma-4-26B-A4B-it-qat-q4_0-gguf?blobs=true", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/ggml-org/gemma-4-26B-A4B-it-GGUF?blobs=true", read: 2026-11-13 }
  - { url: "https://huggingface.co/google/gemma-4-26B-A4B-it-qat-q4_0-gguf/blob/d1c082be9cf3c8a514acf63b8761f4b41935842e/README.md", read: 2026-11-15 }
reviewed: 2026-11-15

family: family.gemma-4
slot: text
hub: { repo: google/gemma-4-26B-A4B-it, revision: "4d7ae4984b7db7de8f8457170b3f1a419ee76d52", created: 2026-03-11 }
licence: { spdx: Apache-2.0, commercial: yes, restricted: none, url: "https://ai.google.dev/gemma/docs/gemma_4_license" }
gated: false
modalities: { input: [text], output: [text] }
capabilities: { tools: true, reasoning: toggle, vision: false }
params: { total_b: 25.2, active_b: 3.8, moe: true }
context: { native: 262144 }
architecture:
  layers: 30
  vocab: 262144
  attention:
    - { type: sliding, layers: 25, kv_heads: 8, head_dim: 256, window: 1024 }
    - { type: full, layers: 5, kv_heads: 2, head_dim: 512 }
  expert_layers: 30
artifacts:
  - { artifact: gemma-4-26b-a4b.gguf.q8-0, format: gguf, quant: Q8_0, bpw: 8.52, trust: maintainer-mirror, engines: [engine.llama-cpp] }
  - { artifact: gemma-4-26b-a4b.gguf.qat-q4-0, format: gguf, quant: QAT-Q4_0, bpw: 4.58, trust: vendor, engines: [engine.llama-cpp] }
quality:
  - { task: chat, metric: gpqa_diamond, score: 82.3, source: "https://huggingface.co/google/gemma-4-26B-A4B-it/blob/4d7ae4984b7db7de8f8457170b3f1a419ee76d52/README.md", basis: publisher }
  - { task: coding, metric: livecodebench_v6, score: 77.1, source: "https://huggingface.co/google/gemma-4-26B-A4B-it/blob/4d7ae4984b7db7de8f8457170b3f1a419ee76d52/README.md", basis: publisher }
  - { quant: QAT-Q4_0, metric: published_score_retention, value: null, source: "https://huggingface.co/google/gemma-4-26B-A4B-it-qat-q4_0-gguf/blob/d1c082be9cf3c8a514acf63b8761f4b41935842e/README.md", basis: publisher }
size_class: moe
intents_hint: [faster, balanced]
verified: 2026-11-13
---

## Strengths

It reads 3.8 of its 25.2 billion parameters per token, so where the whole file fits it generates
at about the pace of a four-billion-parameter model. The publisher's own four-bit build is
14.4 GB: a card of 24 GB holds it with a long context, and a card of 16 GB falls just short once
this knowledge base's margins are taken off.

That build was trained for four bits, which the publisher says keeps quality close to the
unquantised model, so it is the one to prefer.

Twenty-five of its 30 layers attend only to the last 1,024 tokens, so their cache stops growing
after that, at about 0.2 GiB in total. Five layers keep a cache for the whole context. Each layer
routes among 128 experts and uses eight per token.

## Limits

Only two rungs are pinned: the publisher's four-bit build and an eight-bit build of 26.9 GB from
the engine maintainers' conversions, which needs a card of 32 GB or unified memory.

The publisher's model also takes images; no projector file is pinned, so this entry is text only.

The five full-attention layers store keys and values as one tensor, by the publisher's account. A
layer entry cannot say that, so the planner over-states the growing part of the cache by up to a
factor of two: about 0.3 GiB too much at 32,768 tokens. No score from an independent index was
available on the day this entry was written.

## Notes

The layer counts, head sizes, window, expert counts, vocabulary and context limit are read from
the publisher's configuration at the revision named above; the card rounds the context to 256K
tokens. Total and active parameters are the card's figures.

The configuration switches the expert block on for the whole stack, which is what `expert_layers`
records. How many bytes of each file are expert weights is not published; it is read from the
file's own tensor list once the file is on disk.

The label `QAT-Q4_0` is this knowledge base's name for the publisher's build, as in the 12B
entry. The eight-bit build is converted from the ordinary weights.
