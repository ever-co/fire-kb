---
id: fix.known-bad-combinations
type: fix
title: Register of known-bad combinations
brief: >-
  The combinations of an engine build, a kind of hardware and sometimes a model file or a setting
  that are known to load and then misbehave, or to fail late and repeatedly. Each entry is an
  article of its own with its signals, its cause and what fits instead. An engine article names
  the entries about its builds in `known_bad`.
aliases: ["known bad", "known-bad list", "bad combination", "loads but wrong", "compatibility register"]
slots: [text, embeddings, stt, tts, image]
status: active
sources:
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/src/ggml-cuda/CMakeLists.txt", read: 2026-11-19 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-model-loader.cpp", read: 2026-11-19 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/docs/build.md", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/blob/v2.1.0/c/cpu_check.h", read: 2026-11-19 }
reviewed: 2026-11-19
diagnosis: >-
  The combination in use is on the register of combinations known to misbehave; its own article
  says how it shows and what fits instead.
do_not:
  - "Do not read an entry as a ban on an engine: an entry is about one build, setting or file on one kind of machine."
---

## Symptoms

Something that installed and started is wrong in use: nonsense answers at normal speed, a load that
stops late, a server that restarts in a loop, a card every tool has lost. A health route that
answers does not rule any of these out.

## Cause

The entries, each with what it combines:

- `fix.cuda12-build-on-newest-gpu`: a CUDA build without machine code for the card, on an NVIDIA
  card of compute capability 12.0 or higher.
- `fix.model-block-unknown-to-build`: a model file with a block newer than the engine build.
- `fix.small-vram-card-restart-loop`: a plan larger than a small card's free memory.
- `fix.metal-mixed-kv-types`: different K and V cache types on Apple silicon.
- `fix.colibri-processor-without-avx2`: Colibri's published programs on an older processor.
- `fix.amd-gfx-override-freeze`: a forced compute target on an AMD card.
- `fix.nvidia-driver-library-mismatch`: an NVIDIA driver updated and not yet restarted.
- `fix.gb10-memory-held-after-stop`: a GB10 machine with a driver of the 590 or 595 branch.
- `fix.gb10-freeze-on-model-start`: a GB10 machine and an engine's memory share with no reserve.
- `fix.tensorfold-build-not-checked-here`: a TensorFold build on a machine its publisher has not run
  it on.

## Fix

Open the entry whose signals match and follow it. Where none matches, the serve proof is the test
that tells a bad combination from a good one: a question with a known answer, asked of the model
that was installed.

## What not to do

Do not work around an entry by forcing the variant, the build or the setting it warns about.

## Notes

An entry is added when a combination is known to misbehave from a build's own files, from its
publisher, or from a recorded run here; each says which, and none here is from a run of this
project yet. What keeps a bad build off a machine is the condition of an install variant; this
register says why the condition is there.
