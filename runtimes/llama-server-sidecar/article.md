---
id: runtime.llama-server-sidecar
type: runtime
title: llama-server sidecar for the local brain
brief: >-
  A local setup server started on loopback. Fire Live carries Linux x86-64 processor and Vulkan
  builds for offline setup. The processor remains available if acceleration fails. Each answer
  must pass Fire's own validation.
aliases: ["sidecar", "llama-server", "brain runtime", "local brain runtime"]
status: active
provides: [brain-runtime]
platforms:
  - { os: windows, arch: x86_64 }
  - { os: windows, arch: arm64 }
  - { os: linux, arch: x86_64 }
  - { os: linux, arch: arm64 }
  - { os: macos, arch: arm64 }
  - { os: macos, arch: x86_64 }
pin: { build: b12287, pinned: 2026-11-11 }
licence: { spdx: MIT, boundary: none }
supply_chain: hashed-archive
recipes: [install, verify, uninstall]
safety: S1
sources:
  - { url: "https://github.com/ggml-org/llama.cpp/releases", read: 2026-11-11 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/master/.github/workflows/release.yml", read: 2026-11-11 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/master/docs/function-calling.md", read: 2026-11-11 }
  - { url: "https://raw.githubusercontent.com/ggml-org/llama.cpp/HEAD/grammars/README.md", read: 2026-11-11 }
  - { url: "https://api.github.com/repos/ggml-org/llama.cpp/releases/tags/b12287", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/tools/cli/CMakeLists.txt", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/tools/server/CMakeLists.txt", read: 2026-11-13 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/tools/server/README.md", read: 2026-12-15 }
  - { url: "https://github.com/ggml-org/llama.cpp/releases/tag/b12287", read: 2026-12-15 }
  - { url: "https://huggingface.co/Qwen/Qwen3.5-4B/blob/main/config.json", read: 2026-12-15 }
  - { url: "https://huggingface.co/openbmb/MiniCPM5-2B/blob/main/config.json", read: 2026-12-15 }
reviewed: 2026-12-15
---

## What it provides

A local server for the setup brain alone, under a permissive licence. It is downloaded on demand,
unpacked inside Fire's own folder, started on the loopback interface and stopped when the setup
ends; nothing outside that folder changes and no compiler is involved.

The processor-only archive is small: about 25 MB on 64-bit Windows, 13 MB on Windows for ARM, 17 MB
on Apple silicon and 23 MB on 64-bit Linux. Prebuilt archives exist for every platform Fire targets,
which is the reason this runtime was chosen over building anything on the user's machine.

It constrains decoding to a grammar or a schema, so the brain's answer always parses and every
identifier in it is one Fire offered. It also speaks the request shape the cloud adapters use, so
one adapter covers the local brain and a remote one.

## When it is needed

Only a local brain needs this server. Fire Live can use the copy on the boot drive. The Vulkan
path requires a working hardware device and driver. If the device check or a constrained request
fails, use the processor variant with the same model if it fits.

It is also likely to be the same software family as one of the engines Fire installs for the user's
real workload. That keeps one download path, one set of digests and one update story rather than
two, but the two installs stay separate: removing the engine does not remove the brain's runtime.

## Limits

The schema subset is narrower than it looks. Enumerations, constants, required properties, array
items and their count, string lengths and alternatives of whole objects are honoured (measured on
this build, 2026-11-19, by Fire's evaluation); several other constructs, including mixing properties
with alternatives, nested references and uniqueness, are skipped without an error. A `pattern` is
worse: a schema holding one, even `^.* .*$`, is decoded with no grammar at all (measured the same
day). Fire's action schemas stay inside the subset and carry no pattern, and its own validator checks
every answer again.

The schema is not shown to the model, only enforced during decoding, so the prompt still has to
describe what is wanted. Upstream publishes several builds a day, so a tested build is pinned per
Fire release rather than following the newest. Whether a downloaded binary of this kind triggers a
Windows antivirus quarantine is unverified.

## Notes

The platform archives are pinned by size and digest. Three recipes use them. Install
fetches and unpacks one archive and proves the binary runs, verify takes a short deterministic turn
on the brain's model, and uninstall establishes that there is an install for Fire to undo.

The proof turn runs through the command-line front end. The separate Fire Live service definition
in `brains/live.json` supplies launch vectors for the short-lived setup server. Its graphics memory
reserves are estimates. The Vulkan path still needs a real request on supported hardware.

Nothing in this knowledge base removes a file. Every effect step records its undo, so removing the
sidecar is Fire replaying the install's records; the uninstall recipe only states the precondition.
