---
id: tuning.llama-cpp
type: tuning
title: Tuning llama.cpp
brief: >-
  What a tuning run varies in llama.cpp's server: the processor threads, drafting from the text
  itself, flash attention, the cache's number type and the two batch sizes, each a parameter of the
  serve recipe with the pinned build's own default. Each says what it does to the plan's memory, and
  a value is kept only if the model still answers the known question with it.
aliases: ["llama.cpp tuning", "llama-server flags", "threads", "-t", "tuning knobs", "cache type", "flash attention", "ubatch", "n-gram drafting"]
slots: [text]
status: active
sources:
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/tools/server/README.md", read: 2026-11-17 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/common/common.cpp", read: 2026-11-14 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/common/arg.cpp", read: 2026-11-19 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/docs/speculative.md", read: 2026-11-19 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/include/ggml.h", read: 2026-11-19 }
reviewed: 2026-11-17

engine: engine.llama-cpp
order: [threads, spec_type, flash_attn, cache_type, ubatch, batch]
knobs:
  - id: threads
    flag: "-t"
    values_from: profile.thread_options
    basis: proposal
    note: >-
      The plan's count less one first, then the counts of whole cores the probe states, then every
      logical processor where there are more. That one fewer helps a busy machine is this project's
      guess, until recorded tunings show it.
    effect: "Processor threads for generation; matters for whatever part of the model is not on a card."
    answer: may_change
    memory: none
    check:
      - http: { method: POST, path: /v1/chat/completions, body_ref: proof/capital.json }
        expect: { status: 200, json: { path: "choices[0].message.content", or_paths: ["choices[0].message.reasoning_content"], contains_any: ["paris"] } }
        timeout_s: 600
  - id: spec_type
    flag: "--spec-type"
    values: [ngram-simple]
    basis: published
    note: >-
      Drafting from the text itself: the server looks the last tokens up in what came before and
      proposes up to 48 that followed them, and the model checks them. Each draft token is a row the
      server keeps an output for, so the logits term grows from one row a sequence to 49.
    effect: "Drafts tokens the reply repeats from the prompt; gains where replies quote the prompt."
    answer: may_change
    memory:
      - term: buffers.logits
        by_value: { none: 1, ngram-simple: 49 }
    check:
      - http: { method: POST, path: /v1/chat/completions, body_ref: proof/capital.json }
        expect: { status: 200, json: { path: "choices[0].message.content", or_paths: ["choices[0].message.reasoning_content"], contains_any: ["paris"] } }
        timeout_s: 600
  - id: flash_attn
    flag: "--flash-attn"
    values: ["on"]
    basis: published
    note: >-
      The engine decides by default and turns it on where the backend has it. Asking for it where the
      engine would not use it is what is tried. It holds no more than the engine's own choice.
    effect: "Fused attention; changes the order of the arithmetic, and so possibly the tokens."
    answer: may_change
    memory: none
    when: { fact: plan.intent, in: [fastest, faster, balanced] }
    check:
      - http: { method: POST, path: /v1/chat/completions, body_ref: proof/capital.json }
        expect: { status: 200, json: { path: "choices[0].message.content", or_paths: ["choices[0].message.reasoning_content"], contains_any: ["paris"] } }
        timeout_s: 600
  - id: cache_type
    flag: "--cache-type-k"
    values: [q8_0, q4_0]
    basis: published
    note: >-
      Keys and values in the same type. A q8_0 block holds 32 values in 34 bytes and a q4_0 block in 18,
      against 64 in f16 (ggml-common.h), so the cache takes 0.53125 and 0.28125 of its f16 size.
    effect: "A smaller context cache; changes the answer, so only for intents that trade some accuracy."
    answer: may_change
    memory:
      - term: kv
        by_value: { f16: 1, q8_0: 0.53125, q4_0: 0.28125 }
    when: { fact: plan.intent, in: [fastest, faster, balanced] }
    check:
      - http: { method: POST, path: /v1/chat/completions, body_ref: proof/capital.json }
        expect: { status: 200, json: { path: "choices[0].message.content", or_paths: ["choices[0].message.reasoning_content"], contains_any: ["paris"] } }
        timeout_s: 600
  - id: ubatch
    flag: "--ubatch-size"
    values: [1024, 256]
    basis: proposal
    note: >-
      The physical batch sizes the engine's working memory, the `scratch` term, which grows with it in
      proportion: this project's reading, until a recorded load of each size states it.
    effect: "Tokens worked on at once; a larger one reads a long prompt faster and holds more."
    answer: may_change
    memory:
      - term: buffers.scratch
        by_value: { "256": 0.5, "512": 1, "1024": 2 }
    when: { fact: plan.intent, in: [fastest, faster, balanced] }
    check:
      - http: { method: POST, path: /v1/chat/completions, body_ref: proof/capital.json }
        expect: { status: 200, json: { path: "choices[0].message.content", or_paths: ["choices[0].message.reasoning_content"], contains_any: ["paris"] } }
        timeout_s: 600
  - id: batch
    flag: "--batch-size"
    values: [4096, 1024]
    basis: published
    note: >-
      The logical batch is split into physical batches of `ubatch` tokens; what it holds of its own is
      the tokens it hands over, not a term the plan counts.
    effect: "Prompt tokens handed over at once; changes the order of the arithmetic on long prompts."
    answer: may_change
    memory: none
    when: { fact: plan.intent, in: [fastest, faster, balanced] }
    check:
      - http: { method: POST, path: /v1/chat/completions, body_ref: proof/capital.json }
        expect: { status: 200, json: { path: "choices[0].message.content", or_paths: ["choices[0].message.reasoning_content"], contains_any: ["paris"] } }
        timeout_s: 600
