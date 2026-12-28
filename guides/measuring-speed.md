---
id: guide.measuring-speed
type: guide
title: Measuring speed honestly
brief: >-
  The same model on the same machine can show speeds that differ by half or more, depending on the prompt. A
  prompt the server has read before, text that repeats itself, a drafter and the kind of text each move the
  figure. This guide lists what a measurement fixes and states, so that two figures can be compared.
aliases: ["benchmark method", "tokens per second benchmark", "prefix cache benchmark", "speculative decoding benchmark", "filler prompt", "acceptance rate", "cold prompt", "why do my numbers differ"]
slots: [text]
status: active
sources:
  - { url: "https://github.com/eugr/llama-benchy/blob/e9be344578cec17745066b220798b80a0d2686d3/README.md", read: 2026-12-13 }
  - { url: "https://github.com/hiceron/spark-nvfp4-lab/blob/dbb2aafd4683db6d65194e4ba1448410246a865f/METHODOLOGY.md", read: 2026-12-13 }
  - { url: "https://github.com/hiceron/spark-nvfp4-lab/blob/dbb2aafd4683db6d65194e4ba1448410246a865f/FINDINGS.md", read: 2026-12-13 }
  - { url: "https://github.com/christopherowen/spark-ds41f/blob/84f5a6092ffbad80125a11b8dd3639eaa3de914f/docs/benchmarks.md", read: 2026-12-13 }
  # Repeated filler against natural text, with the share of drafted tokens kept.
  - { url: "https://github.com/MiaAI-Lab/DeepSeek-v4.1-Flash-1017-2x-DGX-Sparks/issues/92", read: 2026-12-13 }
  # Several tokens in one stream event.
  - { url: "https://github.com/MiaAI-Lab/Qwen3.8-27B-SGLang-DGX-Spark/blob/9fb18edf8cfb3364e8aa89258e6d5ab1fe1fd11a/README.md", read: 2026-12-13 }
  # The grid of the public bench for these machines.
  - { url: "https://github.com/spark-arena/recipe-registry/blob/2fa1e7e17c9549d50738156b0ad09198c1a342a8/benchmarking/spark-arena-v2.yaml", read: 2026-12-13 }
reviewed: 2026-12-13
---

## Summary

Reading a prompt and generating an answer are two speeds, and each is easy to inflate without
meaning to. A prompt the server already holds is not read again. Text that repeats is easy for a
drafter to guess. Code drafts better than prose.

A figure says something when four things are stated with it: the prompt was new, what kind of text it
was and how long, whether drafting was on, and the engine's build.

## When it applies

When a model is measured after setup, when two settings are compared, and when a published figure is
quoted or entered as a result. What sets the speed itself is in `guide.speed-physics`, and which
published collections may be used in `guide.public-benchmark-sources`.

## How it works

**A cached prefix.** Servers keep what they read and skip it when the next prompt begins the same way.
One 32K prompt took 6.47 seconds the first time and 0.24 the second. A tool that repeats its own
prompt between runs measures the second case.

**A drafter** guesses the next tokens and the model checks them. The more of them it keeps, the faster
the answer, and how many it keeps depends on the text. One model kept 98.7 per cent of its drafts on
a repeated block and 74.7 on natural text. Random words bend the figure the other way: nobody can
guess them.

## Rules

1. Every request gets a prompt the server has not seen: a random tag at its very beginning is enough.
   The server's count of cached tokens has to be zero.
2. Natural text, for the prompt and the answer. Neither one block repeated nor random words.
3. With a drafter, measure twice, drafting off and on, and state the share of drafts kept.
4. Prose, code and structured output are separate figures. Never their average, never the best alone.
5. State the prompt's length: reading speed falls as it grows.
6. Count the tokens the server reports as used, not stream events: an event can carry several.
7. Compare only figures of one script on one machine, with one thing changed. Repeat until the runs
   differ by less than the gain claimed, and leave the first run out.
8. For a figure others can set beside theirs, measure cells of the grid below.

## Examples

**A grid in use.** A public bench for GB10 machines asks every server the same: a prompt of 2,048
tokens and an answer of 128, behind 0, 4,096, 8,192, 16,384, 32,768, 65,535 and 100,000 tokens of
earlier context, with 1, 2, 5 and 10 requests at once, three times each. The context is read first, as
a figure of its own. The 28 cells run in a fixed, mixed order, chosen with the machine's heat in mind.

One 27B model with one drafter, tokens per second by kind of text: mathematics 44.6, JSON 36.7, code
32.6, prose 27.3.

Two sets of weights of one model, one stream. On a repeated block: 32 to 33 against 52, which reads as
57 per cent. On natural prose: 84 against 83, which is nothing.

Reading 32K tokens on one build: 4.9k tokens per second of repeated filler, 3.8k of source code.
Two other models went from 6,600 at 8K to 4,850 at 32K, and from 1,600 to 1,085.

One unchanged server gave 68.6 to 71.9 with a script that streams and 92.7 with one that does not.

## Limits

All of these are single reports from GB10 machines, some from several linked to serve one model. The
sizes of the effects will differ elsewhere; the directions follow from how servers work.

Two runs of one setting differed there by 15 per cent, so a gain of 4 could not be shown with two.

A new prompt is the worst case, and not what an agent sees: one report has 86 per cent of agents'
prompt tokens come from the cache. The speed of a follow-up turn is worth measuring too, as a figure
of its own with that name.

## Notes

The text profile here (`bench.text-default`) reads 512 tokens of this project's own text and generates
64, from an empty context, three times after one run that is left out. It has one kind of text and no
test of drafting, so its figures say nothing about drafted speed by kind of text.

Counting events under-read one drafted server about four times, at 3.75 tokens an event.

A GB10 whose GPU clock is stuck low measures at half its speed or less with no warning
(`fix.gb10-gpu-clock-stuck-low`): the clock under load belongs to every measurement there.
