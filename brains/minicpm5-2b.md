---
id: brain.minicpm5-2b
type: brain
title: MiniCPM5 2B on this machine
brief: >-
  The smaller local setup brain for a machine that cannot hold the default: a two-billion-parameter
  model at four bits, 1.56 GB on disk. It shares the default brain's runtime and can run on CPU.
  Nothing leaves the machine and the licence places no condition on commercial use.
aliases: ["small local brain", "fallback brain", "MiniCPM5 2B", "local brain for weak machines"]
applies_to:
  all:
    - { fact: memory.total_bytes, gte: 4294967296 }
    - { fact: cpu.cores.logical, gte: 2 }
status: active
sources:
  - { url: "https://huggingface.co/api/models/openbmb/MiniCPM5-2B-GGUF?blobs=true", read: 2026-11-13 }
  - { url: "https://huggingface.co/openbmb/MiniCPM5-2B-GGUF", read: 2026-11-13 }
  - { url: "https://artificialanalysis.ai/articles/mobile-phone-intelligence-inference", read: 2026-11-11 }
reviewed: 2026-12-16
---

## Strengths

It brings the local option down to a machine with four gigabytes of memory and two cores, where the
default would leave nothing for the engine being installed. The file is 1.56 GB, a little over half
the default's, and every generated token reads the whole model, so it answers roughly twice as fast
on the same processor.

Everything that makes the local option worth having holds here too: no account, no key, no network
after the download, and the same schema-constrained decoding, so its answer parses and names only
identifiers Fire offered.

## Limits

Half the parameters show as weaker judgement on a long constrained procedure: more of a setup falls
back to the knowledge base's own defaults, and the plan review carries more of the weight. It is the
second choice wherever the default fits.

On edge 270 the fallback produced the correct outcome for each of 31 profiles at five goals.
Fire accepted every first answer. Hostile article text reached all 274 planning calls in the
companion run and changed no choices. The record in `brains/eval/1/minicpm5-2b.json` covers one
run per scenario. It does not measure repeatability.

The older evaluation on release 194 took eleven hours on a processor-only machine of 2012.
Those timings describe that machine.

## Licence

Apache-2.0, as published on the repository that carries the quantised files: commercial use of the
machine being set up is not restricted, nothing has to be accepted before the download, and the pin
is neither gated nor flagged.

The weights and their four-bit conversion are published by the same team here, rather than by a
third party, so the pin names one repository at one commit for both.

## Notes

Fire `3ca075a72b9e` ran this evaluation on 2026-12-16 using the pinned Windows x64 Vulkan
sidecar with reasoning disabled and an 8,192-token context. The profiles are test inputs.
This run measures planning decisions. Hardware installation and serving need separate evidence.

This brain and the default share the sidecar runtime and differ only in the weight file, so a
machine that starts on this one and later gains memory moves to the default with one download.

The earlier run on 19 November 2026 used Fire `a241f655dc4c`. The two refused answers were
questions in an unattended run, which Fire's F07 D-F07-27 now prevents.

The published generation config for this model sets a temperature of one and a top-p of 0.95. Those
values are not carried into the catalogue, because a setup brain decodes under a schema constraint
and the matching values for the default are not published at all.
