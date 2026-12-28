---
# Synthetic test fixture (not KB content).
id: fix.example-problem
type: fix
title: Example failure
brief: A synthetic failure of the example engine and the reinstall that fixes it.
sources:
  - { url: "https://example.org/fix", read: 2026-11-01 }
reviewed: 2026-11-01
signals:
  - { warning: EXAMPLE_WARNING }
  - { log_matches: "example failure" }
diagnosis: "The synthetic archive was unpacked twice."
actions:
  - { alt: reinstall, recipe: engine.example/install, safety: S1 }
do_not: ["edit files by hand"]
---

## Symptoms

The server prints the example failure.

## Fix

Reinstall the engine:

```bash
example-server --reinstall
```
