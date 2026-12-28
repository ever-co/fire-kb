---
# Synthetic test fixture (not KB content).
id: model.media-embed
type: model
title: Media embeddings model
brief: A synthetic embeddings model used only by the KB tools' tests.
slots: [embeddings]
sources:
  - { url: "https://example.org/models/media-embed", read: 2026-11-01 }
reviewed: 2026-11-01
family: family.media-family
slot: embeddings
hub: { repo: example/media-embed, revision: "0123456789abcdef0123456789abcdef01234567", created: 2026-10-01 }
licence: { spdx: Apache-2.0, commercial: yes, restricted: none, url: "https://example.org/models/media-embed/licence" }
gated: false
modalities: { input: [text], output: [embedding] }
params: { total_b: 0.5, active_b: 0.5, moe: false }
context: { native: 8192 }
architecture:
  layers: 12
  vocab: 32000
  attention:
    - { type: full, layers: 12, kv_heads: 4, head_dim: 64 }
serving: { max_input_tokens: 8192 }
artifacts:
  - { artifact: media-embed.gguf, format: gguf, quant: Q8_0, trust: vendor, engines: [engine.media] }
size_class: tiny
verified: 2026-11-01
---

## Strengths

Small and synthetic.
