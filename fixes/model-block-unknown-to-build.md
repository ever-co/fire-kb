---
id: fix.model-block-unknown-to-build
type: fix
title: A model file holds a block the engine build does not read
brief: >-
  A model file of a family an engine build knows can still fail to load when it holds a block added
  after that build, such as a head that drafts the next tokens. The architecture name matches, so
  a check of the name passes; the load then stops because the tensors found are not the tensors
  expected. A newer build reads the file, or a file without the block loads on the old one.
aliases: ["wrong number of tensors", "unknown model architecture", "model fails to load", "draft head block", "file newer than the engine"]
slots: [text, embeddings]
status: active
signals:
  - { log_matches: "wrong number of tensors; expected" }
  - { log_matches: "unknown model architecture:" }
sources:
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-model-loader.cpp", read: 2026-11-19 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama-model.cpp", read: 2026-11-19 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama.cpp", read: 2026-11-19 }
reviewed: 2026-11-19
diagnosis: >-
  The model file was written for a newer engine build than the one installed: it carries tensors,
  or an architecture name, that this build does not know.
do_not:
  - "Do not treat a matching architecture name as proof that a build loads a file."
  - "Do not download the same file again: its digest already proved it complete."
---

## Symptoms

The server ends while loading the model, before it serves anything. Its log holds a line that the
model could not be loaded, with the number of tensors it expected and the number it made, or with
an architecture name it does not know. The file's size and digest are right.

## Cause

A model family gains blocks over time, and a file can be published with one before an engine build
reads it. Two cases look different in the log. Where the build does not know the architecture
name at all, it says so. Where it knows the name and not the new block, it builds the tensors it
knows, counts them against the file, and stops on the difference. A check that compares only the
architecture name passes in the second case.

## Fix

Serve the file with an engine build that reads it: in this knowledge base that means moving the
engine's pin, which is reviewed as a whole. Until then, a build of the same model without the
added block loads on the pinned engine. A model build is entered here only against the pinned
engine build, and its first recorded load is the proof.

## What not to do

Do not fetch the file again, and do not change the context or the placement: neither is the cause.

## Notes

Reported for one family's files with a draft-head block on an engine build older than the first
that read them. This project has not reproduced it. The two messages are read from the pinned
build's source.
