---
id: guide.speed-estimator
type: guide
title: The speed estimator
brief: >-
  How a speed is put on a candidate before its file is downloaded: what the estimator reads from
  the catalogue, the machine profile and the results, the formula, and the three levels of
  evidence an estimate can stand on. Every estimate is shown as a range with its level, and the
  first level, before anything is installed, is wide.
aliases: ["speed estimate", "estimated tokens per second", "prior", "calibrated", "evidence level", "estimate range"]
slots: [text]
status: active
sources:
  - { url: "https://github.com/ggml-org/llama.cpp/discussions/15013", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/discussions/4167", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/discussions/10879", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/benches/dgx-spark/dgx-spark.md", read: 2026-11-13 }
reviewed: 2026-11-13
---

## Summary

The estimator turns a placement from the memory planner into two speeds, generation and prompt
processing, each as a range. It needs three kinds of input: the candidate's bytes and layers from
the catalogue, the machine's memory pools from the profile, and coefficients that say how well
this kind of device does this kind of work.

The coefficients are where the evidence levels differ. They come from pooled results before
anything is installed, from a short measurement once an engine is, and from a real run of the
exact file after that.

## When it applies

Before ranking, for every candidate that fits; at the checkpoint after the engine is installed,
when the coefficients are measured; and after a benchmark, when a prediction can be compared with
what happened.

## How it works

Per memory pool the placement uses, the estimator needs the bytes read per token and the achieved
bandwidth. The bytes are the share of the file placed there; for a mixture of experts, the file
times active over total parameters. The cache read is the per-token bytes of the full-attention
layers times the depth.

Generation time per token is the sum over pools of bytes over achieved bandwidth, plus a fixed
cost. It is reported at an empty context, at 4,096 tokens and at the intent's working context.

Prompt processing is a reference speed scaled by the reference model's parameters over the
candidate's active parameters, slowed by a term that grows with depth. Time to first token is the
prompt length over that speed, plus the load time on first use.

## Rules

| Level | Coefficients from | Shown when |
|---|---|---|
| `prior` | pooled published and shared results, plus the probe's measured bandwidth | before any download |
| `calibrated` | a ten-second measurement of a small model on the installed engine | after the engine is installed |
| `measured` | this machine's benchmark of the exact file, or the median of shared results for the same device, build and file | after a run, or on an exact hit |

1. An estimate is always a range and always names its level.
2. A higher level replaces a lower one; it is never averaged with it.
3. Prompt processing at the `prior` level is the least reliable figure Fire shows, and says so.
4. A pooled figure states how many rows it rests on and how far they spread.

## Examples

First pooled figures, derived on the date in `sources` from the published tables named there, all
for one dense 3.8 GB file with flash attention on. Achieved bandwidth in GB per second, as median
and the range from the tenth to the ninetieth percentile:

| Device group | Rows | Median | Range |
|---|---|---|---|
| NVIDIA card under 7.5 GiB | 5 | 108 | 68 to 142 |
| NVIDIA card, 7.5 to 13.5 GiB | 14 | 270 | 132 to 472 |
| NVIDIA card, 13.5 to 25.5 GiB | 23 | 508 | 196 to 704 |
| NVIDIA card, 25.5 to 49.5 GiB | 8 | 571 | 457 to 825 |
| AMD cards, Vulkan | 31 | 313 | 154 to 477 |
| Intel cards, Vulkan | 8 | 198 | 173 to 322 |

On unified memory the same file achieves a median of 69 per cent of rated bandwidth over 38 rows,
range 44 to 82.

## Limits

The figures above are a copy for reading. The table the estimator reads is `results/priors.yaml`,
which reaches Fire as `priors` in the results index; where the two differ, that file is right.
A machine or a backend no row of it covers has no prior, and the estimator says so.

A group keyed by memory size alone is coarse. Within one group the ninetieth percentile is two to
four times the tenth, so a `prior` estimate for a card is a range that wide. Where
`classes/cards.yaml` holds the bandwidth a card's maker rates its memory for, the first row of the
table answers instead, as a fraction of that figure, and the range is far narrower.

For a processor reading system memory there is no published table behind any figure. The probe
measures the bandwidth; the fraction of it reached is a proposal of 0.6, set a little under the
unified-memory median on the assumption that a processor does no better. Nothing has measured it.

## Notes

Two more coefficients were derived from one machine's published depth sweep. A mixture of experts
achieves about 0.78 of the dense bandwidth when its bytes per token are taken as file times
active share: 0.75 and 0.80 on the two models measured. And prompt processing takes 56 to 68 per
cent longer per token at a depth of 32,768 than at none.

The same sweep puts prompt processing for those two models at about half to two thirds of what
scaling a dense reference by active parameters predicts, which is why rule 3 exists.

Expected error once calibrated, to be validated by this project's own runs: 10 to 15 per cent for
a dense model in fast memory, more for a mixture of experts and for split placements.
