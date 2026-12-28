---
id: engine.comfyui
type: engine
title: ComfyUI (headless)
brief: >-
  A program that makes images and video by running a graph of steps, on NVIDIA, AMD and Intel
  cards and on Apple silicon, for most current image and video model families. Run without its
  page it is a server that takes a graph as a job. A Python program under a copyleft licence: Fire
  cannot install it yet, and this project has not run it.
aliases: ["ComfyUI", "comfyui", "Comfy", "ComfyUI headless"]
slots: [image, video]
status: experimental
# GPL-3.0: Fire would only ever start it as a separate process and never link or ship it.
licence: { spdx: GPL-3.0-only, boundary: separate-process }
upstream: { repo: Comfy-Org/ComfyUI, cadence: "a release about every week, a new stable version about every two" }
pin: { version: "0.46.0", pinned: 2026-11-19 }
supply_chain: locked-wheels
# What PyTorch runs on, per system, as the publisher's instructions list it. A word per vendor:
# CUDA 13 for NVIDIA (the default portable build; one for CUDA 12.6 exists), ROCm for AMD, SYCL
# for Intel's cards, Metal on Apple silicon.
platforms:
  - { os: windows, arch: x86_64, backends: [cuda13, cuda12, rocm, sycl, cpu] }
  - { os: linux, arch: x86_64, backends: [cuda13, cuda12, rocm, sycl, cpu] }
  - { os: macos, arch: arm64, backends: [metal, cpu] }
formats: [safetensors]
api:
  other: [jobs]
capabilities:
  batching: none
  multi_gpu: none
lifecycle: managed
# No recipe and no adapter: specs/K12-mainstream-engines §4 and `R-K12-12` to `R-K12-14`.
recipes: []
# A proposal. No model entry names this engine, so the numbers rank nothing today.
priority:
  - when:
      all:
        - { fact: os.family, in: [windows, linux, macos] }
        - { fact: summary.best_device_id, ne: cpu }
    intents: { fastest: 40, faster: 40, balanced: 50, smarter: 60, smartest: 60 }
hardening: { self_update: off }
sources:
  - { url: "https://api.github.com/repos/Comfy-Org/ComfyUI/releases/tags/v0.46.0", read: 2026-11-19 }
  - { url: "https://api.github.com/repos/Comfy-Org/ComfyUI", read: 2026-11-19 }
  - { url: "https://github.com/Comfy-Org/ComfyUI/blob/v0.46.0/README.md", read: 2026-11-19 }
  - { url: "https://github.com/Comfy-Org/ComfyUI/blob/v0.46.0/LICENSE", read: 2026-11-19 }
  - { url: "https://github.com/Comfy-Org/ComfyUI/blob/v0.46.0/comfy/cli_args.py", read: 2026-11-19 }
  - { url: "https://github.com/Comfy-Org/ComfyUI/blob/v0.46.0/server.py", read: 2026-11-19 }
reviewed: 2026-11-19
---

## When to use

For images on a card, and for video at all. It is the one program in this knowledge base that
runs the current image and video model families on a card of every vendor, and it is the only
planned path for video.

When memory is tight for the model: it manages graphics and system memory itself and moves parts
of a model off the card when a step does not need them.

## When not to use

For an image on a machine with no card, or where a single file must do: `engine.stable-diffusion-cpp`
is one program and one model file, and is what Fire serves images with today.

When nothing may be installed that is not pinned by a hash Fire checks. It is a Python program
with PyTorch under it, several gigabytes of packages chosen per vendor.

## Limits

Fire cannot install it. On Linux and macOS it is a source checkout and a Python environment,
which Fire cannot build from a published tool today. On Windows its publisher ships ready-made
folders per card vendor, each about 2 GB with a published digest, in an archive format Fire does
not unpack.

Fire cannot serve through it either. A request is a whole graph, kept per model as a file of the
release; the answer is a job; and the finished picture is fetched by a file name that the job's
status states, which an adapter's fixed paths cannot say.

A model is several files in fixed folders: the diffusion model, one or more text encoders, an
image decoder. Fire stores a model as one file with named parts and no folders.

Graph steps written by third parties are code that runs with the user's rights. Fire would start
it with all of them disabled, and offline.

## Notes

By default it listens on the loopback address, port 8188. It takes its folders for models, input
and output from one base folder given at the start, and can be told to use the processor only.

Its routes submit a graph, list the queue, give a job's history by id, hand out a stored file and
interrupt the running job.

Nothing here has run.