budget: { seconds: null }
stop: { gain_below_percent: null }
---

## Order

A tuning tries one knob at a time, from the best configuration found so far, and a value that
gains too little ends its knob, not the tuning (Fire's F06 D-F06-107). The time allowed and the stop
threshold are not set here: both are null, so the thresholds policy decides them for every engine.

The order is the likeliest gain first: threads, drafting from the text itself, flash attention, the
cache's number type, the physical batch, the logical batch. Every knob states `may_change` until a
run at temperature 0 has given the same tokens with it and without it, so every value is checked
with the known question before it is measured. The last four are tried only for the intents that
trade some accuracy for speed (`fastest`, `faster`, `balanced`).
`guide.llama-cpp-tuning-candidates` has the rules and what to measure.

## Notes

A knob here is a parameter of the engine's serve recipe, the one that starts the server; a tuning
starts the server again with another value of it and measures generation. A setting that makes the
model faster and its answers wrong is not an improvement: every value is checked with a real
request before it is kept.

Each knob says what its values do to the plan's memory: the cache type scales `kv`, drafting the
`logits` rows, the physical batch the `scratch` term; flash attention and the logical batch hold no
term of their own. Fire tries no value whose memory the plan cannot hold.

Not tried: the context, the sequences and the layers on a card are the plan's, and another value is
another plan. Expert weights in system memory need each build's expert bytes. Drafting from a second
model needs a file the plan chooses, and none is pinned.

Flags are named as the pinned build documents them; the guide is reviewed when the pin moves.

## `threads`

The number of processor threads for generation. The plan's value is the engine's own default: the
cores of the fastest kind on a processor with two kinds, and every core on one with a single kind.

The values tried, in order: one thread fewer than the plan's, which leaves a core to the rest of the
machine; the counts of whole cores the probe states, those of the fastest kind and of every kind;
and every logical processor where a core runs two threads. The first that gains too little ends the
tuning, so the likeliest gain is tried first.

It matters in proportion to the share of the model that is not on a card, and not at all for a
model held entirely on one.
