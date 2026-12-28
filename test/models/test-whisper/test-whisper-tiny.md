---
id: model.test-whisper-tiny
type: model
title: Whisper tiny (test catalogue)
brief: >-
  OpenAI's smallest speech-recognition model, 39 million parameters, multilingual, in whisper.cpp's
  own file of 78 MB; about 273 MB of memory as the engine's documentation states. In the test
  catalogue only, to prove the speech-to-text path with a real engine.
aliases: ["whisper tiny test", "ggml-tiny.bin"]
status: active
sources:
  - { url: "https://github.com/openai/whisper/blob/86098128c0b4f24f0e2aa2994de830614b474227/README.md", read: 2026-11-21 }
  - { url: "https://huggingface.co/api/models/ggerganov/whisper.cpp/tree/5359861c739e955e79d9a303bcbc70fb988958b1", read: 2026-11-21 }
  - { url: "https://github.com/ggml-org/whisper.cpp/blob/d1be6fde11ac6e0407606b4e42fe72d34add8037/README.md", read: 2026-11-21 }
reviewed: 2026-11-21

family: family.test-whisper
slot: stt
hub: { repo: ggerganov/whisper.cpp, revision: "5359861c739e955e79d9a303bcbc70fb988958b1", created: 2023-03-22 }
licence: { spdx: MIT, commercial: yes, restricted: none, url: "https://github.com/openai/whisper/blob/86098128c0b4f24f0e2aa2994de830614b474227/LICENSE" }
gated: false
modalities: { input: [audio], output: [text] }
params: { total_b: 0.039, active_b: 0.039, moe: false }
serving:
  working_set:
    - id: decoding
      gib: 0.19
      basis: published
      note: >-
        whisper.cpp's documentation gives about 273 MB of memory for tiny; the term is that less the
        78 MB file, which the weights count.
artifacts:
  - { artifact: test-whisper-tiny.ggml, format: ggml, trust: maintainer-mirror, engines: [engine.whisper-cpp] }
size_class: tiny
verified: 2026-11-21
---

## Strengths

Small and quick: 78 MB of weights and about 273 MB of memory in all.

## Limits

More mistakes than base, and not offered to anyone: it is in the test catalogue only.

## Notes

Its parameters are OpenAI's figure for the size. The file is the engine project's own conversion,
`ggml-tiny.bin`, from the repository and revision of the catalogue's base model.
