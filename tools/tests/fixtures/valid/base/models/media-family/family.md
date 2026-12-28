---
# Synthetic test fixture (not KB content).
id: family.media-family
type: family
title: Media model family
brief: A synthetic family of models of several slots, used only by the KB tools' tests.
slots: [embeddings, stt, image, video]
sources:
  - { url: "https://example.org/media-models", read: 2026-11-01 }
reviewed: 2026-11-01
vendor: Example
licence_class: permissive
architecture: { attention: full, note: "invented" }
sizes: [model.media-embed, model.media-stt, model.media-image, model.media-video]
capabilities: { tools: false, reasoning: none, vision: false }
engine_support:
  - { engine: engine.media, since: m10 }
---

## Overview

Four synthetic models, one per slot.
