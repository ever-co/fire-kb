---
id: guide.native-low-precision-builds
type: guide
title: Builds made for low precision
brief: >-
  Some publishers release a model that was trained to run at four bits. That build is the model as
  its publisher evaluated it, not a reduced copy of something larger. Such a build is preferred
  over a later conversion at the same size, is never converted again to fewer bits, and never has
  a larger build offered as an upgrade when none exists.
aliases: ["QAT", "quantisation-aware training", "MXFP4", "native four-bit", "vendor quantised build", "native low precision"]
slots: [text]
status: active
sources:
  - { url: "https://huggingface.co/openai/gpt-oss-20b/blob/6cee5e81ee83917806bbde320786a8fb61efebee/README.md", read: 2026-11-13 }
  - { url: "https://huggingface.co/openai/gpt-oss-20b/blob/6cee5e81ee83917806bbde320786a8fb61efebee/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/google/gemma-4-12B-it-qat-q4_0-gguf/blob/29d097773436b69ff9feafd636ab4cf873786537/README.md", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/google/gemma-4-12B-it-qat-q4_0-gguf?blobs=true", read: 2026-11-13 }
  - { url: "https://unsloth.ai/docs/basics/unsloth-dynamic-2.0-ggufs", read: 2026-11-13 }
reviewed: 2026-11-13

decides: quant
rules:
  - when: { fact: plan.model, in: [model.gpt-oss-20b, model.gpt-oss-120b] }
    prefer: [MXFP4]
    because: "The expert weights were trained at four bits and the publisher's scores were measured in that form; no larger build of this model exists."
  - when: { fact: plan.model, in: [model.gemma-4-12b, model.gemma-4-26b-a4b] }
    prefer: [QAT-Q4_0]
    because: "The publisher trained these weights for four bits and ships the build itself, saying it keeps quality close to the unquantised model."
---

## Summary

An ordinary quantised build is made after training: a finished model is rounded to fewer bits and
loses a little. A native low-precision build is different. The weights were trained, or trained
further, with the rounding in place, so the model learnt to work at that precision.

Two families entered here are of this kind. One was released with its expert weights at four bits
and nothing larger. The other is published at full precision too, with a four-bit build its
publisher trained for and ships itself.

## When it applies

When a build is chosen for a model whose publisher provides a native low-precision build, and
whenever a plan would otherwise present a larger build as the better one.

## How it works

For the family released at four bits, the four-bit file is the reference. Its configuration marks
the expert weights as four-bit and leaves attention, routing and the vocabulary tables at full
precision; the publisher states that every reported score was measured that way.

For the family with a four-bit-trained build beside the full-precision weights, both exist. The
publisher says the trained build keeps quality close to the unquantised model while cutting
memory. An eight-bit conversion of the ordinary weights is also pinned, as a stand-in for the
unquantised model where memory allows.

On the ladder both native labels stand at the four-bit rung, before the plain four-bit labels.

## Rules

1. Prefer the native build over any other build of about the same size.
2. Never convert a native build to fewer bits. Rounding weights that were trained for one grid
   onto another discards what the training bought.
3. Never present a larger build as an upgrade where none exists. For a model released at four
   bits, the plan says that this is the full model.
4. A native four-bit build satisfies a four-bit floor, whatever its label.
5. A draft or assistant model used beside a four-bit-trained model has to be the matching
   four-bit-trained one, by the publisher's account.

## Examples

gpt-oss-20b offers one file of 12.1 GB labelled `MXFP4`. Every intent admits it, and no plan
suggests looking for an eight-bit version.

Gemma 4 12B offers `QAT-Q4_0` at 7.0 GB and `Q8_0` at 12.7 GB. Where both fit, the first is
preferred for every intent that gives speed real weight; the second is there for the intent that
puts quality first on a machine with room for it.

## Limits

How close a trained four-bit build is to its unquantised model is the publisher's claim here. On
the previous generation of one of these families, an independent quantiser measured the
publisher's four-bit-trained build about one point under its own eight-bit build on a 100-point
test, and its own post-training four-bit build slightly above the trained one at a smaller size.
That is one test on an older model, and both parties have an interest.

Whether a four-bit-trained build beats the eight-bit build of the ordinary weights is not
measured here, which is why the eight-bit build stays on offer.

## Notes

The label `QAT-Q4_0` is this knowledge base's own. The publisher's file is stored in the engine's
plain four-bit type, and a plain four-bit conversion of ordinary weights carries the same type
name; the prefix is what keeps the two apart.

Native builds in tensor formats that the pinned engine does not read are out of scope until an
engine that reads them is entered.
