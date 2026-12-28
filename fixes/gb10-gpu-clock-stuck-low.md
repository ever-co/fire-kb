---
id: fix.gb10-gpu-clock-stuck-low
type: fix
title: A GB10's GPU stays at 500 to 850 MHz under full load
brief: >-
  On a GB10 (DGX Spark and partner boxes) the GPU's clock can stay far below normal while the GPU is busy, cool
  and drawing only 10 to 20 W, with no reason given by the driver's tool. Models then run at half speed or
  less. A restart does not help: only taking the machine off its power supply for some minutes does.
aliases: ["GPU clock pinned at 721 MHz", "513 MHz cap", "DGX Spark suddenly slow", "14W GPU power draw", "clock latch", "half the tokens per second", "power delivery"]
applies_to:
  all:
    - { fact: "gpus[any].vendor", eq: nvidia }
    - any:
        - { fact: "gpus[any].pci.device_id", eq: "2e12" }
        - { fact: "gpus[any].name", matches: "^NVIDIA GB10" }
slots: [text, embeddings, stt, tts, image]
status: active
sources:
  - { url: "https://forums.developer.nvidia.com/t/376039", read: 2026-12-13 }
  - { url: "https://forums.developer.nvidia.com/t/376239", read: 2026-12-13 }
  - { url: "https://forums.developer.nvidia.com/t/361294", read: 2026-12-13 }
  # The measurements, the cause and the prevention.
  - { url: "https://github.com/christopherowen/spark-ds41f/blob/84f5a6092ffbad80125a11b8dd3639eaa3de914f/docs/recovery.md", read: 2026-12-13 }
reviewed: 2026-12-13
diagnosis: >-
  The box's embedded controller has stopped giving the chip its power limits, and the chip runs on low
  fallback limits that the GPU driver does not see.
do_not:
  - "Do not set a higher GPU clock with the driver's tool: the limit sits below the driver and the setting is ignored."
  - "Do not cut the power while a firmware update is being written."
---

## Symptoms

The GPU is busy at 90 per cent or more, at 500 to 850 MHz and 10 to 20 W, and cool. The driver's tool
shows its highest performance state and no reason for a lower clock, and no log has an error.
Generation runs at about half its earlier speed, and work bound by arithmetic at far less.

A healthy GB10 stays near 2,400 MHz while it serves. Under 1,000 MHz under load is this fault.

## Cause

A small controller in the box gives the chip its power limits, runs the fans and keeps the hardware
clock. One investigation found that it can stop doing the first when the system writes the time to
the hardware clock at the moment other traffic reaches it. That write comes after the first time
synchronisation of every start and every 11 minutes afterwards. The chip then falls back to 20 W.

It was also reported after a machine had run out of memory, and after firmware updates.

## Fix

Shut the machine down, unplug the power supply from the wall, wait one to five minutes, plug it in and
start. Then look at the GPU's clock under load. Repeat once with a longer wait if it is still low.

To keep it from coming back, that investigation has the time kept by a service that does not write
the hardware clock (chrony without its `rtcsync` line). This is a change to the system: an
administrator's, with consent.

## What not to do

Do not install the driver again, and do not take a speed measured in this state for the machine's.

## Notes

One owner reports that cutting the power did not help; the maker's support asks for its field
diagnostic then. The cause rests on one investigation, on several machines, and the maker had not
confirmed it on the day read.
Reported from others' machines; not reproduced by this project, which has no GB10.
