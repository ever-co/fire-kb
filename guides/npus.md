---
id: guide.npus
type: guide
title: NPUs, what each runs and when it is worth it
brief: >-
  Neural-processing units run small quantised models at low power, through each vendor's own stack
  rather than through llama.cpp. Fire's probe reports every NPU it finds; no engine Fire installs uses
  one yet. This guide says, per vendor, which runtime reaches the NPU, what limits it has for language
  models, and when it beats the integrated graphics or the processor.
aliases: ["NPU", "neural processing unit", "Intel NPU", "AI Boost", "Ryzen AI", "XDNA", "Hexagon", "Neural Engine", "ANE", "Copilot+ PC"]
slots: [text, embeddings, stt]
status: active
sources:
  - { url: "https://docs.kernel.org/accel/introduction.html", read: 2026-11-11 }
  - { url: "https://docs.kernel.org/accel/amdxdna/amdnpu.html", read: 2026-11-11 }
  - { url: "https://github.com/intel/linux-npu-driver", read: 2026-11-11 }
  - { url: "https://github.com/openvinotoolkit/openvino/blob/master/docs/articles_en/get-started/install-openvino/configurations/configurations-intel-npu.rst", read: 2026-11-11 }
  - { url: "https://github.com/openvinotoolkit/model_server/blob/main/docs/llm/reference.md", read: 2026-11-11 }
  - { url: "https://github.com/openvinotoolkit/model_server/releases", read: 2026-11-11 }
  - { url: "https://github.com/microsoft/onnxruntime-genai", read: 2026-11-11 }
  - { url: "https://github.com/ROCm/FastFlowLM", read: 2026-11-11 }
  - { url: "https://github.com/lemonade-sdk/lemonade", read: 2026-11-11 }
  - { url: "https://github.com/qualcomm/GenieX", read: 2026-11-11 }
  - { url: "https://learn.microsoft.com/en-us/windows/win32/dxcore/dxcore-enum-adapters", read: 2026-11-11 }
reviewed: 2026-11-18
---

## Summary

An NPU is a low-power matrix engine beside the processor. For language models it is a niche path in
v1: it runs small models (about 1 to 8B, four- or eight-bit) for an assistant that runs in the
background or on battery, and it is slower than a discrete card. Each vendor reaches it through its
own runtime; none of the engines Fire installs today (llama.cpp, whisper.cpp, stable-diffusion.cpp)
uses an NPU. Fire's probe lists each one under `accelerators` with its vendor, driver version and the
runtimes it found.

## When it applies

On machines whose profile lists an accelerator of kind `npu`: Intel Core Ultra (Meteor Lake and
later), AMD Ryzen AI (XDNA and XDNA2), Qualcomm Snapdragon X (Hexagon) and every Apple silicon Mac
(the Neural Engine, which the probe cannot enumerate and infers from the chip).

## How it works

| NPU | Runtime that reaches it | What to know for language models |
|---|---|---|
| Intel NPU | OpenVINO Model Server, target device `NPU` (Windows 11, Ubuntu; Apache-2.0) | OpenVINO's own model format; on the NPU a fixed-shape pipeline without batching or prefix caching, prompts of at most 1,024 tokens unless an option raises it |
| AMD XDNA2 (Strix, Krackan, Strix Halo) | FastFlowLM, alone or behind AMD's Lemonade server; ONNX Runtime with the Vitis AI provider | FastFlowLM's command line is MIT, its NPU kernels closed binaries (free use, unmodified redistribution); needs AMD's NPU driver |
| Qualcomm Hexagon | ONNX Runtime GenAI with the QNN provider; Qualcomm's GenieX for Snapdragon | GenieX is a developer preview (BSD-3-Clause plus Qualcomm's terms), Windows and Linux on ARM64; it takes GGUF (Q4_0 suggested for the NPU) or pre-compiled bundles |
| Apple Neural Engine | Core ML only | llama.cpp and MLX use the GPU instead; no public API enumerates it |

## Rules

- Fire never claims an engine can use an NPU unless that engine's runtime is present and the engine's
  recipe for it is in the release.
- Intel NPUs are the first candidate path, through OpenVINO Model Server, once it has an engine
  article and a recipe verified on a cell 9 machine of the test matrix.
- AMD and Qualcomm NPU engines stay "next".
- On a machine that also has a discrete card or Apple silicon's GPU, the NPU is not the default for
  any slot: it wins on watts, not on speed.

## Limits

- Language-model throughput on NPUs is not in this knowledge base yet: no recorded run, and vendors
  publish few comparable figures. Any speed shown for an NPU would be a proposal.
- Drivers move with the OS vendor's update channel on Windows; on Linux the Intel NPU needs kernel 6.6
  or later and the vendor's user-space driver package.

## Notes

Speech-to-text and embeddings are where an NPU is most often useful today (short inputs, small
models); the slots above say so, and the same rule holds: no runtime, no claim.
