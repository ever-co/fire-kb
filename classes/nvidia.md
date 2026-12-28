---
id: class.nvidia
type: class
title: NVIDIA GPU, Turing or newer
brief: >-
  Machines whose best device is an NVIDIA GPU with compute capability 7.5 or higher. The widest
  software choice of any family: CUDA builds of every engine, plus Vulkan as a fallback. On this
  family the display driver alone is enough, because engines ship the CUDA runtime beside the binary.
aliases: ["NVIDIA", "GeForce", "RTX", "CUDA GPU", "Turing", "Ampere", "Blackwell"]
applies_to: { fact: summary.family, eq: nvidia }
status: active
family: nvidia
slot_defaults: { text: on, embeddings: on, stt: on, tts: on, image: "tier>=s", video: "tier>=l" }
sources:
  - { url: "https://docs.nvidia.com/cuda/archive/13.0.0/cuda-toolkit-release-notes/index.html", read: 2026-11-11 }
  - { url: "https://docs.nvidia.com/cuda/cuda-toolkit-release-notes/index.html", read: 2026-11-11 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/master/.github/workflows/release.yml", read: 2026-11-11 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/.github/workflows/release.yml", read: 2026-11-15 }
reviewed: 2026-11-15
---

## What defines it

The best device is an NVIDIA GPU and its compute capability is 7.5 or higher, which is the floor
CUDA 13 set when it narrowed support to Turing and newer. Usable model memory is free VRAM minus
0.5 GiB, so the tier follows the card rather than the amount of system RAM.

Which CUDA builds run is a driver question, not a card question: any CUDA 13 application needs
driver 580 or newer, and a CUDA 12.9 application needs 576.57 on Windows or 575.57.08 on Linux. The
driver articles own that table; the profile reports the outcome as a usable or blocked backend with a
reason code.

## What runs well

Text generation at every tier, and the heavier slots from `s` upwards. Prebuilt engine archives
exist per CUDA major version, and the CUDA runtime libraries ship as a separate archive beside them,
so nothing but the display driver has to be installed on the machine: no CUDA toolkit, no compiler.

System RAM matters as soon as a model is larger than VRAM. Keeping the routed experts of a
mixture-of-experts model in RAM while attention and the cache stay on the GPU is the usual way a
16 to 24 GiB card runs a model of 100B parameters or more, so a machine in tier `m` with plenty of
RAM has options a machine in tier `m` without it does not.

## Limits

Compute capability is also a ceiling: the newest GPU generations are not covered by the native code
in an older CUDA 12 build, and a build that loads anyway can return wrong output rather than fail.
That combination belongs in a fix article and in an engine's `known_bad` list, not here.

Laptops in this family are frequently hybrid-graphics machines where the display runs on the
integrated GPU; the discrete GPU then has to be selected explicitly and loses about 1 GiB of VRAM
when it does drive a display.

## Notes

On Windows Fire installs the CUDA 13 build on this family, with its runtime libraries from the second
archive unpacked into the same folder, when the probe reports CUDA usable and the driver supports
CUDA 13.5; otherwise the Vulkan build, which needs only the display driver and is slower at prompt
processing than CUDA on the same card. On Linux it installs the CUDA 13 build where the driver
supports CUDA 13.5, else the CUDA 12.8 build where it supports 12.8 (that build has code for every
card from Maxwell to Blackwell's first generation), each with its runtime archive's folder unpacked
beside the program, and the C library at 2.39 or newer; otherwise the Vulkan build. On a machine with
two cards the plan's card is named to the engine by its UUID (K03). The slot defaults above are
proposals, not measured.
