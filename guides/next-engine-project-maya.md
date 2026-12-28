---
id: guide.next-engine-project-maya
type: guide
title: project-maya, a multi-GPU engine that stays "next"
brief: >-
  project-maya runs four very large mixture-of-experts model families on one to sixteen NVIDIA or AMD
  cards, keeping the busiest experts on the cards, more in RAM and the rest on an NVMe drive. It ships
  source only and compiles on the machine, so Fire does not install it in v1. This guide holds what a
  later engine article needs.
aliases: ["project-maya", "Project Maya", "maya", "engine.project-maya", "multi-GPU MoE engine"]
slots: [text]
status: active
sources:
  - { url: "https://api.github.com/repos/mw00/project-maya", read: 2026-11-18 }
  - { url: "https://api.github.com/repos/mw00/project-maya/releases?per_page=3", read: 2026-11-18 }
  - { url: "https://github.com/mw00/project-maya/blob/v1.1.67/README.md", read: 2026-11-18 }
  - { url: "https://github.com/mw00/project-maya/blob/v1.1.67/LICENSE", read: 2026-11-18 }
  - { url: "https://github.com/mw00/project-maya/blob/v1.1.67/SECURITY.md", read: 2026-11-11 }
  - { url: "https://github.com/mw00/project-maya/blob/v1.1.67/docs/SETUP.md", read: 2026-11-11 }
  - { url: "https://github.com/mw00/project-maya/blob/v1.1.67/docs/MEMORY.md", read: 2026-11-11 }
reviewed: 2026-11-18
---

## Summary

project-maya serves a small set of very large mixture-of-experts models (GLM-5.3 and its Flash
variant, DeepSeek-V4.1-Flash, MiniMax-M3.1-Flash) with a hand-written engine per model. It keeps the
experts a conversation uses most in the cards' memory, the next ones in pinned system memory and the
rest on an NVMe drive, and moves them as the conversation goes. It splits layers across up to sixteen
cards and has tensor parallelism for two of the models. It answers OpenAI, Anthropic and Responses
requests on loopback. MIT licence; release v1.1.67 on 2026-11-18.

Fire does not install it in v1: its releases are tags with no files (none on 2026-11-11 across all of
them, none on the three newest on 2026-11-18), so an install compiles the engine on the user's
machine, which Fire does not do: such engines stay "next".

## When it applies

A workstation with one or more cards of 24 GB or more and 64 to 512 GB of RAM, where one of its four
model families is wanted at tens of tokens a second. Machines of that kind report 15 to 150 tokens a
second for GLM-5.3-Flash on one to three cards (the project's own table, self-reported, single
stream).

Not for a machine without a card: there is no processor-only path. Not under WSL2.

## How it works

The engine measures at start how fast the processor and the PCIe link are, and decides per layer
whether a missing expert is copied to the card or computed in RAM by the processor. A calibration
run (10 to 15 minutes) tunes that split, the threads and the drive's read size, and keeps a setting
only when it is faster. The engine pins all of free RAM but about 6 GB at start, so the machine is
effectively given to it while it runs, unless an idle unload is set.

## Rules

- Fire offers it nowhere until two things hold: a release that carries a hashed build per platform,
  or signed binaries built by Ever; and a status in Fire that lists an
  engine without offering it (K10, R-K10-1).
- Its install script fetches source from the default branch and one dependency as an unhashed
  archive; none of the four supply-chain levels Fire accepts fits that.

## Limits

- Requirements (README at v1.1.67): NVIDIA from compute capability 7.0, or AMD with ROCm 7; Linux
  x86-64 or Windows 10 and 11 native, macOS experimental; 32 GB of RAM at least.
- Build on the machine: a CUDA toolkit (12.8 or 13) or the ROCm SDK, a C++ compiler (Visual Studio
  2022 Build Tools on Windows) and Python 3.10, 20 to 40 minutes per build and per update.
- Several releases a day, with regressions reported between neighbouring ones.

## Notes

It grew out of another tiering engine and keeps that engine's copyright line beside its own. Some
offered model builds have refusals removed; those would not be offered by default.
