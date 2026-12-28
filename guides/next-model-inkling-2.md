---
id: guide.next-model-inkling-2
type: guide
title: Inkling 2 Mini and Small wait for a newer llama.cpp build
brief: >-
  Inkling 2 Mini stores 26.4 billion parameters in 24 layers and runs the middle 12 three times,
  with a context of up to 1,048,576 tokens. Its four-bit file is 16.6 GB. The pinned llama.cpp build
  and the pinned vLLM release do not read it. Inkling 2 Small, at 594 billion, is beyond one planned
  machine.
aliases: ["Inkling-2-Mini", "Inkling 2 Mini", "Inkling-2-Small", "Inkling 2 Small", "inkling2", "inkling2_loop", "Inkling2LoopForConditionalGeneration"]
slots: [text]
status: active
sources:
  - { url: "https://huggingface.co/thinkingmachines/Inkling-2-Mini/blob/5703cc202c340ac1bfcaa761345d5fd4cfc1d21c/config.json", read: 2026-12-13 }
  - { url: "https://huggingface.co/thinkingmachines/Inkling-2-Mini/blob/5703cc202c340ac1bfcaa761345d5fd4cfc1d21c/README.md", read: 2026-12-13 }
  - { url: "https://huggingface.co/thinkingmachines/Inkling-2-Small/blob/885d78bfca61a7e9a498e33cfa7ad35850533b8c/config.json", read: 2026-12-13 }
  - { url: "https://huggingface.co/thinkingmachines/Inkling-2-Small/blob/885d78bfca61a7e9a498e33cfa7ad35850533b8c/README.md", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/unsloth/Inkling-2-Mini-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/ggml-org/Inkling-2-Mini-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/unsloth/Inkling-2-Small-GGUF?blobs=true", read: 2026-12-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/commit/29b52d398b294509746ec0a3f28948a3107c0213", read: 2026-12-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/commit/5c008e00085f4d3e394f9a1be649284999de1326", read: 2026-12-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/459ab1cdd3c566168c814b6f50cb1a7e6eb79914/src/llama-arch.cpp", read: 2026-12-13 }
  - { url: "https://github.com/vllm-project/vllm/blob/62d4bc3c7e33b1b6c906e233e6af2d3506c482ca/vllm/model_executor/models/registry.py", read: 2026-12-13 }
  - { url: "https://github.com/vllm-project/vllm/blob/4cc0dd4cb95e7cbe783e2532778520cfda95b914/vllm/model_executor/models/registry.py", read: 2026-12-13 }
  - { url: "https://github.com/MiaAI-Lab/Inkling-2-Mini-DGX-Spark-TensorFold/blob/fa47a7e065de169688586a31c24e97284dd3bedd/README.md", read: 2026-12-13 }
  - { url: "https://github.com/MiaAI-Lab/Inkling-2-Mini-RTX-PRO-6000-TensorFold/blob/43aa991e943862881d1c68549bb3be52c5966210/README.md", read: 2026-12-13 }
reviewed: 2026-12-13
---

## Summary

Thinking Machines Lab released Inkling 2 in November 2026. Mini has 26.4 billion parameters, 3.4
billion active; because it passes its middle layers three times, its card counts 5.4 billion
effective active parameters per token. Small has 594 billion, 17 billion active.

Neither llama.cpp nor vLLM reads them as pinned.
llama.cpp reads Mini from build b12600 and Small from b12406; the pin is b12287. vLLM registers both
from 0.35.0; the pin is 0.34.0. Mini's builds are single files. Those of unsloth are in the candidate
tier, which does not say that an engine reads them, and nothing here has run one.

## When it applies

When the llama.cpp pin moves to b12600 or later, and when a person asks for Inkling 2.

Mini suits a card of 24 GB, or 16 GB with the smaller builds. Small's smallest build read here is
171.7 GB, so it waits for larger machines whatever the engine.

## How it works

- **Layers**: 24, of which the middle 12 run three times with shared weights, 48 visits per token.
- **Attention**: a token meets 8 global visits and 40 that see the last 1,024 tokens.
- **Cache**: with one cache per visit, 32 KiB per token at 16 bits from the global visits, and 160 MiB
  per sequence for the windows. Whether llama.cpp keeps one per visit was not checked.
- **Experts**: 128 in each layer, 8 routed per token.
- **Context**: 1,048,576 tokens. **Vocabulary**: 201,024.

Measured by others, with TensorFold: 16,896 bytes per token with an 8-bit cache, and 4.59 to 4.91 GiB
for a window of 262,144 tokens, reserved whole at the start. On one 96 GB RTX PRO 6000 three windows
of 1,047,552 tokens take 51.81 GiB.

## Rules

- The llama.cpp pin moves first. Build b12611 corrects how the repeated layers share memory, so it is
  the better floor.
- What the acceptable use policy restricts is read before an entry, as under Limits.
- An entry then needs a recorded run.

## Limits

- **Licence**: the card names Apache-2.0 and, beside it, the maker's Model Acceptable Use Policy. The
  repository holds no licence file. Whether the policy binds a user makes the difference between the
  classes `permissive` and `use-policy`, and was not settled here.
- The maker's folder of Mini is 20.2 GB in NVFP4, which is not on the quantisation ladder.
- One project's speed figures for the DGX Spark were taken on a checkpoint with its refusals removed.
  They are left out. The memory figures above do not depend on it.
- It reads images too. An entry would be text only.

## Notes

`unsloth/Inkling-2-Mini-GGUF` at commit `8078d149286eec7193795413b9e0643da6d11fa1`:

| Build | Bytes | SHA-256 |
|---|---|---|
| UD-Q4_K_M | 16,610,544,608 | `78fcedcf93c5d1bfe83e225513b71392bb52259be0eaa5f8899c856a2e5834ae` |
| UD-IQ4_XS | 15,733,756,512 | `374970bf6f151fc50da49419751c3e77b82e373a3b9445ded617bd386cd12163` |
| UD-IQ3_XXS | 11,663,310,784 | `fd9ccedae17c1bb89744612fbb46730b5275f2a342133d0419776bd1ae311657` |
| UD-Q2_K_XL | 9,138,716,608 | `b42841608ea380ddde5a3f1125081357128a3c71b80d006246de4e31292fc6c1` |

The engine maintainers' `Q8_0` is 27.8 GB, also one file. Small is split: unsloth's `UD-Q2_K_XL` is
204,969,055,296 bytes in 6 files. Cache figures are computed from the configuration unless measured.
