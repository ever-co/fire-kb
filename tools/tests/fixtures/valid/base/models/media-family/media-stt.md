---
# Synthetic test fixture (not KB content).
id: model.media-stt
type: model
title: Media stt model
brief: A synthetic stt model used only by the KB tools' tests.
slots: [stt]
sources:
  - { url: "https://example.org/models/media-stt", read: 2026-11-01 }
reviewed: 2026-11-01
family: family.media-family
slot: stt
hub: { repo: example/media-stt, revision: "0123456789abcdef0123456789abcdef01234567", created: 2026-10-01 }
licence: { spdx: Apache-2.0, commercial: yes, restricted: none, url: "https://example.org/models/media-stt/licence" }
gated: false
modalities: { input: [audio], output: [text] }
params: { total_b: 0.5, active_b: 0.5, moe: false }
serving:
  working_set:
    - { id: decoder, gib: 0.25, basis: published }
artifacts:
  - { artifact: media-stt.bin, format: ggml, trust: vendor, engines: [engine.media] }
size_class: tiny
verified: 2026-11-01
---

## Strengths

Small and synthetic.
