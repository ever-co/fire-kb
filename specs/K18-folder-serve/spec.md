# K18 — Serving a model that is a folder

The knowledge base installs three engines that load a model as a folder — vLLM and text-embeddings-inference as
container images, the faster-whisper server as an image too — and describes a fourth, mlx-lm, with no recipe at
all. An engine of that kind serves only when Fire hands it a folder (`R-K12-7`), and Fire does: a build that is
a folder is laid out in its store, named to a recipe by `ref: model_folder` and mounted read-only into a
container, a container's shared memory is set from the definition, and a Python tool's environment is built from
a pinned interpreter by a named program. This spec is the knowledge base's half: the serve recipes and service
definitions, engine by engine, and the folder model that proves them. It is what the folder candidates of spec
K17 need before they serve (K17 §6).

Decisions are `D-K18-n`, requests to Fire `R-K18-n`. **Nothing here has run.** Every recipe is `derived`, from
each engine's documentation and source at its pin. Evidence is a run on a machine with the engine's card, which
waits for a test machine of that family; the cross-repository check's plan shows a recipe selected and nothing
more.

Status: vLLM's and text-embeddings-inference's `serve` recipes and service definitions are written (§2, §3),
and their folder models are in the test catalogue (§5). SGLang's are written too (§2a) and no model names a folder
for it yet. mlx-lm has no install and no serve (§4).

## 1. Scope

In: vLLM on an NVIDIA card (§2), SGLang on one and on a GB10 (§2a), text-embeddings-inference on an NVIDIA card
and on the processor (§3), the folder model that the check plans (§5), and mlx-lm (§4), which needs its install
first. Out: vLLM on an AMD card
(`R-K18-1`); the faster-whisper server, which does not take a folder (§6); any `verified` claim.

## 2. vLLM, as a container, on an NVIDIA card

**D-K18-1 — A container service, the folder as the image's first argument.** The publisher's image
(`vllm.0.34.0.linux-x64.cuda`, pinned by digest) starts `vllm serve` (its `ENTRYPOINT`, `docker/Dockerfile`
stage `vllm-openai`, tag `v0.34.0`), so the definition's arguments begin with the model: the folder, which Fire
mounts read-only and names by its path inside the container. The service:

```yaml
service:
  id: vllm-server
  exec:
    container: { image: vllm.0.34.0.linux-x64.cuda, port: 8000, gpus: all, shm_mib: <D-K18-2> }
    args: ["{model_dir}", "--served-model-name", "{model_name}", "--host", "0.0.0.0", "--port", "8000",
           "--max-model-len", "{context}", "--max-num-seqs", "{sequences}"]
    env: { VLLM_API_KEY: "{upstream_key}" }
  ready: [{ http: { method: GET, path: /health }, expect: { status: 200 } }]
  proof: [{ http: { method: POST, path: /v1/chat/completions, body_ref: proof/one-turn.json }, … }]
```

The server reads its key from `VLLM_API_KEY` (`vllm/envs.py` at the tag), so the key is never an argument. It
listens on all of the container's addresses, which is the container's own network; Fire publishes the port on
the loopback address only. `--trust-remote-code` is never given: a model whose configuration asks for code of
its own is not offered (spec K17, D-K17-3).

**D-K18-2 — Shared memory is stated, never the host's.** The publisher starts the image with the host's
inter-process memory (`--ipc=host`, `docs/deployment/docker.md` at the tag), which Fire never gives. A
container's own shared memory (`shm_mib`, `KR-FREQ-10`) replaces it: 4,096 MiB in the definition. The size is a
PROPOSAL until a run measures it: what one card's server uses is small; several cards (tensor parallelism) use
it to pass tensors, which no plan of this spec does.

