---
id: model.qwen3-reranker-0-6b
type: model
title: Qwen3 Reranker 0.6B
brief: >-
  Scores each passage against a search query so a client can put the most relevant passages
  first. The 8-bit GGUF weighs 639 MB. Fire gives each query and passage together 8,192 tokens.
aliases: ["Qwen3-Reranker-0.6B", "qwen3-reranker:0.6b"]
status: active
sources:
  - { url: "https://huggingface.co/api/models/Qwen/Qwen3-Reranker-0.6B", read: 2026-12-16 }
  - { url: "https://huggingface.co/Qwen/Qwen3-Reranker-0.6B/blob/e61197ed45024b0ed8a2d74b80b4d909f1255473/config.json", read: 2026-12-16 }
  - { url: "https://huggingface.co/Qwen/Qwen3-Reranker-0.6B/blob/e61197ed45024b0ed8a2d74b80b4d909f1255473/README.md", read: 2026-12-16 }
  - { url: "https://huggingface.co/api/models/ggml-org/Qwen3-Reranker-0.6B-Q8_0-GGUF/revision/a02f48bb4f057028298c21fa033da2b30d7742d5?blobs=true", read: 2026-12-16 }
reviewed: 2026-12-16

family: family.qwen3-embedding
slot: rerank
hub: { repo: Qwen/Qwen3-Reranker-0.6B, revision: "e61197ed45024b0ed8a2d74b80b4d909f1255473", created: 2025-05-29 }
licence: { spdx: Apache-2.0, commercial: yes, restricted: none, url: "https://huggingface.co/Qwen/Qwen3-Reranker-0.6B/blob/e61197ed45024b0ed8a2d74b80b4d909f1255473/README.md" }
gated: false
modalities: { input: [text], output: [score] }
params: { total_b: 0.596, active_b: 0.596, moe: false }
context: { native: 40960 }
architecture:
  layers: 28
  vocab: 151669
  attention:
    - { type: full, layers: 28, kv_heads: 8, head_dim: 128 }
serving:
  max_input_tokens: 8192
artifacts:
  - { artifact: qwen3-reranker-0-6b.gguf.q8-0, format: gguf, quant: Q8_0, bpw: 8.58, trust: maintainer-mirror, engines: [engine.llama-cpp] }
size_class: tiny
verified: 2026-12-16
---

## Strengths

The model can sort a short list of search results on a processor. Each result includes the
position of the passage in the original list, so the client can recover its text.

## Limits

Retrieve the candidate passages before calling the reranker. The query, passage and formatting
must fit in one 8,192-token batch. Splitting a long document into passages leaves room for the query.

## Notes

The original Qwen configuration allows 40,960 positions. The pinned 8-bit conversion comes from
the llama.cpp maintainers. Fire downloads it only when the user selects this model.
