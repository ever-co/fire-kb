---
id: engine.whisper-cpp
type: engine
title: whisper.cpp (whisper-server)
brief: >-
  The speech-to-text engine of the Whisper models, on the same tensor library as llama.cpp. Its
  server answers one transcription at a time, on a path Fire sets to the OpenAI-style route. It
  reads WAV only, so Fire converts other recordings first. Pinned for Windows and Linux on the
  processor and for NVIDIA cards on Windows.
aliases: ["whisper.cpp", "whisper-server", "whisper cpp", "speech to text engine"]
slots: [stt]
status: active
licence: { spdx: MIT, boundary: none }
upstream: { repo: ggml-org/whisper.cpp, cadence: "numbered builds; the version tags carry no files" }
pin: { build: b5454, pinned: 2026-11-17 }
supply_chain: hashed-archive
sources:
  - { url: "https://api.github.com/repos/ggml-org/whisper.cpp/releases/tags/b5454", read: 2026-11-20 }
  - { url: "https://github.com/ggml-org/whisper.cpp/blob/d1be6fde11ac6e0407606b4e42fe72d34add8037/examples/server/README.md", read: 2026-11-17 }
  - { url: "https://github.com/ggml-org/whisper.cpp/blob/d1be6fde11ac6e0407606b4e42fe72d34add8037/examples/server/server.cpp", read: 2026-11-17 }
  - { url: "https://github.com/ggml-org/whisper.cpp/blob/d1be6fde11ac6e0407606b4e42fe72d34add8037/README.md", read: 2026-11-17 }
  - { url: "https://github.com/ggml-org/whisper.cpp/blob/d1be6fde11ac6e0407606b4e42fe72d34add8037/.github/workflows/release.yml", read: 2026-11-19 }
  - { url: "https://github.com/ggml-org/whisper.cpp/blob/d1be6fde11ac6e0407606b4e42fe72d34add8037/ggml/src/ggml-cuda/CMakeLists.txt", read: 2026-11-19 }
  # The other archives of the pinned release, listed and never unpacked or run (DECISIONS.md K-37).
  - { url: "https://github.com/ggml-org/whisper.cpp/releases/download/b5454/whisper-bin-win-cpu-arm64.zip", read: 2026-11-19 }
  - { url: "https://github.com/ggml-org/whisper.cpp/releases/download/b5454/whisper-bin-win-cuda-12.4.0-x64.zip", read: 2026-11-19 }
  - { url: "https://github.com/ggml-org/whisper.cpp/releases/download/b5454/whisper-bin-ubuntu-x64.tar.gz", read: 2026-11-19 }
  - { url: "https://github.com/ggml-org/whisper.cpp/releases/download/b5454/whisper-bin-ubuntu-arm64.tar.gz", read: 2026-11-19 }
reviewed: 2026-11-21
# What Fire installs, in the order it prefers there (DECISIONS.md K-21, K-37).
platforms:
  - { os: windows, arch: x86_64, backends: [cuda12, cpu] }
  - { os: windows, arch: arm64, backends: [cpu] }
  - { os: linux, arch: x86_64, backends: [cpu] }
formats: [ggml]
api:
  openai: [audio_transcriptions]
  other: [health]
capabilities:
  tools: false
  structured_output: false
  vision: none
  batching: none
  moe_offload: false
  multi_gpu: none
lifecycle: managed
recipes: [install, serve]
priority:
  - when: { fact: os.family, in: [windows, linux] }
    intents: { fastest: 80, faster: 80, balanced: 80, smarter: 80, smartest: 80 }
hardening: { self_update: off, usage_stats: off, cloud_features: off }
---

## When to use

For speech to text on a processor, or on an NVIDIA card on Windows, with the Whisper models in the
engine's own file format. On Windows beside a card the pinned release has no build for, the
processor build is installed and transcribes on the processor, not on the card. One
process holds one model; the server answers on the path Fire gives it
(`--inference-path /v1/audio/transcriptions`), so requests pass through unchanged but for the
recording, which Fire converts to 16 kHz WAV first.

## When not to use

On a machine upstream publishes no program for. A Mac has none: the Apple file of a release is a
library for app developers. Linux on 64-bit ARM has an archive Fire cannot serve from yet. Fire
builds nothing.

On Linux without the system's C++ and OpenMP runtimes, `libstdc++.so.6` and `libgomp.so.1`: the
archive does not hold them. The probe looks for both (`scan.libstdcxx`, `scan.libgomp`), and a machine
without one is not offered the Linux build at all, before anything is downloaded. A bare container
lacks both (on Debian and Ubuntu, `libstdc++6` and `libgomp1`).

Not where speech has to run on the card and the card has no build. No Vulkan build is published,
so an AMD or Intel card has none, and an NVIDIA card of compute capability 12.0 or higher has none
either: the pinned CUDA build for x86-64 is made with toolkit 12.4 and has no code for it
(`fix.cuda12-build-on-newest-gpu`). On Windows such a machine gets the processor build; on Linux
it has no speech-to-text candidate.

## Limits

The server works on one request at a time: a second waits for the first. It reads WAV only; its own
conversion needs a program Fire does not install, so it stays off. It also answers a route that
loads another model from a path; Fire's endpoint never forwards that route.

## Notes

The Windows x64 archive keeps its programs under `Release/`, the server among them, with the
processor code in one library per instruction set; the engine picks the one the processor runs at
start, the AVX one included for a processor without AVX2 (read in the archive's listing and the
release workflow at the pin). Its programs need the Visual C++ runtime, so the install has a
variant that adds it first where it is missing.

The other builds were read, not run: 64-bit ARM Windows with one processor library; the CUDA 12.4
build with NVIDIA's runtime libraries inside; the Linux x86-64 build, which needs C library 2.34 and
the system's C++ and OpenMP runtimes. With the CUDA build the server uses its first CUDA device, and
nothing at install proves the card is used: a backend that does not load is skipped silently.
