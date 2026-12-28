---
id: guide.next-model-ornith-1-5
type: guide
title: Ornith 1.5 can be served today and waits for a recorded run
brief: >-
  Ornith 1.5 is a family tuned for coding and agent work in four sizes: 9B, 35B-A3B, 122B and 397B,
  by its cards under MIT. The maker publishes single GGUF files that the pinned llama.cpp build has
  the architecture for. They are candidates, so an entry waits for a recorded run of this project.
aliases: ["Ornith-1.5", "Ornith 1.5", "Ornith-1.5-35B-A3B", "Ornith-1.5-9B", "Ornith-1.5-122B", "Ornith-1.5-397B", "ornith"]
slots: [text]
status: active
sources:
  - { url: "https://huggingface.co/ornith-ai/Ornith-1.5-35B-A3B/blob/10fbf86fed7ecee4a061f8b499a618f46001cac1/config.json", read: 2026-12-13 }
  - { url: "https://huggingface.co/ornith-ai/Ornith-1.5-35B-A3B/blob/10fbf86fed7ecee4a061f8b499a618f46001cac1/README.md", read: 2026-12-13 }
  - { url: "https://huggingface.co/ornith-ai/Ornith-1.5-9B/blob/489cb97981b8654bcfcf30ce1f94ed1b62e07b53/config.json", read: 2026-12-13 }
  - { url: "https://huggingface.co/ornith-ai/Ornith-1.5-9B/blob/489cb97981b8654bcfcf30ce1f94ed1b62e07b53/README.md", read: 2026-12-13 }
  - { url: "https://huggingface.co/ornith-ai/Ornith-1.5-122B/blob/7681ef608624e7532d8164128bcffdbdbaf1b1af/config.json", read: 2026-12-13 }
  - { url: "https://huggingface.co/ornith-ai/Ornith-1.5-397B/blob/ce1e106dc0899629a6373e24137ebd892512ae28/config.json", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/ornith-ai/Ornith-1.5-35B-A3B-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/ornith-ai/Ornith-1.5-9B-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/ornith-ai/Ornith-1.5-122B-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/ornith-ai/Ornith-1.5-35B-A3B-FP8?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/ornith-ai/Ornith-1.5-35B-A3B-NVFP4?blobs=true", read: 2026-12-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/459ab1cdd3c566168c814b6f50cb1a7e6eb79914/src/llama-arch.cpp", read: 2026-12-13 }
  - { url: "https://github.com/vllm-project/vllm/blob/62d4bc3c7e33b1b6c906e233e6af2d3506c482ca/vllm/model_executor/models/registry.py", read: 2026-12-13 }
  - { url: "https://github.com/MiaAI-Lab/Ornith-1.5-35B-A3B-DGX-Spark/blob/9fd7fe7896230550fad1c773e85ad765292cfde5/README.md", read: 2026-12-13 }
reviewed: 2026-12-13
---

## Summary

ornith-ai published Ornith 1.5 in August 2026 and its 122B size in October: models tuned for coding
and agent work, built on Qwen3.5 and Gemma 4 according to its cards.

Nothing technical is missing for the 9B, the 35B-A3B and the 122B. The maker's own GGUF builds are
single files, and their architectures, `qwen35` and `qwen35moe`, are the ones Qwen3.5 and Qwen3.6
already use on the pinned llama.cpp build. These files are candidates today. A candidate becomes an
entry by a recorded run (spec K13), and there is none.

## When it applies

When a test machine is free for a run, and when a person asks for Ornith 1.5.

- **9B**: the four-bit file is 5.8 GB, for a card of 8 GB.
- **35B-A3B**: 21.7 GB, for the machines of `model.qwen3-6-35b-a3b`. It is the one to run first.
- **122B**: 75.8 GB, for 96 GB or more of unified memory, or a card with that much system memory.
- **397B**: 244.3 GB at four bits, beyond the machines planned here.

## How it works

One layer in four is full attention, the others are linear attention with a fixed state. Computed from
the configurations, the cache at 16 bits:

| Size | Layers | Cache per token | State per sequence |
|---|---|---|---|
| 9B | 32 | 32 KiB | 50,331,648 bytes |
| 35B-A3B | 40 | 20 KiB | 62,914,560 bytes |
| 122B | 48 | 24 KiB | 150,994,944 bytes |
| 397B | 60 | 30 KiB | 188,743,680 bytes |

The three larger ones are mixtures of experts, with 8 of 256 read per token (10 of 512 in the 397B).
Context 262,144, vocabulary 248,320. Each file ends with one more block, the draft head.

Measured by others, with vLLM on one DGX Spark: the 35B-A3B as a 4-bit NVFP4 folder, at 0.83 of the
memory, leaves room for 6,479,260 tokens of 8-bit cache.

## Rules

- The 35B-A3B runs first: installed, served, verified and benchmarked on a known machine.
- The pins are then the candidates' own files, and `kb candidates build` takes them out of the tier.
- The licence needs a second look before an entry, as under Limits.

## Examples

The smaller and the larger size, from `ornith-ai/Ornith-1.5-9B-GGUF` at commit
`abdd624b12ebf020b767fff532ff44fe552b28c3` and `ornith-ai/Ornith-1.5-122B-GGUF` at
`8d5893d767c449a4f18dd08f4bb6d0d6d4426175`:

| Build | Bytes | SHA-256 |
|---|---|---|
| 9B Q4_K_M | 5,780,090,816 | `70c112196e0b7023803c9762752e46d29e612a92c83f995bc3ba1ceb07e8fab6` |
| 122B Q4_K_M | 75,843,911,648 | `729fe18c2491aaa446074a923e12f184f9f2239ffd5ce3dae47b0ce9cf8df40c` |

## Limits

- The cards state MIT, and the repositories hold no licence file at the commits read.
- The maker's folders of the 35B-A3B are 71.9 GB (BF16), 39.4 GB (FP8) and 23.4 GB (NVFP4). vLLM
  0.34.0 registers the class. `FP8` and `NVFP4` are not on the quantisation ladder, and no folder is
  in the candidate tier.
- The maker's card gives the 35B-A3B 89.2 on GPQA Diamond and the 9B 86.4. It states no
  LiveCodeBench v6 score, so the coding task could not rank it.

## Notes

`ornith-ai/Ornith-1.5-35B-A3B-GGUF` at commit `12393612fd4f730ff5aadc23e9b8f9648aa49ceb`:

| Build | Bytes | SHA-256 |
|---|---|---|
| Q8_0 | 37,802,149,280 | `de46c4baf4b4dd85ea438bb0f757f21c38841a353506579979bba114311658c3` |
| Q6_K | 29,208,731,392 | `15d4658bbfc9c6034621729c15bbb50662c82b32a7ddd9624a1e545a74bdbb4b` |
| Q5_K_M | 25,347,532,544 | `91df97de5845100e850b4b5ec5ff35695382020b880fad6f7f51787b3a953bd0` |
| Q4_K_M | 21,713,463,040 | `42739874cc2ccfdb8523b23fbe52e29b2a7555c8176737ca9ca0b5d59859d41f` |

Sizes and digests are the model API's. Nothing here has run.
