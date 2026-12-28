---
id: guide.next-model-qwen4-35b-a3b
type: guide
title: Qwen4 35B-A3B waits for a newer llama.cpp build
brief: >-
  Qwen4 35B-A3B stores 35 billion parameters and reads 3 billion per token, with a native context of
  1,048,576 tokens, under Apache-2.0. The pinned llama.cpp build and the pinned vLLM release do not
  read it. This guide holds its figures, its files and what an entry still needs.
aliases: ["Qwen4-35B-A3B", "qwen4 35b", "qwen4", "Qwen4", "Qwen4-35B-A3B-FP8", "qwen4exp", "Qwen4MoeForConditionalGeneration"]
slots: [text]
status: active
sources:
  - { url: "https://huggingface.co/Qwen/Qwen4-35B-A3B/blob/c93e56b88723044caa5fb44d752795e41f7a0cc8/config.json", read: 2026-12-13 }
  - { url: "https://huggingface.co/Qwen/Qwen4-35B-A3B/blob/c93e56b88723044caa5fb44d752795e41f7a0cc8/README.md", read: 2026-12-13 }
  - { url: "https://huggingface.co/Qwen/Qwen4-35B-A3B/blob/c93e56b88723044caa5fb44d752795e41f7a0cc8/LICENSE", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/bartowski/Qwen4-35B-A3B-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/unsloth/Qwen4-35B-A3B-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/Qwen/Qwen4-35B-A3B-FP8?blobs=true", read: 2026-12-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/commit/74e7f44650e264c311e777cd894e24f9847dc050", read: 2026-12-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/459ab1cdd3c566168c814b6f50cb1a7e6eb79914/src/llama-arch.cpp", read: 2026-12-13 }
  - { url: "https://github.com/vllm-project/vllm/blob/5d8fb5b037fee1be5cb579ce992bf22ca201882e/vllm/model_executor/models/registry.py", read: 2026-12-13 }
  - { url: "https://github.com/vllm-project/vllm/blob/4cc0dd4cb95e7cbe783e2532778520cfda95b914/vllm/model_executor/models/registry.py", read: 2026-12-13 }
  - { url: "https://github.com/MiaAI-Lab/Qwen4-35B-FP8-DGX-Spark/blob/9d5ad0d9143afea23876a37e557eddc2b4670fc4/README.md", read: 2026-12-13 }
  - { url: "https://github.com/MiaAI-Lab/Qwen4-35B-RTX-PRO-6000/blob/2e1a7b9bdb71cf4de5b40bf56bef18a0a56ec831/README.md", read: 2026-12-13 }
reviewed: 2026-12-13
---

## Summary

Alibaba Cloud's Qwen4 35B-A3B (2026-12-03, Apache-2.0) follows Qwen3.6 35B-A3B: 35 billion parameters
with 3 billion read per token, plus a 20-billion n-gram table and a 2-billion draft head.

Neither llama.cpp nor vLLM reads it as pinned.
llama.cpp does from build b12969, and the pin is b12287. vLLM registers its class on the main branch
of 2026-12-13 only: neither 0.34.0, the pin, nor 0.35.0 does. Single files by other uploaders are in the
candidate tier, such as `Atomic-Germ/Qwen4-35B-A3B-GGUF`. The tier does not say that an engine reads
them, and nothing here has run one.

## When it applies

When the llama.cpp pin moves to b12969 or later, and when a person asks why Qwen4 is not offered.

It suits the machines of `model.qwen3-6-35b-a3b`, a card of 24 GB or more or a pool of unified memory,
with four times the native context. The four-bit file is 37.3 GB, but 14.1 GB of it is the n-gram
table. llama.cpp places that table with its input layer, which it keeps in system memory, so about
23 GB is left for the card.

## How it works

- **Layers**: 40, of which 10 are full attention with a sparse index and 30 linear attention.
- **Cache**: 20 KiB per token at 16 bits, from 10 layers of 2 heads with 256-wide keys and values.
  The sparse index adds to it and is not counted here.
- **Fixed state**: 62,914,560 bytes per sequence for the linear layers.
- **Experts**: 256 in each layer, 8 routed and 1 shared per token.
- **Context**: 1,048,576 tokens. **Vocabulary**: 248,320.

Measured by others, with another engine: TensorFold on one DGX Spark counts 14.82 KiB per token with
an 8-bit cache, and holds 3,893,248 tokens of it in 55.43 GiB beside the 8-bit weights. On one
96 GB RTX PRO 6000 the same engine opens the whole 1,048,576-token window.

## Rules

- The llama.cpp pin moves first, to b12969 or later. An older build knows the architecture name from
  Qwen3.8-Flash-Next and still lacks this model's tokenizer and layer layout.
- An entry then needs a recorded run and one publisher's builds as single files (K-06).
- A vLLM folder build waits for a release that registers `Qwen4MoeForConditionalGeneration`.

## Limits

- The engine maintainers and the publisher pinned for the other Qwen models split every build into
  two or three numbered files, which a pin cannot express. Of the publishers read, only bartowski has single files.
- The maker's folders are 113.6 GB (BF16) and 60.2 GB (FP8). `FP8` is not a label of the
  quantisation ladder, so that folder would meet no floor.
- The published model reads images and video. An entry would be text only until a projector is pinned.
- The card shows its scores as a picture. No figure was copied from it.

## Notes

Single files of `bartowski/Qwen4-35B-A3B-GGUF` at commit
`beca70cfdea28322e3ed11e224848936fb0ccfc6`, for the day they become pins:

| Build | Bytes | SHA-256 |
|---|---|---|
| Q6_K | 53,339,214,112 | `2b424fdbea8fdc8ca74bd3ebf5b2558c987c33fb083607d331eb07c795fc784d` |
| Q5_K_M | 43,149,517,088 | `834915d5447a8c8a589f3df50e69156ca2fdbc45e2a1f9651e2e1739471c5a8f` |
| Q4_K_M | 37,308,182,816 | `e460b427a02773d2efb8f7c267460763333991ef46fb7e6db632894f7a2da3e7` |
| IQ4_XS | 32,227,348,768 | `5b04ce3872f18b5732b8e06445eb212b52f84c9203991d496a4d66e5970b5b2d` |
| Q3_K_M | 29,715,747,104 | `e36621e05ecf7f35b40ed0b774fed9a0875f7862956842c3b3cb22fe2899b713` |
| IQ3_XXS | 27,919,995,168 | `acae4d8c665486f639bea9dcc43f57a889d8a9c4f1a8b8f0b82cdfb7be005739` |

Sizes and digests are the model API's. Cache and state are computed from the configuration.
