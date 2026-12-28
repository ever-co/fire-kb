---
id: engine.stable-diffusion-cpp
type: engine
title: stable-diffusion.cpp (sd-server)
brief: >-
  The image engine on the same tensor library as llama.cpp. Its server answers the OpenAI-style image
  routes itself, with the image as base64, and loads one model at its start. Pinned for Windows,
  Linux and Apple silicon: on a processor an image takes minutes; a card makes it practical.
aliases: ["stable-diffusion.cpp", "sd-server", "sd.cpp", "image engine"]
slots: [image]
status: active
licence: { spdx: MIT, boundary: none }
upstream: { repo: leejet/stable-diffusion.cpp, cadence: "a numbered master build per change" }
pin: { build: master-1106-532d2c1, pinned: 2026-11-17 }
supply_chain: hashed-archive
sources:
  - { url: "https://api.github.com/repos/leejet/stable-diffusion.cpp/releases/tags/master-1106-532d2c1", read: 2026-11-17 }
  - { url: "https://github.com/leejet/stable-diffusion.cpp/blob/532d2c15c430a785a712b2d94281f04e733008a4/examples/server/README.md", read: 2026-11-17 }
  # What the Vulkan build needs of the driver (K15, D-K15-10): the library the build carries, at the
  # commit its release names.
  - { url: "https://github.com/leejet/ggml/blob/eeda9ec48fc84a3df0bb9dcc19ae9053075a2539/src/ggml-vulkan/ggml-vulkan.cpp", read: 2026-11-20 }
  # The server's device listing and the name a Vulkan device has in it (K15, D-K15-10).
  - { url: "https://github.com/leejet/stable-diffusion.cpp/blob/532d2c15c430a785a712b2d94281f04e733008a4/examples/common/common.cpp", read: 2026-11-20 }
  - { url: "https://github.com/leejet/stable-diffusion.cpp/blob/532d2c15c430a785a712b2d94281f04e733008a4/examples/server/main.cpp", read: 2026-11-20 }
  - { url: "https://github.com/leejet/ggml/blob/eeda9ec48fc84a3df0bb9dcc19ae9053075a2539/include/ggml-vulkan.h", read: 2026-11-20 }
  - { url: "https://github.com/leejet/stable-diffusion.cpp/blob/532d2c15c430a785a712b2d94281f04e733008a4/examples/server/api.md", read: 2026-11-17 }
  - { url: "https://github.com/leejet/stable-diffusion.cpp/blob/532d2c15c430a785a712b2d94281f04e733008a4/docs/distilled_sd.md", read: 2026-11-17 }
  - { url: "https://github.com/leejet/stable-diffusion.cpp/blob/532d2c15c430a785a712b2d94281f04e733008a4/.github/workflows/build.yml", read: 2026-11-17 }
  # The other archives of the pinned release, listed and never unpacked or run (DECISIONS.md K-37).
  - { url: "https://github.com/leejet/stable-diffusion.cpp/releases/download/master-1106-532d2c1/sd-master-532d2c1-bin-win-vulkan-x64.zip", read: 2026-11-19 }
  - { url: "https://github.com/leejet/stable-diffusion.cpp/releases/download/master-1106-532d2c1/sd-master-532d2c1-bin-Linux-Ubuntu-26.04-x86_64.zip", read: 2026-11-19 }
  - { url: "https://github.com/leejet/stable-diffusion.cpp/releases/download/master-1106-532d2c1/sd-master-532d2c1-bin-Linux-Ubuntu-26.04-x86_64-vulkan.zip", read: 2026-11-19 }
  - { url: "https://github.com/leejet/stable-diffusion.cpp/releases/download/master-1106-532d2c1/sd-master-532d2c1-bin-Darwin-macOS-26.7.2-arm64.zip", read: 2026-11-19 }
  - { url: "https://github.com/leejet/stable-diffusion.cpp/releases/download/master-1106-532d2c1/sd-master-532d2c1-bin-win-cuda12-x64.zip", read: 2026-11-19 }
  - { url: "https://github.com/leejet/stable-diffusion.cpp/releases/download/master-1106-532d2c1/cudart-sd-bin-win-cu12-x64.zip", read: 2026-11-19 }
reviewed: 2026-11-19
# What Fire installs, in the order it prefers there (DECISIONS.md K-21, K-37).
platforms:
  - { os: windows, arch: x86_64, backends: [vulkan, cpu] }
  - { os: linux, arch: x86_64, backends: [vulkan, cpu] }
  - { os: macos, arch: arm64, backends: [metal] }
formats: [safetensors, gguf]
api:
  openai: [images, models]
  other: [jobs]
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
  - when: { fact: os.family, in: [windows, linux, macos] }
    intents: { fastest: 80, faster: 80, balanced: 80, smarter: 80, smartest: 80 }
hardening: { self_update: off, usage_stats: off, cloud_features: off }
---

## When to use

For images from a prompt, and edits of an image, on the processor or a card. One process holds the
model it was started with; Fire passes the two image routes through unchanged.

## When not to use

On a machine upstream publishes no program for: 64-bit ARM Windows and Linux, and an Intel Mac.
On Linux with a C library older than 2.43 or a Mac before macOS 26: the published builds need them.
For video, which the engine runs as a job of its own: not offered in this release.

## Limits

The OpenAI-style routes take a prompt, a count and a size; the sampling steps are not a member of
them. A request sets them inside the prompt, in the engine's own block, or the server's start
option decides; Fire passes neither, so the engine's default of 20 steps applies. Fire's own checks
ask one step in that block, the edit route's from a text file sent as its prompt field (K07
D-K07-41): a check proves that the route answers, not how well or how fast the engine draws.

## Notes

The Windows x64 processor archive holds the server at its root with one processor library per
instruction set, the AVX one among them; the engine picks the one the processor runs at start
(read in the archive's listing and the build workflow at the pin). Its programs need the Visual C++
runtime, so the install has a variant that adds it first where it is missing.

The other builds were read, not run: Vulkan for a card of any vendor on Windows and Linux, the
processor on Linux, and Metal on Apple silicon, all with the server at the archive's top. A Vulkan
install asks the server's own device listing for a Vulkan device, because a backend that does not
load is skipped silently. The CUDA 12 and ROCm builds upstream publishes are not offered yet.

The server also answers routes that list, load and unload models from folders, and a job API;
Fire's endpoint forwards only the image routes.
