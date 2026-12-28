---
id: family.test-smollm2
type: family
title: SmolLM2 (test catalogue)
brief: >-
  Hugging Face's compact text models under Apache-2.0. Entered in the test catalogue only, for runs
  with real engines: the 135-million-parameter instruct model, about 105 MB at four bits. Never in a
  public release.
aliases: ["SmolLM2 test"]
slots: [text]
status: active
sources:
  - { url: "https://huggingface.co/api/models/HuggingFaceTB/SmolLM2-135M-Instruct", read: 2026-11-21 }
  - { url: "https://huggingface.co/HuggingFaceTB/SmolLM2-135M-Instruct/blob/12fd25f77366fa6b3b4b768ec3050bf629380bac/README.md", read: 2026-11-21 }
reviewed: 2026-11-21

vendor: Hugging Face
licence_class: permissive
architecture:
  attention: full
  note: >-
    A decoder of the Llama layout whose every layer attends to the whole context, with three
    key-value heads shared by nine query heads.
sizes: [model.test-smollm2-135m-instruct]
capabilities: { tools: false, reasoning: none, vision: false }
---

## Overview

SmolLM2 is a family of three small text models from Hugging Face, the smallest of 135 million
parameters. The test catalogue holds that one to prove the text path on a processor in minutes, not
to answer anyone's questions (spec K16).

## Sizes

135M Instruct, at four bits: 105 MB.

## Strengths

Small enough to download, load and answer on any runner in well under a minute.

## Limits

A model this small is not entered for what it knows. Its context is 8,192 tokens, so it is planned
for the intent `fastest` with the workload `chat` only.

## Notes

The publisher ships no GGUF file of its own; the file is a community conversion, already a line of
the unverified tier.
