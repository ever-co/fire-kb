---
id: engine.faster-whisper-server
type: engine
title: faster-whisper server (Speaches)
brief: >-
  A server that transcribes and translates speech with faster-whisper, the Whisper models run
  through the CTranslate2 library, which is fast on NVIDIA cards. It answers the common
  transcription request shape, streams text as it is recognised, and loads and unloads models by
  itself. Published as container images. Its images can be fetched on Linux; this project has not
  run it.
aliases: ["faster-whisper", "Speaches", "speaches", "faster-whisper-server", "CTranslate2 whisper"]
slots: [stt]
status: experimental
licence: { spdx: MIT, boundary: none }
upstream: { repo: speaches-ai/speaches, cadence: "irregular; no stable release since September 2025, release candidates since" }
pin: { version: "0.8.3", pinned: 2026-11-19 }
supply_chain: image-digest
platforms:
  - { os: linux, arch: x86_64, backends: [cuda12, cpu] }
formats: [ctranslate2]
api:
  openai: [audio_transcriptions, audio_translations, audio_speech, realtime, models]
capabilities:
  batching: none
  multi_gpu: none
lifecycle: managed
recipes: [install]
# A proposal: below the engine Fire transcribes with today, because nothing of this one has been
# measured or run by this project, and no model entry names it.
priority:
  - when:
      all:
        - { fact: os.family, eq: linux }
        - { fact: os.arch, eq: x86_64 }
    intents: { fastest: 55, faster: 55, balanced: 45, smarter: 45, smartest: 45 }
hardening: { self_update: off }
sources:
  - { url: "https://api.github.com/repos/speaches-ai/speaches/releases/tags/v0.8.3", read: 2026-11-19 }
  - { url: "https://api.github.com/repos/speaches-ai/speaches/releases", read: 2026-11-19 }
  - { url: "https://github.com/speaches-ai/speaches/blob/v0.8.3/README.md", read: 2026-11-19 }
  - { url: "https://github.com/speaches-ai/speaches/blob/v0.8.3/Dockerfile", read: 2026-11-19 }
  - { url: "https://api.github.com/repos/speaches-ai/speaches", read: 2026-11-19 }
  - { url: "https://api.github.com/repos/SYSTRAN/faster-whisper", read: 2026-11-19 }
  # The images, as the registry states them.
  - { url: "https://ghcr.io/v2/speaches-ai/speaches/manifests/0.8.3-cuda", read: 2026-11-19 }
  - { url: "https://ghcr.io/v2/speaches-ai/speaches/manifests/0.8.3-cpu", read: 2026-11-19 }
reviewed: 2026-11-19
---

## When to use

When a lot of speech has to be transcribed on an NVIDIA card. The library underneath runs the
Whisper models in a form converted for it, and is built for speed on that hardware.

When text should arrive while the recording is still being read: the server streams what it has
recognised. It also translates speech into English.

On Linux where a container runtime is already installed.

## When not to use

On a machine without an NVIDIA card, or on Windows or macOS through Fire. `engine.whisper-cpp`
transcribes on every system Fire serves, from one model file, and is what Fire uses today.

When a current release matters more than speed. Its newest stable release, the one pinned here,
is from September 2025; what came after are release candidates and builds under a moving tag.

## Limits

Only `install` is written. A model here is a folder in the library's own format, and Fire stores
a model as one file, so no model entry can name a build it loads and nothing is served through it.

Left to itself the server fetches a model from the model host when a request names it, and
unloads it after a while. Behind Fire it would be given a folder Fire pinned, and no network.

The NVIDIA image is about 4.0 GB. Its build file starts from CUDA 12.9 unless told otherwise,
so the variant asks for a driver that supports it; the image itself was not opened to confirm.

## Notes

The same server can also speak, with the Kokoro model and another small speech model, and has a
route for live sessions. Only transcription and translation are in the adapter: the other slots
have engines of their own here.

The library and the server are both MIT-licensed; the library's project is SYSTRAN's.

The processor image is about 850 MB. Both images are pinned by the registry's digest for Linux on
x86-64.

Nothing here has run. No machine of this project runs Linux with a container runtime.
