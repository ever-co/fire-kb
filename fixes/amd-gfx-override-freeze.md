---
id: fix.amd-gfx-override-freeze
type: fix
title: Forcing an AMD card's compute target can hang the machine
brief: >-
  AMD's compute stack can be told to treat a card as another gfx target through an environment
  variable. Set to a target that is not close to the card's own, the engine crashes when it starts;
  restarted in a loop by a service, that has left a machine unable to finish booting. The override
  is never a default: a card the compute release does not list runs through Vulkan.
aliases: ["HSA_OVERRIDE_GFX_VERSION", "gfx override", "ROCm unsupported card", "machine freezes at boot", "AMD crash loop"]
applies_to:
  all:
    - { fact: os.family, eq: linux }
    - { fact: "gpus[any].vendor", eq: amd }
slots: [text, embeddings, stt, tts, image]
status: active
sources:
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/docs/build.md", read: 2026-11-19 }
  - { url: "https://rocm.docs.amd.com/en/latest/compatibility/compatibility-matrix.html", read: 2026-11-11 }
  - { url: "https://rocm.docs.amd.com/projects/install-on-linux/en/latest/install/prerequisites.html", read: 2026-11-11 }
reviewed: 2026-11-19
diagnosis: >-
  An environment variable makes the AMD compute runtime load code built for another card
  generation, and a service keeps restarting an engine that crashes on it.
do_not:
  - "Do not set HSA_OVERRIDE_GFX_VERSION to a fixed value as a fallback when a card's target could not be read."
  - "Do not let a service restart an engine without limit when it crashes while starting on a card."
  - "Do not pass the variable empty: an empty value is not the same as no value."
---

## Symptoms

An engine on an AMD card through the vendor's compute stack crashes as it starts. A service
manager starts it again, and again. The desktop stutters or the whole machine stops responding,
and after a restart it hangs again as soon as the service starts.

## Cause

The compute runtime picks the code for a card by its gfx target. `HSA_OVERRIDE_GFX_VERSION` replaces
the target the card reports with the one given. It exists so that a card can borrow the code of a
near sibling of the same generation. Given a value for a different generation, the card is sent
code that was not built for it. Each crash leaves work queued on the card, and a tight restart
loop piles those up until the graphics driver stops answering.

## Fix

Stop the service before anything else, from a console or a boot without it. Remove the variable
from the service's environment. Then run the card through Vulkan, which needs only the display
driver, unless the card's own target is in the compute release's list.

## What not to do

Do not guess a target, and do not copy one from a card of another generation. Do not rely on the
override on Windows, where the runtime does not read it.

## Notes

No recipe here sets the variable, and Fire starts an engine with an environment built from
nothing, so a value in a user's shell does not reach it. The machine hang was reported for one card
generation given another's target; this project has not reproduced it.
