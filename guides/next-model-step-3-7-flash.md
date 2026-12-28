---
id: guide.next-model-step-3-7-flash
type: guide
title: Step 3.7 Flash waits for split GGUF builds
brief: >-
  Step 3.7 Flash stores 196 billion parameters and reads about 11 billion per token, by its card
  under Apache-2.0. Its builds of two to four bits take 66 to 122 GB. The pinned llama.cpp build
  knows its architecture, but the maker's builds are split into numbered files, which a pin cannot
  express.
aliases: ["Step-3.7-Flash", "Step 3.7 Flash", "step 3.7", "step35", "Step3p7ForConditionalGeneration"]
slots: [text]
status: active
sources:
  - { url: "https://huggingface.co/stepfun-ai/Step-3.7-Flash/blob/5f6244077ac62e04eec3f320501ff8c2b293373a/config.json", read: 2026-12-13 }
  - { url: "https://huggingface.co/stepfun-ai/Step-3.7-Flash/blob/5f6244077ac62e04eec3f320501ff8c2b293373a/README.md", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/stepfun-ai/Step-3.7-Flash-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/unsloth/Step-3.7-Flash-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/vultr/Step-3.7-Flash-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/stepfun-ai/Step-3.7-Flash-FP8?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/stepfun-ai/Step-3.7-Flash-NVFP4?blobs=true", read: 2026-12-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/459ab1cdd3c566168c814b6f50cb1a7e6eb79914/src/llama-arch.cpp", read: 2026-12-13 }
  - { url: "https://github.com/vllm-project/vllm/blob/62d4bc3c7e33b1b6c906e233e6af2d3506c482ca/vllm/model_executor/models/registry.py", read: 2026-12-13 }
reviewed: 2026-12-13
---

## Summary

StepFun published Step 3.7 Flash in May 2026: a mixture of experts of 196 billion parameters with about
11 billion active, beside a picture encoder of 1.8 billion.

Its architecture, `step35`, is in the pinned llama.cpp build's list. Missing are a pin that holds a
split GGUF, or a decision to take a less-known uploader's single file, and a recorded run. Its folder
builds ask for code of their own, which this knowledge base refuses (spec K17), although vLLM 0.34.0
registers the class.

## When it applies

When a pin can name a split GGUF, and when a person with 96 to 128 GB of unified memory, or a card with
that much system memory behind it, asks for this model.

At 11 billion active parameters it reads nearly four times as much per token as the 35B-A3B models, so
it is for quality on a large memory, not for pace.

## How it works

- **Layers**: 45, of which 12 are full attention and 33 see the last 512 tokens. The configuration
  lists three more for the draft head.
- **Cache**: 48 KiB per token at 16 bits from the full layers, with 8 groups of 128-wide keys and
  values, and 66 MiB per sequence for the windows. 32,768 tokens cost 1.5 GiB.
- **Experts**: 288 in each of 42 layers, 8 routed per token, and a shared one.
- **Context**: 262,144 tokens. **Vocabulary**: 128,896.

## Rules

- A pin that lists the numbered files of one GGUF comes first.
- A vLLM folder build is out while the model's configuration points to code in its repository.
- An entry then needs a recorded run.

## Limits

- The maker's folders are 402.7 GB (BF16), 212.5 GB (FP8) and 129.2 GB (NVFP4). None is in the
  candidate tier.
- In that tier, the model has the single file of `vultr/Step-3.7-Flash-GGUF` under Notes. The one of
  `stepfun-ai/Step-3.7-Flash-GGUF`, 3.7 GB, is a draft head.
- The card states Apache-2.0, and the repository holds no licence file at the commit read.
- It reads images too. An entry would be text only.
- The open recipe read for it runs on two machines, so no figure was taken from it.

## Notes

Split builds on the quantisation ladder:

| Publisher | Build | Files | Bytes |
|---|---|---|---|
| stepfun-ai | IQ4_XS | 3 | 104,993,562,624 |
| stepfun-ai | Q3_K_M | 3 | 93,801,444,352 |
| stepfun-ai | IQ3_XXS | 2 | 75,758,680,960 |
| unsloth | UD-Q4_K_M | 4 | 122,090,426,976 |

Commits: stepfun-ai `0b69336d2fd2adfdef9c66e425f7778196c31482`, unsloth `8dd62fe8a98f3c8994160d0c521542560b558f37`.
One single file exists, of `vultr/Step-3.7-Flash-GGUF` at `43c9a2282486df33c1bc6bf096870419ac4f16eb`:

| Build | Bytes | SHA-256 |
|---|---|---|
| Q4_K_M | 130,407,663,392 | `fa434beeb6375571f7f0f0d67766e7885cc852d26a5a7061c0561670500f90f6` |
