---
# Synthetic test fixture (not KB content).
id: guide.example-guide
type: guide
title: Example decision guide
brief: A synthetic guide that prefers the example engine on CPU-class machines.
slots: [text]
sources:
  - { url: "https://example.org/guide", read: 2026-11-01 }
reviewed: 2026-11-01
decides: engine
rules:
  - when: { fact: summary.hardware_class, matches: "^cpu\\." }
    prefer: [engine.example]
    because: "The example engine is the only synthetic engine."
---

## Summary

On a CPU-class machine the example engine is preferred over Zorblax.
