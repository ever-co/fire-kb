---
id: guide.next-model-nemotron-3-5-lightning
type: guide
title: Nemotron 3.5 Lightning can be served and waits for a recorded run
brief: >-
  Nemotron 3.5 Lightning 30B-A3B stores 30 billion parameters, reads 3 billion per token and keeps a
  cache of only 6 KiB per token at 16 bits. Its licence, OpenMDW-1.1, is permissive. Single GGUF
  files exist and are candidates, so an entry waits for a recorded run of this project.
aliases: ["Nemotron 3.5 Lightning", "Nemotron-3.5-Lightning-30B-A3B", "nemotron 3.5", "nemotron_h_moe", "NemotronHForCausalLM", "NVIDIA-Nemotron-3.5-Lightning-30B-A3B-NVFP4"]
slots: [text]
status: active
sources:
  - { url: "https://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-Lightning-30B-A3B-BF16/blob/a9904d24bcc1d289a1950fa9d2b978c47cf903b9/config.json", read: 2026-12-13 }
  - { url: "https://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-Lightning-30B-A3B-BF16/blob/a9904d24bcc1d289a1950fa9d2b978c47cf903b9/README.md", read: 2026-12-13 }
  - { url: "https://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-Lightning-30B-A3B-BF16/blob/a9904d24bcc1d289a1950fa9d2b978c47cf903b9/LICENSE", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/bartowski/NVIDIA-Nemotron-3.5-Lightning-30B-A3B-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/unsloth/NVIDIA-Nemotron-3.5-Lightning-30B-A3B-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/ggml-org/NVIDIA-Nemotron-3.5-Lightning-30B-A3B-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/nvidia/NVIDIA-Nemotron-3.5-Lightning-30B-A3B-NVFP4?blobs=true", read: 2026-12-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/459ab1cdd3c566168c814b6f50cb1a7e6eb79914/src/llama-arch.cpp", read: 2026-12-13 }
  - { url: "https://github.com/vllm-project/vllm/blob/62d4bc3c7e33b1b6c906e233e6af2d3506c482ca/vllm/model_executor/models/registry.py", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/2a674b552498739e783a31c2573fc9ccf4d8cc0d/docs/supported-models.md", read: 2026-12-13 }
  - { url: "https://github.com/MiaAI-Lab/Nemotron3.5-Lightning-DGX-Spark-RTX-5090-6000-PRO/blob/38c16a403ea57f26f1828fa572270245ae51f01d/README.md", read: 2026-12-13 }
reviewed: 2026-12-13
---

## Summary

NVIDIA published Nemotron 3.5 Lightning in August 2026: a mixture of experts of 30 billion parameters,
3 billion active, whose layers are mostly a state-space model.

Nothing technical is missing. Its architecture, `nemotron_h_moe`, is in the pinned llama.cpp build's
list, and vLLM 0.34.0 registers its class. Three publishers offer single GGUF files, and one set is in
the candidate tier. A candidate becomes an entry by a recorded run (spec K13), and there is none.

`engine.tensorfold` lists it too at its pin, for folder builds, and none of them is pinned here. Only
this model of the Nemotron 3.5 line was read.

## When it applies

When a test machine is free for a run, and when a person asks for this model or for a very long
context on one machine.

The four-bit file is 25.5 GB and the smallest near 18.9 GB, so it needs a card of 24 GB with the small
builds, 32 GB, a pool of unified memory, or a card with the experts in system memory.

## How it works

- **Blocks**: 52, of which 6 are attention, 23 a state-space model and 23 hold the experts.
- **Cache**: 6 KiB per token at 16 bits, from 6 blocks of 2 heads with 128-wide keys and values. A
  window of 262,144 tokens costs 1.5 GiB.
- **Fixed state**: 48,234,496 bytes per sequence for the 23 state-space blocks.
- **Experts**: 128 in each of 23 blocks, 6 routed and 1 shared per token.
- **Vocabulary**: 131,072. Thinking can be turned on and off.

Measured by others, with SGLang on one DGX Spark: about 4.93 million tokens of 8-bit cache in 14.1 GiB,
and one request of up to 1,048,570 tokens.

## Rules

- The run comes first, on the candidate's own files, and the pins are then those files.
- The context of an entry is settled on that run: the configuration says 262,144 tokens, the card up
  to 1,048,576, and the GGUF files of the publishers disagree in the same way.

## Limits

- bartowski's builds do not shrink with their label: `IQ3_XXS`, 19.8 GB, is larger than `IQ4_XS`,
  18.9 GB. A ladder of pins needs sizes that fall.
- The maker's folders are 65.8 GB (BF16) and 21.6 GB (NVFP4). `NVFP4` is not on the quantisation
  ladder, and no folder is in the candidate tier.
- The maker's card gives 75.4 on GPQA Diamond without tools, below the 86.0 of
  `model.qwen3-6-35b-a3b`. It states no LiveCodeBench v6 score.

## Notes

The candidate, `bartowski/NVIDIA-Nemotron-3.5-Lightning-30B-A3B-GGUF` at commit
`f0eec2267ae843d9eb21ea3926ab0046da0a8628`:

| Build | Bytes | SHA-256 |
|---|---|---|
| Q8_0 | 35,004,643,296 | `adba46df36ef92ee12cf9e6848b706a245cc246dca6a36ae7364abbb9233e6ca` |
| Q6_K | 34,305,161,184 | `928ba75ef36eb88e11e7f0fc47ee2e48a5ad5e2f81008927f6ce078d3acd18f4` |
| Q5_K_M | 26,964,179,424 | `0d9d9bfecdc8bdcbf2cf03068200876d225736e93458891fbdc4fba468a67b39` |
| Q4_K_M | 25,477,403,616 | `b520a8992e94c4d61e6a0833edffc499a46f42522df446c290d75dc5787a9158` |
| IQ4_XS | 18,918,361,056 | `c7be5d2ca9700a0e02de1a6707bbcdda3b38b7721caef7ac05bf9dda158aa270` |

Sizes and digests are the model API's. Cache and state are computed from the configuration. Nothing
here has run.
