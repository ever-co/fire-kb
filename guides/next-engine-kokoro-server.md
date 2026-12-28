---
id: guide.next-engine-kokoro-server
type: guide
title: Kokoro's speech server, a text-to-speech engine that stays "next"
brief: >-
  Kokoro-FastAPI serves the small Kokoro speech model in the common speech request shape, with
  many voices, streaming and a choice of audio formats. It is published as container images with
  the model inside. Fire does not offer it yet: an engine article cannot name the format of its
  model, and a model inside an image has no entry. This guide holds what a later engine article
  needs.
aliases: ["Kokoro", "Kokoro-FastAPI", "kokoro-fastapi", "Kokoro-82M", "engine.kokoro-server", "kokoro tts"]
slots: [tts]
status: active
applies_to:
  all:
    - { fact: os.family, eq: linux }
sources:
  - { url: "https://api.github.com/repos/remsky/Kokoro-FastAPI", read: 2026-11-19 }
  - { url: "https://api.github.com/repos/remsky/Kokoro-FastAPI/releases/tags/v0.10.0", read: 2026-11-19 }
  - { url: "https://github.com/remsky/Kokoro-FastAPI/blob/v0.10.0/README.md", read: 2026-11-19 }
  - { url: "https://github.com/remsky/Kokoro-FastAPI/blob/v0.10.0/docker/scripts/download_model.py", read: 2026-11-19 }
  - { url: "https://ghcr.io/v2/remsky/kokoro-fastapi-cpu/manifests/v0.10.0", read: 2026-11-19 }
  - { url: "https://ghcr.io/v2/remsky/kokoro-fastapi-gpu/manifests/v0.10.0", read: 2026-11-19 }
reviewed: 2026-11-19
---

## Summary

Kokoro-FastAPI is a Python server around the Kokoro speech model. It answers the common speech
request shape, returns MP3, WAV, Opus, FLAC, AAC or raw samples, streams the sound as it is made,
and lists its voices on a route of its own; two voices can be blended into one. Apache-2.0;
release 0.10.0 on 2026-11-08. It listens on port 8880.

Its publisher ships container images with the model and the voices inside: one for the processor,
on x86-64 and 64-bit ARM, and one for NVIDIA cards.

## When it applies

Linux with a container runtime already installed, on the processor alone or with an NVIDIA card.
The NVIDIA image of the pinned tag is built for CUDA 12.6, which its publisher gives for cards up
to the RTX 40 generation; the newest generation and AMD cards have images of their own. On Apple
silicon its publisher starts it natively, as a Python program, with no image.

Fire starts containers on Linux only, so this is a Linux path. On every other system Fire serves
speech through `engine.llama-cpp`.

## How it works

The image is the whole engine: server, model and voices. Nothing is fetched when it starts. A
definition for it would name the image by its digest and the port inside, and prove a start with
one short sentence spoken through the speech route.

The images of tag `v0.10.0`, as the registry states them for one platform each: the processor
image is about 1.5 GB on x86-64 and 1.4 GB on 64-bit ARM; the NVIDIA image is about 4.6 GB on
x86-64.

## Limits

Two things keep it out of the engine list, and both are requests in
`specs/K12-mainstream-engines`. The model is a PyTorch checkpoint, a format an engine article's
list of formats has no word for, and one Fire itself never opens. And the model comes inside the
image: a model Fire plans is a file it pinned and hands to an engine, so a model that arrives with
its engine has no entry to stand in.

The server also offers a web page and other routes beside the speech route. Behind Fire only the
speech route would be reached.

## Notes

The model file the image is built with is named in the publisher's build script with its SHA-256,
so the digest of the image fixes the model too.

Nothing here has run. No machine of this project runs Linux with a container runtime.
