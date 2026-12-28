---
id: guide.next-model-glm-5-3
type: guide
title: GLM-5.3 and GLM-5.3-Flash wait for split GGUF builds
brief: >-
  GLM-5.3-Flash stores 320 billion parameters and reads 18 billion per token, under MIT. Its
  smallest builds need a machine with 128 GB of memory. The pinned llama.cpp build knows its
  architecture, but every trusted build is split into numbered files, which a pin cannot express.
  The full GLM-5.3 fits no single machine planned here.
aliases: ["GLM-5.3-Flash", "GLM 5.3 Flash", "GLM-5.3", "glm-5.3-flash", "glm5-next", "glm-dsa", "Glm5NextForConditionalGeneration"]
slots: [text]
status: active
sources:
  - { url: "https://huggingface.co/zai-org/GLM-5.3-Flash/blob/46a050bec13002ad29ee795c16e61cf4fa3c4a9c/config.json", read: 2026-12-13 }
  - { url: "https://huggingface.co/zai-org/GLM-5.3-Flash/blob/46a050bec13002ad29ee795c16e61cf4fa3c4a9c/README.md", read: 2026-12-13 }
  - { url: "https://huggingface.co/zai-org/GLM-5.3-Flash/blob/46a050bec13002ad29ee795c16e61cf4fa3c4a9c/LICENSE", read: 2026-12-13 }
  - { url: "https://huggingface.co/zai-org/GLM-5.3/blob/ba32f8c19c8738e2c57c71798c601d477a7bf844/config.json", read: 2026-12-13 }
  - { url: "https://huggingface.co/zai-org/GLM-5.3/blob/ba32f8c19c8738e2c57c71798c601d477a7bf844/LICENSE", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/unsloth/GLM-5.3-Flash-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/ggml-org/GLM-5.3-Flash-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/unsloth/GLM-5.3-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/nvidia/GLM-5.3-Flash-NVFP4?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/incoai/GLM-5.3-Flash-DFlash2/revision/6cc6c481eee930a5139619ed919f78726371adbc?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/incoai/GLM-5.3-Flash-DFlash2/revision/bf582e4eacc1810f76656d1811693ff6c6737d2a?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/incoai/GLM-5.3-Flash-DFlash2/revision/7d74cdd881ed7e32c31175984a67823127b66cfe?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/incoai/GLM-5.3-DFlash2/revision/8f02251dc71a9da2053dfc15bfa293fbee5579b0?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/incoai/GLM-5.3-DFlash2/revision/425aa615ce320caac34400208b30808c8f14f76c?blobs=true", read: 2026-12-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/459ab1cdd3c566168c814b6f50cb1a7e6eb79914/src/llama-arch.cpp", read: 2026-12-13 }
  - { url: "https://github.com/vllm-project/vllm/blob/62d4bc3c7e33b1b6c906e233e6af2d3506c482ca/vllm/model_executor/models/registry.py", read: 2026-12-13 }
  - { url: "https://github.com/MiaAI-Lab/GLM-5.3-Flash-1210-DGX-Spark/blob/ccfc2be6681f76d3dcd9bc1e83865cccc8ec5a00/README.md", read: 2026-12-13 }
reviewed: 2026-12-13
---

## Summary

Z.AI published both on 2026-08-25. GLM-5.3-Flash has 320 billion parameters, 18 billion of them read
per token, under MIT. GLM-5.3 is the full model, about 753 billion, under a licence of its own.

The architecture of each, `glm5-next` and `glm-dsa`, is in the pinned llama.cpp build's list, and vLLM
0.34.0 registers both. Three things are missing: a pin that holds a GGUF split into numbered files, a
build on the quantisation ladder that fits one machine with room to spare, and a recorded run.

## When it applies

When a pin can name a split GGUF, and when a person with 128 GB or more of unified memory asks for
GLM-5.3-Flash.

On such a machine only its builds of about two bits fit. 192 GB or more of system memory behind
a card opens `UD-IQ4_XS`, 156.8 GB. The full GLM-5.3 starts at 216.7 GB for its smallest one-bit build
and 253.9 GB for `UD-Q2_K_XL`.

## How it works

**GLM-5.3-Flash**: 45 layers, 11 of compressed sparse attention and 34 linear. The first 3 are dense,
the other 42 hold 288 experts with 8 routed and 1 shared. Each attention layer keeps one 512-wide
vector per token, so the cache is 11 KiB per token at 16 bits, before its sparse index. Context
1,048,576, vocabulary 154,880.

**GLM-5.3**: 78 layers, all of compressed sparse attention, 256 experts in 75 of them. A 576-wide
vector per layer gives 87.75 KiB per token at 16 bits, before the index.

Measured by others, with TensorFold on one DGX Spark: GLM-5.3-Flash at 2.5 bits takes 100.29 GiB, the
cache 6.80 KiB per token at 8 bits, and a window of 786,432 tokens opens with 5.22 GiB of shared cache.

## Rules

- A pin that lists the numbered files of one GGUF comes first, and Fire has to lay them side by side.
- An entry then needs a recorded run on a machine of this size.
- The full GLM-5.3 gets no entry while no planned machine holds it.

## Limits

- The MIT licence covers GLM-5.3-Flash only. The full model's licence asks a company that offers
  models as a service, with over US$10 billion of yearly revenue in its group, to pass the
  publisher's security review before commercial use. That is of the class `business-restricted`,
  and `candidates/licences.yaml` has no row for it.
- The maker's own files are an 8-bit folder of 328.3 GB; NVIDIA's NVFP4 folder is 204.4 GB. Neither
  fits one planned card, neither label is on the ladder, and no folder is in the candidate tier.
- **Drafters**: by its card, incoai's `GLM-5.3-Flash-DFlash2` is Apache-2.0 at revision `6cc6c481`
  (2026-11-10). The weights are those of `bf582e4e`, which states CC BY-NC-ND 4.0, as the two
  revisions before it do with other weights. `GLM-5.3-DFlash2` went the same way on the same day:
  Apache-2.0 at `8f02251d`, the weights of `425aa615`. Neither is a default here.
- It reads images too. An entry would be text only.

## Notes

Builds of `unsloth/GLM-5.3-Flash-GGUF` at commit `a38483c8cd5df544f53d70fb281afe97369d5ab6`, all split:

| Build | Files | Bytes |
|---|---|---|
| UD-IQ4_XS | 5 | 156,822,111,200 |
| UD-IQ3_XXS | 4 | 120,367,571,840 |
| UD-Q2_K_XL | 4 | 108,720,071,552 |

The engine maintainers' `Q2_K` is 133,809,056,544 bytes in 2 files. The digest of each part is in the
model API at that commit. Cache figures are computed from the configuration. Nothing here has run.
