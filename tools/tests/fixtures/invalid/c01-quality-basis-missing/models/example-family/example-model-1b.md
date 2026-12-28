---
# Synthetic test fixture (not KB content): a scored task row that does not say who measured it.
id: model.example-model-1b
type: model
title: Example model 1B
brief: A synthetic one-billion-parameter text model used only by the KB tools' tests.
slots: [text]
sources:
  - { url: "https://example.org/models/example-model-1b", read: 2026-11-01 }
reviewed: 2026-11-01
family: family.example-family
slot: text
hub: { repo: example/model-1b, revision: "0123456789abcdef0123456789abcdef01234567", created: 2026-10-01 }
licence: { spdx: Apache-2.0, commercial: yes, restricted: none, url: "https://example.org/models/example-model-1b/licence" }
gated: false
modalities: { input: [text], output: [text] }
capabilities: { tools: false, reasoning: none }
params: { total_b: 1.0, active_b: 1.0, moe: false }
context: { native: 32768 }
architecture:
  layers: 16
  vocab: 32000
  attention:
    - { type: full, layers: 16, kv_heads: 4, head_dim: 64 }
  kv_bytes_per_token_f16: 16384
artifacts:
  - { artifact: example-model-1b.gguf.q4-k-m, format: gguf, quant: Q4_K_M, bpw: 4.9, trust: vendor, engines: [engine.example] }
quality:
  - { task: chat, metric: example_score, score: 50.0, source: "https://example.org/models/example-model-1b/scores" }
size_class: tiny
intents_hint: [fastest]
known_issues: []
verified: 2026-11-01
---

## Strengths

Small and synthetic.
