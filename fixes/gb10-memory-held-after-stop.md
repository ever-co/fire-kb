---
id: fix.gb10-memory-held-after-stop
type: fix
title: A GB10 keeps an engine's memory after the engine has ended
brief: >-
  On a GB10 (DGX Spark and partner boxes) the NVIDIA driver can go on holding most of an engine's memory after
  the engine has ended. Available memory stays low, no program shows as its owner, and the next engine refuses
  to start or is planned too small. Flushing the system's page cache gives the memory back; a restart does too.
aliases: ["ghost memory", "unified memory not released", "MemAvailable stays low after vLLM stops", "Engine core initialization failed", "Decrease GPU memory utilization or reduce GPU memory used by other processes", "drop_caches", "docker restart fails on DGX Spark"]
applies_to:
  all:
    - { fact: "gpus[any].vendor", eq: nvidia }
    - any:
        - { fact: "gpus[any].pci.device_id", eq: "2e12" }
        - { fact: "gpus[any].name", matches: "^NVIDIA GB10" }
slots: [text, embeddings, stt, tts, image]
status: active
signals:
  - { log_matches: "is less than desired GPU memory utilization" }
sources:
  - { url: "https://github.com/hiceron/spark-nvfp4-lab/blob/dbb2aafd4683db6d65194e4ba1448410246a865f/TROUBLESHOOTING.md", read: 2026-12-13 }
  - { url: "https://forums.developer.nvidia.com/t/driver-590-48-01-regression-uma-memory-not-released-after-cuda-process-exit-works-on-580-126-09/359969", read: 2026-12-13 }
  # The measurement on driver 595.71.05, with the engine's message.
  - { url: "https://github.com/vllm-project/vllm/issues/56824", read: 2026-12-13 }
  # The text of the message, and when the check runs.
  - { url: "https://github.com/vllm-project/vllm/blob/5d8fb5b037fee1be5cb579ce992bf22ca201882e/vllm/v1/worker/utils.py", read: 2026-12-13 }
  - { url: "https://docs.nvidia.com/dgx/dgx-spark/known-issues.html", read: 2026-12-13 }
reviewed: 2026-12-13
diagnosis: >-
  The memory of an engine that has ended is still held by the driver, so the next start finds too
  little of the shared pool available.
do_not:
  - "Do not restart the engine's container in place: the new engine meets the memory its own end left behind."
  - "Do not flush the page cache while an engine is serving or loading a model."
---

## Symptoms

No engine is running and no program uses much memory, yet `MemAvailable` stays tens of GiB under its
value after a restart of the machine. Reports have 94 GiB in use with nothing running, and 60 GiB
still held a minute after a program had ended.

vLLM then stops while starting and says that the free memory on the device is less than the desired
GPU memory utilization, or only that the engine core's initialisation failed.

## Cause

The driver keeps the memory. It shows in none of the system's usual counts, and waiting does not
release it. Seen with drivers 590.48.01 and 595.71.05; the report on the first says 580.126.09
gives memory back at once.

A new GPU program can in fact reuse what is held. What fails is the check an engine makes first, and
a plan made from `MemAvailable`, which is then too small.

## Fix

Stop the engine and wait until it has ended. With no engine running, an administrator writes the
files to disk and flushes the page cache, then reads `MemAvailable` again: two reports have it back
near its fresh value in 4 and 10 seconds. Only then start the next engine.

If it does not come back, restart the machine. On the 580 driver branch, which the maker ships, the
report above did not see the fault.

## What not to do

Do not lower the engine's share of memory until it starts: the plan is then made for a machine
smaller than this one. Do not remove a model to make room.

## Notes

The maker's page names the flush as a way to debug, followed by a restart of the application, and not
as routine. A vLLM build that grows its cache after loading, the default on CUDA in the version
read, skips the check and shows no message.
Reported from others' machines; not reproduced by this project, which has no GB10.
