---
# Synthetic test fixture (not KB content): a runtime whose environment interface leaves out the lock.
id: runtime.example-runtime
type: runtime
title: Example runtime
brief: A synthetic runtime used only by the KB tools' tests. It provides a small local server and carries the definition Fire would start it with.
sources:
  - { url: "https://example.org/runtime", read: 2026-11-01 }
reviewed: 2026-11-01
provides: [example-server]
platforms:
  - { os: linux, arch: x86_64 }
pin: { build: r7, pinned: 2026-11-01 }
py_env: { args: ["venv", "--python", "{python}", "{dest}"] }
licence: { spdx: MIT, boundary: none }
supply_chain: hashed-archive
recipes: []
safety: S1
---

## What it provides

A synthetic local server that exists only to exercise the validator and the compiler.

## Limits

It runs nowhere; nothing installs it.
