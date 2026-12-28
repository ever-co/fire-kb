---
id: model.qwen3-5-2b
type: model
title: Qwen3.5 2B
brief: >-
  The smallest model entered for this family: about two billion parameters, 1.3 GB at four bits and
  2.0 GB at eight. It answers at once rather than thinking first, calls tools, and keeps a cache of
  12 KiB per token of context, so it runs on a processor alone and on the smallest cards.
aliases: ["Qwen3.5-2B", "qwen 3.5 2b", "qwen3.5:2b"]
status: active
sources:
  - { url: "https://huggingface.co/api/models/Qwen/Qwen3.5-2B", read: 2026-11-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.5-2B/blob/15852e8c16360a2fea060d615a32b45270f8a8fc/config.json", read: 2026-11-13 }
  - { url: "https://huggingface.co/Qwen/Qwen3.5-2B/blob/15852e8c16360a2fea060d615a32b45270f8a8fc/README.md", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/unsloth/Qwen3.5-2B-GGUF?blobs=true", read: 2026-11-13 }
  - { url: "https://huggingface.co/api/models/mlx-community/Qwen3.5-2B-MLX-4bit/revision/93760be4f1f69842a46bc13dbdc0f19e291392a3?blobs=true", read: 2026-12-13 }
  - { url: "https://github.com/ashhart/TensorFold/blob/v1.4.2/docs/recipes/qwen3.5-2b-native.md", read: 2026-12-13 }
reviewed: 2026-11-15

family: family.qwen3-5
slot: text
hub: { repo: Qwen/Qwen3.5-2B, revision: "15852e8c16360a2fea060d615a32b45270f8a8fc", created: 2026-02-28 }
licence: { spdx: Apache-2.0, commercial: yes, restricted: none, url: "https://huggingface.co/Qwen/Qwen3.5-2B/blob/main/LICENSE" }
gated: false
modalities: { input: [text], output: [text] }
capabilities: { tools: true, reasoning: toggle, vision: false }
params: { total_b: 2.27, active_b: 2.27, moe: false }
context: { native: 262144 }
architecture:
  layers: 24
  vocab: 248320
  attention:
    - { type: full, layers: 6, kv_heads: 2, head_dim: 256 }
    - { type: linear, layers: 18, state_bytes_per_seq: 18874368 }
artifacts:
  - { artifact: qwen3-5-2b.gguf.q8-0, format: gguf, quant: Q8_0, bpw: 8.55, trust: community, engines: [engine.llama-cpp] }
  - { artifact: qwen3-5-2b.gguf.q6-k, format: gguf, quant: Q6_K, bpw: 6.7, trust: community, engines: [engine.llama-cpp] }
  - { artifact: qwen3-5-2b.gguf.q5-k-m, format: gguf, quant: Q5_K_M, bpw: 6.1, trust: community, engines: [engine.llama-cpp] }
  - { artifact: qwen3-5-2b.gguf.q4-k-m, format: gguf, quant: Q4_K_M, bpw: 5.45, trust: community, engines: [engine.llama-cpp] }
  # A folder for TensorFold (DECISIONS.md K-70).
  - artifact: qwen3-5-2b.mlx-4bit.weights
    format: mlx
    quant: MLX-4bit
    bpw: 6.23
    trust: community
    engines: [engine.tensorfold]
    folder:
      - { path: chat_template.jinja, artifact: qwen3-5-2b.mlx-4bit.chat-template }
      - { path: config.json, artifact: qwen3-5-2b.mlx-4bit.config }
      - { path: model.safetensors, artifact: qwen3-5-2b.mlx-4bit.weights }
      - { path: model.safetensors.index.json, artifact: qwen3-5-2b.mlx-4bit.weights-index }
      - { path: tokenizer.json, artifact: qwen3-5-2b.mlx-4bit.tokenizer }
      - { path: tokenizer_config.json, artifact: qwen3-5-2b.mlx-4bit.tokenizer-config }
quality:
  - { task: chat, metric: gpqa_diamond, score: 51.6, source: "https://huggingface.co/Qwen/Qwen3.5-2B/blob/15852e8c16360a2fea060d615a32b45270f8a8fc/README.md", basis: publisher }
# Keeps the TensorFold build off every machine its publisher has not run it on.
known_issues: [fix.tensorfold-build-not-checked-here]
size_class: tiny
intents_hint: [fastest]
verified: 2026-11-13
---

## Strengths

It is the model for a machine that can hold nothing larger, and for the intent that puts speed
first. The four-bit file is 1.3 GB, so the whole model, a working context and the engine's buffers
fit in about 4 GiB.

It does not think before it answers unless asked to, which is the opposite of its larger siblings
and makes it the quickest of the family to a first word. Its publisher lists tool calling among
its abilities.

Only six of its 24 layers keep a cache that grows with the conversation. A context of 32,768
tokens therefore costs about 0.4 GiB of cache at full precision, where a model of this depth with
a cache in every layer would cost four times that.

## Limits

Two billion parameters is a small model. It is entered for speed and for weak machines, and no
score from an independent index was available for it on the day this entry was written, so it is
ranked without one.

The publisher's model also reads images and video. That needs a projector file beside the weights,
none is pinned here, and so this entry is text in and text out.

The quantised files are a community conversion: the publisher ships no GGUF of its own. Nothing
below four bits is offered, because a model this small is the kind widely reported to lose the
most from heavy quantisation.

The folder build is for TensorFold. It is quantised evenly to four bits, just under the floor every
intent sets for a model this small, so no plan picks it today.

## Notes

The layer counts, the head sizes, the vocabulary and the context limit are read from the
publisher's configuration at the revision named above. The parameter count is the tensor total the
model host reports for the publisher's repository, which includes the vision encoder; the text
weights a quantised file carries count about 1.9 billion.

The fixed state of the 18 linear-attention layers, 18 MiB per sequence in total, is computed from
that configuration rather than published or measured; the guide on hybrid attention gives the
formula. Bits per weight are each file's size over the parameter count in that file's own
metadata.
