---
id: guide.next-model-deepseek-v4-flash
type: guide
title: DeepSeek V4 and V4.1 Flash wait for split GGUF builds
brief: >-
  DeepSeek-V4-Flash-0731 and DeepSeek-V4.1-Flash-1017 are mixtures of experts under MIT. The first
  has two-bit builds near 97 GB, for a machine with 128 GB; the second starts at 233 GB. The pinned
  llama.cpp build knows both architectures, but every build read is split into numbered files, which
  a pin cannot express.
aliases: ["DeepSeek-V4-Flash", "DeepSeek V4 Flash", "DeepSeek-V4-Flash-0731", "DeepSeek-V4.1-Flash", "DeepSeek-V4.1-Flash-1017", "deepseek4", "deepseek41"]
slots: [text]
status: active
sources:
  - { url: "https://huggingface.co/deepseek-ai/DeepSeek-V4-Flash-0731/blob/7872f01b1d1fe23eabc4c98b48bffcef5a386062/config.json", read: 2026-12-13 }
  - { url: "https://huggingface.co/deepseek-ai/DeepSeek-V4-Flash-0731/blob/7872f01b1d1fe23eabc4c98b48bffcef5a386062/README.md", read: 2026-12-13 }
  - { url: "https://huggingface.co/deepseek-ai/DeepSeek-V4-Flash-0731/blob/7872f01b1d1fe23eabc4c98b48bffcef5a386062/LICENSE", read: 2026-12-13 }
  - { url: "https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1017/blob/08c8657f02291e11b6f6b63e0e16014f8e748518/config.json", read: 2026-12-13 }
  - { url: "https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1017/blob/08c8657f02291e11b6f6b63e0e16014f8e748518/README.md", read: 2026-12-13 }
  - { url: "https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1017/blob/08c8657f02291e11b6f6b63e0e16014f8e748518/LICENSE", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/unsloth/DeepSeek-V4-Flash-0731-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/ggml-org/DeepSeek-V4-Flash-0731-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/unsloth/DeepSeek-V4.1-Flash-1017-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/ggml-org/DeepSeek-V4.1-Flash-1017-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/459ab1cdd3c566168c814b6f50cb1a7e6eb79914/src/llama-arch.cpp", read: 2026-12-13 }
  - { url: "https://github.com/vllm-project/vllm/blob/62d4bc3c7e33b1b6c906e233e6af2d3506c482ca/vllm/model_executor/models/registry.py", read: 2026-12-13 }
  - { url: "https://github.com/MiaAI-Lab/DeepSeek-v4-Flash-One-DGX-Spark/blob/fdcd538fbf95fb15b2d6850db9613d22b2c889b8/README.md", read: 2026-12-13 }
reviewed: 2026-12-13
---

## Summary

DeepSeek published V4-Flash-0731 on 2026-07-31 and V4.1-Flash-1017 on 2026-10-17, both under MIT. The
GGUF files count 284 billion parameters for the first and 748 billion for the second, about 197
billion of those in two n-gram tables.

Their architectures, `deepseek4` and `deepseek41`, are in the pinned llama.cpp build's list, and vLLM
0.34.0 registers both classes. Missing are a pin that holds a split GGUF and a recorded run.

## When it applies

When a pin can name a split GGUF, and when a person with 128 GB or more of unified memory asks for
DeepSeek V4 Flash.

V4-Flash-0731 fits such a machine at about two bits, 96.8 GB, and needs 192 GB or more for the
maintainers' 4-bit `MXFP4`, 155.0 GB. V4.1-Flash-1017 needs more than 256 GB for all but its two
one-bit builds.

## How it works

**V4-Flash-0731**: 43 layers, 256 experts with 6 routed and 1 shared per token, context 1,048,576,
vocabulary 129,280. Its configuration names a window of 128 tokens and compresses what is older, by 4
in 21 layers and by 128 in 20. No closed form for that cache is written here.

**V4.1-Flash-1017**: 40 layers, 384 experts with 6 routed and 1 shared, the same context and
vocabulary, and n-gram tables read at layers 1 and 14.

Measured by others, on one DGX Spark: a 3-bit EXL3 build of V4-Flash-0731 of 106.8 GB, with a
changed vLLM, left 439,622 tokens of compressed cache with 0.94 of the memory given to the
engine. One window of 384,000 tokens opened, and a phrase near the start of a prompt of 370,104
tokens was recalled.

## Rules

- A pin that lists the numbered files of one GGUF comes first, and Fire has to lay them side by side.
- The cache per token is then read from the engine's own log, because nothing here computes it.
- An entry needs a recorded run on a machine of this size.

## Limits

- On 128 GB the measured setup served one sequence and left a few gigabytes to the system.
- The maker's folders are 166.9 GB for V4-Flash-0731 and 510.3 GB for V4.1-Flash-1017, beyond one
  planned card. No folder is in the candidate tier.
- In that tier, V4-Flash-0731 has one single file of 156.4 GB by another uploader, and V4.1-Flash-1017
  has no build. The single file of `unsloth/DeepSeek-V4.1-Flash-1017-GGUF`, 8.0 GB, is a draft head.
- V4.1-Flash-1017 ships no chat template of the usual form, only a reference program for its prompts.

## Notes

Builds on the quantisation ladder, all split:

| Model | Publisher | Build | Files | Bytes |
|---|---|---|---|---|
| V4 0731 | ggml-org | MXFP4 | 2 | 154,991,539,328 |
| V4 0731 | unsloth | UD-IQ4_XS | 4 | 136,662,446,656 |
| V4 0731 | unsloth | UD-IQ3_XXS | 4 | 104,207,848,032 |
| V4 0731 | unsloth | UD-Q2_K_XL | 3 | 96,832,508,352 |
| V4.1 1017 | unsloth | UD-Q2_K_XL | 7 | 334,793,544,836 |

Commits: ggml-org `64da7c18350c54db6406cd085731f2a34363bf66`, unsloth `fbbb5b93fb787c21338159b0af3318bb3f4d9768` for V4 and
`dfcee0ec8d6b874c6663eca0fc55d90ab32534c8` for V4.1. Each part's digest is in the model API there.
