---
id: model.soprano-1-1-80m
type: model
title: Soprano 1.1 80M
brief: >-
  An English text-to-speech model of 80 million parameters with one voice, under Apache-2.0, as two
  GGUF files of 146 MB: an 8-bit backbone and its 16-bit codec, which llama.cpp loads as the
  projector. Answers WAV at 32 kHz.
aliases: ["Soprano-1.1-80M", "soprano"]
status: active
sources:
  - { url: "https://huggingface.co/api/models/ggml-org/Soprano-1.1-80M-GGUF/tree/29f9f7b1871033ff9f35aa08cc6c44d2f324809a", read: 2026-11-17 }
  - { url: "https://huggingface.co/ggml-org/Soprano-1.1-80M-GGUF/blob/29f9f7b1871033ff9f35aa08cc6c44d2f324809a/README.md", read: 2026-11-17 }
  - { url: "https://huggingface.co/ekwek/Soprano-1.1-80M/blob/27b5a5f5f541a1db3a51d6fd1b0fc7147b92cd01/README.md", read: 2026-11-17 }
  - { url: "https://huggingface.co/ekwek/Soprano-1.1-80M/blob/27b5a5f5f541a1db3a51d6fd1b0fc7147b92cd01/config.json", read: 2026-11-17 }
  - { url: "https://huggingface.co/api/models/ggml-org/Soprano-1.1-80M-GGUF?expand[]=gguf", read: 2026-11-17 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/tools/tts/README.md", read: 2026-11-17 }
reviewed: 2026-11-17

family: family.soprano
slot: tts
hub: { repo: ekwek/Soprano-1.1-80M, revision: "27b5a5f5f541a1db3a51d6fd1b0fc7147b92cd01", created: 2026-01-14 }
licence: { spdx: Apache-2.0, commercial: yes, restricted: none, url: "https://huggingface.co/ekwek/Soprano-1.1-80M/blob/27b5a5f5f541a1db3a51d6fd1b0fc7147b92cd01/README.md" }
gated: false
modalities: { input: [text], output: [audio] }
params: { total_b: 0.0797, active_b: 0.0797, moe: false }
# The backbone that writes the audio tokens, as its publisher's config states it (K07, D-K07-39):
# llama.cpp's buffer terms read the vocabulary (`logits`) and the attention groups (`checkpoints`,
# `sliding_batch`), and plan nothing for a speech model that does not state them.
context: { native: 1024 }
architecture:
  layers: 17
  vocab: 8192
  attention:
    - { type: full, layers: 17, kv_heads: 1, head_dim: 128 }
serving:
  working_set:
    - id: synthesis
      gib: 0.5
      basis: proposal
      note: >-
        The publisher gives under 1 GB of memory with its own runtime; this is that less the files,
        the codec's work included. The backbone's cache at the speech definition's 1,024 tokens is
        under 10 MB. Replaced by the first recorded load.
artifacts:
  - artifact: soprano-1-1-80m.gguf.q8-0
    format: gguf
    quant: Q8_0
    trust: maintainer-mirror
    engines: [engine.llama-cpp]
    parts:
      - { role: mmproj, artifact: soprano-1-1-80m.mmproj.f16 }
size_class: tiny
verified: 2026-11-17
---

## Strengths

The smallest speech model the pinned llama.cpp documents under a permissive licence: the M6 path
test can speak with it on a processor.

## Limits

English only, one voice; the request's `voice` is ignored and `speed` must be 1.0. Numbers should be
spelled out.

## Notes

Its backbone is a Qwen3-shaped model of 17 layers with one key-value head and a vocabulary of 8,192
audio and text tokens, trained on 1,024 positions; 79,714,048 parameters by the file's metadata. The
codec is the projector file, given to the server with `--mmproj`. The files come from the
engine maintainers' conversion of the publisher's model.
