---
id: fix.vllm-context-larger-than-cache
type: fix
title: vLLM has too little memory left for one request at full context
brief: >-
  vLLM divides its memory between the weights and the key-value cache when it starts. Where what is left for
  the cache does not hold a single request at the context asked for, it stops and prints the two sizes. How
  much one request needs differs several times over between models of like size, so a share of memory that
  suits one model does not carry over to the next.
aliases: ["KV cache is needed, which is larger than the available KV cache memory", "max seq len", "estimated maximum model length", "Decreasing max_model_len", "gpu-memory-utilization too low"]
slots: [text]
status: active
signals:
  - { log_matches: "To serve at least one request with the model's max seq len" }
sources:
  - { url: "https://github.com/vllm-project/vllm/blob/5d8fb5b037fee1be5cb579ce992bf22ca201882e/vllm/v1/core/kv_cache_planning.py", read: 2026-12-13 }
  # The case on a GB10, with its numbers and how the share was worked out.
  - { url: "https://github.com/hiceron/spark-nvfp4-lab/blob/dbb2aafd4683db6d65194e4ba1448410246a865f/TROUBLESHOOTING.md", read: 2026-12-13 }
reviewed: 2026-12-13
diagnosis: >-
  The memory left for the key-value cache is smaller than one request needs at the context the engine
  was started with.
do_not:
  - "Do not raise the engine's share of memory on a GB10 without counting the reserve first: there it can stop the whole machine."
---

## Symptoms

The weights load, and the engine then ends with a message that names the context length, the cache one
request needs and the cache memory available. Newer versions add the longest context that would fit.

## Cause

The cache of one request grows with the context and depends on the model: its full-attention layers,
their heads and the cache's number format. On one GB10, at 262,144 tokens, a 35B mixture of experts
with an 8-bit cache needed about 3.25 GiB, and a dense 27B with a 16-bit one 27.14, where 21.51 were
left.

## Fix

In this order:

- shorten the context to what the purpose needs, or to the length the message names;
- keep the cache in 8 bits, where the model's files carry the scales for it;
- raise the engine's share, when the machine has the memory. What the engine uses beside the cache is
  its share of the total less the cache it reported. Add the cache one request needs, and divide by
  the total.

On that GB10 the engine's share was 0.55 of 121.63 GiB, so 66.9. Less the 21.51 it reported, 45.4 went
beside the cache. Plus 27.14 for one request makes 72.5, and 72.5 / 121.63 is a share of 0.60. The
report itself puts the line at about 0.65 and ran at 0.70, so some room belongs on top.

## What not to do

Do not carry a share over from another model of the same size.

## Notes

The memory planner here counts the cache before an engine is started, so this message after a plan
says that the plan's model facts or the engine's defaults were wrong.
