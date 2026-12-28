---
id: guide.choosing-a-brain
type: guide
title: Choosing a setup brain
brief: >-
  The four ways Fire can make its decisions: a small model on this machine, the hosted Ever brain,
  the user's own provider key, or no model at all. What each needs, what leaves the machine, what it
  costs, and the minimum a machine has to meet before a local brain is worth downloading.
aliases: ["brain", "setup brain", "which brain", "local model", "BYOK", "no brain"]
status: active
sources:
  - { url: "https://huggingface.co/api/models/unsloth/Qwen3.5-4B-GGUF/tree/main", read: 2026-11-11 }
  - { url: "https://huggingface.co/api/models/openbmb/MiniCPM5-2B-GGUF/tree/main", read: 2026-11-11 }
  - { url: "https://huggingface.co/api/models/LiquidAI/LFM3-1.7B-GGUF/tree/main", read: 2026-11-11 }
  - { url: "https://huggingface.co/LiquidAI/LFM3-1.7B/blob/main/LICENSE", read: 2026-11-11 }
  - { url: "https://www.liquid.ai/blog/introducing-lfm2-5-the-next-generation-of-on-device-ai", read: 2026-11-11 }
  - { url: "https://artificialanalysis.ai/articles/mobile-phone-intelligence-inference", read: 2026-11-11 }
  - { url: "https://developers.openai.com/api/docs/pricing", read: 2026-11-11 }
reviewed: 2026-11-13
---

## Summary

The brain chooses among options Fire has already built from the signed knowledge base and the probe:
it never invents an identifier, never runs a command, and never decides anything a plan review does
not show. So the choice of brain is a choice about privacy, cost and quality of judgement, not about
how much power the model has.

Four options exist: a small model running on this machine, the hosted Ever brain, the user's own
provider key, or no model at all, where every decision takes the knowledge base's default.

## When it applies

Once, before anything model-related is downloaded, and again whenever a brain becomes unreachable
mid-run. The brain card shows each option with its download size, its licence and whether this
machine meets the local minimum, which a fast probe has already established at that point.

## How it works

| Option | Needs | Leaves the machine | Cost |
|---|---|---|---|
| local | about 4 GB free memory, 2 GB disk, a 64-bit CPU | nothing | a download, then CPU time |
| Ever | an Ever sign-in and a network | the minimised context per call | free within a budget |
| own key | a provider key and a network | the minimised context per call | a few cents per setup |
| none | nothing | nothing | no judgement beyond the defaults |

The minimised context is the profile summary without host name, user name, serials, addresses or
home paths, the candidate identifiers, the knowledge-base snippets and the truncated result of the
last step. Keys, file contents and the user's own prompts are never part of it.

## Rules

1. Below the local minimum, the hosted options are offered first: a 4 GB model file plus its cache
   on a machine with 4 GB of memory leaves nothing for the engine being installed.
2. A model whose licence restricts commercial use is never a default. It is shown with its
   restriction and switched on by the user.
3. A brain is offered with a passing grade only when it has been through Fire's own evaluation for
   the installed knowledge-base release. Published tool-calling scores are a pre-filter, not the
   gate, because they test generic tools rather than Fire's.
4. When a brain becomes unreachable or runs out of budget, the run pauses with its state on disk and
   offers the other options. A setup never fails because a brain was unavailable.
5. No brain is a supported configuration, not a degraded one: it is what scripted and air-gapped
   installs use.

## Examples

Candidates for the local brain, with the file sizes published for their four-bit builds: a 4B model
at 2.74 GB under a permissive licence, a 2B fallback at 1.56 GB, also permissive, and a 1.7B model at
1.10 GB whose licence excludes commercial use by organisations at or above ten million dollars of
annual revenue, which makes it an opt-in rather than a default.

Speed on a CPU follows the file size, because every generated token reads the whole model. Published
measurements on a 2024-class laptop CPU give 116 tokens per second for a 1.2B model at four bits and
62 for a 1.7B, with prompt processing in the thousands per second.

## Limits

Almost every published tool-calling score for models this small is reported by the vendor that
trained them, and the one independent set of measurements covers different models from the ones
shortlisted here. Treat the ranking as a starting point and Fire's own evaluation as the answer.

A whole setup is estimated at one to four minutes of local brain time on a laptop CPU, which is an
estimate scaled from the measurements above rather than a measured run. Whether the prebuilt CPU
builds run on a CPU without the second generation of vector extensions is unverified.

## Notes

The local brain and the engines Fire installs are different things that happen to share a runtime:
the brain is a small model that reads this knowledge base, while the engine serves the model the user
actually wanted. They are downloaded separately, and removing one does not touch the other.

The two permissively licensed local brains are now in `brains/catalogue.yaml` with a pinned weight
file each. The third candidate below, the 1.7B model whose licence caps commercial use, is not: it
would be an extra the user switches on rather than a default, and nothing offers it yet.
