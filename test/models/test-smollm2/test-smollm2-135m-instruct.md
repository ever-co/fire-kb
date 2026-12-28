---
id: model.test-smollm2-135m-instruct
type: model
title: SmolLM2 135M Instruct (test catalogue)
brief: >-
  A text model of 135 million parameters, 105 MB at four bits, with a context of 8,192 tokens. In the
  test catalogue only, to prove setup, serving and undo with a real engine on a processor. Planned
  for the intent fastest with the workload chat.
aliases: ["SmolLM2-135M-Instruct test"]
status: active
sources:
  - { url: "https://huggingface.co/api/models/HuggingFaceTB/SmolLM2-135M-Instruct", read: 2026-11-21 }
  - { url: "https://huggingface.co/HuggingFaceTB/SmolLM2-135M-Instruct/blob/12fd25f77366fa6b3b4b768ec3050bf629380bac/config.json", read: 2026-11-21 }
  - { url: "https://huggingface.co/HuggingFaceTB/SmolLM2-135M-Instruct/blob/12fd25f77366fa6b3b4b768ec3050bf629380bac/README.md", read: 2026-11-21 }
  - { url: "https://huggingface.co/api/models/bartowski/SmolLM2-135M-Instruct-GGUF?blobs=true", read: 2026-11-21 }
  - { url: "https://huggingface.co/api/models/HuggingFaceTB/SmolLM2-135M-Instruct/revision/12fd25f77366fa6b3b4b768ec3050bf629380bac?blobs=true", read: 2026-11-21 }
reviewed: 2026-11-21

family: family.test-smollm2
slot: text
hub: { repo: HuggingFaceTB/SmolLM2-135M-Instruct, revision: "12fd25f77366fa6b3b4b768ec3050bf629380bac", created: 2024-10-31 }
licence: { spdx: Apache-2.0, commercial: yes, restricted: none, url: "https://huggingface.co/HuggingFaceTB/SmolLM2-135M-Instruct/blob/12fd25f77366fa6b3b4b768ec3050bf629380bac/README.md" }
gated: false
modalities: { input: [text], output: [text] }
capabilities: { tools: false, reasoning: none, vision: false }
params: { total_b: 0.135, active_b: 0.135, moe: false }
context: { native: 8192 }
architecture:
  layers: 30
  vocab: 49152
  attention:
    - { type: full, layers: 30, kv_heads: 3, head_dim: 64 }
artifacts:
  - { artifact: test-smollm2-135m-instruct.gguf.q4-k-m, format: gguf, quant: Q4_K_M, bpw: 6.27, trust: community, engines: [engine.llama-cpp] }
  # The publisher's own repository as a folder, for vLLM (spec K18, D-K18-7): 16-bit weights.
  - artifact: test-smollm2-135m-instruct.st.weights
    format: safetensors
    # No quantisation of its own: the hub counts its parameters as BF16 (134,515,008) at the revision
    # (D-K17-6, K-61).
    quant: BF16
    bpw: 16.0
    trust: vendor
    engines: [engine.vllm]
    folder:
      - { path: config.json, artifact: test-smollm2-135m-instruct.st.config }
      - { path: generation_config.json, artifact: test-smollm2-135m-instruct.st.generation-config }
      - { path: merges.txt, artifact: test-smollm2-135m-instruct.st.merges }
      - { path: model.safetensors, artifact: test-smollm2-135m-instruct.st.weights }
      - { path: special_tokens_map.json, artifact: test-smollm2-135m-instruct.st.special-tokens-map }
      - { path: tokenizer.json, artifact: test-smollm2-135m-instruct.st.tokenizer }
      - { path: tokenizer_config.json, artifact: test-smollm2-135m-instruct.st.tokenizer-config }
      - { path: vocab.json, artifact: test-smollm2-135m-instruct.st.vocab }
size_class: tiny
intents_hint: [fastest]
verified: 2026-11-21
---

## Strengths

The whole path of a text model in about 130 MB of downloads, the engine's archive included: fetched,
checked against its pin, loaded and answering on a processor in seconds.

## Limits

Not entered for what it knows, and not offered to anyone: it is in the test catalogue only. Its
context is the least the intent `fastest` plans and less than every other intent and both tool
workloads ask, so no other plan takes it. It does not call tools.

## Notes

The layer, head and vocabulary counts and the context are the publisher's configuration at the
revision named above. The parameter count is the file's own metadata. Bits per weight are the file's
size over that count: 6.27, because the embedding table of a model this small is a large share of it
and is kept at a higher precision than four bits.
