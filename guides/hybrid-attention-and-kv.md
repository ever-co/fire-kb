---
id: guide.hybrid-attention-and-kv
type: guide
title: Hybrid attention and the size of the cache
brief: >-
  Current model families mix layer kinds: some keep a cache that grows with every token, some keep
  one that stops at a window, some keep a small fixed state. A cache formula that treats every layer
  alike over-states them two to six times. This guide says how each kind is sized and what each
  field of a model entry's attention list means.
aliases: ["KV cache", "hybrid attention", "linear attention", "sliding window attention", "kv formula", "attention layout"]
slots: [text]
status: active
sources:
  - { url: "https://huggingface.co/Qwen/Qwen3.5-4B/blob/851bf6e806efd8d0a36b00ddf55e13ccb7b8cd0a/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.8-27B/blob/37561816e66b5b9153b1b64c10968c18c1e6f4a0/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/google/gemma-4-12B-it/blob/43c9d014b231474fa7212dbb48a762566c2b255d/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/google/gemma-4-12B-it/blob/43c9d014b231474fa7212dbb48a762566c2b255d/README.md", read: 2026-11-13 }
  - { url: "https://huggingface.co/openai/gpt-oss-120b/blob/b5c939de8f754692c1647ca79fbf85e8c1e70f8a/config.json", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/benches/dgx-spark/dgx-spark.md", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/discussions/15013", read: 2026-11-13 }
reviewed: 2026-11-13
---

## Summary

A model entry lists its layers by kind, and the cache is the sum over that list. Three kinds are in
use. A full layer keeps keys and values for every token of the context. A sliding layer keeps them
for the last tokens only, up to its window. A linear layer keeps no per-token cache at all, only a
state of fixed size per sequence.

Only full layers make a long context expensive. In the families entered here they are a quarter,
a sixth or a half of the stack.

## When it applies

Whenever the cache of a text model is sized, which is every time the memory planner runs, and
whenever the cost of a longer context is estimated, because the same bytes are read again for every
generated token.

It applies to the model entries of this knowledge base as they are. A model whose layers are all
full attention is the simple case of the same rule: one entry of kind full.

## How it works

Each item of `architecture.attention` describes a group of layers of one kind:

| Field | Meaning |
|---|---|
| `type` | `full`, `sliding` or `linear` |
| `layers` | how many layers are in the group |
| `kv_heads`, `head_dim` | per layer: key-value heads and the width of one |
| `window` | per layer, sliding only: the tokens it keeps |
| `state_bytes_per_seq` | linear only: bytes for the whole group, per sequence |

Per layer and per token a full or sliding group stores two tensors of `kv_heads` times `head_dim`
values. A full group multiplies that by the context, a sliding group by the smaller of context and
window. The counts in the list add up to `architecture.layers`.

## Rules

1. Never size a cache from the layer count alone. Sum the groups.
2. `state_bytes_per_seq` is a total for its group, not a figure per layer, and is counted once per
   sequence however long the context.
3. The values in an entry are per layer for heads, width and window, and per group for the layer
   count and the state. Reading a per-layer field as a total, or the reverse, is the mistake this
   table exists to prevent.
4. Where an engine log reports the cache it allocated, the log wins over the sum.

## Examples

Bytes per token of context at sixteen bits, from the entries:

| Model | Full layers of all | Per token | All-layer formula |
|---|---|---|---|
| Qwen3.5 4B and 9B | 8 of 32 | 32 KiB | 128 KiB |
| Qwen3.8 27B | 16 of 64 | 64 KiB | 256 KiB |
| Qwen3.6 35B-A3B | 10 of 40 | 20 KiB | 80 KiB |
| gpt-oss-120b | 18 of 36 | 36 KiB | 72 KiB |
| Gemma 4 12B | 8 of 48 | 16 KiB | far more |

The windowed layers of Gemma 4 12B hold 0.31 GiB in total once the context passes 1,024 tokens, and
those of gpt-oss-120b under 5 MiB. The linear layers of Qwen3.8 27B hold 144 MiB per sequence.

## Limits

The fixed state of a linear group is computed, not published: value heads times key width times
value width times four bytes per layer, from the configuration. The short convolution state beside
it, a few per cent, is left out, and no engine log has confirmed the figure.

One publisher states that its full layers keep keys and values as a single tensor. The list has no
field for that, so those layers are counted as two tensors and their cache is over-stated by up to
a factor of two. The error is on the safe side.

Layer kinds this list cannot describe at all, such as a compressed or latent cache, would need a
measured figure per token instead; no model entered here needs one.

## Notes

The sum was checked against one published measurement. On one unified-memory machine,
gpt-oss-120b generates 58.7 tokens per second with an empty context and 42.8 at a depth of 32,768
tokens. Reading 36 KiB per token of depth, 1.2 GB at that depth, at the rate the same machine
reaches on a dense model predicts 44; for gpt-oss-20b and its 24 KiB the prediction is 64 against a
measured 61.7. Both are within five per cent, on one machine.

That is evidence that the layer lists of those two entries are right, and none for the others.
