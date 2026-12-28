---
id: family.test-bge
type: family
title: BGE (test catalogue)
brief: >-
  BAAI's English text-embedding models under the MIT licence. Entered in the test catalogue only, for
  runs with real engines: bge-small-en-v1.5, 37 MB at eight bits in the engine maintainers' own
  conversion. Never in a public release.
aliases: ["BGE test"]
slots: [embeddings]
status: active
sources:
  - { url: "https://huggingface.co/api/models/BAAI/bge-small-en-v1.5", read: 2026-11-21 }
  - { url: "https://huggingface.co/BAAI/bge-small-en-v1.5/blob/5c38ec7c405ec4b44b94cc5a9bb96e735b38267a/README.md", read: 2026-11-21 }
reviewed: 2026-11-21

vendor: BAAI
licence_class: permissive
architecture:
  attention: full
  note: >-
    A BERT encoder: every layer attends to the whole input in both directions, and the embedding is
    the first token's vector.
sizes: [model.test-bge-small-en-v1-5]
capabilities: { tools: false, reasoning: none }
---

## Overview

BGE is a family of text-embedding models from BAAI. The test catalogue holds the small English
one to prove the embedding path on a processor (spec K16).

## Sizes

bge-small-en-v1.5, at eight bits: 37 MB.

## Strengths

Small and quick: 33 million parameters and inputs of at most 512 tokens.

## Limits

English only, and in the test catalogue only: nothing offers it to anyone.

## Notes

The file is the engine maintainers' conversion of the publisher's model.
