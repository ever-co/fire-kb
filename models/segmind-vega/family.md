---
id: family.segmind-vega
type: family
title: Segmind Vega
brief: >-
  Segmind's distilled image model under Apache-2.0: an SDXL-shaped denoiser cut to 745 million
  parameters, published as one 16-bit file with its text encoders and decoder. Trained at 1,024
  pixels. The smallest permissive image model stable-diffusion.cpp documents.
aliases: ["Segmind Vega", "Segmind-Vega", "vega"]
slots: [image]
status: active
sources:
  - { url: "https://huggingface.co/segmind/Segmind-Vega/blob/7714c4363e5856ff974a4f4b068e8691f26d0b40/README.md", read: 2026-11-17 }
  - { url: "https://github.com/leejet/stable-diffusion.cpp/blob/532d2c15c430a785a712b2d94281f04e733008a4/docs/distilled_sd.md", read: 2026-11-17 }
reviewed: 2026-11-17

vendor: Segmind
licence_class: permissive
sizes: [model.segmind-vega]
capabilities: { tools: false, reasoning: none }
---

## Overview

Vega draws an image from a prompt. It keeps the two text encoders and the decoder of SDXL and
distils the denoiser to a smaller one.

## Sizes

One size, entered as the publisher's file of 3.29 GB.

## Strengths

Small enough to draw on a processor, slowly, under a licence with no use restriction.

## Limits

Its card names weak photorealism, text in images and complex compositions. It was trained at 1,024
pixels; smaller images lose detail.

## Notes

stable-diffusion.cpp's guide for distilled models loads it as one file with `--model`.
