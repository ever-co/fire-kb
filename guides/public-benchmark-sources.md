---
id: guide.public-benchmark-sources
type: guide
title: Public benchmark sources, and what may be taken from each
brief: >-
  Published speed figures help seed and check the estimator, but most collections state no licence and
  many hold estimates rather than measurements. This guide lists the public sources the project reads,
  each with its licence as read, and whether a figure may be imported, cited one at a time, or only
  linked. No source's table is copied into the knowledge base.
aliases: ["benchmark sources", "public benchmarks", "speed tables", "leaderboard", "where do the speed numbers come from", "public rows"]
slots: [text]
status: active
sources:
  - { url: "https://github.com/ggml-org/llama.cpp/discussions/15013", read: 2026-11-11 }
  - { url: "https://github.com/ggml-org/llama.cpp/discussions/10879", read: 2026-11-11 }
  - { url: "https://github.com/ggml-org/llama.cpp/discussions/4167", read: 2026-11-11 }
  - { url: "https://github.com/ggml-org/llama.cpp/discussions/16578", read: 2026-11-11 }
  - { url: "https://docs.github.com/en/site-policy/github-terms/github-terms-of-service", read: 2026-11-18 }
  - { url: "https://api.github.com/repos/cjpais/LocalScore", read: 2026-11-18 }
  - { url: "https://www.localscore.ai/about", read: 2026-11-11 }
  - { url: "https://tokatlas.github.io/data/sources.json", read: 2026-11-18 }
  - { url: "https://api.github.com/repos/tokatlas/tokatlas.github.io", read: 2026-11-18 }
  - { url: "https://llmcheck.net/data/benchmarks.json", read: 2026-11-18 }
  - { url: "https://api.github.com/repos/XiongjieDai/GPU-Benchmarks-on-LLM-Inference", read: 2026-11-18 }
  - { url: "https://www.hardware-corner.net/gpu-llm-benchmarks/", read: 2026-11-11 }
  - { url: "https://siliconscore.com/benchmarks.json", read: 2026-11-11 }
  - { url: "https://openbenchmarking.org/test/pts/llama-cpp", read: 2026-11-11 }
  - { url: "https://tensorfold.dev/benchmarks", read: 2026-11-15 }
reviewed: 2026-11-18
---

## Summary

The estimator's priors come from three kinds of rows: `ours` (measured by the project on
a known machine), `user-shared` (from people who switched sharing on, under CC BY 4.0)
and `public` (a published figure, cited). This guide governs the third kind. A number is
a fact and may be cited with its source; a collection of numbers is a work, and is reused only under a
licence that allows it. Most public collections state none.

## When it applies

Whenever a contributor adds a `public` row, or a guide or tuning article quotes a published speed.

## How it works

Three uses, one per source:

- **import**: the source states a licence that allows reuse (for example CC BY 4.0) on the data
  itself; only its measured rows are taken, with attribution in `source_url`, never its estimates.
- **cite**: one figure at a time, as an anchor row, with the URL of the post or result and the date
  read; the setup the figure was measured on must be stated beside it.
- **link**: named as a place to look, never copied, not even one figure at a time without first
  finding the figure's original post.

## Rules

| Source | Licence of its data, as read | Use |
|---|---|---|
| llama.cpp's scoreboard discussions (CUDA, Vulkan, Apple, DGX Spark) | none; GitHub's terms | cite: each post names build, card, settings |
| LocalScore | code Apache-2.0; no licence stated for results | link |
| Token Atlas | none stated (each row points to its own source) | link: follow the row to its original, then cite that |
| LLMCheck | none in its data file (2026-11-14); a third party lists CC BY 4.0 | link until it states one itself; most rows are estimates |
| GPU benchmarks repository (XiongjieDai) | none; last updated 2024-05 | link: old builds, useful for shape only |
| Hardware Corner, Silicon Score | none stated | link |
| OpenBenchmarking.org llama.cpp profile | not read (the site refused the request) | link |
| TensorFold's benchmark board | none stated for data (the engine is Apache-2.0) | cite, one result at a time, as delivered speed of that engine with drafting allowed |

## Limits

- A figure measured on another engine, build or setting is evidence for that engine only.
- Self-reported collections without checks can carry wrong hardware; a cited figure passes the
  physics check of `guide.speed-physics` before it enters a row.
- Shared figures never make a recipe `verified`; only the project's own recorded runs do.

## Notes

Licences change; each source's `read` date says when it was last checked, and the review interval of
this guide re-checks them.
