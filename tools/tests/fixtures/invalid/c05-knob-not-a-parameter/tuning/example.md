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
order: [threads, fit]
knobs:
  - { id: threads, flag: "-t", values_from: profile.physical_core_options, effect: "more threads until memory bandwidth saturates", basis: published, answer: same, memory: none }
  - { id: fit, flag: "-fit", values: ["on", "off"], basis: published }
budget: { seconds: 120 }
stop: { gain_below_percent: 2 }
---

## Order

Only one knob.

## fit

Not a parameter.

## threads

Try each physical core count.
