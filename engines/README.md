# engines/

One folder per engine (something that serves models over an API), named by the engine id's slug:
`engines/<engine>/` holds `engine.<engine>`.

| File | Schema (`schema/1/`) |
|---|---|
| `article.md` — frontmatter + the sections `When to use`, `When not to use`, `Limits`, `Notes` | `article-engine.schema.json` |
| `service.yaml` — how Fire runs it as a service: what it is started with, how it is told its port and its credential, when it is ready and proven, how it is stopped | `service.schema.json` |
| `adapter.yaml` — which protocol shape, **which routes**, and the field mapping. The one statement of an engine's routes Fire reads: the service definition repeats it and the article's `api` must offer every route in it | `adapter.schema.json` |
| `recipes/<verb>.yaml` — one file per verb listed in the article's `recipes` | `recipe.schema.json` |
| `templates/`, `workflows/`, `proof/` … — files a recipe, service or adapter refers to | shipped as-is when referenced |

An engine has the files that were written for it, and its article's `recipes` lists the verbs it has.
`engine.llama-cpp`, `engine.whisper-cpp` and `engine.stable-diffusion-cpp` are `active`, with `install` and `serve`.
The others are `experimental` and `derived`. An engine with an `install` recipe and no `serve` can be installed and
not started: `engine.colibri` (DECISIONS.md K-35) and `engine.strata` (K-36) say why.
No model entry names an engine that declares no `serve`.

An install is a release archive or, on Linux, the publisher's container image by digest (the engines of
`specs/K12-mainstream-engines`, and `engine.sglang`, DECISIONS.md K-65); an engine that is a Python program with neither
has no recipe yet: `engine.mlx-lm`, `engine.comfyui` and `engine.exllamav3` (K-66). `engine.ollama` is the one
`external` engine: an install a person already has, found through `scan/`. An engine whose model files are in a
format of its own states `formats: [own]` and names the format in its body (K12, D-K12-12).
