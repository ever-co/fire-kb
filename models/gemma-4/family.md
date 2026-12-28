---
id: family.gemma-4
type: family
title: Gemma 4
brief: >-
  Google DeepMind's 2026 open-weight family under Apache-2.0. Most layers attend to a sliding
  window of recent tokens and a few to the whole context, so the cache grows slowly. Its publisher
  ships its own four-bit builds, trained for four bits. Two sizes are entered: a dense 12-billion
  model and a mixture of experts of 25 billion with 3.8 active.
aliases: ["Gemma 4", "gemma4", "gemma-4"]
slots: [text]
status: active
sources:
  - { url: "https://huggingface.co/api/models/google/gemma-4-12B-it", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/google/gemma-4-26B-A4B-it", read: 2026-11-13 }
  - { url: "https://huggingface.co/google/gemma-4-12B-it/blob/43c9d014b231474fa7212dbb48a762566c2b255d/README.md", read: 2026-11-13 }
  - { url: "https://huggingface.co/google/gemma-4-12B-it/blob/43c9d014b231474fa7212dbb48a762566c2b255d/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/google/gemma-4-26B-A4B-it/blob/4d7ae4984b7db7de8f8457170b3f1a419ee76d52/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/google/gemma-4-12B-it-qat-q4_0-gguf/blob/29d097773436b69ff9feafd636ab4cf873786537/README.md", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-arch.cpp", read: 2026-11-13 }
reviewed: 2026-11-13

vendor: Google DeepMind
licence_class: permissive
architecture:
  attention: sliding
  note: >-
    Five of every six layers attend to the last 1,024 tokens only; the sixth attends to the whole
    context and stores keys and values as one tensor. The last layer is always a full one.
sizes: [model.gemma-4-12b, model.gemma-4-26b-a4b]
capabilities: { tools: true, reasoning: toggle }
---

## Overview

Gemma 4 is an open-weight family from Google DeepMind, tagged Apache-2.0 on its repositories. The
two sizes entered share a vocabulary of 262,144 tokens and a context of 262,144 tokens, which
their cards round to 256K.

Its layers come in groups of six. Five attend only to a sliding window of the last 1,024 tokens,
so their cache stops growing once the conversation is longer than the window. The sixth attends
to everything and keeps the usual growing cache. By the publisher's account those full layers
store keys and values as a single tensor to save memory on long contexts.

## Sizes

| Entry | Layers | Parameters | Kind |
|---|---|---|---|
| 12B | 48 (8 full) | 12 billion | dense |
| 26B-A4B | 30 (5 full) | 25.2 billion, 3.8 active | mixture of experts |

The publisher's four-bit builds are 7.0 GB and 14.4 GB. An eight-bit build of each is pinned from
the engine maintainers' conversions, at 12.7 GB and 26.9 GB.

The 26B-A4B model routes each token through eight of 128 experts per layer.

## Strengths

The publisher trains these models to be run at four bits and ships that build itself, saying it
keeps quality close to the unquantised model. A four-bit build with the publisher behind it is a
stronger starting point than a conversion made afterwards, and it is the publisher's own file.

The window keeps the cache small: the windowed layers of the 12B model hold about 0.3 GiB however
long the context, and those of the 26B-A4B model about 0.2 GiB.

Both sizes call tools, and thinking is switched on per conversation rather than being the default.

## Limits

Only two rungs per model are pinned, four bits and eight, with nothing between and nothing below.

The full layers' single key-and-value tensor cannot be expressed in a model entry, so the planner
counts those layers twice over. The error is on the safe side and small: about a quarter of a
gibibyte at 32,768 tokens.

The published models take images, and the 12B model audio as well. That needs a projector file
beside the weights; none is pinned, so the family is entered as text only. No score
from an independent index was available for either size on the day these entries were written.

## Notes

The label `QAT-Q4_0` on the four-bit builds is this knowledge base's own. The files are stored in
the engine's plain four-bit type; the prefix records that the weights were trained for it, which
is what separates them from a plain four-bit conversion of the ordinary weights.

The 12B model takes images and audio without a separate encoder: patches and waveforms are
projected straight into the model. A projector file is still published for it and is still needed
by the engine.

The pinned engine build lists the architecture these files declare. The first build that loaded
the family was not established, so no "since" entry is recorded.
