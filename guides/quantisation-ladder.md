---
id: guide.quantisation-ladder
type: guide
title: The quantisation ladder
brief: >-
  The order of the builds a model can be offered in, from the unquantised types of a folder build
  through eight bits down to two, and where the floors of the intents policy cut it. The order itself is data in that policy, so a
  floor named by label can be compared with a build named by label without any knowledge in
  Fire's code.
aliases: ["quantisation", "quantization", "quant ladder", "bits per weight", "Q4_K_M", "which quant", "GGUF types"]
slots: [text]
status: active
sources:
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/tools/quantize/README.md", read: 2026-11-13 }
  - { url: "https://unsloth.ai/docs/basics/unsloth-dynamic-2.0-ggufs", read: 2026-11-13 }
  - { url: "https://huggingface.co/google/gemma-4-12B-it-qat-q4_0-gguf/blob/29d097773436b69ff9feafd636ab4cf873786537/README.md", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/unsloth/Qwen3.8-27B-GGUF?blobs=true", read: 2026-11-13 }
reviewed: 2026-11-28

decides: quant
rules:
  - when: { fact: plan.slot, eq: text }
    avoid: [UD-IQ2_M, IQ2_M, UD-IQ2_S, IQ2_S, UD-IQ2_XXS, IQ2_XXS, UD-IQ1_M, IQ1_M, UD-IQ1_S, IQ1_S]
    because: "Below the two-bit K build, agreement with the unquantised model over several tokens collapses and tool calling breaks."
---

## Summary

A quantised build stores a model's weights in fewer bits. Fewer bits mean a smaller file, which
fits where a larger one does not and is read faster, at some cost in quality. The ladder is the
list of builds in order of that trade.

The ladder is `quant_ladder` in the intents policy, best first, beside the floors it serves. The
policy names its floors by label, a model entry names each build by label, and the position of a
label in that list is what lets one be compared with the other: a build is at or above a floor
when its label stands at or before the floor's.

## When it applies

Whenever a build of a text model is chosen or filtered: when the planner steps down because a
candidate does not fit, and when the ranking drops builds below the floor of an intent.

Every label a floor names and every label a model entry's build carries must stand on the ladder.
The validator refuses a knowledge base where one does not, because a label off the ladder cannot be
compared with anything.

## How it works

| Label | Bits per weight | Points lost |
|---|---|---|
| F32 | 32 | none measured here |
| BF16 | 16 | none measured here |
| F16 | 16 | none measured here |
| Q8_0 | 8.5 | reference: 71.6 of 100 |
| Q6_K | 6.6 | none |
| Q5_K_M | 5.7 | none |
| Q4_K_M | 4.9 | about half a point |
| Q3_K_M | 4.0 | about one |
| IQ3_XXS | 3.3 | about three |
| Q2_K | 3.2 | about three |
| IQ2_M | 2.9 | five |
| IQ2_XXS | 2.4 | twelve |

Bits per weight are the engine's own figures for one 8B model, and an unquantised type's are its
width; the points are one publisher's scores for one 27B dense model on a multiple-choice test,
against its eight-bit build. A real file's bits per weight are higher, because some tensors are
kept at more bits: each model entry records its own.

## Rules

1. Take the highest build that fits; the fidelity weight of the intent decides how much that is
   worth against speed.
2. Never go below the floor of the intent for the model's size class.
3. A label with the prefix `UD-` is a publisher's mixed build of that type, with the tensors that
   matter most kept at more bits. It stands just before the plain label.
4. `MXFP4` and `QAT-Q4_0` are builds whose weights were trained for four bits. They stand at the
   four-bit rung, before the plain four-bit labels, so a four-bit floor admits them.
5. Nothing under the two-bit K build is on the ladder, so nothing under it can be chosen.
6. `F32`, `BF16` and `F16` label a folder build stored in that type with no quantisation of its own.
   They stand first, in that order. A GGUF file is never read as one of them.

## Examples

A small model under the Balanced intent has a floor of `Q4_K_M`. Its builds `Q8_0`, `Q6_K`,
`Q5_K_M` and `Q4_K_M` all stand at or before that label, so all four are candidates and the largest
that fits is preferred.

The 122B mixture-of-experts model offers `UD-IQ3_XXS` and `UD-Q2_K_XL`. Under Smarter its floor is
`IQ3_XXS`: the first build stands before that label and is admitted, the second stands after and is
not. Under Smartest the floor is `Q2_K` and both are admitted.

A natively four-bit model offers `MXFP4` only. It stands before `Q4_K_M`, so every intent admits
it.

## Limits

The order is a judgement where two labels are close. `IQ3_XXS` and the two-bit K build score within
half a point of each other on the one test cited, and the list puts the three-bit label first
because its files are larger.

The loss figures come from a single dense family. That small models lose more is widely reported
and not shown by these sources; that very large mixture-of-experts models lose less is suggested by
the same publisher's task scores and not measured here.

The eight-bit cache type is a separate knob from the weights and is not on this ladder.

## Notes

Smaller is not always faster. In the engine's own table for an 8B model, generation speed is
nearly flat from two to five bits and falls from six bits upward, in proportion to size at eight
and sixteen. Below about five bits the cost of unpacking the weights, not the memory read, sets
the pace on that machine.

The unquantised types stand first because every quantised label is a lossy copy of weights stored
in one of them. `F32` leads on width alone: an `F32` upload of a model trained in `BF16` is an
upcast, and nothing cited measures the difference. `BF16` before `F16` is a proposal, on an
assumption no source here counts: that a `BF16` folder is more often stored in its training type.

The order is no rule of this guide. It
lives in `policy/intents.yaml` and reaches Fire in `index/policy.json`, under `intents`, as
`quant_ladder`. The one rule left here names the labels below the ladder, which no floor can reach.
