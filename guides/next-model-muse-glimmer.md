---
id: guide.next-model-muse-glimmer
type: guide
title: Muse Glimmer 30B can be served and waits for a recorded run
brief: >-
  Muse Glimmer 30B is a dense model of 29.6 billion parameters made for agent work, under
  Apache-2.0. Its four-bit file is 16.8 GB from the maker and its cache 13 KiB per token. The pinned
  llama.cpp build is newer than the first that reads it. It is a candidate, so an entry waits for a
  recorded run of this project.
aliases: ["Muse-Glimmer-30B", "Muse Glimmer", "muse glimmer 30b", "muse-glimmer", "MuseGlimmerForConditionalGeneration"]
slots: [text]
status: active
sources:
  - { url: "https://huggingface.co/meta-models/Muse-Glimmer-30B/blob/1297fd7dfeac4598948a5d15886968435c81c2b7/config.json", read: 2026-12-13 }
  - { url: "https://huggingface.co/meta-models/Muse-Glimmer-30B/blob/1297fd7dfeac4598948a5d15886968435c81c2b7/README.md", read: 2026-12-13 }
  - { url: "https://huggingface.co/meta-models/Muse-Glimmer-30B/blob/1297fd7dfeac4598948a5d15886968435c81c2b7/LICENSE", read: 2026-12-13 }
  - { url: "https://huggingface.co/meta-models/Muse-Glimmer-30B-GGUF/blob/b44f1072cf75e918a1b82a3a17b45c4389b076e7/README.md", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/meta-models/Muse-Glimmer-30B-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/ggml-org/Muse-Glimmer-30B-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/unsloth/Muse-Glimmer-30B-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/nvidia/Muse-Glimmer-30B-NVFP4?blobs=true", read: 2026-12-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/459ab1cdd3c566168c814b6f50cb1a7e6eb79914/src/llama-arch.cpp", read: 2026-12-13 }
  - { url: "https://github.com/vllm-project/vllm/blob/62d4bc3c7e33b1b6c906e233e6af2d3506c482ca/vllm/model_executor/models/registry.py", read: 2026-12-13 }
  - { url: "https://github.com/MiaAI-Lab/Muse-Glimmer-30B-DGX-Spark-RTX-5090-6000-PRO/blob/1b71dc011010a3e2c373eafd8a41f12c7c7913fc/README.md", read: 2026-12-13 }
reviewed: 2026-12-13
---

## Summary

Meta published Muse Glimmer 30B in August 2026: a dense model of 29.6 billion parameters, its picture
encoder included, for tool use over many turns on a person's own machine.

Nothing technical is missing. The maker's card asks for llama.cpp b10353 or newer, and the pin is
b12287. vLLM registers the class from 0.28.0, and the pin is 0.34.0. Three publishers offer single
GGUF files, and one set is in the candidate tier. A candidate becomes an entry by a recorded run
(spec K13), and there is none.

## When it applies

When a test machine is free for a run, and when a person asks for this model.

It suits a card of 24 GB, the machines of `model.qwen3-8-27b`. A dense model reads all of itself for
every token, so it has no use for a card much smaller than its file.

## How it works

- **Layers**: 52, of which 13 are full attention and 39 see the last 2,048 tokens.
- **Cache**: 13 KiB per token at 16 bits from the full layers, with 2 heads of 128-wide keys and
  values, and 78 MiB per sequence for the windows.
- **Context**: 131,072 tokens. **Vocabulary**: 202,048.

Measured by others, with a changed vLLM on one DGX Spark: given 0.42 of the memory, a 4-bit NVFP4
folder with a drafter takes about 32.5 GiB and leaves room for 2,414,048 tokens of 8-bit cache. They
ran windows of 262,144 tokens, twice what the model was trained on, and say so.

## Rules

- The run comes first, on files that are then pinned.
- One publisher gives the whole ladder (K-04). The maker has one build on it, the engine maintainers
  two and unsloth four, so which set is pinned is a choice to state in the entry.

## Limits

- The maker's second build, `KQuant-Dynamic-Q4_K_XL`, 19.7 GB, has a label that is not on the
  quantisation ladder.
- The maker's folder is 59.6 GB (BF16) and NVIDIA's 24.7 GB (NVFP4, also off the ladder). No folder is
  in the candidate tier.
- The maker's card gives 83.5 on GPQA Diamond, below the 86.0 of `model.qwen3-6-35b-a3b`, and no
  LiveCodeBench v6 score.
- It reads images too. An entry would be text only.

## Notes

The maker's `meta-models/Muse-Glimmer-30B-GGUF` at `b44f1072cf75e918a1b82a3a17b45c4389b076e7`
and, for the candidate, `unsloth/Muse-Glimmer-30B-GGUF` at `faa5b025c584459c13febfa5c59883516710ae39`:

| Build | Bytes | SHA-256 |
|---|---|---|
| Maker Q4_K_M | 16,756,683,904 | `4cc57c0f51040a226e5a72cc47b7613f7772950e460a665f7083de89f183f60e` |
| Q8_0 | 29,612,957,984 | `f2c087d694ca8242a4a436076df7c041703ab051ac4b72bb1bfe2698299b0e86` |
| UD-Q5_K_M | 19,194,274,848 | `27c27bc0cc2591344a9ef977d57aa79a9d36ddebee59660bd2abbf738f940f5b` |
| UD-IQ3_XXS | 13,130,658,848 | `97897bb6d1d756339eb75fc4af5181ac9cf0b2e7ba1b6346ab82117d9e76800f` |
| UD-Q2_K_XL | 12,444,212,256 | `3d63a1daff23fdc2a6927316151e855cacffe89b5cb9b9397a5aec0c412ec08d` |

Cache figures are computed from the configuration. Nothing here has run.
