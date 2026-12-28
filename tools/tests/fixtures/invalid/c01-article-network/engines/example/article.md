---
# Synthetic test fixture (not KB content): an engine article that states its network, which only a service definition does.
id: engine.example
type: engine
title: Example engine
brief: >-
  A synthetic engine used only by the KB tools' tests. It serves text over an OpenAI-style route on Linux.
slots: [text]
status: active
sources:
  - { url: "https://example.org/engine", read: 2026-11-01 }
reviewed: 2026-11-01
licence: { spdx: MIT, boundary: none }
upstream: { repo: example/engine, cadence: "monthly" }
pin: { build: b100, pinned: 2026-11-01 }
supply_chain: hashed-archive
platforms:
  - { os: linux, arch: x86_64, backends: [cpu, vulkan] }
  - { os: linux, arch: arm64, backends: [cpu] }
formats: [gguf]
api: { openai: [chat, completions] }
capabilities: { tools: false, structured_output: false, vision: none, batching: slots, moe_offload: false, multi_gpu: none }
lifecycle: managed
adopt: { scan: [scan.example-store] }
recipes: [install, serve]
priority:
  - when: { fact: summary.hardware_class, matches: "^cpu\\." }
    intents: { fastest: 50, faster: 50, balanced: 50, smarter: 50, smartest: 50 }
known_bad: [fix.example-problem]
hardening: { self_update: off, usage_stats: off, cloud_features: off, network: none }
buffers:
  - { id: scratch, gib: 0.25, basis: proposal, note: "Invented for the fixture." }
  - { id: logits, bytes_per_vocab_entry: 4, rows_per_sequence: 1, basis: published }
---

## When to use

A synthetic engine that exists only to exercise the validator and the compiler.

## Limits

It runs nowhere; its archives are invented.