**D-K18-3 — What the plan decides is told, the rest is the engine's default.** The context the plan computed and
the sequences it serves are passed (`--max-model-len`, `--max-num-seqs`); the share of the card's memory the
engine takes is its default until the planner states one, because vLLM takes it when it starts whatever the model
needs (the article's Limits). On NVIDIA and AMD cards that default is all of what it measures as free after its
warm-up (`docs/configuration/optimization.md` at the tag). A GB10 shares its memory with the system, so its
definition states a share (DECISIONS K-67).

**D-K18-3a — The plan's card is named, as for llama.cpp.** `gpus: all` hands the container every card, and a
plan is made for one. Each container service therefore states its backend's selector,
`devices: { cuda13: { order: runtime, identifier: uuid, env: CUDA_VISIBLE_DEVICES } }` (`cuda12` for
text-embeddings-inference's card image). Fire puts the variable in the container's environment at every start,
and CUDA inside the container then sees that card alone. Without it, Fire refuses the plan on a machine with more
than one card (`DEVICE_NOT_SELECTABLE`), which is every Linux NVIDIA profile in `eval/`. Not run on two cards:
that waits for a test machine.

## 2a. SGLang, as a container, on an NVIDIA card and on a GB10

**D-K18-8 — vLLM's shape, where this engine allows it.** The shared memory (D-K18-2) and the card's name
(D-K18-3a) are vLLM's. What differs, read in the source at the tag `v1.0.0`:

- The image's entrypoint runs the command it is given, so the arguments begin with the program, `sglang serve`.
  The folder goes to `--model-path`: a path alone opens an interactive guide
  where the publisher has a recipe for the model (`python/sglang/cli/serve.py`).
- The cache is the plan's. `--max-total-tokens` takes the plan's context, which the sequences share, beside
  `--context-length` and `--max-running-requests`. Without it the cache fills the engine's share of the memory
  whatever the model needs, which is what D-K18-3 leaves open for vLLM. Its help text calls the flag one for
  development and debugging, so its behaviour under load is the first thing a run has to show.
- The key is a line of the settings file `--config` names: `api-key: ` and the secret, in a file whose name ends in
  `.yaml`. The definition states that form (`key_file`, `R-K18-3`), and `auth: bearer`.

**D-K18-9 — A definition of its own for the GB10** (`services/sglang-server-gb10.yaml`): the ARM image, a share of
0.75 of the memory available, and at most four compilers at the start. The recipe is offered only where 96 GiB
are available. The file and the recipe show the sums.

## 3. text-embeddings-inference, as a container

**D-K18-4 — The folder as `--model-id`, on a card or on the processor.** The router takes a local folder as its
model id (`router/src/main.rs`, tag `v1.9.4`) and reads its pooling from the folder's `1_Pooling/config.json` when
none is given. Two images, both pinned: the processor's starts `text-embeddings-router`, the card's an
entrypoint script that picks the build for the card's compute capability (`Dockerfile`, `Dockerfile-cuda-all`).
Arguments: `--model-id {model_dir}`, `--served-model-name {model_name}`, `--hostname 0.0.0.0`, `--port 3000`;
the key from the environment (`API_KEY`). Ready on `/health`; the proof the embeddings route Fire serves. The
card's image names the card as vLLM's does (D-K18-3a).

## 4. mlx-lm, on Apple silicon — after its install

**D-K18-5 — Install first, as a Python environment from locked wheels.** mlx-lm has no release archive: it is a
package of wheels. Fire builds an environment from a lock with a pinned tool on a pinned interpreter
(`py_env.program`, `interpreter`, `interpreter_bin`). So mlx-lm's install is: the interpreter's archive and the
tool's archive fetched by their pins, an environment built from a lock of mlx-lm 0.32.2 and its dependencies,
and its program started once (`--help`). That needs a runtime article for the tool and pins for the
interpreter, the tool and every wheel of the lock — a pull request of its own, before serve. None of it is
written: mlx-lm has an article and no recipe.

**D-K18-6 — Serve as a program.** `mlx_lm.server --model {model_dir} --host 127.0.0.1 --port {port}`
(`mlx_lm/server.py`, tag `v0.32.2`). It takes no key, so its definition states `auth: none` and
`network: none`, and Fire's endpoint is the only door to it. `--trust-remote-code` is never given.

## 5. The folder model the check plans

**D-K18-7 — One small folder model for vLLM and for text-embeddings-inference each, in the test catalogue.**
The cross-repository check needs a curated model whose build is a folder, so that a Fire plans it and the plan
shows the folder laid out and the server registered with it. The two are folder builds of the test catalogue's
models (spec K16): the publisher's own repository of SmolLM2-135M-Instruct for vLLM, and of bge-small-en-v1.5
for text-embeddings-inference (`test/artifacts/test-folder-models.yaml`). Each file of the folder is a pin:
size and SHA-256. The hub publishes the SHA-256 of the weights (its large-file records) and not of the small
files it keeps in git — configuration, tokenizer, template — which have only git's own SHA-1. **Those few files
have to be read to be hashed** (a configuration is a few kilobytes; a tokenizer a few megabytes; no weights).
So for the two check models the small files' SHA-256 are computed once from a download at the pinned revision
and checked against the hub's git object id; the download is deleted, and only the sizes and digests enter the
knowledge base — nothing over about 50 MB a model, one model per engine. Weights stay metadata-only. For the
tier at scale the hashing is the weekly job's (K17, D-K17-4).

## 6. What does not fit, and why

- **vLLM on an AMD card.** Its image needs the card's device nodes (`/dev/kfd`, `/dev/dri`); a container service
  is given all cards or none (`gpus`), and device nodes are a `container` step's (`R-K18-1`). The `serve` recipe
  has no variant for an AMD card.
- **The faster-whisper server** names a model by its hub id and downloads it into its own cache
  (`speaches`, `config.py` at tag `v0.8.3`); it is not handed a folder. It stays install-only.

## 7. Requests to Fire

| Id | Request |
|---|---|
| `R-K18-1` | **Device nodes for a container service**, as a `container` step has them (`devices: [kfd, dri]`), so that vLLM's AMD image can serve. Taken by Fire (Fire's D-F10-128); no variant here uses it yet |
| `R-K18-2` | **The path inside the container** that `{model_dir}` becomes, stated in the plan's review, so that a person approving it sees what the engine is told. Not decided by Fire |
| `R-K18-3` | **A secret file in a form the definition states**: a fixed text before the secret, and a file name that ends as given. SGLang reads its key from a YAML file (`api-key: …`) or from its arguments, and from nowhere else; `{upstream_key_file}` held the secret alone. vLLM reads such a file too. Taken by Fire (Fire's D-F10-142), and used by SGLang's two definitions (DECISIONS.md K-77) |
| `R-K18-4` | **The size of a recurrent model's state pool**, counted by the plan and stated as a fact. SGLang keeps the pool beside its cache and takes a cap for it (`--max-mamba-cache-size`); without one it takes up to nearly half of what its share leaves. Not asked of Fire yet |
| `R-K18-5` | **The cards asked for in the form the runtime is set up for.** Fire asks Docker with `--gpus all` and Podman with `--device nvidia.com/gpu=all`. SGLang's publisher found its GB10s set up for the second form alone, with Docker. Not asked of Fire yet |
| `R-K18-6` | **A recipe's memory condition read again at every start.** Fire reads it when it offers the recipe; a later load or a restart is checked against the plan's own claim, which is less than vLLM or SGLang takes on a GB10. Not asked of Fire yet |

## 8. Order, and what waits

1. Fire reads what the recipes use — `ref: model_folder`, a container's `shm_mib`, a Python environment's
   program — before a recipe here names it (DECISIONS.md K-52).
2. vLLM's and text-embeddings-inference's `serve` recipes and service definitions, and their folder models.
   What holds them is `tools/fire-reads-it.sh` and a plan of each folder model on a profile of its platform,
   which show no `RECIPE_INVALID` and the folder served.
3. mlx-lm's install, then its serve: neither is written.

**The small files' SHA-256** for the two check models are computed as D-K18-7 says. For the tier at scale they
are the weekly job's (K17's `--files`): `KB_CANDIDATES_PR_TOKEN` is not provisioned, so the refresh is run by
hand.
