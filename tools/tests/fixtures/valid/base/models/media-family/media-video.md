---
# Synthetic test fixture (not KB content).
id: model.media-video
type: model
title: Media video model
brief: A synthetic video model used only by the KB tools' tests.
slots: [video]
sources:
  - { url: "https://example.org/models/media-video", read: 2026-11-01 }
reviewed: 2026-11-01
family: family.media-family
slot: video
hub: { repo: example/media-video, revision: "0123456789abcdef0123456789abcdef01234567", created: 2026-10-01 }
licence: { spdx: Apache-2.0, commercial: yes, restricted: none, url: "https://example.org/models/media-video/licence" }
gated: false
modalities: { input: [text], output: [video] }
params: { total_b: 0.5, active_b: 0.5, moe: false }
serving:
  width: 320
  height: 192
  pixels: 61440
  steps: 4
  frames: 9
  working_set:
    - { id: latents, bytes_per_pixel: 128, basis: proposal, note: "Invented for the fixture." }
artifacts:
  - artifact: media-video.gguf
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
