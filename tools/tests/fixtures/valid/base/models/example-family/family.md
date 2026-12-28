---
# Synthetic test fixture (not KB content).
id: family.example-family
type: family
title: Example model family
brief: A synthetic model family used only by the KB tools' tests.
slots: [text]
sources:
  - { url: "https://example.org/models", read: 2026-11-01 }
reviewed: 2026-11-01
vendor: Example
licence_class: permissive
architecture: { attention: full, note: "every layer uses full attention" }
sizes: [model.example-model-1b]
capabilities: { tools: false, reasoning: none, vision: false }
engine_support:
  - { engine: engine.example, since: b100 }
---

## Overview

One synthetic size.
