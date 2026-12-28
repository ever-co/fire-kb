---
id: fix.cuda12-build-on-newest-gpu
type: fix
title: An older CUDA build on a newer card loads and answers wrongly
brief: >-
  A CUDA build of an engine holds machine code only for the card generations its toolkit knew. On
  a newer card the driver compiles an older generation's generic code when the engine loads: the
  engine starts, reports itself healthy and runs at normal speed, and what it writes can be
  nonsense. The build made with a toolkit that knows the card is the one that belongs there.
aliases: ["CUDA 12 on a new card", "wrong output new GPU", "every token a question mark", "compute capability 12", "sm_120", "sm_121"]
applies_to:
  all:
    - { fact: "gpus[best].vendor", eq: nvidia }
    - { fact: "gpus[best].compute.cuda_cc", ver_gte: "12.0" }
slots: [text]
status: active
sources:
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/src/ggml-cuda/CMakeLists.txt", read: 2026-11-19 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/.github/workflows/release.yml", read: 2026-11-15 }
  - { url: "https://docs.nvidia.com/deploy/cuda-compatibility/index.html", read: 2026-11-15 }
reviewed: 2026-11-19
diagnosis: >-
  The installed CUDA build has no machine code for this card's compute capability. The driver built
  it from an older generation's generic code when the engine loaded, and that code misbehaves.
do_not:
  - "Do not install a CUDA 12.4 build on a card of compute capability 12.0 or higher because its driver also supports CUDA 12."
  - "Do not take a passing health check or a normal speed as proof the build is right for the card."
---

## Symptoms

The engine starts and its health route answers. The model loads on the card at the expected speed.
Every answer is garbage: one repeated character, or text unrelated to the question. Nothing in the
log says so.

## Cause

At the pinned llama.cpp build the CUDA backend is compiled with machine code for a card generation
only when the toolkit is new enough to know it: for compute capability 12.0 from toolkit 12.8, for
12.1 from 12.9. A build made with toolkit 12.4 ends at generic code for capability 9.0, which the
driver compiles for whatever card it finds. That path loads on a newer card and was not what the
build was made or tested for.

## Fix

Install the build whose toolkit knows the card: the CUDA 13 build where the driver supports it. The
install variants of `engine.llama-cpp` already choose by compute capability and driver, so the fix
is to let them: remove the build that was installed by hand and install again. Where the driver is
too old for any build with code for the card, the Vulkan build is the one that fits until the
driver is updated.

## What not to do

Do not pick a CUDA build by the CUDA version the driver supports alone. A new driver runs old
builds, which is exactly how the wrong one gets installed.

## Notes

The wrong output was reported for one machine class, compute capability 12.1 on a CUDA 12 build
without code for it. This project has not reproduced it and has no such card. The cause is read
from the build files. A serve proof that asks a question with a known answer catches it.
