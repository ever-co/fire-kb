---
id: guide.intents
type: guide
title: The five intents
brief: >-
  Fastest, Faster, Balanced, Smarter and Smartest are five positions on one axis between speed and
  quality. They are five views over a single ranking of the candidates that fit, not five lists.
  This guide says what each position changes: which candidates are filtered out, and how the rest
  are weighed.
aliases: ["intent", "intents", "fastest", "faster", "balanced", "smarter", "smartest", "preference slider", "workload", "workloads"]
slots: [text]
status: active
sources:
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/tools/quantize/README.md", read: 2026-11-13 }
  - { url: "https://unsloth.ai/docs/basics/unsloth-dynamic-2.0-ggufs", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/tools/server/README.md", read: 2026-11-13 }
reviewed: 2026-11-15
---

## Summary

An intent is what the user says they want from the machine, as one of five words. It does not name
a model. It sets three filters and three weights, all of them numbers in the intents policy, and
the same ranking code then produces a different order for each word.

Moving from Fastest towards Smartest shifts weight from predicted speed to model quality, raises
the minimum context, allows fewer bits per weight on large models, and adds a floor under the
speed a candidate must reach.

## When it applies

When candidates are ranked for a slot: after the memory planner has kept the ones that fit and the
speed estimator has put a number on each. It applies again when the user moves the intent, which
re-ranks without probing or planning anything anew.

## How it works

First the filters. A candidate is dropped when its build is below the intent's quantisation floor
for the model's size class, when the context that fits is under the intent's minimum, or when its
predicted generation speed is under the intent's speed floor.

Then the score, a weighted geometric mean of three terms between 0 and 1: quality, speed and
fidelity. The weights are the intent's and sum to 1. A geometric mean lets no term buy out
another: a candidate that is very poor on one term scores poorly whatever the others say.

The highest score is the default plan. The setup brain sees the leading candidates with their
numbers and may choose another, with a reason.

A plan is also made for a workload: what the model is for (`chat`, `coding`, `agent`). The workload
names the task quality is judged on and may set a floor every intent keeps: a working context, a
number of sequences served at once on one shared cache, and tool calling. A candidate below it is
dropped with the reason.

## Rules

| Intent | Quality | Speed | Fidelity | Minimum context | Speed floor |
|---|---|---|---|---|---|
| Fastest | 0.18 | 0.72 | 0.1 | 8,192 | none |
| Faster | 0.315 | 0.585 | 0.1 | 16,384 | none |
| Balanced | 0.45 | 0.45 | 0.1 | 32,768 | none |
| Smarter | 0.675 | 0.225 | 0.1 | 32,768 | 15 tokens/s |
| Smartest | 0.81 | 0.09 | 0.1 | 32,768 | 5 tokens/s |

The policy file is the authority; this table is a copy for reading. Four bits is the floor for
every size class in the first three intents. Smarter lets the largest mixture-of-experts models
go to three bits, and Smartest lets medium and mixture-of-experts models go to three and the
largest classes to two. Nothing goes below the two-bit K build.

Smartest ranks by quality for the workload's task; a model without a score comes last. Above 15
tokens per second speed counts no more, so the more capable model leads, and of two builds of it
the one higher on the ladder. A plan split between a card and system memory leads one whole on the
card only with a score three points higher, and under Fastest never.

## Examples

Balanced weighs speed and quality evenly. Suppose a mixture-of-experts model that reads 3 billion
parameters per token and a dense model of 28 billion both fit at four bits. The first is several
times faster, so it leads unless the second's quality score is far higher.

On the same machine, Smartest gives speed a weight of 0.09. The dense model leads as long as its
predicted speed clears five tokens per second, and its six-bit build can overtake its four-bit one,
because fidelity now weighs more than speed.

## Limits

Every number in the table is a first proposal; the policy file says what each rests on.

The quality term needs a score per model for the task, on the one metric the policy names for it.
Each entry carries a GPQA Diamond score for `chat` and, all but the smallest, a LiveCodeBench v6
score for `coding`, in percent, each marked with who measured it; there is none for agent work, so
`agent` is judged on `chat`. A score one publisher measured of another's model counts at 0.95 of
itself. They are numbers measured in settings that differ, so they are proposals. Under every
intent but Smartest, where one candidate lacks the task's score, quality is left out of every
candidate's score.

What the fidelity term reads is not settled. No build carries a measured divergence from its
unquantised model, so bits per weight is the only per-build figure the catalogue has.

## Notes

Each model entry carries an `intents_hint`: the intents for which this project expects it to be a
sensible choice. It is a hint for explaining a choice and for breaking ties among unscored
entries, and it never overrides a filter.

The speed term is read without a ceiling unless the intent states one (`speed_cap_tps`, Smartest
only), so that Fastest can still tell a fast candidate from a faster one, and it is meant to include
the gain from speculative decoding where an engine supports it.
