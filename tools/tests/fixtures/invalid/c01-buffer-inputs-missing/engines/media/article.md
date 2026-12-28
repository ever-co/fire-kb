---
# Synthetic test fixture (not KB content): an engine of several slots (K07).
id: engine.media
type: engine
title: Media engine
brief: >-
  A synthetic engine used only by the KB tools' tests. It serves embeddings, speech to text, images
  and video, one definition per slot.
slots: [embeddings, stt, image, video]
status: active
sources:
  - { url: "https://example.org/media", read: 2026-11-01 }
reviewed: 2026-11-01
licence: { spdx: MIT, boundary: none }
upstream: { repo: example/media, cadence: "monthly" }
pin: { build: m10, pinned: 2026-11-01 }
supply_chain: hashed-archive
platforms:
  - { os: linux, arch: x86_64, backends: [cpu] }
formats: [gguf, ggml, safetensors]
api: { openai: [embeddings, audio_transcriptions, images, videos], other: [jobs, health] }
capabilities: { tools: false, structured_output: false, vision: none, batching: none, moe_offload: false, multi_gpu: none }
lifecycle: managed
recipes: [install, serve]
priority:
  - when: { fact: summary.hardware_class, matches: "^cpu\\." }
    intents: { fastest: 50, faster: 50, balanced: 50, smarter: 50, smartest: 50 }
hardening: { self_update: off, usage_stats: off, cloud_features: off }
buffers:
  - { id: logits, bytes_per_vocab_entry: 4, rows_per_sequence: 1, basis: published }
---

## When to use

A synthetic engine that exists only to exercise the validator and the compiler.

## Limits

It runs nowhere; its archives are invented.
