---
id: class.amd-rocm
type: class
title: AMD GPU on the supported compute stack
brief: >-
  Machines whose best device is an AMD GPU whose gfx target the current compute release lists, on an
  operating system that release supports. These get the vendor's compute path, which is faster at
  prompt processing than the portable one, at the cost of a user-space stack that has to match.
aliases: ["AMD", "Radeon", "ROCm", "HIP", "gfx"]
applies_to: { fact: summary.family, eq: amd-rocm }
status: active
family: amd-rocm
slot_defaults: { text: on, embeddings: on, stt: on, tts: on, image: "tier>=s", video: "tier>=l" }
sources:
  - { url: "https://rocm.docs.amd.com/en/latest/compatibility/compatibility-matrix.html", read: 2026-11-11 }
  - { url: "https://rocm.docs.amd.com/en/latest/about/release-notes.html", read: 2026-11-11 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/master/.github/workflows/release.yml", read: 2026-11-11 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/.github/workflows/release.yml", read: 2026-11-15 }
  - { url: "https://github.com/GPUOpen-Tools/device_info/blob/dff4582f/device_info.cpp", read: 2026-11-15 }
reviewed: 2026-11-15
---

## What defines it

The best device is an AMD GPU, the operating system is Linux or Windows, and the GPU's gfx target
appears in the compute release's support list. On Linux the probe reads the target from the kernel;
on Windows it cannot, and the class rules map the card's PCI device id to its target from AMD's own
device table, for the targets the release supports on Windows. The current release is 10.1, published 2026-10-05; it
lists the gfx950, gfx942, gfx90a and gfx908 datacentre targets, the gfx1201, gfx1200 and gfx1100 to
gfx1102 desktop targets, gfx1030 for two professional cards only, and the gfx1150 to gfx1153 and
gfx1103 APU targets.

Usable model memory is free VRAM minus 0.5 GiB on a discrete card, or the addressable share of
system memory on an APU. Windows support in that release is limited to recent Radeon and Ryzen parts
with a matching driver version.

## What runs well

The same model sizes as an NVIDIA card of the same memory. Generation speed on the largest desktop
AMD cards is close to a comparable NVIDIA card, so the tier is a fair guide for generation.

Prebuilt engine archives for this stack exist for Windows and Ubuntu. The Windows one carries the
vendor's HIP runtime but not its BLAS library, which it expects on the search path of a developer
install; Fire gives a program no search path, so Fire installs the Vulkan build on this family for
now, which needs only the display driver.

## Limits

Prompt processing is the weak side: on the portable backend one large AMD card measured about a
quarter of a comparable NVIDIA card's prompt throughput, so long documents take longer to read even
where generation matches. Whether the vendor stack closes that gap on a given card is a question for
measured results.

The support list is a list, not a range. A card one generation older than a listed one is usually
absent, and an unsupported target that is forced into the stack by an override is unsupported: that
path has frozen machines and is not offered.

## Notes

An integrated AMD GPU next to a discrete one can destabilise the compute stack even when it is
hidden by an environment variable; the vendor's own advice is to disable it in firmware. Fire reports
that situation rather than changing firmware. The slot defaults above are proposals.
