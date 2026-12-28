---
id: fix.small-vram-card-restart-loop
type: fix
title: A model on a small card runs out of memory and restarts in a loop
brief: >-
  A card with little memory of its own cannot hold a model, its context and the engine's working
  memory together. The engine then fails to allocate when it loads, or is ended by the system as
  the context fills, and a service that restarts it without looking repeats the failure while
  setup reports success. A plan sized from the card's free memory avoids it.
aliases: ["cudaMalloc failed", "out of memory", "exit 137", "2 GB card", "4 GB card", "restart loop", "OOM"]
applies_to:
  all:
    - { fact: summary.best_device_id, ne: cpu }
    - { fact: "gpus[best].vram_total_bytes", lt: 8589934592 }
slots: [text]
status: active
signals:
  - { log_matches: "cudaMalloc failed: out of memory" }
  - { exit_code: 137 }
sources:
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/src/ggml-cuda/ggml-cuda.cu", read: 2026-11-19 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/tools/server/README.md", read: 2026-11-13 }
reviewed: 2026-11-19
diagnosis: >-
  The model, its context and the engine's working memory do not fit the card's free memory, and
  the engine was started again without a smaller plan.
do_not:
  - "Do not raise the context above the plan's on a card under 8 GiB to meet a floor set for another purpose."
  - "Do not report a setup as done because the server's port answers: ask the model a question."
---

## Symptoms

The server ends while loading, with a line that an allocation on the card failed, or it loads and
is ended by the system later, as a long prompt fills the context (status 137 on Linux). A service
starts it again and the same happens. A health check made between two restarts can pass.

## Cause

Two cases. A card of 2 to 4 GiB was given a model placed wholly on it, although what is free after
the display's share holds no model worth serving. Or a card under 8 GiB was started with a context
far above what was planned, for example a large floor meant for agents, and the cache for that
context does not fit beside the weights.

## Fix

Plan again from the card's free memory as the probe reports it now: a smaller model, a shorter
context, or the model on the processor with the card unused. The class rules here treat a card
under 2 GiB as no card. Where a purpose needs a long context, choose the model for the context,
not the context for the model.

## What not to do

Do not restart without changing the plan. Do not close the gap by quantising the cache on a card
this small before shortening the context.

## Notes

The engine's own fitter keeps a margin per device and will not go below a context of 4,096; the
serve recipe here starts it with the fitter off and the plan's values, so the plan must be right.
Both cases were reported from the field for small NVIDIA cards; this project has no card.
