---
id: guide.llama-cpp-tuning-candidates
type: guide
title: What a llama.cpp tuning may try, and what it checks first
brief: >-
  Three rules for tuning llama.cpp beyond thread counts: a model file's tensor types are read and
  compared with the pinned build before a load; every option is sorted into one that leaves the
  answer as it is or one that may change it; and drafting tokens from the text itself is a
  candidate measured against a run without it. No run has confirmed any of them yet.
aliases: ["tensor type check", "output identical", "output may change", "n-gram drafting", "ngram-simple", "speculative decoding without a draft model", "tuning candidates"]
slots: [text]
status: active
sources:
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/include/ggml.h", read: 2026-11-19 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/docs/speculative.md", read: 2026-11-19 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/common/arg.cpp", read: 2026-11-19 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-model-loader.cpp", read: 2026-11-19 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/tools/server/server-context.cpp", read: 2026-11-13 }
reviewed: 2026-11-19
---

## Summary

A tuning that only varies thread counts leaves most of the engine's speed untouched, and one that
varies everything can make a model faster and wrong. Three rules keep it between the two. Check the
file before loading it. Sort the options by what they do to the answer, and try the ones that leave
it alone first. Treat drafting from the text itself as the first new candidate, because it needs no
second file and no extra memory worth counting.

## When it applies

To every text plan served by llama.cpp that is tuned. The drafting rule matters most where a reply
repeats what the prompt holds: editing a file, rewriting code, filling a structure.

## How it works

A GGUF file lists every tensor with a type number. The pinned build knows the numbers 0 to 43, some
of them removed. A file that uses another number does not load. A file made with a modified build
can use a number the pinned build gives to a different layout: that loads and computes nonsense.
So the types are read from the file's header, which is at its start, before the file is fetched
whole or loaded.

Drafting from the text itself looks up the last few tokens in the text so far and proposes the
tokens that followed them last time. The model checks the proposal in one pass and keeps the
tokens it agrees with.

## Rules

- A file whose tensor types are not all types of the pinned build is refused before the load. A
  file's name and its quantisation label prove nothing about its types.
- An option is in the first group, "the answer stays as it is", only after a run at temperature 0
  with it and one without gave the same tokens on the benchmark's prompts, on that backend.
- Options of the second group, "the answer may change", are never in a default tuning. They are
  tried only where the plan's intent allows it and a quality check passes, and the row says so.
- A drafting candidate is kept only on the workload it was measured on.

## Examples

Expected in the first group: processor threads; locking the model in memory; the number of
sequences; context checkpoints; drafts the model checks. Each is confirmed by the token comparison
before it is treated so.

In the second group: the cache's number type; where layers run, card or processor, and the batch
size, which change the order of the arithmetic; flash attention; anything that drops experts,
narrows attention on a model not trained for it, or approximates.

Drafting, measured: the intent's own prompts, alternating runs with it off and on; generation
speed, the share of drafted tokens kept, time to the first token, memory held, and whether the
tokens at temperature 0 are the same.

## Limits

Nothing here has run. The serve recipe has parameters for the cache type, flash attention, both
batch sizes and drafting from the text, and `tuning.llama-cpp` varies them; no option has yet been
confirmed by a token comparison, so every one is checked as one that may change the answer. Which
model entry needs which tensor types is not recorded: a model entry has no field for it.

Drafting raises the rows the server keeps an output for, by the tokens it may draft for each
sequence, so the engine's `logits` term grows with the draft length. On prompts with nothing to
repeat it proposes little and costs a lookup.

## Notes

The option names at the pinned build: `--spec-type ngram-simple`, with the lookup length, the draft
length and the least number of earlier matches as three options beside it. The server renames
options between builds; `tuning.llama-cpp` is reviewed with the pin, and this guide with it.
