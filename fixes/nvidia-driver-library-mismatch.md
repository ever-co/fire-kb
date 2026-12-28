---
id: fix.nvidia-driver-library-mismatch
type: fix
title: NVIDIA driver and library versions differ until a restart
brief: >-
  After an NVIDIA driver update on Linux the new user-space libraries are on disk while the old
  kernel module is still loaded. Every tool that talks to the card then reports a version mismatch
  and no engine finds the card. The installed files are right: the machine needs a restart, or the
  old module unloaded, and nothing needs to be installed again.
aliases: ["Driver/library version mismatch", "NVRM: API mismatch", "nvidia-smi fails after update", "NVML error 18", "reboot after driver update"]
applies_to:
  all:
    - { fact: os.family, eq: linux }
    - { fact: "gpus[any].vendor", eq: nvidia }
slots: [text, embeddings, stt, tts, image]
status: active
signals:
  - { log_matches: "Driver/library version mismatch" }
  - { log_matches: "NVRM: API mismatch" }
sources:
  - { url: "https://ubuntu.com/server/docs/how-to/graphics/install-nvidia-drivers/", read: 2026-11-11 }
  - { url: "https://docs.nvidia.com/deploy/archive/R550/nvml-api/group__nvmlDeviceEnumvs.html", read: 2026-11-11 }
reviewed: 2026-11-19
diagnosis: >-
  The driver's user-space libraries were updated while the old kernel module is still loaded.
actions:
  - { alt: reboot, recipe: os/reboot, safety: S4 }
do_not:
  - "Do not reinstall the driver: the files on disk are already the new ones."
  - "Do not fall back to the processor silently: say that a restart brings the card back."
---

## Symptoms

The vendor's status tool ends with a message that the driver and library versions do not match.
The kernel log has a line about an API mismatch that names two versions. Engines that worked
before the update start on the processor or do not find a card.

## Cause

A driver is two parts: a kernel module and user-space libraries. A package update replaces both on
disk, and the running kernel keeps the old module until it is unloaded. The new libraries refuse
to talk to the old module.

## Fix

Restart the machine. That loads the module that matches the libraries. On a machine that cannot
restart, stopping everything that uses the card and reloading the driver's modules does the same,
which is an administrator's step and not one a recipe here takes.

## What not to do

Do not install the driver again and do not roll it back: both leave the same two versions apart
until the next restart.

## Notes

A plan that finds this state says "restart" before it installs anything; whether the probe reports
it as a warning of its own is not established. A restart is the highest safety class: it is offered
and never taken by itself.
Read from the documentation; not reproduced by this project, which has no such card.
