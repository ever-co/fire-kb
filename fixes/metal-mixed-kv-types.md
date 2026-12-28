---
id: fix.metal-mixed-kv-types
type: fix
title: Mixed K and V cache types run attention on the processor on a Mac
brief: >-
  On Apple silicon the pinned llama.cpp runs flash attention on the GPU only when the K and V caches
  have the same type. A mixed pair, such as K at q8_0 and V at q4_0, moves that operation to the
  processor, and reading a prompt and generating both slow down. Keep K and V the same type.
aliases: ["mixed kv cache", "cache-type-k cache-type-v", "slow on Mac", "flash attention Metal", "kv quantisation Mac"]
applies_to: { fact: summary.family, eq: apple }
slots: [text]
status: active
sources:
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/src/ggml-metal/ggml-metal-device.m", read: 2026-11-15 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-context.cpp", read: 2026-11-15 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/src/ggml-backend.cpp", read: 2026-11-15 }
reviewed: 2026-11-15
diagnosis: >-
  The Metal backend refuses flash attention when the K and V cache types differ, so the scheduler
  runs that operation on the processor for every layer.
do_not:
  - "Do not quantise V alone on a Mac: a quantised V turns flash attention on, and with an f16 K the pair is mixed."
  - "Do not turn flash attention off to avoid this: the engine refuses a quantised V cache without it."
---

## Symptoms

Prompt reading and generation are several times slower than the same model with an f16 cache, or
with K and V at one quantised type, on the same Mac. The engine starts and answers normally.

## Cause

At the pinned build the Metal backend accepts flash attention only for equal K and V types: f32,
f16, q8_0, q4_0, q4_1, q5_0, q5_1, and bf16 where the GPU has it (`ggml-metal-device.m:1805-1823`). A
quantised V cache makes the engine turn flash attention on (`llama-context.cpp:4573-4577`), so with
a mixed pair the operation is placed on another backend that accepts it, which is the processor.

## Fix

Start the server with the same type for both caches: both f16, both q8_0 or both q4_0. Where memory
forces a smaller cache, lower both together, or shorten the context before quantising further.

## What not to do

Do not mix types to save a little memory on a Mac, and do not switch flash attention off: with a
quantised V cache the engine then refuses to start.

## Notes

No serve recipe here sets the cache types yet. This is recorded for when one does.
Not run on a Mac: read from the source.
