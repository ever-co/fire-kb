---
id: family.qwen3-8
type: family
title: Qwen3.8
brief: >-
  The August 2026 family on the same hybrid attention as Qwen3.5, under Apache-2.0 for the model
  entered here: a dense 28-billion-parameter model that thinks by default at an adjustable depth.
  Its 64 layers keep a growing cache in only 16, so a long context costs a quarter of what a
  model of that depth usually asks.
aliases: ["Qwen 3.8", "qwen3.8", "Qwen3.8 series"]
slots: [text]
status: active
sources:
  - { url: "https://huggingface.co/api/models/Qwen/Qwen3.8-27B", read: 2026-11-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.8-27B/blob/37561816e66b5b9153b1b64c10968c18c1e6f4a0/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.8-27B/blob/37561816e66b5b9153b1b64c10968c18c1e6f4a0/README.md", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/unsloth/Qwen3.8-27B-GGUF?blobs=true", read: 2026-11-13 }
  - { url: "https://artificialanalysis.ai/models/qwen3-8-27b", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-arch.cpp", read: 2026-11-13 }
reviewed: 2026-11-13

vendor: Alibaba Cloud (Qwen)
licence_class: permissive
architecture:
  attention: hybrid
  note: >-
    Every fourth layer is full attention with a growing cache; the three between are linear
    attention with a fixed state per sequence.
sizes: [model.qwen3-8-27b]
capabilities: { tools: true, reasoning: toggle }
---

## Overview

Qwen3.8 was published in August 2026. The model entered here is under Apache-2.0 and is built on
the attention layout of Qwen3.5: groups of three linear-attention layers and one full-attention
layer, the same vocabulary of 248,320 tokens and the same native context of 262,144 tokens.

It is a dense model, so every parameter is read for every token. That makes it slower per token
than a mixture-of-experts model of similar size on disk.

## Sizes

| Entry | Layers | Parameters | Kind |
|---|---|---|---|
| 27B | 64 | 27.8 billion | dense |

Sixteen of the 64 layers keep a growing cache, at 64 KiB per token at full precision. Six builds
are pinned, from 10.9 GB to 29.1 GB; the four-bit build is 16.6 GB.

## Strengths

It carries the higher of the two independent scores in this knowledge base: 20 points on an index
whose median for comparable models is 8.

Its cache is a quarter of what its depth suggests, so 65,536 tokens of context cost 4 GiB at full
precision and about half that with the cache at eight bits. That is the difference between a
24 GB card holding a long context beside the four-bit file and not holding it.

Thinking is on by default, its depth can be set per request, and earlier thinking is kept in the
conversation unless that is switched off. The model calls tools.

## Limits

It is the slowest entry per token on any given device, because it is the largest dense one.

The licence recorded is that of the one model entered. Nothing here says the whole family shares
it, and a different member would need its own entry and its own licence check.

The publisher ships no GGUF files, so the builds pinned are a community conversion. The published
model reads images and video; no projector file is pinned, so the family is entered as text only.

## Notes

The fixed state of the 48 linear-attention layers, 144 MiB per sequence in total, is computed from
the configuration in the way the Qwen3.5 family article describes and has not been confirmed from
an engine log.

The independent score was measured with thinking at its deepest setting. Lower settings are listed
separately by that index and would score and run differently.

The pinned engine build lists the architecture this family's files declare. The first build that
loaded the family was not established, so no "since" entry is recorded.
