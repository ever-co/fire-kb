---
id: class.intel-gpu
type: class
title: Intel GPU
brief: >-
  Machines whose best device is an Intel discrete or integrated GPU. Three backends compete here:
  Vulkan needs only the graphics driver, the vendor compute backend needs a user-space runtime, and
  the vendor inference server covers GPU, CPU and the neural accelerator on recent laptop chips.
aliases: ["Intel", "Arc", "Iris Xe", "Intel GPU", "SYCL", "Level Zero", "OpenVINO"]
applies_to: { fact: summary.family, eq: intel-gpu }
status: active
family: intel-gpu
slot_defaults: { text: on, embeddings: on, stt: on, tts: "tier>=s", image: "tier>=m", video: off }
sources:
  - { url: "https://github.com/ggml-org/llama.cpp/blob/master/docs/backend/SYCL.md", read: 2026-11-11 }
  - { url: "https://github.com/intel/compute-runtime/releases", read: 2026-11-11 }
  - { url: "https://github.com/openvinotoolkit/openvino/blob/master/docs/articles_en/get-started/install-openvino/configurations/configurations-intel-gpu.rst", read: 2026-11-11 }
  - { url: "https://github.com/ollama/ollama/blob/main/docs/gpu.mdx", read: 2026-11-11 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/.github/workflows/release.yml", read: 2026-11-15 }
reviewed: 2026-11-15
---

## What defines it

The best device is an Intel GPU: a discrete card, or the integrated graphics of a chip whose
addressable share of system memory is large enough for the `best_device` rules to claim it. Usable
model memory is free VRAM minus 0.5 GiB on a discrete card, or that share less the margin the
processor path would have kept, which usually puts the machine in tier `xs` or `s`. Older integrated
graphics with a share of a gibibyte or two are not in this family at all: the rules leave such a
machine on its processor, which has the whole of system memory behind it.

No minimum driver version is documented for the backends themselves. What decides is whether the
user-space compute runtime is present: the vendor compute backend needs it, Vulkan does not.

## What runs well

Small and mid-sized dense models at four bits. On Windows the vendor compute archive of one engine
carries most of its runtime but not all: two libraries its backend loads are left to a developer
install on the search path, and the Linux build needs the runtime on the host. Fire installs the
Vulkan build on this family for now, on both systems.

The neural accelerator on recent laptop chips is reached only through the vendor inference server,
not through the portable engines, and it is a different kind of device: low power rather than high
throughput.

## Limits

This family has the least measured evidence of all. Published prompt-processing numbers for Intel
cards on the portable backend are low, and whether the vendor compute backend or the vendor
inference server is faster on a given card is unverified here, so the first choice for a machine in
this family is a measurement rather than a recommendation.

One engine's Intel-specific distribution was archived in January 2026, and another has no
Intel-specific path and runs these cards through Vulkan, so the field is narrowing to the two
backends above.

## Notes

On Linux, membership of the render group is needed for the compute runtime and takes effect only
after a new login; Fire reports that rather than changing group membership. The slot defaults above
are proposals, not measured.
