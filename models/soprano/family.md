---
id: family.soprano
type: family
title: Soprano
brief: >-
  A small text-to-speech model under Apache-2.0: an 80-million-parameter backbone that writes audio
  tokens and a codec that turns them into sound at 32 kHz. English only, one voice. llama.cpp serves
  it from two GGUF files.
aliases: ["Soprano", "Soprano TTS", "soprano-80m"]
slots: [tts]
status: active
sources:
  - { url: "https://huggingface.co/ekwek/Soprano-1.1-80M/blob/27b5a5f5f541a1db3a51d6fd1b0fc7147b92cd01/README.md", read: 2026-11-17 }
  - { url: "https://huggingface.co/ggml-org/Soprano-1.1-80M-GGUF/blob/29f9f7b1871033ff9f35aa08cc6c44d2f324809a/README.md", read: 2026-11-17 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/tools/tts/README.md", read: 2026-11-17 }
reviewed: 2026-11-17

vendor: ekwek
licence_class: permissive
sizes: [model.soprano-1-1-80m]
capabilities: { tools: false, reasoning: none }
---

## Overview

Soprano writes speech from English text with a fixed voice. Its publisher reports twenty times
faster than real time on a processor with its own runtime, and under 1 GB of memory.

## Sizes

Version 1.1, 80 million parameters, is entered, as the engine maintainers' GGUF files: an 8-bit
backbone and a 16-bit codec, 146 MB together.

## Strengths

Small enough to answer quickly on a processor, which is what the speech slot is tested with.

## Limits

English only, one voice, and text should be given with numbers spelled out.

## Notes

The two files were converted by a llama.cpp commit later than the pinned build. That the pinned
build loads them is proven by Fire's path test, not by a source.
