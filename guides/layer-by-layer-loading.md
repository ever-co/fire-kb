---
id: guide.layer-by-layer-loading
type: guide
title: Layer-by-layer loading, and why Fire does not offer it for chat
brief: >-
  Some tools run a model larger than the machine by reading one layer at a time from disk for every
  token. It works with a few GB of card memory, but each token re-reads the model, so an answer takes
  minutes. AirLLM is the best-known such library. Fire does not offer it for interactive use; this
  guide says why and when it is acceptable.
aliases: ["AirLLM", "airllm", "engine.airllm", "layer streaming", "run a 70B model on 4 GB", "layer by layer"]
slots: [text]
status: active
sources:
  - { url: "https://api.github.com/repos/lyogavin/airllm", read: 2026-11-18 }
  - { url: "https://api.github.com/repos/lyogavin/airllm/releases?per_page=3", read: 2026-11-18 }
  - { url: "https://github.com/lyogavin/airllm/blob/main/README.md", read: 2026-11-11 }
  - { url: "https://github.com/lyogavin/airllm/blob/main/air_llm/airllm/airllm_base.py", read: 2026-11-11 }
  - { url: "https://github.com/lyogavin/airllm/blob/main/air_llm/setup.py", read: 2026-11-11 }
  - { url: "https://github.com/lyogavin/airllm/issues/364", read: 2026-11-11 }
  - { url: "https://github.com/lyogavin/airllm/issues/374", read: 2026-11-11 }
reviewed: 2026-11-18
---

## Summary

Layer-by-layer loading splits a checkpoint into one file per layer and, for every forward pass,
loads a layer onto the device, runs it, frees it and moves to the next. Only one layer has to fit, so
a 70B model runs with a few GB of card memory. The price is that every generated token reads the
whole model (or, for mixture-of-experts models, every routed expert) from disk again.

AirLLM (Apache-2.0, Python, 4.0.0 on 2026-09-05) is the library most people mean. It is a library,
not a server: no HTTP API, no chat template handling in its core, no batching.

## When it applies

Only where minutes per answer are acceptable and nothing else fits: a one-off batch job or an
evaluation on a machine whose memory is far below the model. For chat, coding or anything a person
waits on, an engine that keeps weights resident or streams only the experts a token uses is the
answer, even with a smaller model.

## How it works

The time per token is at least the bytes read divided by the drive's read rate. A dense 70B model in
16-bit is about 140 GB per token; at 7 GB/s that is about 20 seconds before any arithmetic (our
arithmetic, not a published figure). Users report 28.6 seconds a token for a 3B model on Windows and
about 30 minutes for one answer from a 20B model. The project publishes memory figures only, no speed.

## Rules

- Fire does not offer it for any interactive slot, on any machine.
- Were it ever offered for batch use, three things would be needed first: a server around it written
  by Fire, an allow-list of architectures (it falls back to running a model repository's own Python
  code when it does not know an architecture), and refusing legacy pickle checkpoints, which it loads
  without the safe mode.

## Limits

- Disk use is about twice the model: the original plus the per-layer copy.
- Optional 4- and 8-bit compression cuts the bytes read; its claimed speed-up is disputed in the
  project's issues.

## Notes

Engines that keep hot experts on the card and the rest in RAM or on NVMe give tokens per second where
this gives seconds or minutes per token; see `guide.next-engine-project-maya` for one of them.
