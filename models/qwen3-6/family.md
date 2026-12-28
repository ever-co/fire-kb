---
id: family.qwen3-6
type: family
title: Qwen3.6
brief: >-
  The April 2026 successor to Qwen3.5 on the same hybrid attention, under Apache-2.0. One model is
  entered: a 35-billion-parameter mixture of experts that reads about 3 billion per token, so it
  stores a medium model and runs at the pace of a small one. It adds the option of keeping earlier
  thinking in the conversation.
aliases: ["Qwen 3.6", "qwen3.6", "Qwen3.6 series"]
slots: [text]
status: active
sources:
  - { url: "https://huggingface.co/api/models/Qwen/Qwen3.6-35B-A3B", read: 2026-11-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.6-35B-A3B/blob/345d467b117d1fd5eda9b879a5988de9ae5f47a7/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.6-35B-A3B/blob/345d467b117d1fd5eda9b879a5988de9ae5f47a7/README.md", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/unsloth/Qwen3.6-35B-A3B-GGUF?blobs=true", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-arch.cpp", read: 2026-11-13 }
reviewed: 2026-11-13

vendor: Alibaba Cloud (Qwen)
licence_class: permissive
architecture:
  attention: hybrid
  note: >-
    Every fourth layer is full attention with a growing cache; the three between are linear
    attention with a fixed state per sequence. Each layer routes among 256 experts.
sizes: [model.qwen3-6-35b-a3b]
capabilities: { tools: true, reasoning: toggle }
---

## Overview

Qwen3.6 was published in April 2026 under Apache-2.0. It keeps the attention layout of Qwen3.5:
groups of three linear-attention layers and one full-attention layer, with the same vocabulary of
248,320 tokens and the same native context of 262,144 tokens.

The one model entered is a mixture of experts. Each of its 40 layers holds 256 experts, and a
token passes through eight of them and one shared expert. The whole model is about 35 billion
parameters; what one token reads is about 3 billion.

## Sizes

| Entry | Layers | Parameters | Kind |
|---|---|---|---|
| 35B-A3B | 40 | 35 billion, 3 active | mixture of experts |

Ten of the 40 layers keep a growing cache, at 20 KiB per token at full precision. Six builds are
pinned, from 13.2 GB to 36.9 GB; the four-bit build is 22.1 GB.

## Strengths

Generation speed follows the bytes read per token, and this model reads less than a tenth of
itself. Where its file fits entirely it is as quick as a small dense model and draws on far more
weights, which makes it a natural default where speed and quality are weighed evenly.

Its expert weights can stay in system memory while attention and the cache sit on a card, so a
card smaller than the file can still serve it. The cache itself is small: 32,768 tokens of context
cost 0.6 GiB.

It can keep the thinking of earlier turns in the conversation, which its publisher recommends for
agent work, and it calls tools.

## Limits

The four-bit file is 22.1 GB. A card of 24 GB holds it with little room for context; a card of
16 GB holds only the smallest build entirely, or runs with experts in system memory.

The publisher ships no GGUF files, so the builds pinned are a community conversion. The engine
maintainers also publish a conversion of this model with fewer rungs; it is not pinned, to keep
one publisher and one consistent ladder per model.

The published model reads images and video; no projector file is pinned, so the family is entered
as text only.

## Notes

The fixed state of the 30 linear-attention layers, 60 MiB per sequence in total, is computed from
the configuration in the way the Qwen3.5 family article describes and has not been confirmed from
an engine log.

The pinned engine build lists the architecture this family's files declare. The first build that
loaded the family was not established, so no "since" entry is recorded.

Speed with the experts in system memory depends on that memory's bandwidth far more than on the
card, and nothing in this knowledge base has measured it yet.
