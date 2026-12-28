---
id: engine.openvino-model-server
type: engine
title: OpenVINO Model Server
brief: >-
  Intel's server for models in the OpenVINO format, on Intel graphics, the Intel neural processor
  and the processor. It ships native programs for Windows and Linux, answers the common chat,
  completion and embedding request shapes, and batches requests together on graphics and the
  processor. Its release archive can be unpacked; nothing is served through it yet, and this
  project has not run it.
aliases: ["OpenVINO Model Server", "OVMS", "ovms", "OpenVINO"]
slots: [text, embeddings]
status: experimental
licence: { spdx: Apache-2.0, boundary: none }
upstream: { repo: openvinotoolkit/model_server, cadence: "a release about every quarter, with patch releases between" }
pin: { version: "2026.4.1", pinned: 2026-11-19 }
supply_chain: hashed-archive
# One backend word covers the three devices the server chooses between when it starts (`CPU`, `GPU`,
# `NPU`): which one a model runs on is an option of the start, not of the archive. The publisher
# ships no archive for 64-bit ARM and none for macOS.
platforms:
  - { os: windows, arch: x86_64, backends: [openvino, cpu] }
  - { os: linux, arch: x86_64, backends: [openvino, cpu] }
formats: [openvino-ir, gguf]
api:
  openai: [chat, completions, responses, embeddings, audio_speech, audio_transcriptions, images]
  other: [rerank, metrics]
# As the archive without Python is: the publisher states that it applies only plain user and
# assistant turns of a chat template, leaves the system message out, and cannot call tools
# (docs/deploying_server_baremetal.md). The archive with Python can, and Fire cannot start it
# (specs/K12-mainstream-engines `R-K12-8`).
capabilities:
  tools: false
  structured_output: true
  vision: native
  batching: continuous
  multi_gpu: none
lifecycle: managed
recipes: [install]
# A proposal: below the engine Fire serves on the same machines today, because nothing of this one
# has been measured or run by this project. Offered where a device of Intel's is present.
priority:
  - when:
      all:
        - { fact: os.family, in: [windows, linux] }
        - { fact: os.arch, eq: x86_64 }
        - any:
            - { fact: cpu.vendor, eq: intel }
            - { fact: "gpus[any].vendor", eq: intel }
    intents: { fastest: 55, faster: 55, balanced: 50, smarter: 45, smartest: 45 }
hardening: { self_update: off }
sources:
  - { url: "https://api.github.com/repos/openvinotoolkit/model_server/releases/tags/v2026.4.1", read: 2026-11-19 }
  - { url: "https://github.com/openvinotoolkit/model_server/blob/v2026.4.1/LICENSE", read: 2026-11-19 }
  - { url: "https://github.com/openvinotoolkit/model_server/blob/v2026.4.1/docs/deploying_server_baremetal.md", read: 2026-11-19 }
  - { url: "https://github.com/openvinotoolkit/model_server/blob/v2026.4.1/docs/accelerators.md", read: 2026-11-19 }
  - { url: "https://github.com/openvinotoolkit/model_server/blob/v2026.4.1/docs/parameters.md", read: 2026-11-19 }
  - { url: "https://github.com/openvinotoolkit/model_server/blob/v2026.4.1/docs/security_considerations.md", read: 2026-11-19 }
  - { url: "https://github.com/openvinotoolkit/model_server/blob/v2026.4.1/docs/llm/reference.md", read: 2026-11-19 }
  - { url: "https://github.com/openvinotoolkit/model_server/blob/v2026.4.1/docs/pull_hf_models.md", read: 2026-11-19 }
  - { url: "https://github.com/openvinotoolkit/model_server/blob/v2026.4.1/docs/model_server_rest_api_chat.md", read: 2026-11-19 }
  - { url: "https://github.com/openvinotoolkit/model_server/blob/v2026.4.1/docs/windows_service.md", read: 2026-11-19 }
  # How each archive is packed: the folder it unpacks to, and how the Linux program finds its
  # libraries.
  - { url: "https://github.com/openvinotoolkit/model_server/blob/v2026.4.1/create_package.sh", read: 2026-11-19 }
  - { url: "https://github.com/openvinotoolkit/model_server/blob/v2026.4.1/windows_create_package.bat", read: 2026-11-19 }
  - { url: "https://github.com/openvinotoolkit/model_server/blob/v2026.4.1/setupvars.bat", read: 2026-11-19 }
reviewed: 2026-11-19
---

## When to use

On a machine whose devices are Intel's: an Arc card, the graphics built into a Core processor, or
the neural processor of a Core Ultra. It is the publisher's own path to all three, and the only
one in this knowledge base that reaches the neural processor.

On graphics and on the processor it batches requests together, so several people or an agent
with parallel calls are served from one loaded model. The same program serves on the processor
alone, with models quantised to four or eight bits.

It needs no Python and no container: the publisher ships a native program for Windows and for
Linux.

## When not to use

On a machine with no Intel device. The other engines serve NVIDIA, AMD and Apple hardware; this
one does not.

When the model exists only as a GGUF file and has to run today. Its own format is a folder made
by converting a model, or one of the publisher's ready conversions. It reads some GGUF files, from
a list the publisher keeps, for text only.

When tools or a system message are needed: the archive Fire can start is the one without Python,
and it does neither.

## Limits

Only `install` is written. A model here is a folder, and Fire stores a model as one file, so no
model entry can name a build it loads and nothing is served through it.

On the neural processor the server uses another pipeline, which ignores most serving options,
takes models of fixed shape, and by default cuts a prompt at 1,024 tokens.

The devices need Intel's drivers, which the archive does not carry. On Linux the account that
runs the server must be in the group that may use the graphics device, and the archive needs the
system's XML library. On Windows it needs the Visual C++ runtime, and the install is offered only
where that is present.

Left to itself the server listens on every network interface, without a key. A definition for it
has to bind the loopback address and hand it a key file, both of which it takes as options.

## Notes

The archives are for Ubuntu 22.04, Ubuntu 24.04, RHEL 9.6 and Windows 11. The two Ubuntu archives
and the Windows one are installed; RHEL waits for a condition on its version and a system package.

Its generation routes are under a `/v3` prefix in this release, not `/v1`; the adapter states it.

It can also run as a Windows service and fetch models itself from a model host. Fire uses
neither: a model Fire serves is one it pinned.

Nothing here has run. No machine of this project has an Intel card or neural processor.
