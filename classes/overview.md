---
id: class.overview
type: class
title: Hardware classes, tiers and tags
brief: >-
  How Fire names a machine. A class is `family.tier`: the family says which software stack applies,
  the tier says how large a model fits, and tags carry everything situational such as a laptop on
  battery or a slow disk. The rule set that derives all three from probed facts is classes/rules.yaml.
aliases: ["hardware class", "machine class", "class taxonomy", "tier"]
status: active
sources:
  - { url: "https://github.com/ggml-org/llama.cpp/blob/master/tools/quantize/README.md", read: 2026-11-11 }
  - { url: "https://huggingface.co/blog/llama31", read: 2026-11-11 }
reviewed: 2026-11-13
---

## What defines it

Four values, all derived from the probe by `classes/rules.yaml`, never by Fire's code:

| Value | Derived from | Example |
|---|---|---|
| best device | the `best_device` rules, over the cards found | a card's id, or `cpu` |
| family | the best device's vendor, generation and memory | `nvidia`, `apple`, `cpu` |
| tier | usable model memory in GiB, against the boundaries | `xs` … `xxl` |
| class | family and tier joined by a dot | `nvidia.s`, `cpu.m` |
| tags | facts that change a decision but not the stack | `laptop`, `slow-disk` |

The best device comes first, because every other rule reads it. The probe does not choose it: which
card is best is a judgement, not a fact, so it belongs in rules that are signed and can be corrected.
The `best_device` rules are tried against each card and the first that claims one wins: a card with
memory of its own beats a unified pool, which beats processor graphics with a large share of system
RAM, which beats a hypervisor's slice. A card no rule claims is not usable, and when none is claimed
the answer is `cpu`.

## What runs well

The tier is a statement about size only. At 4 bits a dense 8B model is 4.58 GiB on disk and its
32K key-value cache about 4 GiB, which is the measurement the boundaries are built around:

| Tier | Usable model memory | Typical fit at 4 bits |
|---|---|---|
| `xs` | under 6 GiB | up to 4B dense; 8B only with part of the model on the CPU |
| `s` | 6 to 12 GiB | 7B to 14B dense |
| `m` | 12 to 24 GiB | 14B to 32B dense, or a small mixture-of-experts model |
| `l` | 24 to 48 GiB | 32B at a higher quantisation, 70B at three bits |
| `xl` | 48 to 96 GiB | 70B dense, or a mid-sized mixture-of-experts model |
| `xxl` | 96 GiB and above | 100B and larger mixture-of-experts models |

## Limits

Two machines in one class are not interchangeable. The tier says nothing about speed: generation
speed follows memory bandwidth, so a `cpu.xl` server with slow memory and an `apple.xl` laptop
differ by an order of magnitude, which is why the bandwidth tags exist. Free VRAM and available RAM
also move with whatever the user has open, so a class derived at probe time can shift between runs.

Every boundary in `classes/rules.yaml` is a first proposal, chosen from published model and cache
sizes rather than from measurement. The two that decide the best device are the newest and the least
tested: 2 GiB of dedicated memory as the line between a card and a carve-out, and an 8 GiB share of
system RAM as the point where processor graphics are worth using at all. Three tags of the intended
taxonomy are not derived yet, because no probed fact carries them: `multi-gpu`, `mixed-vendor` and
`cloud`.

## Notes

A class is only ever used to select articles and recipes, so a wrong class produces a worse plan, not
an unsafe one. Changing a boundary means editing `classes/rules.yaml`, raising `rules_version` and
two reviewers, because every article that keys on a class is affected at once.

The chosen device is published as `summary.best_device_id`, its stable id and never an enumeration
index, because the compute and display interfaces number the same cards differently, and as
`summary.best_device_rule`, the rule that claimed it.

Those rules ask about memory sizes rather than about whether a card is discrete or integrated,
because not every platform can answer that: on Windows the display interface cannot tell a card with
its own memory from processor graphics reserving a carve-out, so the probe reports `unknown` there.
One tag pays for that gap. `hybrid-graphics` asks for one integrated and one discrete adapter, so it
cannot hold, and saying it by size would need a condition comparing two adapters.
