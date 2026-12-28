---
id: model.gpt-oss-20b
type: model
title: gpt-oss-20b
brief: >-
  A mixture-of-experts model of about 21 billion parameters that reads 3.6 billion per token and
  was released at four bits: the 12.1 GB file is the model as its publisher evaluated it, not a
  reduced copy. It always reasons before answering, at a depth set per request, and calls tools.
aliases: ["gpt-oss:20b", "gpt oss 20b", "openai gpt-oss-20b"]
status: active
sources:
  - { url: "https://huggingface.co/api/models/openai/gpt-oss-20b", read: 2026-11-13 }
  - { url: "https://huggingface.co/openai/gpt-oss-20b/blob/6cee5e81ee83917806bbde320786a8fb61efebee/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/openai/gpt-oss-20b/blob/6cee5e81ee83917806bbde320786a8fb61efebee/README.md", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/ggml-org/gpt-oss-20b-GGUF?blobs=true", read: 2026-11-13 }
  - { url: "https://arxiv.org/abs/2508.10925", read: 2026-11-15 }
  - { url: "https://huggingface.co/Qwen/Qwen3.5-4B/blob/851bf6e806efd8d0a36b00ddf55e13ccb7b8cd0a/README.md", read: 2026-11-15 }
reviewed: 2026-11-15

family: family.gpt-oss
slot: text
hub: { repo: openai/gpt-oss-20b, revision: "6cee5e81ee83917806bbde320786a8fb61efebee", created: 2025-08-04 }
licence: { spdx: Apache-2.0, commercial: yes, restricted: none, url: "https://huggingface.co/openai/gpt-oss-20b/blob/main/LICENSE" }
gated: false
modalities: { input: [text], output: [text] }
capabilities: { tools: true, reasoning: always, vision: false, structured_output: true }
params: { total_b: 20.91, active_b: 3.6, moe: true }
context: { native: 131072 }
architecture:
  layers: 24
  vocab: 201088
  attention:
    - { type: sliding, layers: 12, kv_heads: 8, head_dim: 64, window: 128 }
    - { type: full, layers: 12, kv_heads: 8, head_dim: 64 }
  expert_layers: 24
artifacts:
  - { artifact: gpt-oss-20b.gguf.mxfp4, format: gguf, quant: MXFP4, bpw: 4.63, trust: maintainer-mirror, engines: [engine.llama-cpp] }
quality:
  - { task: chat, metric: gpqa_diamond, score: 71.5, source: "https://arxiv.org/abs/2508.10925", basis: publisher }
  - { task: coding, metric: livecodebench_v6, score: 74.6, source: "https://huggingface.co/Qwen/Qwen3.5-4B/blob/851bf6e806efd8d0a36b00ddf55e13ccb7b8cd0a/README.md", basis: third_party }
  - { quant: MXFP4, metric: published_score_retention, value: 1.0, source: "https://huggingface.co/openai/gpt-oss-20b/blob/6cee5e81ee83917806bbde320786a8fb61efebee/README.md", basis: publisher }
size_class: moe
intents_hint: [fastest, faster]
verified: 2026-11-13
---

## Strengths

It reads 3.6 of its 21 billion parameters per token, so it generates at about the pace of a small
dense model. Its publisher says it runs within 16 GB of memory, and the one file pinned is
12.1 GB.

There is no better build to look for. The expert weights were trained at four bits and every
score its publisher reports was measured in that form, so this file is the full model.

Its cache is small: twelve layers attend only to the last 128 tokens and twelve keep a cache for
the whole context, 24 KiB per token at full precision. Its whole context of 131,072 tokens costs
3 GiB. Tool calling and schema-constrained answers are among the abilities its publisher lists.

## Limits

There is one build and one size of file, so the planner has nothing to step down to: where
12.1 GB of weights do not fit, the remaining choices are the experts in system memory or another
model.

Reasoning cannot be switched off, only set lower, so every answer spends some tokens thinking
first. The model was trained on its publisher's own conversation format and behaves badly without
it; the engine applies that format from the template in the file.

Its context is half that of the other families here. No score from an independent index was
available for it on the day this entry was written.

## Notes

The layer counts, head sizes, window, expert counts, vocabulary and context limit are read from
the publisher's configuration at the revision named above. The total is the tensor count the model
host reports and the active count is the card's figure.

Every layer carries the expert block, 32 experts with four used per token, which is what
`expert_layers` records. How many bytes of the file are expert weights is not published; it is
read from the file's own tensor list once the file is on disk.

The file is a conversion by the engine's maintainers of the publisher's weights. The publisher's
repository also carries a one-paragraph usage policy beside the licence, which asks for compliance
with applicable law and adds no commercial condition.
