---
id: model.segmind-vega
type: model
title: Segmind Vega
brief: >-
  A distilled SDXL-shaped image model under Apache-2.0 whose denoiser has 745 million parameters, as
  one 16-bit file of 3.29 GB with its text encoders and decoder. Planned at 512 by 512 pixels and the
  engine's 20 steps, so that a processor draws one in minutes.
aliases: ["Segmind-Vega", "segmind-vega.safetensors"]
status: active
sources:
  - { url: "https://huggingface.co/api/models/segmind/Segmind-Vega/tree/7714c4363e5856ff974a4f4b068e8691f26d0b40", read: 2026-11-17 }
  - { url: "https://huggingface.co/segmind/Segmind-Vega/blob/7714c4363e5856ff974a4f4b068e8691f26d0b40/README.md", read: 2026-11-17 }
  - { url: "https://github.com/leejet/stable-diffusion.cpp/blob/532d2c15c430a785a712b2d94281f04e733008a4/docs/distilled_sd.md", read: 2026-11-17 }
  - { url: "https://github.com/leejet/stable-diffusion.cpp/blob/532d2c15c430a785a712b2d94281f04e733008a4/examples/server/api.md", read: 2026-11-17 }
reviewed: 2026-11-17

family: family.segmind-vega
slot: image
hub: { repo: segmind/Segmind-Vega, revision: "7714c4363e5856ff974a4f4b068e8691f26d0b40", created: 2023-11-30 }
licence: { spdx: Apache-2.0, commercial: yes, restricted: none, url: "https://huggingface.co/segmind/Segmind-Vega/blob/7714c4363e5856ff974a4f4b068e8691f26d0b40/README.md" }
gated: false
modalities: { input: [text, image], output: [image] }
params: { total_b: 0.745, active_b: 0.745, moe: false }
serving:
  width: 512
  height: 512
  pixels: 262144
  sizes: ["512x512", "768x768", "1024x1024"]
  steps: 20
  working_set:
    - id: denoising
      bytes_per_pixel: 4096
      basis: proposal
      note: >-
        The activations of one sampling step, 1 GiB at 512 by 512. The engine publishes no figure;
        replaced by the first recorded load.
    - id: decoding
      bytes_per_pixel: 8192
      basis: proposal
      note: >-
        The decoder's work at the end, 2 GiB at 512 by 512, without tiling. Replaced by the first
        recorded load.
artifacts:
  - { artifact: segmind-vega.safetensors, format: safetensors, trust: vendor, engines: [engine.stable-diffusion-cpp] }
size_class: small
verified: 2026-11-17
---

## Strengths

Under a permissive licence and small enough for a processor. One file, so nothing has to be matched.

## Limits

Planned at 512 pixels a side to keep a processor's wait in minutes; it was trained at 1,024, which
looks better and takes about four times as long. The steps are the engine's default of 20: the
image routes take no steps member.

## Notes

Its parameter counts were read from the file's own header: 745,225,604 in the denoiser, 817,720,320
in the two text encoders and 83,653,863 in the image decoder and encoder.
