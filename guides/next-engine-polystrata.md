---
id: guide.next-engine-polystrata
type: guide
title: PolyStrata, Strata with a second engine for eleven more models, stays "next"
brief: >-
  PolyStrata is Strata's package with one engine added, `strata-poly`, which runs eleven more
  mixture-of-experts models on a card smaller than the model. Its one prebuilt file is two Windows
  programs for NVIDIA cards, with no server, so Fire does not install it in v1. This guide holds
  what a later engine article needs, and two switches any recipe keeps off.
aliases: ["PolyStrata", "polystrata", "strata-poly", "engine.polystrata", "Strata fork", "experimental speed projection", "tail-skip"]
slots: [text]
status: active
sources:
  - { url: "https://api.github.com/repos/simplexai-labs/PolyStrata", read: 2026-11-19 }
  - { url: "https://api.github.com/repos/simplexai-labs/PolyStrata/releases?per_page=6", read: 2026-11-19 }
  - { url: "https://api.github.com/repos/simplexai-labs/PolyStrata/releases/tags/v0.1.45-poly.10", read: 2026-11-19 }
  - { url: "https://github.com/simplexai-labs/PolyStrata/blob/v0.1.45-poly.10/README.md", read: 2026-11-19 }
  - { url: "https://github.com/simplexai-labs/PolyStrata/blob/v0.1.45-poly.10/LICENSE", read: 2026-11-19 }
  - { url: "https://github.com/simplexai-labs/PolyStrata/blob/v0.1.45-poly.10/SECURITY.md", read: 2026-11-19 }
  - { url: "https://github.com/simplexai-labs/PolyStrata/blob/v0.1.45-poly.10/docs/FAQ.md", read: 2026-11-19 }
  - { url: "https://github.com/simplexai-labs/PolyStrata/blob/v0.1.45-poly.10/docs/INSTALL.md", read: 2026-11-19 }
  - { url: "https://github.com/simplexai-labs/PolyStrata/blob/v0.1.45-poly.10/docs/HOW_IT_WORKS.md", read: 2026-11-19 }
  - { url: "https://github.com/simplexai-labs/PolyStrata/blob/v0.1.45-poly.10/data/experimental-speed-projection/README.md", read: 2026-11-19 }
  # The release's one file: its central directory and its build record, read by range requests.
  - { url: "https://github.com/simplexai-labs/PolyStrata/releases/download/v0.1.45-poly.10/strata-poly-windows-x64-3a95fb8cdef41631.zip", read: 2026-11-19 }
  # How the second engine places experts, its backends and its server, as read in its source.
  - { url: "https://github.com/simplexai-labs/PolyStrata/blob/main/docs/BACKENDS.md", read: 2026-11-15 }
  - { url: "https://github.com/simplexai-labs/PolyStrata/issues/168", read: 2026-11-15 }
reviewed: 2026-11-19
---

## Summary

PolyStrata is `engine.strata`'s package kept whole, with a second engine beside Strata's own:
`strata-poly`. Strata's engine runs one model family. The second runs eleven more
mixture-of-experts models: GLM 5.3 Flash, DeepSeek V4 Flash, LFM2.5, Flint, Qwen3.6-35B-A3B,
Clover, Ornith 1.5, Gemma 4 26B-A4B, Tiel Coder, MiniCPM-V 4.7 and Kolibri 1. Its publisher,
simplexai-labs, calls all eleven experimental: they ran on one PC with a 32 GB card, eight of them
also on a laptop with an 8 GB card. MIT licence, with Strata's copyright line beside its own.
Release v0.1.45-poly.10 on 2026-11-18.

Fire does not install it in v1. The release holds one file, two Windows programs, and everything
that serves a model is in the source tree.

## When it applies

When a later engine article for it is written, and when a person asks why it is not offered.

Its case over Strata alone is those eleven models on one NVIDIA card of 8 GB or more, with 18 to
33 GB of system memory beside it for the smaller nine; the two largest need 72 to 96 GB beside a
32 GB card and were run on Linux only. Two models of this knowledge base are among the eleven,
Qwen3.6-35B-A3B and Gemma 4 26B-A4B. Whether it reads the builds pinned here was not checked.

Not for a machine without a card: the processor computes the experts the card does not hold and
never runs a model alone.

## How it works

`strata-poly` maps a GGUF file into memory and picks its model code from the file's architecture
name. The card holds what every token needs and a cache of the experts used most; the rest stay
in system memory or are read from the SSD, with the next layer's likeliest experts read ahead.

As in Strata, the HTTP server is a Python program that starts the engine as a child and speaks a
private protocol to it. It answers the common chat request shape and one other vendor's message
shape, binds the loopback address by default, and takes its key from a run configuration file or
an environment variable.

Its installer is a script run from a source checkout. On Windows it fetches the release's engine
and NVIDIA's runtime libraries as Python packages; on Linux and on a Mac it compiles the engine.

## Rules

- Any recipe for it keeps the option its documentation calls the experimental speed projection
  **off**, and Fire never offers it: `--experimental-speed-projection off` at setup, and nothing
  loaded at start. It is not a speed option. Its own notice says it removes a direction from the
  model so that the model refuses far fewer requests.
- Any recipe keeps `--tail-skip` **off**: `STRATA_ROUTE_TAIL_SKIP=0`. The installer starts Qwen3.6
  with `--tail-skip 6`, which skips low-ranked experts that are not on the card and changes the
  answers.
- Fire offers it nowhere until a release carries the server with the engine, and Fire has a status
  that lists an engine without offering it (K10, R-K10-1).

## Limits

- The one prebuilt file: 64-bit Windows, NVIDIA cards of compute capability 7.5, 8.0, 8.6, 8.9 and
  12.0, CUDA 13.0, driver 580 or newer, a processor with AVX2. Three entries: `strata-poly.exe`, a
  picture reader and a build record; 170,203,826 bytes, 373,059,774 unpacked.
- Its only digest is the release API's
  (`36e684e6f0d8f162845313f58c3c9663413dbfe87e53d0d6d70313dba588d260`). The publisher states none,
  and the file's name carries a hash of the source it was built from: it belongs with that commit
  of the source tree.
- The zip holds no CUDA runtime and no server. Linux, AMD cards and Apple silicon are builds on the
  machine, which Fire does not do.
- Its engines stay at Strata's 0.1.45 while `engine.strata` pins 0.1.62.

## Notes

Nothing here has run: read from the release, the documentation at its tag and the zip's own
listing. How the second engine places experts was read in its source on 2026-11-15, on the main
branch of that day.

Both switches are output-changing options in the sense of `guide.llama-cpp-tuning-candidates`: a
tuning never tries them, and a plan never sets them without a person's own choice. One of them
ships under a name that says speed.

The second engine exists because Strata's maintainer declined a request for other model
families; its author writes that the work should move to Strata if Strata takes them.
