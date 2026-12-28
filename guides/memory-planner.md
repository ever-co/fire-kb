---
id: guide.memory-planner
type: guide
title: The memory planner
brief: >-
  How much memory a model needs on a device before anything is downloaded: the file's size, a cache
  that depends on the layers and the context, a fixed state, the engine's buffers and a margin. It
  says where each number comes from, and what is given up first when the total does not fit.
aliases: ["memory planner", "does it fit", "fit", "KV cache size", "VRAM needed", "memory estimate", "memory budget", "memory to spare"]
slots: [text]
status: active
sources:
  - { url: "https://github.com/ever-co/fire/blob/fd98078b96a428d07c513e6a767848d84b836af6/crates/fire-types/src/estimate.rs", read: 2026-12-27 }
  - { url: "https://github.com/ever-co/fire/blob/fd98078b96a428d07c513e6a767848d84b836af6/crates/fire-estimate/src/memory.rs", read: 2026-12-27 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/tools/server/README.md", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/tools/quantize/README.md", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-context.cpp", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/tools/server/server-context.cpp", read: 2026-11-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.8-27B/blob/37561816e66b5b9153b1b64c10968c18c1e6f4a0/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/unsloth/Qwen3.8-27B-GGUF?blobs=true", read: 2026-11-13 }
  - { url: "https://huggingface.co/openai/gpt-oss-120b/blob/b5c939de8f754692c1647ca79fbf85e8c1e70f8a/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/ggml-org/gpt-oss-120b-GGUF?blobs=true", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-memory-recurrent.cpp", read: 2026-11-15 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-kv-cache.cpp", read: 2026-11-15 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-kv-cache-iswa.cpp", read: 2026-11-16 }
  # Windows a formula offered, beside those a full prompt proved.
  - { url: "https://github.com/MiaAI-Lab/Qwen3.8-27B-16gb-NVIDIA-GPUs-one-click-install/blob/bbb11db4b7ff688a62841c68e0892fa099bc3362/README.md", read: 2026-12-13 }
reviewed: 2026-12-20
---

## Summary

For one candidate, meaning one build of one model at one context on one placement, the planner adds
five terms per device: the weights, the cache, the fixed state, the engine's buffers and a margin.
The candidate fits when every device's total is within what that device may hold.

The planner works before a download. The weights are the size of the pinned file. The cache and
the state follow from the layer list in the model entry. The engine can state the size of its
buffers. When that size is unknown, the buffers still need space at run time. The margin is policy.

Read each device separately. Subtract the reserved margin from its budget once to get usable
memory. What other slots already hold and what this slot needs both come out of that amount.
The rest is spare. Count a shared pool only once. Free system memory cannot be added to the
space left on a separate graphics card without changing the placement.

## When it applies

For every candidate before ranking, and again at the checkpoint after the engine is installed. A
candidate that does not fit in any placement is not offered, whatever its other merits.

The budget it is compared with is the usable model memory of the best device, and, for a placement
that keeps part of the model in system memory, the available system memory less its own margin.

When space is tight, start with the largest charge on that device. If it is the context cache,
try a shorter context and plan again. A window that has already filled can stay the same size,
and fixed state does not shrink with context. If weights dominate, compare a smaller file.
If another slot holds the space, compare a plan with fewer simultaneous slots. Check the new
plan on every device before accepting it.

## How it works

| Term | Where it comes from |
|---|---|
| Weights | the `bytes` of the artifact pin the build names |
| Cache | the model entry's attention list, the context and the cache type |
| State | `state_bytes_per_seq` of the linear entries |
| Buffers | the terms of `buffers` in the engine's article: a fixed scratch, a size per vocabulary entry, state copies |
| Margin | the key of `headroom` in the thresholds policy for where the model sits |

The weights are never derived from a parameter count: a file mixes precisions. Sequences served at
once share the full layers' cache; each adds its own windows, state and checkpoint copies.

A full entry costs two tensors of `kv_heads` times `head_dim` values per token and layer. A sliding
entry costs the same but stops growing at its `window`. A linear entry adds nothing per token. One
value is two bytes at the default cache type and 8.5 bits at the eight-bit type.

`snapshots_per_sequence` counts copies of the linear state and window.

## Rules

1. Context first. When a candidate does not fit, the context comes down towards the intent's
   minimum before anything else changes. The served context is the largest that fits.
2. Then the cache type, from sixteen bits to eight.
3. Then the next build down the ladder, never below the floor of the model's size class.
4. Then another placement: the expert weights of a mixture-of-experts model in system memory, or
   some layers there for a dense one. Both fit more and run slower.
5. A model that overflows memory and is read back from disk on every token is offered only for the
   intent that puts quality first, with a plain warning.
6. Each device takes one margin, once, and a margin is never spent to make something fit.

## Examples

Qwen3.8 27B at four bits, 65,536 tokens, eight-bit cache, one sequence. Weights 16.56 GB, which is
15.4 GiB. Cache: 16 full layers of 4 heads by 256 are 64 KiB per token at sixteen bits, so 4.0 GiB,
and 2.1 GiB at eight bits. State 0.14 GiB. Buffers 0.5 GiB, and one checkpoint's copy of the
state, 0.14 GiB. Margin 1 GiB. About 19.3 GiB, inside a card of 24 GiB.

gpt-oss-120b at its whole context of 131,072 tokens, sixteen-bit cache. Weights 63.39 GB, which is
59.0 GiB. Cache: 18 full layers of 8 heads by 64 are 36 KiB per token, so 4.5 GiB; the 18 windowed
layers add under 5 MiB, and one checkpoint's copy of their window as much again. Buffers 0.5 GiB,
with 22.5 MiB more for the 640 cells the windowed layers keep beyond their window (a batch of 512,
rounded up to 768 with the window).
Margin 1 GiB. About 65 GiB.

**A sum and its proof.** On 14.7 GB others filled windows of 148,480 and 77,824 tokens with two builds
of one 27B model. Their formula had offered 69,888 and none.

## Limits

The buffer term is the weakest. The engine publishes no figure for its working memory; the 0.5
GiB of scratch in its article is this project's proposal, with nothing measured behind it.

The logits part is exact and small: four bytes per vocabulary entry, one output row a sequence.

A sliding cache keeps a batch of 512 cells beyond its windows, rounded with them to a multiple of
256 (`tokens_per_sliding_cache`, `sliding_cache_multiple`): 160 MiB for Gemma 4 12B. The engine caps
it at the context and the term does not, so below about 2,560 tokens the plan counts more.

For a mixture-of-experts model, how many bytes of the file are expert weights is not published, so
the split between card and system memory cannot be exact before the file is on disk.

Where full layers keep keys and values as one tensor, the rule above counts them twice.

The engine keeps its checkpoints in system memory; a plan with layers on a card counts them on
the card.

## Notes

A formula that multiplies one cache size by every layer over-states these models several times
over: four times for the linear-attention families, twice for the alternating one and six times
for the windowed one at long contexts. The guide on hybrid attention explains each layer kind.

Each place a model sits has one margin. On a card's own memory it is `vram_gib`: the engine keeps
1,024 MiB per device when it fits a model, and the policy matches it, on top of what the class rule
kept for the display. In memory a card shares with the system it is `unified_gib`, on the processor
`processor_gib`; both are zero, because the class rule already kept the system's share and the
planner fills exactly the usable model memory the tier was read from. Beside a card it is
`ram_gib`, the desktop's share: there no class rule has kept anything.

The engine will not shrink a context below 4,096 tokens. Swap and page files never count as memory
here.
