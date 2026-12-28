---
id: model.gpt-oss-120b
type: model
title: gpt-oss-120b
brief: >-
  A mixture-of-experts model of about 117 billion parameters that reads 5.1 billion per token and
  was released at four bits: the 63.4 GB file is the full model. Entered for machines with 96 GB
  or more of unified memory, or a card beside a great deal of system memory. It always reasons.
aliases: ["gpt-oss:120b", "gpt oss 120b", "openai gpt-oss-120b"]
status: active
sources:
  - { url: "https://huggingface.co/api/models/openai/gpt-oss-120b", read: 2026-11-13 }
  - { url: "https://huggingface.co/openai/gpt-oss-120b/blob/b5c939de8f754692c1647ca79fbf85e8c1e70f8a/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/openai/gpt-oss-120b/blob/b5c939de8f754692c1647ca79fbf85e8c1e70f8a/README.md", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/ggml-org/gpt-oss-120b-GGUF?blobs=true", read: 2026-11-13 }
  - { url: "https://artificialanalysis.ai/models/gpt-oss-120b", read: 2026-11-13 }
  - { url: "https://arxiv.org/abs/2508.10925", read: 2026-11-15 }
  - { url: "https://huggingface.co/Qwen/Qwen3.5-122B-A10B/blob/dc4d348443bc740c68e2d77492492c11606384d5/README.md", read: 2026-11-15 }
reviewed: 2026-11-15

family: family.gpt-oss
slot: text
hub: { repo: openai/gpt-oss-120b, revision: "b5c939de8f754692c1647ca79fbf85e8c1e70f8a", created: 2025-08-04 }
licence: { spdx: Apache-2.0, commercial: yes, restricted: none, url: "https://huggingface.co/openai/gpt-oss-120b/blob/main/LICENSE" }
gated: false
modalities: { input: [text], output: [text] }
capabilities: { tools: true, reasoning: always, vision: false, structured_output: true }
params: { total_b: 116.83, active_b: 5.1, moe: true }
context: { native: 131072 }
architecture:
  layers: 36
  vocab: 201088
  attention:
    - { type: sliding, layers: 18, kv_heads: 8, head_dim: 64, window: 128 }
    - { type: full, layers: 18, kv_heads: 8, head_dim: 64 }
  expert_layers: 36
artifacts:
  - { artifact: gpt-oss-120b.gguf.mxfp4, format: gguf, quant: MXFP4, bpw: 4.34, trust: maintainer-mirror, engines: [engine.llama-cpp] }
quality:
  - { task: chat, metric: gpqa_diamond, score: 80.1, source: "https://arxiv.org/abs/2508.10925", basis: publisher }
  - { task: coding, metric: livecodebench_v6, score: 82.7, source: "https://huggingface.co/Qwen/Qwen3.5-122B-A10B/blob/dc4d348443bc740c68e2d77492492c11606384d5/README.md", basis: third_party }
  - { quant: MXFP4, metric: published_score_retention, value: 1.0, source: "https://huggingface.co/openai/gpt-oss-120b/blob/b5c939de8f754692c1647ca79fbf85e8c1e70f8a/README.md", basis: publisher }
  - { task: chat, metric: aa_intelligence_index, score: 4, source: "https://artificialanalysis.ai/models/gpt-oss-120b", basis: third_party }
size_class: xl-moe
intents_hint: [smarter, smartest]
verified: 2026-11-13
---

## Strengths

It stores 117 billion parameters and reads 5.1 billion per token, so on a machine that holds the
file it generates several times faster than a dense model a quarter of its size. Its publisher
describes it as fitting a single 80 GB card.

The file is the full model: the expert weights were trained at four bits and its publisher's
scores were measured in that form, so there is no larger build to prefer.

Eighteen layers attend only to the last 128 tokens and eighteen keep a cache for the whole
context, 36 KiB per token at full precision: its whole context of 131,072 tokens costs 4.5 GiB.
Its 36 layers each route among 128 experts, and those weights can stay in system memory.

## Limits

One build of 63.4 GB is all there is, so nothing smaller can be chosen for a tighter machine. It
needs about 96 GB of unified memory, or a card with most of the experts kept in a large pool of
system memory, and how fast the second arrangement runs depends on that memory's bandwidth.

It is one of the two entries with a score from an independent index, and the score is low: 4
points, at the lower end of what that index reports for comparable models. That index weighs long
agentic tasks heavily, and the eight entries without a score were not measured at all, so the
number says little about how this model compares with them.

Reasoning cannot be switched off, and its context is half that of the other families here.

## Notes

The layer counts, head sizes, window, expert counts, vocabulary and context limit are read from
the publisher's configuration at the revision named above. The total is the tensor count the model
host reports and the active count is the card's figure.

Every layer carries the expert block, which is what `expert_layers` records. How many bytes of the
file are expert weights is not published; it is read from the file's own tensor list once the
file is on disk.

The index score is version 5.0.1 of that index, measured with reasoning at its high setting and
read on the date in `sources`. The file is a conversion by the engine's maintainers.
