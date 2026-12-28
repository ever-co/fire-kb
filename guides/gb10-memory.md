---
id: guide.gb10-memory
type: guide
title: Memory on a GB10 machine (DGX Spark and partner boxes)
brief: >-
  On a GB10 the processor, the GPU and the system share one pool of memory. A model start that asks for too
  much does not fail as it does on a card: the whole machine stops answering until its power is cut. This
  guide says which figure to plan from, the reserve published recipes keep, and the check made right before
  every start.
aliases: ["DGX Spark", "GB10", "Ascent GX10", "unified memory freeze", "machine hangs on model start", "MemAvailable", "memory reserve", "Memory-Usage Not Supported", "gpu-memory-utilization on Spark", "mem-fraction-static on Spark"]
applies_to:
  all:
    - { fact: "gpus[any].vendor", eq: nvidia }
    - any:
        - { fact: "gpus[any].pci.device_id", eq: "2e12" }
        - { fact: "gpus[any].name", matches: "^NVIDIA GB10" }
status: active
sources:
  - { url: "https://docs.nvidia.com/dgx/dgx-spark/known-issues.html", read: 2026-12-13 }
  - { url: "https://docs.nvidia.com/dgx/dgx-spark/hardware.html", read: 2026-12-13 }
  - { url: "https://docs.nvidia.com/dgx/dgx-spark/uefi-settings.html", read: 2026-12-13 }
  - { url: "https://docs.nvidia.com/dgx/dgx-spark/release-notes.html", read: 2026-12-13 }
  # The maker's playbooks: the buffer cache note, and the share to lower first.
  - { url: "https://github.com/NVIDIA/dgx-spark-playbooks/blob/8874c78db44843d7a94fd237f0e9e630294b845b/nvidia/playbook-vllm/README.md", read: 2026-12-13 }
  - { url: "https://github.com/NVIDIA/dgx-spark-playbooks/blob/8874c78db44843d7a94fd237f0e9e630294b845b/nvidia/playbook-sglang/README.md", read: 2026-12-13 }
  - { url: "https://github.com/NVIDIA/dgx-spark-playbooks/blob/8874c78db44843d7a94fd237f0e9e630294b845b/nvidia/playbook-nemotron/README.md", read: 2026-12-13 }
  # Machines that stopped answering, and what was free just before.
  - { url: "https://github.com/vllm-project/vllm/issues/46307", read: 2026-12-13 }
  - { url: "https://github.com/vllm-project/vllm/issues/56824", read: 2026-12-13 }
  - { url: "https://github.com/hiceron/spark-nvfp4-lab/blob/dbb2aafd4683db6d65194e4ba1448410246a865f/TROUBLESHOOTING.md", read: 2026-12-13 }
  - { url: "https://github.com/MiaAI-Lab/DeepSeek-v4.1-Flash-1017-2x-DGX-Sparks/blob/c7f2b85100f0a7b099c92a4e21825e30d93c9c51/docs/memory-and-safety.md", read: 2026-12-13 }
  # The reserves and the guards.
  - { url: "https://github.com/MiaAI-Lab/Qwen4-35B-FP8-DGX-Spark/blob/9d5ad0d9143afea23876a37e557eddc2b4670fc4/README.md", read: 2026-12-13 }
  - { url: "https://github.com/MiaAI-Lab/GLM-5.3-Flash-1210-DGX-Spark/blob/ccfc2be6681f76d3dcd9bc1e83865cccc8ec5a00/README.md", read: 2026-12-13 }
  - { url: "https://github.com/MiaAI-Lab/Inkling-2-Mini-DGX-Spark-TensorFold/blob/fa47a7e065de169688586a31c24e97284dd3bedd/README.md", read: 2026-12-13 }
  - { url: "https://github.com/MiaAI-Lab/Qwen3.8-27B-DFlash2-EXL3-5.0bpw/blob/1242187390f780dba907e30659f1639fd0b491c8/README.md", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/548819cc81b3e4e21036cfe4a079ff9ac4510efd/docs/api.md", read: 2026-12-13 }
  - { url: "https://github.com/christopherowen/spark-ds41f/blob/84f5a6092ffbad80125a11b8dd3639eaa3de914f/docs/recovery.md", read: 2026-12-13 }
reviewed: 2026-12-13
---

## Summary

A GB10 has one pool of memory, 128 GB or 64 GB, for the processor, the GPU, the desktop and every
other program. When a model start takes more than is free, there is no out-of-memory error from a
card. The system runs out together with the model: remote login stops answering, and in most
reports only cutting the power brings the machine back.

A plan here starts from `MemAvailable`, keeps a reserve, and is checked once more right before the
engine starts.

## When it applies

To every model start on a GB10, and to every change of engine, context or number of parallel
requests. Not to a card with memory of its own: there an allocation that does not fit is refused
and the system goes on.

The figures are from single machines unless they say "linked", which means two or more GB10s
serving one model. This base plans one machine.

## How it works

- **The GPU tool shows no memory.** `nvidia-smi` answers "Not Supported", and CUDA's own free
  figure leaves out what the system could reclaim. The maker says to read `MemAvailable`.
- **Files stay in memory after they are read.** `MemAvailable` counts that page cache as
  available. The maker's playbooks still report trouble below capacity until it is flushed.
- **An engine's share is no ceiling.** vLLM, given 0.70 of the memory, took one machine from
  29 GiB available to 2.5 in nine seconds, before it served anything. Draft buffers come on top of
  the share and grow with the parallel requests: 0.80 with four of them locked a machine in two
  minutes, and 0.70 with two ran.

## Rules

1. Budget from `MemAvailable` now, never from installed memory.
2. Keep the larger of 8 GiB and 15 per cent of it free: about 17 GiB on an idle 128 GB machine. A
   proposal; published guards stop an engine at 2.5 to 8 GiB.
3. Start only while `MemAvailable` covers the whole plan plus that reserve, read at that moment. An
   engine that just stopped can still hold memory (`fix.gb10-memory-held-after-stop`).
4. The whole plan is the weights, the cache of every parallel request, the working buffers, a
   drafter with its buffers, and the image part.
5. Where an engine takes a share, lower the share first. The maker's playbooks go from 0.8 to 0.70
   with vLLM and to 0.75 with SGLang.
6. Watch `MemAvailable` during the start, not only after it. One published guard (linked) ends the
   engine below 5 GiB while it loads and below 3 GiB while it serves, at once.
7. Then ask a real question: a health route can answer for an engine that is gone.

## Examples

What published recipes keep free:

| Kept free | Where |
|---|---|
| 2 GiB | a 35B mixture of experts at 8 bits |
| 4.5 GiB | a model of about 100 GiB, with a guard that stops it below 2.5 GiB; 6.5 GiB on each of two linked |
| 9 GiB | a mixture of experts with eight parallel requests |
| a tenth, at least 4 GiB | TensorFold's default: 12 GiB of 120 |
| 12.2 GiB | two linked machines; one froze when it was lowered to 10 |
| 16 GB | a 27B model at 5 bits |

An idle 128 GB machine reports about 116 GiB available. The larger of 8 GiB and 15 per cent is
17.4, so 98.6 GiB are the budget. With a desktop and other programs leaving 45 GiB available, the
reserve is 8 GiB and the budget 37.

## Limits

No reserve here was measured by this project, which has no GB10. Each published one belongs to one
engine, model and setting, and two machines stopped with more than most of them nominally left:
10 GiB on linked machines, and about 24 GiB beside vLLM's share of 0.80.

A guard helps and does not protect for certain. The driver reported a failed allocation
(`NV_ERR_NO_MEMORY`) in one run while `MemAvailable` still read 22 GiB, and a fast allocation can
outrun a check made every two seconds. The same line also appears during starts that end well, so
it is no signal alone.

## Notes

The firmware keeps 2 GB for the display. Its automatic setting keeps 0.5 GB when no display is
connected. A desktop session takes a GiB or two more, which starting without a desktop gives back.

Copying a large file fills the page cache and can press an engine that is serving: a copy of 5.8 GB
led a guard to stop one, on linked machines.

Heat, clocks, cores and drivers are in `guide.gb10-heat-and-drivers`. How the budget enters the
other rules is in `guide.usable-model-memory`.
