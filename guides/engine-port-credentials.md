---
id: guide.engine-port-credentials
type: guide
title: Which engine servers take a credential
brief: >-
  An engine listens on a loopback port while it runs, and any program of any account on the machine
  can reach that port unless the server asks for a key. llama.cpp's server and SGLang's take one, and
  Fire gives each its own. whisper.cpp's and stable-diffusion.cpp's servers take none. This guide
  records what each accepts, and what would let Fire close the gap.
aliases: ["API key", "api-key", "upstream key", "loopback port", "other accounts", "Unix socket", "KR-F20-2", "TM-19", "HR-6"]
slots: [text, embeddings, tts, stt, image]
status: active
sources:
  - { url: "https://github.com/ggml-org/whisper.cpp/blob/b5454/examples/server/server.cpp", read: 2026-11-18 }
  - { url: "https://github.com/ggml-org/whisper.cpp/blob/master/examples/server/server.cpp", read: 2026-11-18 }
  - { url: "https://github.com/ggml-org/whisper.cpp/pull/4124", read: 2026-11-18 }
  - { url: "https://api.github.com/repos/ggml-org/whisper.cpp/releases?per_page=5", read: 2026-11-18 }
  - { url: "https://github.com/leejet/stable-diffusion.cpp/blob/master-1106-532d2c1/examples/server/main.cpp", read: 2026-11-18 }
  - { url: "https://github.com/leejet/stable-diffusion.cpp/blob/master-1106-532d2c1/examples/server/runtime.cpp", read: 2026-11-18 }
  - { url: "https://github.com/leejet/stable-diffusion.cpp/blob/master/examples/server/main.cpp", read: 2026-11-18 }
  - { url: "https://github.com/leejet/stable-diffusion.cpp/pull/2367", read: 2026-11-18 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/tools/server/README.md", read: 2026-11-18 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/srt/arg_groups/fields/serving.py", read: 2026-12-13 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/srt/entrypoints/http_server.py", read: 2026-12-13 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/srt/utils/auth.py", read: 2026-12-13 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/srt/utils/server_args_config_parser.py", read: 2026-12-14 }
  - { url: "https://github.com/sgl-project/sglang/blob/168f85b3a1d85935da845cef2dd7fdd777329db1/python/sglang/srt/entrypoints/engine.py", read: 2026-12-14 }
reviewed: 2026-11-18
---

## Summary

| Engine server | Pin | Takes a credential | Browser origins | Unix socket |
|---|---|---|---|---|
| llama.cpp (`llama-server`) | b12287 | yes: a key in the environment, on the command line or in a file; Fire passes one in the environment (`{upstream_key}`), so only its router can use the port | — | yes (a host ending in `.sock`) |
| whisper.cpp (`whisper-server`) | b5454 | no, at the pin and on the default branch | any origin may read answers | not at the pin; on the default branch since PR 4124 (merged 2026-10-30), Linux and macOS only |
| stable-diffusion.cpp (`sd-server`) | master-1106-532d2c1 | no, at the pin and on the default branch | echoes any origin and allows credentials, so a web page can call it too | no |
| SGLang (`sglang serve`) | 1.0.0 | yes: in a settings file, which Fire writes | any | no |

So while one of the two that take none runs, any program of any account can send it work and read
the result. Fire states this on its security page (threat TM-19).

## When it applies

On every machine where Fire serves the `stt` slot with whisper.cpp or the `image` slot with
stable-diffusion.cpp, and on shared machines most of all.

## How it works

Fire's router is the only door it opens to people: it checks Fire's own keys and forwards to the
engine on loopback. An engine that checks a key of its own, given by Fire in a file only Fire's
account can read, refuses everyone else who finds the port. An engine that checks nothing relies on
the port staying unknown, which is not a control.

## Rules

- No build of whisper.cpp or stable-diffusion.cpp takes a credential, so no pin changes today.
- stable-diffusion.cpp: upstream PR 2367 (opened 2026-11-16, open on 2026-11-18) adds a key on the
  command line or in a file, and an origin list. When a numbered build carries it, the pin moves to
  that build and the service definition passes Fire's `{upstream_key}` to it, as a file rather than an
  argument, so the key stays out of the process list.
- whisper.cpp: no change upstream adds a key. Socket support (PR 4124) reaches Fire with the first
  numbered build after b5454 that carries files (none on 2026-11-18); then a Linux and macOS variant
  can bind a socket in the instance's owner-only folder. Windows keeps the gap.
- SGLang: never the argument, which every account reads in the process list. Fire writes the settings
  file. Its health and metrics paths answer without the key.

## Limits

Nothing here was run: each statement comes from the server's source at the named revision. The
socket file is not removed when whisper.cpp's server stops, so a variant using it would remove it
before each start.

## Notes

Asked by Fire's hardening review (HR-6, `KR-F20-2`). The knowledge base's spec
K10 (D-K10-12) holds the decision.
