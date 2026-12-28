---
id: fix.gb10-powers-off-under-load
type: fix
title: A GB10 switches itself off under long GPU load
brief: >-
  Some GB10 machines (DGX Spark and partner boxes) go off completely, without a restart and without a line in
  any log, when the GPU works at about 90 W for a while. The maker calls it a known issue and names a lower
  maximum GPU clock as the workaround. At 2,200 MHz generation loses about one per cent.
aliases: ["DGX Spark shuts down", "hard power-off", "DGX Spark turns off during inference", "sudden shutdown", "power off under sustained load", "nvidia-smi -lgc 300,2200"]
applies_to:
  all:
    - { fact: "gpus[any].vendor", eq: nvidia }
    - any:
        - { fact: "gpus[any].pci.device_id", eq: "2e12" }
        - { fact: "gpus[any].name", matches: "^NVIDIA GB10" }
slots: [text, embeddings, stt, tts, image]
status: active
sources:
  # The report, and the maker's moderator on it.
  - { url: "https://forums.developer.nvidia.com/t/hard-power-off-under-sustained-gpu-load-at-90w-persists-after-full-platform-firmware-update/378315", read: 2026-12-13 }
  - { url: "https://github.com/eugr/spark-vllm-docker/blob/cac2c3a92d1f2077976f5f7dfe9b4d97becb9337/README.md", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/548819cc81b3e4e21036cfe4a079ff9ac4510efd/RUNBOOK.md", read: 2026-12-13 }
  - { url: "https://docs.nvidia.com/dgx/dgx-spark/known-issues.html", read: 2026-12-13 }
reviewed: 2026-12-13
diagnosis: >-
  The machine cuts its own power under long GPU load at full clock; with the GPU's maximum clock
  lowered to about 2,200 MHz the same load is reported to finish.
do_not:
  - "Do not look for a fault in the engine or the model: the same load finishes with the clock capped."
---

## Symptoms

The machine is off, not restarted and not hung. Nothing in a log says why, and the last lines are of
normal work. It happens minutes into heavy GPU work: long prompts, several requests at once, a
benchmark. In the published case the GPU drew about 92 W at 82 °C.

## Cause

Not published. The maker's moderator answered that it is a known issue. It remained after all the
firmware updates of July 2026. Another power supply than the one that came with the machine can
switch it off as well, by the maker's own page.

## Fix

Check that the machine's own power supply is in use. Then, as an administrator and with consent, limit
the GPU's clock to a range of 300 to 2,200 MHz with the driver's tool. In the published case the load
that had switched the machine off then finished, and a larger one after it. Another project uses
2,150 MHz.

The setting is gone after a restart: it has to be made at every start, or the fault returns. The
maker offers a field diagnostic for a machine that still switches off.

## What not to do

Do not rely on a temperature limit alone: the machine above went off at 82 to 83 °C, and the same
temperatures were harmless with the cap.

## Notes

What the cap costs is in `guide.gb10-heat-and-drivers`: 1 to 1.5 per cent of generation speed and 2 to
5 of cold prompts on two linked machines.
Reported from others' machines; not reproduced by this project, which has no GB10.
