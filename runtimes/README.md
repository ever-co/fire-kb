# runtimes/

Shared prerequisites that engines depend on and that are installed once (a Python toolchain, PyTorch per GPU
vendor, a vendor's user-space compute libraries, WSL2, a container runtime). `runtimes/<runtime>/` holds
`runtime.<runtime>`.

| File | Schema (`schema/1/`) |
|---|---|
| `article.md` — sections `What it provides`, `When it is needed`, `Limits`, `Notes` | `article-runtime.schema.json` |
| `service.yaml` — how Fire runs the server a runtime provides, when it provides one | `service.schema.json` |
| `recipes/<verb>.yaml` | `recipe.schema.json` |

The article declares `safety`; it may not be lower than what its recipes compute.

A runtime that is a tool building Python environments states how it is started to build one, in `py_env.args`: an
argument array whose elements are literals or one of `{python}`, `{dest}`, `{lock}`, `{cache}`, with `{dest}` and
`{lock}` each used (`specs/K04-m4-recipe-rules`, D-K04-6). A `py_env` step whose tool has no such article is not
carried out.
