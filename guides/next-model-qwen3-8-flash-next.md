---
id: guide.next-model-qwen3-8-flash-next
type: guide
title: Qwen3.8-Flash-Next waits for split GGUF builds and a run
brief: >-
  Qwen3.8-Flash-Next stores 125 billion parameters and reads 6 billion per token, with a further
  51-billion n-gram table. It suits a machine with 96 GB or more. Its licence is restricted for two
  kinds of business. The pinned llama.cpp build knows its architecture; the trusted builds are split
  into numbered files, which a pin cannot express.
aliases: ["Qwen3.8-Flash-Next", "qwen3.8 flash", "Qwen3.8 Flash Next", "Qwen3.8-Flash-Next-125B", "qwen4exp", "Qwen4ExpForConditionalGeneration"]
slots: [text]
status: active
sources:
  - { url: "https://huggingface.co/Qwen/Qwen3.8-Flash-Next/blob/812d96e10a0dd82b69d749e68693698cf6c36daa/config.json", read: 2026-12-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.8-Flash-Next/blob/812d96e10a0dd82b69d749e68693698cf6c36daa/README.md", read: 2026-12-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.8-Flash-Next/blob/812d96e10a0dd82b69d749e68693698cf6c36daa/LICENSE", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/mradermacher/Qwen3.8-Flash-Next-i1-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/unsloth/Qwen3.8-Flash-Next-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/ggml-org/Qwen3.8-Flash-Next-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/bartowski/Qwen3.8-Flash-Next-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/Qwen/Qwen3.8-Flash-Next-FP8?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/nvidia/Qwen3.8-Flash-Next-NVFP4?blobs=true", read: 2026-12-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/459ab1cdd3c566168c814b6f50cb1a7e6eb79914/src/llama-arch.cpp", read: 2026-12-13 }
  - { url: "https://github.com/vllm-project/vllm/blob/62d4bc3c7e33b1b6c906e233e6af2d3506c482ca/vllm/model_executor/models/registry.py", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/2a674b552498739e783a31c2573fc9ccf4d8cc0d/docs/supported-models.md", read: 2026-12-13 }
reviewed: 2026-12-13
---

## Summary

Alibaba Cloud published Qwen3.8-Flash-Next on 2026-08-24: a mixture of experts of 125 billion
parameters with 6 billion read per token, plus a 51-billion n-gram table and a 4-billion draft head.

Its architecture, `qwen4exp`, is in the pinned llama.cpp build's list, and vLLM 0.34.0 registers its
class. Missing are a pin that holds a split GGUF, or a decision to take a less-known uploader's single
files, and a recorded run. `engine.tensorfold` lists it too at its pin, for folder builds, and none
of them is pinned here. It is no size of `family.qwen3-8`, which enters the 27B model only.

## When it applies

When a pin can name a split GGUF, and when a person with 96 GB or more of unified memory, or a card
with that much system memory behind it, asks for this model.

The `IQ4_XS` file is 97.5 GB, of which 28.8 GB is the n-gram table. llama.cpp keeps that table in
system memory, so about 69 GB is left to divide between a card and system memory.

## How it works

- **Layers**: 48, of which 12 are full attention with a sparse index and 36 linear attention.
- **Cache**: 24 KiB per token at 16 bits, from 12 layers of 2 heads with 256-wide keys and values.
  The sparse index adds to it and is not counted here.
- **Fixed state**: 113,246,208 bytes per sequence for the linear layers.
- **Experts**: 512 in each layer, 10 routed and 1 shared per token.
- **Context**: 262,144 tokens, extensible to 1,000,000 by the card. **Vocabulary**: 248,320.

It thinks by default and the thinking can be turned off. The maker's card gives 91.7 on GPQA Diamond
and 91.9 on LiveCodeBench v6.

## Rules

- A pin that lists the numbered files of one GGUF comes first. The other way is to decide that one
  uploader of single files is trusted, which K-04 has not done.
- An entry carries `business-restricted`, on the model and on every pin.
- An entry then needs a recorded run.

## Limits

- **Licence**: Qwen Community License 1.0. A business that offers models as a service, or an AI work
  assistant for coding or office work, needs a licence of its own before any commercial use. A
  product above 100 million monthly users or US$20 million of monthly revenue shows the model's name.
- The maker's 8-bit folder is 185.5 GB and NVIDIA's NVFP4 folder 132.7 GB. Neither label is on the
  quantisation ladder, and no folder is in the candidate tier.
- In that tier, `julianmb/Qwen3.8-Flash-Next-IQ4_XS-GGUF` holds the model as one file of 124.0 GB, made
  from the maker's 8-bit folder. The single files of `unsloth/Qwen3.8-Flash-Next-GGUF` are draft heads.
- It reads images and video too. An entry would be text only.

## Notes

Single files of `mradermacher/Qwen3.8-Flash-Next-i1-GGUF` at commit
`f8160c9e51ee2413d324018dc61cbda16b198775`, read as data and not chosen:

| Build | Bytes | SHA-256 |
|---|---|---|
| IQ4_XS | 97,473,154,816 | `0fb405f9c6b4d8282b1da21508016fbfa0bc499ccb1dd9916121de005780dac2` |
| Q3_K_M | 94,137,093,376 | `810ebf259aff6830c6205035acbfee4a262ce52b905d4f61af74e28acea91f52` |
| IQ3_XXS | 88,790,428,928 | `b885a1e8a34dff9b1e093bb41fcf90fc273c2e46b898de3108a68fb2fa226ddc` |
| Q2_K | 80,447,449,856 | `ce83c18737394de54b5b26804967290aee89e540f11328fa11400d7877d55937` |

The split builds are near those sizes: unsloth's `UD-IQ4_XS` is 93,672,359,738 bytes in 4 files and
bartowski's `Q4_K_M` 119,599,030,080 in 4. Cache and state are computed from the configuration.
