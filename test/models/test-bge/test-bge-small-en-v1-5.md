---
id: model.test-bge-small-en-v1-5
type: model
title: bge-small-en-v1.5 (test catalogue)
brief: >-
  An English text-embedding model of 33 million parameters, 37 MB at eight bits in the engine
  maintainers' conversion, for inputs of at most 512 tokens. In the test catalogue only, to prove
  the embedding path with a real engine on a processor.
aliases: ["bge-small-en-v1.5 test"]
status: active
sources:
  - { url: "https://huggingface.co/api/models/BAAI/bge-small-en-v1.5", read: 2026-11-21 }
  - { url: "https://huggingface.co/BAAI/bge-small-en-v1.5/blob/5c38ec7c405ec4b44b94cc5a9bb96e735b38267a/config.json", read: 2026-11-21 }
  - { url: "https://huggingface.co/BAAI/bge-small-en-v1.5/blob/5c38ec7c405ec4b44b94cc5a9bb96e735b38267a/1_Pooling/config.json", read: 2026-11-21 }
  - { url: "https://huggingface.co/BAAI/bge-small-en-v1.5/blob/5c38ec7c405ec4b44b94cc5a9bb96e735b38267a/README.md", read: 2026-11-21 }
  - { url: "https://huggingface.co/api/models/ggml-org/bge-small-en-v1.5-Q8_0-GGUF?blobs=true", read: 2026-11-21 }
  - { url: "https://huggingface.co/api/models/BAAI/bge-small-en-v1.5/revision/5c38ec7c405ec4b44b94cc5a9bb96e735b38267a?blobs=true", read: 2026-11-21 }
reviewed: 2026-11-21

family: family.test-bge
slot: embeddings
hub: { repo: BAAI/bge-small-en-v1.5, revision: "5c38ec7c405ec4b44b94cc5a9bb96e735b38267a", created: 2023-09-12 }
licence: { spdx: MIT, commercial: yes, restricted: none, url: "https://huggingface.co/BAAI/bge-small-en-v1.5/blob/5c38ec7c405ec4b44b94cc5a9bb96e735b38267a/README.md" }
gated: false
modalities: { input: [text], output: [embedding] }
params: { total_b: 0.0332, active_b: 0.0332, moe: false }
context: { native: 512 }
architecture:
  layers: 12
  vocab: 30522
  attention:
    - { type: full, layers: 12, kv_heads: 12, head_dim: 32 }
serving:
  max_input_tokens: 512
artifacts:
  - { artifact: test-bge-small-en-v1-5.gguf.q8-0, format: gguf, quant: Q8_0, bpw: 8.84, trust: maintainer-mirror, engines: [engine.llama-cpp] }
  # The publisher's own repository as a folder, for text-embeddings-inference (spec K18, D-K18-7): 32-bit weights.
  - artifact: test-bge-small-en-v1-5.st.weights
    format: safetensors
    # No quantisation of its own: the hub counts its weights as F32 (33,360,000; 512 more are I64
    # position ids) at the revision (D-K17-6, K-61).
    quant: F32
    bpw: 32.0
    trust: vendor
    engines: [engine.tei]
    folder:
      - { path: 1_Pooling/config.json, artifact: test-bge-small-en-v1-5.st.pooling-config }
      - { path: config.json, artifact: test-bge-small-en-v1-5.st.config }
      - { path: config_sentence_transformers.json, artifact: test-bge-small-en-v1-5.st.config-sentence-transformers }
      - { path: model.safetensors, artifact: test-bge-small-en-v1-5.st.weights }
      - { path: modules.json, artifact: test-bge-small-en-v1-5.st.modules }
      - { path: sentence_bert_config.json, artifact: test-bge-small-en-v1-5.st.sentence-bert-config }
      - { path: special_tokens_map.json, artifact: test-bge-small-en-v1-5.st.special-tokens-map }
      - { path: tokenizer.json, artifact: test-bge-small-en-v1-5.st.tokenizer }
      - { path: tokenizer_config.json, artifact: test-bge-small-en-v1-5.st.tokenizer-config }
      - { path: vocab.txt, artifact: test-bge-small-en-v1-5.st.vocab }
size_class: tiny
verified: 2026-11-21
---

## Strengths

The embedding path in 37 MB: fetched, checked, loaded and answering on a processor in seconds.

## Limits

English only, inputs of at most 512 tokens, and not offered to anyone: it is in the test catalogue
only.

## Notes

The layer, head and vocabulary counts and the input limit are the publisher's configuration at the
revision named above; the head size is the hidden size, 384, over the 12 heads. The file states the
first token's vector as the embedding, as the publisher's pooling configuration does. Its parameter
count, 33,212,160, is the file's own metadata, and bits per weight are the file's size over it.
