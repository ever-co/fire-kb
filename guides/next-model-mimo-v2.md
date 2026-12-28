---
id: guide.next-model-mimo-v2
type: guide
title: "MiMo V2.6: the 9B waits for a run, Flash for split GGUF builds"
brief: >-
  Xiaomi's MiMo V2.6 comes as Flash, 309 billion parameters with 15 billion read per token, and as a
  9B model distilled onto Qwen3.5, by their cards under MIT. The 9B has single GGUF files the pinned
  llama.cpp build has the architecture for. Flash starts at 126 GB, split into numbered files, which
  a pin cannot express.
aliases: ["MiMo-V2.6-Flash", "MiMo V2.6 Flash", "MiMo-V2.6-Flash-RL", "MiMo-V2.6-Distill-Qwen-9B", "MiMo-V2", "mimo2", "MiMoV2ForCausalLM"]
slots: [text]
status: active
sources:
  - { url: "https://huggingface.co/XiaomiMiMo/MiMo-V2.6-Flash-RL/blob/9ab15d2b55a7c40b0886b26ca22ef3b52f1d9f92/config.json", read: 2026-12-13 }
  - { url: "https://huggingface.co/XiaomiMiMo/MiMo-V2.6-Flash-RL/blob/9ab15d2b55a7c40b0886b26ca22ef3b52f1d9f92/README.md", read: 2026-12-13 }
  - { url: "https://huggingface.co/XiaomiMiMo/MiMo-V2.6-Distill-Qwen-9B/blob/4ebd5043501b335f24e4968767f3995ab43e60a4/config.json", read: 2026-12-13 }
  - { url: "https://huggingface.co/XiaomiMiMo/MiMo-V2.6-Distill-Qwen-9B/blob/4ebd5043501b335f24e4968767f3995ab43e60a4/README.md", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/ggml-org/MiMo-V2.6-Flash-RL-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/bartowski/MiMo-V2.6-Distill-Qwen-9B-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/ggml-org/MiMo-V2.6-Distill-Qwen-9B-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/459ab1cdd3c566168c814b6f50cb1a7e6eb79914/src/llama-arch.cpp", read: 2026-12-13 }
  - { url: "https://github.com/vllm-project/vllm/blob/62d4bc3c7e33b1b6c906e233e6af2d3506c482ca/vllm/model_executor/models/registry.py", read: 2026-12-13 }
reviewed: 2026-12-13
---

## Summary

Xiaomi published both on 2026-09-21. MiMo-V2.6-Flash-RL reads text, pictures, video and sound.
MiMo-V2.6-Distill-Qwen-9B is Qwen3.5 9B tuned further on data that MiMo made.

**The 9B**: nothing technical is missing. Its architecture, `qwen35`, is served today for
`model.qwen3-5-9b`. Other uploaders' builds of it are in the candidate tier, and a candidate becomes an
entry by a recorded run (spec K13), which does not exist.

**Flash**: its architecture, `mimo2`, is in the pinned llama.cpp build's list. A pin that holds a split
GGUF and a recorded run are missing.

## When it applies

When a test machine is free for a run of the 9B, and when a person asks for MiMo.

The 9B's four-bit file is 5.8 GB, for a card of 8 GB. Flash needs 192 GB or more of memory: its
two-bit build is 126.4 GB and its 4-bit `MXFP4` 167.4 GB.

## How it works

**The 9B**: 32 layers, 8 of full attention and 24 linear. The cache is 32 KiB per token at 16 bits, the
fixed state 50,331,648 bytes per sequence. Context 262,144, vocabulary 248,320. Thinking is switched
by the chat template.

**Flash**: 48 layers, 9 of full attention and 39 that see the last 128 tokens. 47 layers hold 256
experts, 8 read per token. The cache is 22.5 KiB per token at 16 bits from the full layers, whose 4
heads have 192-wide keys and 128-wide values. Context 1,048,576, vocabulary 152,576.

## Rules

- The 9B runs first. Its pins are then the files that ran.
- Flash waits for a pin that lists the numbered files of one GGUF.
- Flash's folder is out for vLLM while its configuration points to code in its repository (spec K17).

## Limits

- The cards state MIT, and the repositories hold no licence file at the commits read.
- The card of the 9B gives no GPQA Diamond and no LiveCodeBench v6 score, so it could not be ranked
  beside `model.qwen3-5-9b`. It keeps a picture encoder, and an entry would be text only.
- The maker's folder of Flash is 172.9 GB in mixed low precision. The card says a released vLLM may
  lag behind it. No folder is in the candidate tier.
- The open recipes found for MiMo are under the AGPL or no licence. Nothing was taken from them.

## Notes

The 9B, `bartowski/MiMo-V2.6-Distill-Qwen-9B-GGUF` at commit
`4371da10c84fb26da3592d4cf312d24aa82b7b65`:

| Build | Bytes | SHA-256 |
|---|---|---|
| Q8_0 | 9,545,979,424 | `2fad0aa11bb9e7aa491ff12f768954f9dd0a6e7d4ce4a897ca73ec420f3b90ae` |
| Q6_K | 7,793,710,624 | `ef96d05a2ddf2cbb450d1af1ac3860ec769d3575bafa70692ee5609bda3fad7d` |
| Q5_K_M | 6,876,124,704 | `04cf46f2b5584ef922697d6c063f94879434fb86c467f1a09e52daf0cddaf35f` |
| Q4_K_M | 5,841,049,120 | `4bca6f18c73f72270c7a20c2ea2bea581de8246e318714277120369d34048c81` |

Flash, `ggml-org/MiMo-V2.6-Flash-RL-GGUF` at `1220766716ad53d4121358d60c878fe30cd9c94c`, 2 files
each: `MXFP4` 167,369,465,248 bytes, `Q2_K` 126,365,949,344. Cache and state are computed from the
configurations. Nothing here has run.
