---
id: family.test-whisper
type: family
title: Whisper (test catalogue)
brief: >-
  OpenAI's speech-recognition models under the MIT licence, in whisper.cpp's own file format.
  Entered in the test catalogue only, for runs with real engines: tiny, 39 million parameters,
  78 MB. Never in a public release.
aliases: ["Whisper test"]
slots: [stt]
status: active
sources:
  - { url: "https://github.com/openai/whisper/blob/86098128c0b4f24f0e2aa2994de830614b474227/README.md", read: 2026-11-21 }
  - { url: "https://huggingface.co/api/models/ggerganov/whisper.cpp/tree/5359861c739e955e79d9a303bcbc70fb988958b1", read: 2026-11-21 }
reviewed: 2026-11-21

vendor: OpenAI
licence_class: permissive
architecture:
  attention: full
  note: >-
    An encoder over 30-second windows of audio and a decoder that writes the text; both run for
    every window.
sizes: [model.test-whisper-tiny]
capabilities: { tools: false, reasoning: none }
---

## Overview

The catalogue's family article holds Whisper base. The test catalogue has an article of its own for
the smaller tiny, because a family lists its sizes and the catalogue may not list a test entry
(spec K16).

## Sizes

Tiny, 39 million parameters, multilingual: 78 MB.

## Strengths

The speech-to-text path in 78 MB, with about 273 MB of memory in all.

## Limits

Tiny makes more mistakes than base; the test asks only that the text is not empty.

## Notes

The file is the engine project's own conversion, from the repository and revision of the
catalogue's base model.
