---
id: model.qwen3-8-27b
type: model
title: Qwen3.8 27B
brief: >-
  A dense model of about 28 billion parameters, the largest dense entry here: 16.6 GB at four bits,
  so it fits a card of 24 GB with a long context. Thinking by default with an adjustable depth, tool
  calling, and a cache of 64 KiB per token because only 16 of its 64 layers keep one.
aliases: ["Qwen3.8-27B", "qwen 3.8 27b", "qwen3.8:27b"]
status: active
sources:
  - { url: "https://huggingface.co/api/models/Qwen/Qwen3.8-27B", read: 2026-11-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.8-27B/blob/37561816e66b5b9153b1b64c10968c18c1e6f4a0/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.8-27B/blob/37561816e66b5b9153b1b64c10968c18c1e6f4a0/README.md", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/unsloth/Qwen3.8-27B-GGUF?blobs=true", read: 2026-11-13 }
  - { url: "https://artificialanalysis.ai/models/qwen3-8-27b", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/TensorFold/Qwen3.8-27B-MLX-4bit/revision/22d8d538154e0e5b6f8dcb1fcc74a60a0798104c?blobs=true", read: 2026-12-13 }
  - { url: "https://huggingface.co/api/models/z-lab/Qwen3.8-27B-DFlash2/revision/50307d4c4cde6860d4eee73e2547cd786fe8e8a4?blobs=true", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/docs/recipes/qwen3.8-27b.md", read: 2026-12-13 }
reviewed: 2026-11-15

family: family.qwen3-8
slot: text
hub: { repo: Qwen/Qwen3.8-27B, revision: "37561816e66b5b9153b1b64c10968c18c1e6f4a0", created: 2026-08-05 }
licence: { spdx: Apache-2.0, commercial: yes, restricted: none, url: "https://huggingface.co/Qwen/Qwen3.8-27B/blob/main/LICENSE" }
gated: false
modalities: { input: [text], output: [text] }
capabilities: { tools: true, reasoning: toggle, vision: false }
params: { total_b: 27.78, active_b: 27.78, moe: false }
context: { native: 262144, extended: 1000000 }
architecture:
  layers: 64
  vocab: 248320
  attention:
    - { type: full, layers: 16, kv_heads: 4, head_dim: 256 }
    - { type: linear, layers: 48, state_bytes_per_seq: 150994944 }
artifacts:
  - { artifact: qwen3-8-27b.gguf.q8-0, format: gguf, quant: Q8_0, bpw: 8.51, trust: community, engines: [engine.llama-cpp] }
  - { artifact: qwen3-8-27b.gguf.ud-q6-k, format: gguf, quant: UD-Q6_K, bpw: 6.44, trust: community, engines: [engine.llama-cpp] }
  - { artifact: qwen3-8-27b.gguf.ud-q5-k-m, format: gguf, quant: UD-Q5_K_M, bpw: 5.82, trust: community, engines: [engine.llama-cpp] }
  - { artifact: qwen3-8-27b.gguf.ud-q4-k-m, format: gguf, quant: UD-Q4_K_M, bpw: 4.85, trust: community, engines: [engine.llama-cpp] }
  - { artifact: qwen3-8-27b.gguf.ud-iq4-xs, format: gguf, quant: UD-IQ4_XS, bpw: 4.2, trust: community, engines: [engine.llama-cpp] }
  - { artifact: qwen3-8-27b.gguf.ud-iq3-xxs, format: gguf, quant: UD-IQ3_XXS, bpw: 3.2, trust: community, engines: [engine.llama-cpp] }
  # A folder for TensorFold (DECISIONS.md K-70). The last two files are the model that drafts for it. They stand where
  # the engine looks for a drafter on the disk, and the plan counts their 3.8 GB with the rest.
  - artifact: qwen3-8-27b.mlx-4bit.weights-1
    format: mlx
    quant: MLX-4bit
    bpw: 4.69
    trust: community
    engines: [engine.tensorfold]
    folder:
      - { path: LICENSE, artifact: qwen3-8-27b.mlx-4bit.licence }
      - { path: chat_template.jinja, artifact: qwen3-8-27b.mlx-4bit.chat-template }
      - { path: config.json, artifact: qwen3-8-27b.mlx-4bit.config }
      - { path: generation_config.json, artifact: qwen3-8-27b.mlx-4bit.generation-config }
      - { path: model-00001-of-00003.safetensors, artifact: qwen3-8-27b.mlx-4bit.weights-1 }
      - { path: model-00002-of-00003.safetensors, artifact: qwen3-8-27b.mlx-4bit.weights-2 }
      - { path: model-00003-of-00003.safetensors, artifact: qwen3-8-27b.mlx-4bit.weights-3 }
      - { path: model.safetensors.index.json, artifact: qwen3-8-27b.mlx-4bit.weights-index }
      - { path: tokenizer.json, artifact: qwen3-8-27b.mlx-4bit.tokenizer }
      - { path: tokenizer_config.json, artifact: qwen3-8-27b.mlx-4bit.tokenizer-config }
      - { path: models--z-lab--Qwen3.8-27B-DFlash2/snapshots/50307d4c4cde6860d4eee73e2547cd786fe8e8a4/config.json, artifact: qwen3-8-27b.dflash2.config }
      - { path: models--z-lab--Qwen3.8-27B-DFlash2/snapshots/50307d4c4cde6860d4eee73e2547cd786fe8e8a4/model.safetensors, artifact: qwen3-8-27b.dflash2.weights }
quality:
  - { task: chat, metric: gpqa_diamond, score: 89.2, source: "https://huggingface.co/Qwen/Qwen3.8-27B/blob/37561816e66b5b9153b1b64c10968c18c1e6f4a0/README.md", basis: publisher }
  - { task: coding, metric: livecodebench_v6, score: 90.3, source: "https://huggingface.co/Qwen/Qwen3.8-27B/blob/37561816e66b5b9153b1b64c10968c18c1e6f4a0/README.md", basis: publisher }
  - { task: chat, metric: aa_intelligence_index, score: 20, source: "https://artificialanalysis.ai/models/qwen3-8-27b", basis: third_party }
# Keeps the TensorFold build off every machine its publisher has not run it on.
known_issues: [fix.tensorfold-build-not-checked-here]
size_class: medium
intents_hint: [balanced, smarter, smartest]
verified: 2026-11-13
---

## Strengths

It is the strongest dense model entered here and one of the two entries that carry a score from
an independent index: 20 points, well above the median that index reports for comparable models.

A dense model of this size normally asks for a large cache. This one keeps a growing cache in 16
of its 64 layers, 64 KiB per token at full precision, so 65,536 tokens of context cost 4 GiB, and
about half that with the cache quantised to eight bits. Beside the 16.6 GB four-bit file, that is
what lets a card of 24 GB hold a long context.

It thinks before answering by default, the depth of that thinking can be set per request, and its
publisher lists tool calling among its abilities.

## Limits

Every parameter is read for every token, so it generates at the pace of a 28-billion-parameter
model: several times slower than the mixture-of-experts entries on the same device. On a card of
16 GB the four-bit file does not fit; the builds that do are under four bits, and the floors admit
those only for the intent that puts quality first.

The score above was measured with the thinking depth at its highest setting, which is also the
slowest; the same index lists lower settings separately and they are not entered here.

No projector file is pinned, so it is text only. The files are a community conversion.

The folder build is for TensorFold, on the few machines its publisher has run it on. It is quantised
evenly, which puts it just under the four-bit floor: only the intent that puts quality first admits it.

## Notes

The layer counts, head sizes, vocabulary and context limits are read from the publisher's
configuration and card at the revision named above. The parameter count is the tensor total the
model host reports, vision encoder included.

The 144 MiB of fixed state for the 48 linear-attention layers is computed from the configuration,
not published or measured. Bits per weight are each file's size over the parameter count in its
own metadata.

The folder is 16.1 GB, and 3.8 GB more for a small model that drafts for it. The engine keeps a drafted
token only where plain decoding would have chosen it, so drafting changes the speed and not the answer.

The index score is version 5.0.1 of that index, read on the date in `sources`. The publisher also
offers a hosted version of this model with a longer default context; nothing about that service
is described here.
