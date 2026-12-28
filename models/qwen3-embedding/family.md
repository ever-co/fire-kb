---
id: family.qwen3-embedding
type: family
title: Qwen3 Embedding and Reranker
brief: >-
  Qwen's multilingual models for search. The embedding model turns text into vectors for
  retrieval. The reranker scores the passages a search returns against the query.
aliases: ["Qwen3 Embedding", "Qwen3-Embedding", "qwen3 embeddings", "Qwen3 Reranker"]
slots: [embeddings, rerank]
status: active
sources:
  - { url: "https://huggingface.co/api/models/Qwen/Qwen3-Embedding-0.6B", read: 2026-11-17 }
  - { url: "https://huggingface.co/Qwen/Qwen3-Embedding-0.6B/blob/97b0c614be4d77ee51c0cef4e5f07c00f9eb65b3/config.json", read: 2026-11-17 }
  - { url: "https://huggingface.co/Qwen/Qwen3-Embedding-0.6B-GGUF/blob/370f27d7550e0def9b39c1f16d3fbaa13aa67728/README.md", read: 2026-11-17 }
  - { url: "https://huggingface.co/Qwen/Qwen3-Reranker-0.6B/blob/e61197ed45024b0ed8a2d74b80b4d909f1255473/README.md", read: 2026-12-16 }
reviewed: 2026-12-16

vendor: Qwen
licence_class: permissive
architecture:
  attention: full
  note: >-
    Both use full attention. The embedding model reads the last token's state and the
    reranker scores a query and a passage together.
sizes: [model.qwen3-embedding-0-6b, model.qwen3-reranker-0-6b]
capabilities: { tools: false, reasoning: none }
---

## Overview

Qwen3 Embedding turns text into vectors for search and retrieval. A client can then send the
query and the top passages to Qwen3 Reranker to refine their order.

## Sizes

Both models have 0.6 billion parameters. Each 8-bit GGUF takes about 0.64 GB.

## Strengths

Both run on a processor. Qwen reports a multilingual benchmark mean of 64.33 for the embedding model.

## Limits

This release includes only the smallest size of each model. Fire plans 8,192 tokens per input.

## Notes

Qwen publishes the embedding GGUF with last-token pooling. The llama.cpp maintainers supply the
reranker GGUF. Each runs in a separate process with its own route.
