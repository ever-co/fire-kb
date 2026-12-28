---
id: guide.speed-physics
type: guide
title: What sets the speed of a model
brief: >-
  Generating a token means reading the active weights and the cache once, so generation speed is
  set by how fast memory can be read, not by how much arithmetic a device can do. Reading a prompt
  is the opposite: it is bound by arithmetic. This guide gives the two rules, what a longer
  context, a split placement and a slow disk each cost, and the published figures behind them.
aliases: ["tokens per second", "generation speed", "prompt processing", "memory bandwidth", "why is it slow", "speed model"]
slots: [text]
status: active
sources:
  - { url: "https://github.com/ggml-org/llama.cpp/discussions/15013", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/discussions/4167", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/discussions/10879", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/benches/dgx-spark/dgx-spark.md", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/tools/quantize/README.md", read: 2026-11-13 }
reviewed: 2026-11-13
---

## Summary

Two numbers describe a text model's speed, and different things limit them.

Generation, in tokens per second, is limited by memory. Each new token reads every active weight
once and the whole cache so far, and the time that takes is bytes divided by the rate at which the
device reads its memory.

Prompt processing, also in tokens per second, is limited by arithmetic. Many tokens are pushed
through at once, the weights are read once for the batch, and the device's matrix kernels set the
pace.

## When it applies

To one request at a time on one machine, which is the case a plan is made for. Serving many
requests together is a different regime: the weights are read once for all of them, and total
throughput rises well above the single-stream figure.

## How it works

Time per generated token is the bytes read per token over the achieved bandwidth, plus the cache
bytes read at the current depth over the same bandwidth, plus a small fixed cost.

For a dense model the bytes per token are the file. For a mixture of experts they are the file
times the active share of the parameters, and the achieved bandwidth is lower, because the reads
are scattered.

Achieved bandwidth is what a device reaches on this work, a fraction of what its memory is rated
for. It is the quantity estimates are built on, and it has to be measured or taken from results:
it cannot be read off a specification.

## Rules

1. Generation speed scales with bytes read per token. Twice the file is half the speed on the same
   device, once the file is large enough for the fixed cost not to matter.
2. A deeper context is slower: the cache read per token grows with depth, by the bytes per token
   of the model's full-attention layers.
3. Where a model is split across devices, the times add. The share in the slower memory dominates.
4. A model read back from disk on every token is bounded by the disk: speed is at most the disk's
   read rate over the bytes missing from memory.
5. Prompt processing is never predicted from a device's rated arithmetic. It is taken from results
   or measured.

## Examples

One published table runs the same 3.8 GB dense file on more than fifty NVIDIA cards. The fastest
generates 300 tokens per second and a mid-range card 77: 1,150 and 290 GB per second achieved.

On one unified-memory machine a dense 3.8 GB file generates 56.7 tokens per second, 217 GB per
second achieved. A 63 GB mixture-of-experts model that reads 4.4 per cent of itself per token
generates 58.7 on the same machine: 2.8 GB per token and 163 GB per second, three quarters of the
dense rate. At a depth of 32,768 tokens it falls to 42.8, as rule 2 predicts.

Two cards one generation apart process a prompt at 14,771 and 14,970 tokens per second, while the
newer one generates 59 per cent faster than the older.

## Limits

The fraction of rated bandwidth a device achieves varies widely. On 38 published rows for one
unified-memory platform it runs from 36 to 84 per cent, with a median of 69, and it falls as the
rated bandwidth rises: the smallest chips reach about 80 per cent and the largest about 40 to 55.

Small models gain less from a fast device than the first rule suggests, because the fixed cost per
token becomes a visible share of the time.

The engine build matters. One chip in the same table went from 94 to 125 tokens per second on the
same file between an early build and a recent one, so a figure without its build is half a figure.

## Notes

Fewer bits are not always faster. In the engine's own table for one 8B model, builds from two to
five bits all generate at about the same speed, and speed only follows size from six bits up. Below
that the cost of unpacking the weights sets the pace.

Published tables are collected from many hands. A figure taken from one is checked against the
physical bound before it is used for anything: the bandwidth it implies cannot exceed what the
device's memory is rated for.

A processor reading system memory follows the same rule with a far lower bandwidth, which the
probe measures. No published table read for this guide covers that case.
