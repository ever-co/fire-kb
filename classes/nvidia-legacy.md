---
id: class.nvidia-legacy
type: class
title: NVIDIA GPU below compute capability 7.5
brief: >-
  Machines whose best device is an NVIDIA GPU of the Maxwell, Pascal or Volta generations. A separate
  family because CUDA 13 dropped these cards: only CUDA 12 builds or Vulkan run, the newest engine
  releases may stop shipping a matching build, and the memory on these cards is usually small.
aliases: ["Maxwell", "Pascal", "Volta", "GTX 10", "legacy NVIDIA"]
applies_to: { fact: summary.family, eq: nvidia-legacy }
status: active
family: nvidia-legacy
slot_defaults: { text: on, embeddings: on, stt: on, tts: "tier>=s", image: "tier>=m", video: off }
sources:
  - { url: "https://docs.nvidia.com/cuda/archive/13.0.0/cuda-toolkit-release-notes/index.html", read: 2026-11-11 }
  - { url: "https://github.com/ollama/ollama/blob/main/docs/gpu.mdx", read: 2026-11-11 }
  - { url: "https://download.nvidia.com/XFree86/Linux-x86_64/620.70.06/README/kernel_open.html", read: 2026-11-11 }
reviewed: 2026-11-15
---

## What defines it

The best device is an NVIDIA GPU whose compute capability is below 7.5. CUDA 13 supports Turing
through Grace Blackwell, so these cards are limited to CUDA 12 builds of an engine, or to Vulkan.
Usable model memory is free VRAM minus 0.5 GiB, as on any discrete GPU.

Engines set their own floors below that line. One mainstream engine accepts compute capability 5.0
and above but needs driver 550 or newer, and 570 or newer for capability 5.0 to 6.2, so a card that
a CUDA 12 build would accept can still be blocked by the installed driver.

## What runs well

Small dense models at four bits, in the `xs` and `s` tiers where most of these cards sit. Vulkan
builds are the safest choice when no CUDA 12 build is available for the engine Fire wants, and they
need no CUDA runtime at all.

Partial offload matters more here than in any other GPU family: with 4 to 8 GiB of VRAM a 7B or 8B
model usually runs with some layers on the CPU, which makes system memory bandwidth part of the
answer rather than a detail.

## Limits

These cards are on borrowed time. Engines drop old CUDA majors, and the open kernel modules on Linux
do not support anything before Turing, so a driver branch that still carries these cards is also a
driver branch that stops receiving updates. Flash attention and other recent kernels may be absent
or slower than on newer cards.

Which driver branch is the last to support Maxwell, Pascal and Volta is not confirmed here.

## Notes

A machine in this family is a candidate for the CPU path as well: when the card holds 4 GiB and the
machine holds 64 GiB of fast memory, the larger model on the CPU can be the better plan, and the
estimator decides that per candidate rather than per family. The slot defaults are proposals.

On Windows Fire installs the CUDA 12 build of the first engine on this family, with its runtime
libraries from a second archive in the same folder, when the probe reports CUDA usable and the driver
supports CUDA 12.4: below compute capability 7.5 that build carries only code the driver compiles
when it loads, which needs a driver as new as the build's toolkit. On Linux the CUDA 12.8 build,
with its runtime archive's folder unpacked beside the program, when CUDA is usable, the driver
supports CUDA 12.8 and the C library is 2.39 or newer (K03). Otherwise the Vulkan build.
