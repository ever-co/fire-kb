---
# Synthetic test fixture (not KB content).
id: model.media-image
type: model
title: Media image model
brief: A synthetic image model used only by the KB tools' tests.
slots: [image]
sources:
  - { url: "https://example.org/models/media-image", read: 2026-11-01 }
reviewed: 2026-11-01
family: family.media-family
slot: image
hub: { repo: example/media-image, revision: "0123456789abcdef0123456789abcdef01234567", created: 2026-10-01 }
licence: { spdx: Apache-2.0, commercial: yes, restricted: none, url: "https://example.org/models/media-image/licence" }
gated: false
modalities: { input: [text, image], output: [image] }
params: { total_b: 0.5, active_b: 0.5, moe: false }
serving:
  width: 512
  height: 512
  pixels: 262144
  sizes: ["512x512", "1024x1024"]
  steps: 8
  request: { steps: 8 }
  working_set:
    - { id: latents, gib: 1, bytes_per_pixel: 64, basis: proposal, note: "Invented for the fixture." }
artifacts:
  - artifact: media-image.gguf
    format: gguf
    quant: Q8_0
    trust: vendor
    engines: [engine.media]
    parts:
      - { role: vae, artifact: media-image.vae }
size_class: tiny
verified: 2026-11-01
---

## Strengths

Small and synthetic.
