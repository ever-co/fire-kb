---
id: model.whisper-base
type: model
title: Whisper base
brief: >-
  OpenAI's base speech-recognition model, 74 million parameters, multilingual, in whisper.cpp's own
  file of 148 MB. About 388 MB of memory as the engine's documentation states. The smallest entry
  that transcribes well enough to test the slot.
aliases: ["whisper base", "ggml-base.bin", "whisper-base"]
status: active
sources:
  - { url: "https://github.com/openai/whisper/blob/86098128c0b4f24f0e2aa2994de830614b474227/README.md", read: 2026-11-17 }
  - { url: "https://huggingface.co/api/models/ggerganov/whisper.cpp/tree/5359861c739e955e79d9a303bcbc70fb988958b1", read: 2026-11-17 }
  - { url: "https://github.com/ggml-org/whisper.cpp/blob/d1be6fde11ac6e0407606b4e42fe72d34add8037/README.md", read: 2026-11-17 }
reviewed: 2026-11-17

family: family.whisper
slot: stt
hub: { repo: ggerganov/whisper.cpp, revision: "5359861c739e955e79d9a303bcbc70fb988958b1", created: 2023-03-22 }
licence: { spdx: MIT, commercial: yes, restricted: none, url: "https://github.com/openai/whisper/blob/86098128c0b4f24f0e2aa2994de830614b474227/LICENSE" }
gated: false
modalities: { input: [audio], output: [text] }
params: { total_b: 0.074, active_b: 0.074, moe: false }
serving:
  working_set:
    - id: decoding
      gib: 0.23
      basis: published
      note: >-
        whisper.cpp's documentation gives about 388 MB of memory for base; the term is that less the
        148 MB file, which the weights count.
artifacts:
  - { artifact: whisper-base.ggml, format: ggml, trust: maintainer-mirror, engines: [engine.whisper-cpp] }
size_class: tiny
verified: 2026-11-17
---

## Strengths

Small and quick: 148 MB of weights and about 388 MB of memory in all. Multilingual, so a recording in
another language is transcribed rather than refused.

## Limits

No word error rate is entered yet: the transcription task has no score for it in this release.

## Notes

Its parameters are OpenAI's figure for the size. The file is the engine project's own conversion.
