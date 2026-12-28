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
order: [threads, context]
knobs:
  - { id: threads, flag: "-t", values_from: profile.physical_core_options, effect: "more threads until memory bandwidth saturates", basis: published, answer: same, memory: none }
  - { id: context, flag: "-c", values: [4096, 8192], basis: proposal, note: "Invented for the fixture." }
budget: { seconds: 120 }
stop: { gain_below_percent: 2 }
---

## Order

Only one knob.

## context

The plan fixes it.

## threads

Try each physical core count.
