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
  - id: threads
    flag: "-t"
    values_from: profile.physical_core_options
    effect: "more threads until memory bandwidth saturates"
    basis: published
    answer: may_change
    memory: none
    check:
      - http: { method: POST, path: /v1/chat/completions, body_ref: proof/nowhere.json }
        expect: { status: 200, json: { path: "choices[0].message.content", non_empty: true } }
        timeout_s: 120
budget: { seconds: 120 }
stop: { gain_below_percent: 2 }
---

## Order

Only one knob.

## threads

Try each physical core count.
