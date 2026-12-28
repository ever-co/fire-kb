---
# Synthetic test fixture (not KB content).
id: tuning.example
type: tuning
title: Tuning the example engine
brief: A synthetic tuning guide with one knob.
sources:
  - { url: "https://example.org/tuning", read: 2026-11-01 }
reviewed: 2026-11-01
engine: engine.example
order: [threads]
knobs:
  - { id: threads, flag: "-t", values: [2, 4], effect: "more threads until memory bandwidth saturates", basis: published, answer: same, memory: [{ term: buffers.nothing, by_value: { "2": 1, "4": 2 } }] }
budget: { seconds: 120 }
stop: { gain_below_percent: 2 }
---

## Order

Only one knob.

## threads

Try each physical core count.
