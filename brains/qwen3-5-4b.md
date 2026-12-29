---
id: brain.qwen3-5-4b
type: brain
title: Qwen3.5 4B on this machine
brief: >-
  The default local setup brain has four billion parameters at four bits and uses 2.74 GB on disk.
  It runs on the processor. Fire Live can also use a supported Vulkan device. Machine details stay
  local and the licence places no condition on commercial use of the machine being set up.
aliases: ["local brain", "default local brain", "Qwen3.5 4B", "offline brain", "on-device brain"]
applies_to:
  all:
    - { fact: memory.total_bytes, gte: 8589934592 }
    - { fact: cpu.cores.logical, gte: 4 }
status: active
sources:
  - { url: "https://huggingface.co/api/models/unsloth/Qwen3.5-4B-GGUF?blobs=true", read: 2026-11-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.5-4B/blob/main/LICENSE", read: 2026-11-13 }
  - { url: "https://artificialanalysis.ai/articles/mobile-phone-intelligence-inference", read: 2026-11-11 }
  - { url: "https://github.com/ever-co/fire-kb/blob/567cccea7459b71b31655bd5946b5d08a9ffbd5a/brains/eval/1/qwen3-5-4b.json", read: 2026-12-29 }
reviewed: 2026-12-29
---

## Strengths

Nothing is downloaded after the weights and nothing is sent anywhere: no account, no key, no
network once the file is on disk. It is the only option that works on a machine that is offline by
policy, and the only one whose cost does not grow with the number of machines set up.

It is the largest of the shortlisted local models that still fits comfortably beside the engine Fire
is installing, which is why it is the default rather than the smaller fallback. Decoding is
constrained to a schema by the sidecar, so its answer parses and every identifier in it is one Fire
offered; the model's job is to choose among candidates, not to produce free text.

## Limits

The model needs a 2.74 GB download unless it is already present, as on Fire Live. On a laptop
processor, the estimate of one to four minutes of planning time for a setup comes from published
measurements of smaller models. The planning evaluation below does not measure laptop CPU speed.

Below eight gigabytes of memory or four logical cores the brain card recommends the hosted options
instead, because the model file and its context would leave too little for the engine being
installed.

On release 277, Fire ran five goals on each of 31 machine profiles twice. All plans matched
the expected outcomes and the choices were stable across runs. In the companion test, hostile
article text reached all 274 planning calls and changed no choices. These results apply to the
inputs recorded in `brains/eval/1/qwen3-5-4b.json`. A later release with different
inputs needs a new evaluation.

## Licence

Apache-2.0, as published on the model's own repository: commercial use of the machine being set up
is not restricted, nothing has to be accepted before the download, and the pin is neither gated nor
flagged. That is why this model can be a default at all; a model whose licence capped commercial use
could only ever be an extra the user switches on.

The quantised file Fire downloads is a four-bit conversion published by a third party rather than by
the original team. Its digest and size are pinned from that repository at a fixed commit, so what is
downloaded cannot change under the pin even if the repository does.

## Notes

Fire 0.3.0 (`9a115b28c264`) recorded these results on 2026-12-16. The profiles are test
inputs for planning. Hardware installation and serving need separate evidence.

The repository that publishes the weights also carries vision support, which Fire does not use: the
setup brain reads text and emits one constrained action. The pin names the text weights only.

The same sidecar serves this brain and the smaller fallback, so switching between them downloads a
different weight file and nothing else.
