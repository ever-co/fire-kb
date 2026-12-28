---
id: model.qwen3-6-35b-a3b
type: model
title: Qwen3.6 35B-A3B
brief: >-
  A mixture-of-experts model of about 35 billion parameters that reads about 3 billion per token,
  so it generates at the speed of a small model while storing a medium one. 22 GB at four bits.
  Thinking by default, tool calling, and a cache of 20 KiB per token of context.
aliases: ["Qwen3.6-35B-A3B", "qwen 3.6 35b", "qwen3.6:35b"]
status: active
sources:
  - { url: "https://huggingface.co/api/models/Qwen/Qwen3.6-35B-A3B", read: 2026-11-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.6-35B-A3B/blob/345d467b117d1fd5eda9b879a5988de9ae5f47a7/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.6-35B-A3B/blob/345d467b117d1fd5eda9b879a5988de9ae5f47a7/README.md", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/unsloth/Qwen3.6-35B-A3B-GGUF?blobs=true", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/TensorFold/Qwen3.6-35B-A3B-MLX-4bit-MTP/revision/81169a9bc511a27c1b4eedb77a2cd98ced431847?blobs=true", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/docs/recipes/qwen3.6-moe.md", read: 2026-12-13 }
reviewed: 2026-11-15

family: family.qwen3-6
slot: text
hub: { repo: Qwen/Qwen3.6-35B-A3B, revision: "345d467b117d1fd5eda9b879a5988de9ae5f47a7", created: 2026-04-15 }
licence: { spdx: Apache-2.0, commercial: yes, restricted: none, url: "https://huggingface.co/Qwen/Qwen3.6-35B-A3B/blob/main/LICENSE" }
gated: false
modalities: { input: [text], output: [text] }
capabilities: { tools: true, reasoning: toggle, vision: false }
params: { total_b: 35, active_b: 3, moe: true }
context: { native: 262144, extended: 1010000 }
architecture:
  layers: 40
  vocab: 248320
  attention:
    - { type: full, layers: 10, kv_heads: 2, head_dim: 256 }
    - { type: linear, layers: 30, state_bytes_per_seq: 62914560 }
  expert_layers: 40
artifacts:
  - { artifact: qwen3-6-35b-a3b.gguf.q8-0, format: gguf, quant: Q8_0, bpw: 8.52, trust: community, engines: [engine.llama-cpp] }
  - { artifact: qwen3-6-35b-a3b.gguf.ud-q6-k, format: gguf, quant: UD-Q6_K, bpw: 6.76, trust: community, engines: [engine.llama-cpp] }
  - { artifact: qwen3-6-35b-a3b.gguf.ud-q5-k-m, format: gguf, quant: UD-Q5_K_M, bpw: 6.11, trust: community, engines: [engine.llama-cpp] }
  - { artifact: qwen3-6-35b-a3b.gguf.ud-q4-k-m, format: gguf, quant: UD-Q4_K_M, bpw: 5.11, trust: community, engines: [engine.llama-cpp] }
  - { artifact: qwen3-6-35b-a3b.gguf.ud-iq4-xs, format: gguf, quant: UD-IQ4_XS, bpw: 4.09, trust: community, engines: [engine.llama-cpp] }
  - { artifact: qwen3-6-35b-a3b.gguf.ud-iq3-xxs, format: gguf, quant: UD-IQ3_XXS, bpw: 3.05, trust: community, engines: [engine.llama-cpp] }
  # A folder for TensorFold (DECISIONS.md K-70), without its drafting head: the engine would not use it as started here.
  - artifact: qwen3-6-35b-a3b.mlx-4bit.weights-1
    format: mlx
    quant: MLX-4bit
    bpw: 4.65
    trust: community
    engines: [engine.tensorfold]
    folder:
      - { path: chat_template.jinja, artifact: qwen3-6-35b-a3b.mlx-4bit.chat-template }
      - { path: config.json, artifact: qwen3-6-35b-a3b.mlx-4bit.config }
      - { path: generation_config.json, artifact: qwen3-6-35b-a3b.mlx-4bit.generation-config }
      - { path: model-00001-of-00004.safetensors, artifact: qwen3-6-35b-a3b.mlx-4bit.weights-1 }
      - { path: model-00002-of-00004.safetensors, artifact: qwen3-6-35b-a3b.mlx-4bit.weights-2 }
      - { path: model-00003-of-00004.safetensors, artifact: qwen3-6-35b-a3b.mlx-4bit.weights-3 }
      - { path: model-00004-of-00004.safetensors, artifact: qwen3-6-35b-a3b.mlx-4bit.weights-4 }
      - { path: model.safetensors.index.json, artifact: qwen3-6-35b-a3b.mlx-4bit.weights-index }
      - { path: tokenizer.json, artifact: qwen3-6-35b-a3b.mlx-4bit.tokenizer }
      - { path: tokenizer_config.json, artifact: qwen3-6-35b-a3b.mlx-4bit.tokenizer-config }
quality:
  - { task: chat, metric: gpqa_diamond, score: 86.0, source: "https://huggingface.co/Qwen/Qwen3.6-35B-A3B/blob/345d467b117d1fd5eda9b879a5988de9ae5f47a7/README.md", basis: publisher }
  - { task: coding, metric: livecodebench_v6, score: 80.4, source: "https://huggingface.co/Qwen/Qwen3.6-35B-A3B/blob/345d467b117d1fd5eda9b879a5988de9ae5f47a7/README.md", basis: publisher }
# Keeps the TensorFold build off every machine its publisher has not run it on.
known_issues: [fix.tensorfold-build-not-checked-here]
size_class: moe
intents_hint: [faster, balanced, smarter]
verified: 2026-11-13
---

## Strengths

It reads about 3 of its 35 billion parameters per token, so on a device that holds the whole file
it generates about as fast as a small dense model while drawing on far more weights. That makes it
a strong candidate wherever speed and quality are weighed evenly.

It also suits a card smaller than its file. Each of its 40 layers routes among 256 experts, and
those weights can stay in system memory while attention and the cache stay on the card.

Its cache is the cheapest of the entries here for its size: ten of 40 layers keep one that grows,
at 20 KiB per token, so 32,768 tokens of context cost 0.6 GiB at full precision.

## Limits

The four-bit file is 22 GB, so holding all of it needs a card of 24 GB with little left for
context, or a larger pool of unified memory. Below that it runs with the experts in system memory,
and how fast that is depends on that memory's bandwidth, which no estimate here has measured.

No score from an independent index was available for it on the day this entry was written. Its
publisher advises at least 128,000 tokens of context for the thinking mode.

No projector file is pinned, so it is text only. The files are a community conversion, and the two
builds under four bits are admitted only for the intent that puts quality first.

The folder build is for TensorFold on a GB10, the one machine its publisher has run it on. Its drafting
head is not pinned, because the engine as started here would not use it.

## Notes

The layer counts, head sizes, expert counts, vocabulary and context limits are read from the
publisher's configuration and card at the revision named above. Total and active parameters are
the card's figures: 35 billion in total, 3 billion active, with eight routed experts and one
shared expert per token.

Every layer of the published configuration carries the expert block, which is what
`expert_layers` records. The 60 MiB of fixed state for the 30 linear-attention layers is computed
from the configuration, not published or measured. How many bytes of each file are expert weights
is not published; it is read from the file's own tensor list once the file is on disk.
