---
id: fix.tensorfold-build-not-checked-here
type: fix
title: A TensorFold build on a machine its publisher has not run it on
brief: >-
  TensorFold has one loader for each model family, and its publisher states on which machines each
  one was run. On any other machine the build may refuse to start, or answer wrongly with nobody
  having looked. So Fire offers a TensorFold build only on the machines listed here, and another
  engine's build of the same model everywhere else.
aliases: ["TensorFold qualified machines", "TensorFold unsupported Mac", "tensorfold-native refuses the model"]
# Names the machines that are NOT on the publisher's list: first on a Mac, by the name of the chip, then elsewhere, by
# the card's device id (2e12 is the GB10). A term about a fact the machine did not report is never true, so a missing
# fact has a line of its own and counts as a machine off the list.
applies_to:
  all:
    - { fact: plan.engine, eq: engine.tensorfold }
    - any:
        - all:
            - { fact: os.family, eq: macos }
            - any:
                - { fact: "gpus[best].name", exists: false }
                - { fact: plan.model, eq: model.qwen3-6-35b-a3b }
                - all:
                    - { fact: plan.model, eq: model.qwen3-8-27b }
                    - not: { fact: "gpus[best].name", in: ["Apple M3 Ultra", "Apple M5 Pro", "Apple M5 Max", "Apple M5 Ultra"] }
                - all:
                    - { fact: plan.model, eq: model.qwen3-5-2b }
                    - any:
                        - not: { fact: "gpus[best].name", in: ["Apple M5 Max", "Apple M5 Ultra"] }
                        - { fact: os.version, exists: false }
                        - not: { fact: os.version, ver_gte: "27" }
        - all:
            - { fact: os.family, ne: macos }
            - any:
                - { fact: "gpus[best].pci.device_id", exists: false }
                - all:
                    - { fact: plan.model, in: [model.qwen3-8-27b, model.qwen3-6-35b-a3b] }
                    - { fact: "gpus[best].pci.device_id", ne: "2e12" }
                - all:
                    - { fact: plan.model, eq: model.qwen3-5-2b }
                    - { fact: "gpus[best].pci.device_id", ne: "2e12" }
                    - { fact: "gpus[best].name", ne: "NVIDIA RTX A4500" }
slots: [text]
status: active
sources:
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/docs/supported-models.md", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/docs/recipes/qwen3.5-2b-native.md", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/docs/recipes/qwen3.8-27b.md", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/docs/recipes/qwen3.6-moe.md", read: 2026-12-13 }
reviewed: 2026-12-13
diagnosis: >-
  The planned TensorFold build was not run by its publisher on this kind of machine, so nothing says
  that it starts here or answers as it should.
do_not:
  - "Do not read the list as a list of slow machines: it says where the publisher ran a build, and nothing about the rest."
---

## Symptoms

The engine is installed and runs other models, and this one ends at the start with a message about the
model's shape or the machine. Or it starts, and its replies differ from those of the same model
elsewhere.

## Cause

The machines the publisher states for the pinned release:

| Model | Run on |
|---|---|
| Qwen3.8 27B | Apple M3 Ultra, M5 Pro, M5 Max and M5 Ultra; NVIDIA GB10 |
| Qwen3.6 35B-A3B | NVIDIA GB10 |
| Qwen3.5 2B | Apple M5 Max and M5 Ultra with macOS 27; NVIDIA GB10; RTX A4500 |

The pinned program for a Mac refuses the shape of the 35B, by the publisher's own word. The publisher's
table says that the 2B is untested on M1 to M4 and on an M5 with another system version.

## Fix

Plan the same model with another engine: every one of these models has builds for llama.cpp, which
Fire offers on its own when this entry applies.

## What not to do

Do not force the engine on a machine off the list to gain speed. The speeds published for it were all
read on machines that are on it.

## Notes

This is a list of checks, and it grows with them: a machine is added when the publisher, or a recorded
run, states one. Nothing here was run by this project.
