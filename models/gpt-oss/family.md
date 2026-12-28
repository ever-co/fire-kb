---
id: family.gpt-oss
type: family
title: gpt-oss
brief: >-
  OpenAI's open-weight pair from August 2025 under Apache-2.0: two mixture-of-experts models
  released at four bits, so the four-bit file is the full model and there is nothing larger to
  prefer. Half the layers attend to the last 128 tokens only. Both always reason before answering,
  at a depth set per request, and call tools.
aliases: ["gpt-oss", "gpt oss", "openai open weights"]
slots: [text]
status: active
sources:
  - { url: "https://huggingface.co/api/models/openai/gpt-oss-20b", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/openai/gpt-oss-120b", read: 2026-11-13 }
  - { url: "https://huggingface.co/openai/gpt-oss-20b/blob/6cee5e81ee83917806bbde320786a8fb61efebee/README.md", read: 2026-11-13 }
  - { url: "https://huggingface.co/openai/gpt-oss-20b/blob/6cee5e81ee83917806bbde320786a8fb61efebee/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/openai/gpt-oss-120b/blob/b5c939de8f754692c1647ca79fbf85e8c1e70f8a/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/openai/gpt-oss-20b/blob/6cee5e81ee83917806bbde320786a8fb61efebee/USAGE_POLICY", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-arch.cpp", read: 2026-11-13 }
reviewed: 2026-11-13

vendor: OpenAI
licence_class: permissive
architecture:
  attention: sliding
  note: >-
    Layers alternate between a sliding window of 128 tokens and full attention, so half of them
    keep a cache that grows with context. Every layer routes among experts.
sizes: [model.gpt-oss-20b, model.gpt-oss-120b]
capabilities: { tools: true, reasoning: always, structured_output: true }
---

## Overview

gpt-oss is a pair of open-weight models published by OpenAI in August 2025 under Apache-2.0. Both
are mixtures of experts with a vocabulary of 201,088 tokens and a context of 131,072 tokens.

Two things matter for planning. The expert weights were trained at four bits, so the four-bit file
is the model its publisher evaluated and not a reduced copy of something larger. And the layers
alternate: one attends to a window of the last 128 tokens, the next to the whole context, so only
half of them keep a cache that grows.

## Sizes

| Entry | Layers | Parameters | Experts per layer | File |
|---|---|---|---|---|
| 20b | 24 | 21 billion, 3.6 active | 32, four used | 12.1 GB |
| 120b | 36 | 117 billion, 5.1 active | 128, four used | 63.4 GB |

The growing cache costs 24 KiB per token on the smaller model and 36 KiB on the larger, at full
precision. The windowed layers add a few mebibytes and no more.

## Strengths

Each model reads a small part of itself per token, so generation speed is that of a model of 4 to
5 billion parameters wherever the file fits. The publisher says the smaller model runs within
16 GB of memory and the larger fits a single 80 GB card.

Because the release is already at four bits, there is no question of which build to take and no
quality lost to a later conversion of the expert weights.

Both call tools and can constrain an answer to a schema, by their publisher's account, and the
depth of reasoning can be set to low, medium or high per request.

## Limits

One build per model is all there is. The planner cannot step down a rung when the file does not
fit, so the alternatives are the experts in system memory or a different model.

Reasoning cannot be switched off. The models were trained on their publisher's own conversation
format and do not work correctly without it; an engine applies it from the template in the file.

The context is half that of the other families entered here. The one independent score available,
for the larger model, is low on an index that weighs long agentic tasks heavily, and the smaller
model has none.

## Notes

The files pinned are conversions by the engine's maintainers of the publisher's weights, since the
publisher's own repositories hold a different format. They are marked as a maintainer mirror on
each entry.

Beside the licence, each repository carries a one-paragraph usage policy asking for compliance
with applicable law. It adds no commercial condition, so the family is entered as permissive with
nothing to accept before a download.

The pinned engine build lists the architecture these files declare. The first build that loaded
the family was not established, so no "since" entry is recorded.
