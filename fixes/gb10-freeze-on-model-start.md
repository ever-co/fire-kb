---
id: fix.gb10-freeze-on-model-start
type: fix
title: A GB10 stops answering while a model starts
brief: >-
  On a GB10 (DGX Spark and partner boxes) a model start that needs more memory than is free takes the whole
  machine with it: remote login hangs, the screen stands still, and often only cutting the power helps. The
  engine's memory share did not cover everything it takes while it loads. A smaller plan with a reserve, and a
  guard during the start, avoid it.
aliases: ["DGX Spark hangs", "DGX Spark freezes", "SSH dies when the model loads", "NVRM out of memory", "_memdescAllocInternal", "Capture target verify CUDA graph end", "host wedges", "hard lock", "power cycle needed"]
applies_to:
  all:
    - { fact: "gpus[any].vendor", eq: nvidia }
    - any:
        - { fact: "gpus[any].pci.device_id", eq: "2e12" }
        - { fact: "gpus[any].name", matches: "^NVIDIA GB10" }
slots: [text, embeddings, stt, tts, image]
status: active
signals:
  - { log_matches: "NV_ERR_NO_MEMORY" }
sources:
  - { url: "https://github.com/vllm-project/vllm/issues/46307", read: 2026-12-13 }
  - { url: "https://github.com/vllm-project/vllm/issues/56824", read: 2026-12-13 }
  - { url: "https://github.com/hiceron/spark-nvfp4-lab/blob/dbb2aafd4683db6d65194e4ba1448410246a865f/TROUBLESHOOTING.md", read: 2026-12-13 }
  - { url: "https://github.com/christopherowen/spark-ds41f/blob/84f5a6092ffbad80125a11b8dd3639eaa3de914f/docs/recovery.md", read: 2026-12-13 }
  # SGLang: the last line before the machine started again, and the build that mended it.
  - { url: "https://github.com/MiaAI-Lab/Qwen3.8-27B-SGLang-DGX-Spark/blob/9fb18edf8cfb3364e8aa89258e6d5ab1fe1fd11a/README.md", read: 2026-12-13 }
reviewed: 2026-12-13
diagnosis: >-
  The engine took more of the shared memory during its start than its share stated, and the operating
  system ran out together with it.
do_not:
  - "Do not start the same plan again after the machine is back: it will stop in the same place."
  - "Do not read a line with NV_ERR_NO_MEMORY as the failure itself: starts that end well log it too."
---

## Symptoms

The weights are loaded and the engine measures its memory or captures its graphs. Then remote login
hangs, and the machine answers nothing or starts again. `MemAvailable` falls by 20 GiB or more within
seconds. The kernel's log can hold lines of the NVIDIA driver with `NV_ERR_NO_MEMORY`.

With SGLang and a drafter, the last line of one such start was "Capture target verify CUDA graph
end".

## Cause

The GPU and the system share one pool, so nothing refuses the engine in time. The share an engine is
given does not bound what it takes on top: the trial run that measures memory, the profiling of
images, graph capture, and the buffers of a drafter, which grow with the parallel requests. One
machine stopped at a share of 0.70, another at 0.80 in two minutes.

## Fix

After the restart, plan again with less, in this order:

- fewer parallel requests, above all with a drafter;
- a smaller share for the engine, or a shorter context;
- weights at fewer bits: half-precision weights stopped a machine where 4-bit ones are reported to
  start;
- with a model that also reads images, no profiling of images at the start, where the engine has
  that option.

Keep the reserve of `guide.gb10-memory` and watch `MemAvailable` through the whole start. Once the
machine is back, check the GPU's clock (`fix.gb10-gpu-clock-stuck-low`).

## What not to do

Do not raise the engine's share to make a model fit. Do not rely on a check made before the start
alone: it passes, and the machine stops afterwards.

## Notes

The SGLang case was a fault of its build and is mended in later images; a share of 0.90 then ran.
An engine that ends with signal 15 and no message was probably stopped by a memory guard, which is
the guard doing its work.
Reported from others' machines; not reproduced by this project, which has no GB10.
