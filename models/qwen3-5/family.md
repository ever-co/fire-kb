---
id: family.qwen3-5
type: family
title: Qwen3.5
brief: >-
  An open-weight family under Apache-2.0 whose layers are mostly linear attention: three layers
  with a small fixed state for every one that keeps a growing cache. A long context therefore costs
  a quarter of what the layer count suggests. Four sizes are entered, from 2 billion parameters to
  a 122-billion mixture-of-experts model, all with tool calling and a thinking mode.
aliases: ["Qwen 3.5", "qwen3.5", "Qwen3.5 series"]
slots: [text]
status: active
sources:
  - { url: "https://huggingface.co/api/models/Qwen/Qwen3.5-2B", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/Qwen/Qwen3.5-4B", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/Qwen/Qwen3.5-9B", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/Qwen/Qwen3.5-122B-A10B", read: 2026-11-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.5-4B/blob/851bf6e806efd8d0a36b00ddf55e13ccb7b8cd0a/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.5-4B/blob/851bf6e806efd8d0a36b00ddf55e13ccb7b8cd0a/README.md", read: 2026-11-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.5-122B-A10B/blob/dc4d348443bc740c68e2d77492492c11606384d5/config.json", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-arch.cpp", read: 2026-11-13 }
reviewed: 2026-11-13

vendor: Alibaba Cloud (Qwen)
licence_class: permissive
architecture:
  attention: hybrid
  note: >-
    Every fourth layer is full attention with a cache that grows with context; the three between
    are linear attention with a fixed state per sequence.
sizes: [model.qwen3-5-2b, model.qwen3-5-4b, model.qwen3-5-9b, model.qwen3-5-122b-a10b]
capabilities: { tools: true, reasoning: toggle }
---

## Overview

Qwen3.5 is an open-weight family published in February 2026 under Apache-2.0. Every member shares
one vocabulary of 248,320 tokens and a native context of 262,144 tokens.

What sets it apart for planning is its attention. The layers come in groups of four: three
linear-attention layers, which carry a fixed-size state however long the conversation, and one
full-attention layer, which keeps the usual cache that grows with every token. Only that fourth
layer counts towards the cache, so the memory a long context needs is a quarter of what the layer
count alone would suggest.

The two later families in this knowledge base, Qwen3.6 and Qwen3.8, are built the same way, and
their quantised files declare the same architecture names as this family's.

## Sizes

| Entry | Layers | Parameters | Kind |
|---|---|---|---|
| 2B | 24 | 2.3 billion | dense |
| 4B | 32 | 4.7 billion | dense |
| 9B | 32 | 9.7 billion | dense |
| 122B-A10B | 48 | 122 billion, 10 active | mixture of experts |

The 4B and 9B models have the same number of layers and the same attention heads; the 9B model is
wider. Their caches therefore cost the same per token, 32 KiB at full precision, while the 9B
weights are twice the size. The 2B model keeps 12 KiB per token and the 122B model 24 KiB.

The dense parameter counts include a vision encoder that the quantised text files do not carry.

## Strengths

The cache is the cheapest of any family of comparable depth, which is what makes long contexts
affordable on small devices: 32,768 tokens cost 1 GiB on the 4B and 9B models.

Every member calls tools and has a thinking mode that can be switched per request. The three larger
entries think by default; the 2B model answers directly by default.

The large member reads about a twelfth of its weights per token, so where its file fits, or where
its expert weights can sit in system memory beside a card, it generates much faster than its size
suggests.

## Limits

The publisher ships no GGUF files, so every build pinned for this family is a community
conversion. That is a weaker origin than the publisher's own files and is marked on each entry.

The publisher advises keeping at least 128,000 tokens of context for the thinking mode. The
planner's minimum contexts are much lower, so a tight machine serves these models with less
context than their publisher recommends.

All four models read images and video in their published form. That needs a projector file beside
the weights; none is pinned, so the family is entered as text only. For the 122B model only the
single-file builds can be pinned, and both are under four bits.

## Notes

The fixed state of the linear-attention layers is not published as a number. It is computed here
from the configuration as value heads times key width times value width times four bytes per
layer, which gives 1 to 4 MiB per layer; the short convolution state beside it is left out. It has
not been confirmed from an engine log.

The pinned engine build lists this family's architecture, in its dense and its mixture-of-experts
form, in its own source. The first build that loaded the family was not established, so no
"since" entry is recorded.

The extended context of about a million tokens that the cards mention is reached by changing the
position scaling. It is recorded on the entries and is not what an engine serves by default.
