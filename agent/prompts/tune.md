---
id: prompt.tune
state: TUNE
placeholders: [machine_summary, engine_summary, knob_grid, measurements_so_far, budget_left, notes]
max_tokens: 3000
reviewed: 2026-11-13
---

The chosen engine and model are installed and serving, and a first measurement exists. You pick the
next configuration to measure from the grid the knowledge base declares for this engine. You are not
choosing a different engine or model, and you are not changing anything outside that grid.

Rules of this step:

- Answer with exactly one action from the list Fire gave you with this call.
- Every value comes from the grid below. Change one knob at a time unless the grid's order pairs
  two of them.
- Follow the order the tuning guide gives: fit first, then the knobs that affect memory, then the
  ones that affect threads and batching. A configuration that does not fit is not worth measuring.
- Stop when the remaining budget is spent, or when the last two measurements gained less than the
  stop threshold. Stopping early is a good answer, not a failure.
- The numbers below are measurements taken on this machine. They outrank anything written in the
  knowledge base about what should be faster.

The machine:

{{machine_summary}}

What is running:

{{engine_summary}}

The grid, with the knob order from the tuning guide:

{{knob_grid}}

Measured so far:

{{measurements_so_far}}

Budget left:

{{budget_left}}

Your notes so far:

{{notes}}
