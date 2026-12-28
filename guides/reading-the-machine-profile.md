---
id: guide.reading-the-machine-profile
type: guide
title: Reading the machine profile
brief: >-
  What the probe reports and how to read it: the fact roots a predicate may name, units carried in
  the key names, the per-fact source and confidence, the coded warnings, and the difference between a
  value measured now and a nominal value that does not move with whatever the user has open.
aliases: ["machine profile", "profile", "probe output", "facts", "MachineProfile"]
status: active
sources:
  - { url: "https://docs.rs/sysinfo/latest/sysinfo/", read: 2026-11-11 }
  - { url: "https://learn.microsoft.com/en-us/windows/wsl/wsl-config", read: 2026-11-11 }
  - { url: "https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-system_power_status", read: 2026-11-11 }
  - { url: "https://github.com/GuillaumeGomez/sysinfo/issues/1197", read: 2026-11-11 }
  - { url: "https://www.cs.virginia.edu/stream/ref.html", read: 2026-11-11 }
reviewed: 2026-11-13
---

## Summary

The probe produces one document describing the machine: operating system, CPU, memory, GPUs,
storage, power, network, what is already installed, and a derived summary. It is the only input to
the filter, and every predicate in this knowledge base names a path inside it.

There are two depths. A fast probe reads facts only and is enough to decide whether the machine can
host a local setup brain. A full probe adds the quick measurements: memory bandwidth, the read speed
of the volume that holds the models, a GPU sanity check and, on an unmetered link, download speed.

## When it applies

Always. The profile is taken before any decision and again when a resetup runs, and a predicate that
names a fact the profile does not carry is treated as false, with the missing term reported to the
user and written to the journal. Every fact path used anywhere in this knowledge base has to exist
in the profile schema, which is why the validator lints them.

## How it works

Facts live under a small number of roots. Arrays are reached through a selector, never by index:

| Root | Holds | Selector |
|---|---|---|
| `os` | family, version, arch, distribution, virtual machine, container, WSL, secure boot | — |
| `cpu` | vendor, model, core counts, instruction sets, cache, emulation | — |
| `memory` | total and available bytes, type, speed, swap, unified, bandwidth | — |
| `gpus` | vendor, kind, VRAM, driver, compute level, link width, backend states | `best`, `any`, `all` |
| `storage` | mount, free and total bytes, media, bus, measured read speed | `model_store`, `state_root` |
| `power` | form factor, mains, battery, power plan, thermal state | — |
| `network` | online, metered, proxy, download speed | — |
| `summary` | class, family, tier, tags, best device, usable memory, backends, warnings | — |

Two further roots exist for predicates: `plan`, the decision being made, and `installed`, what Fire
manages or has adopted on this machine.

## Rules

1. Units are in the key names, as `_bytes`, `_gbps`, `_mbps`, `_mts`, `_gib`, and values are integers
   where the unit allows it. Nothing carries a unit inside a string to be parsed.
2. Anything a decision branches on is a closed set of values, never free text.
3. Every fact records where it came from and how much to trust it. A fact that could not be read is
   null with a reason beside it, never silently absent.
4. The summary block is derived from `classes/rules.yaml`, so a small model never has to do
   arithmetic or compare arrays. The profile records which release derived it.
5. Devices are identified by stable ids, because the compute, graphics and display interfaces number
   the same cards differently.
6. Problems are coded words such as `DRIVER_TOO_OLD_FOR_CUDA13` or `ON_BATTERY`, so an article can
   key on them.
7. No host name, user name, serial number, network address or home path is recorded; paths are
   relative to the home directory.

## Examples

A laptop reports a discrete GPU with 4 GiB of VRAM, 2.8 GiB free, and a driver from 2023 that is
below the floor the current compute major needs. Read in order: the family is the GPU's vendor with a
recent enough compute level, usable model memory is free VRAM less the margin, so 2.3 GiB, the tier
is `xs`, the newest compute backend appears under blocked backends with the reason code, the older
one under usable backends, and the tags carry `laptop` and `hybrid-graphics`. The class is therefore
the GPU family at tier `xs`, with a driver update available as a separate plan step.

The same machine with nothing else running reports 3.5 GiB free instead, which is still tier `xs`.
Where closing applications would change the tier, the question is worth asking; where it would not,
it is noise.

## Limits

Free VRAM and available memory are values measured now: they move with whatever the user has open,
and a profile taken an hour later can name a different tier. Facts measured only in a full probe,
such as memory bandwidth and disk read speed, are absent after a fast probe and the predicates that
name them are false until then.

Inside a container or a virtual machine the probe sees what the guest sees: a memory limit set by the
host, a GPU that may be mapped in or absent, and no view of the host's other load. A disk type read
from the operating system is also sometimes wrong, so a measured read speed decides and a reported
media type only explains.

## Notes

Three facts the intended taxonomy wants are not in the profile schema yet, so the rules cannot derive
the tags that need them: how many GPUs there are, whether they are from different vendors, and
whether the machine is a cloud instance. The usable-memory field also holds one number rather than
the measured and nominal pair this guide describes, so the nominal value is currently only in prose.
