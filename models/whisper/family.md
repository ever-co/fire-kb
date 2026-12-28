---
id: family.whisper
type: family
title: Whisper
brief: >-
  OpenAI's speech-recognition models under the MIT licence, run by whisper.cpp in its own file
  format. One size is entered: base, 74 million parameters, multilingual, for speech to text on a
  processor.
aliases: ["Whisper", "openai whisper", "whisper models"]
slots: [stt]
status: active
sources:
  - { url: "https://github.com/openai/whisper/blob/86098128c0b4f24f0e2aa2994de830614b474227/README.md", read: 2026-11-17 }
  - { url: "https://huggingface.co/api/models/ggerganov/whisper.cpp", read: 2026-11-17 }
  - { url: "https://github.com/ggml-org/whisper.cpp/blob/d1be6fde11ac6e0407606b4e42fe72d34add8037/README.md", read: 2026-11-17 }
reviewed: 2026-11-17

vendor: OpenAI
licence_class: permissive
architecture:
  attention: full
  note: >-
    An encoder over 30-second windows of audio and a decoder that writes the text; both run for
    every window.
sizes: [model.whisper-base]
capabilities: { tools: false, reasoning: none }
---

## Overview

Whisper transcribes speech in many languages, and can translate it to English. whisper.cpp
publishes every size in its own file format.

## Sizes

Base, 74 million parameters, is entered: 148 MB. The larger sizes follow.

## Strengths

Base transcribes faster than speech on a processor and needs about 388 MB of memory, as
whisper.cpp's documentation states.

## Limits

Base makes more mistakes than the larger sizes, especially on names and noisy recordings.

## Notes

The multilingual file is entered rather than the English-only one, so a recording in another
language is not refused.
