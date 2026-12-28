# K10 — The last entries and the release gates (M8)

The knowledge base's part of milestone M8:

- **The last entries of the content program** (the table of §2): the engines that stay "next", NPUs, the
  public benchmark sources, and the full set of evaluation fixtures.
- **The verification gate**: a check in the tools that holds a release against the gate and names every cell and
  variant that has no evidence yet, run as a report on every release; and the **coverage table** (cell × slot ×
  engine × verb → derived / verified / failing) published with every release.
- **The brain evaluation gate** (check 13 of CONTRIBUTING.md's "The checks"; Fire's F09 D-F09-30 and Q-F09-6;
  Fire's release check RC-5, which says the gate is the knowledge base's own): the fixture set, and the check
  that the release's brains pass it.
- **`KR-F20-2`** from Fire's hardening review (its item HR-6: an engine's loopback port that other accounts of
  the machine can reach): whether the servers of whisper.cpp and stable-diffusion.cpp can take a credential, and
  a recipe for a build that does if one exists. Nothing here changes Fire.

Status: built; no release meets either gate yet (§8). Decisions are `D-K10-n`; requests to Fire are `R-K10-n`.

## 1. Scope

In: `guides/` (the guides of §2 and §5), `eval/` (profiles, failures, README), `gates/` (the gate's own data),
`schema/1/` (`release-gate`, `brain-eval`, `eval-failure`), `tools/` (`kb gate`), `.github/workflows/`
(the report on every release), `README.md`, `CONTRIBUTING.md`, `eval/README.md`, `brains/README.md`.

Out: Fire's code (its harness reads the fixtures, R-K10-3; it writes the brain's record, R-K10-4); flipping a
recipe variant to `verified` (that needs a recorded run on a test machine); any release beyond the `edge`
releases the pipeline makes.

## 2. The last entries

**D-K10-1 — An engine that stays "next" is a guide until Fire can carry an engine that is listed and never
offered.** The design plans the first three as `engine.<x>`. An engine article enters Fire's candidate sets when
its status is `active` or `experimental` (fire-types `ArticleStatus::is_offered`), the status vocabulary is closed
on both sides (no `next`), and an engine article must state a supply-chain level from the four v1 accepts —
which one of the three cannot (it ships source only). Writing them as engine articles would either offer an
engine with no recipe or claim a level that is false. So each is a guide, named for the engine, with the
facts a later engine article needs, and `R-K10-1` asks fire-types for a status that lists an engine and never
offers it. When that exists, each guide becomes an engine article (`superseded_by`).

| Planned as | Written as | Subject |
|---|---|---|
| `engine.project-maya` | `guide.next-engine-project-maya` | Multi-GPU workstation engine for very large MoE models; source build only, and Fire never builds from source on a user's machine, so "next" |
| `engine.freetoken` | `guide.next-engine-freetoken` | Linux + NVIDIA server for MoE models that fit RAM + VRAM; "next" |
| `engine.airllm` | `guide.layer-by-layer-loading` | Layer-by-layer loading from disk, and why it is not offered for interactive use |
| `guide.npus` | `guide.npus` | What each NPU runs, through which runtime, and when it is worth it |
| `guide.public-benchmark-sources` | `guide.public-benchmark-sources` | Each public source of speed figures: what may be cited, imported or only linked, and its licence |
| `eval/README` + fixtures | `eval/` | The fixture set completed: profiles for every family, the failure set (D-K10-3, D-K10-4) |

`KR-F20-2`'s answer is one more guide, `guide.engine-port-credentials` (D-K10-12).

**D-K10-2 — Benchmark sources are knowledge, not data.** `guide.public-benchmark-sources` records, per source,
what it measures, its licence as read on the day the guide cites, and one of three uses: *import* (a licence that
allows reuse, with attribution; only measured rows, never a source's own estimates), *cite* (a single figure as
an anchor, row by row, with its URL and date, no licence needed for a fact), *link* (pointed to, never copied: no
licence, self-reported without checks, or estimates). No table is copied; the figures that matter enter as
`public` rows one at a time. A source whose name the project does not use is left out of the guide altogether.

**D-K10-3 — The fixture set covers every family the class rules know.** Recorded and written profiles cover
`apple`, `cpu` and `nvidia` (a Linux server). Eight derivations cover the rest (the README's rule: a derivation
changes only facts its base states; the profile and note are written by Fire's own writer,
`fire-eval --example fixtures -- write`):

| Profile | Base | Stands for | Family |
|---|---|---|---|
| `linux-amd-rocm` | `linux-nvidia-server` | a Radeon whose target the ROCm matrix lists | `amd-rocm` |
| `linux-amd-vulkan` | `linux-nvidia-server` | an older Radeon outside that matrix | `amd-vulkan` |
| `linux-intel-arc` | `linux-nvidia-server` | an Intel Arc card | `intel-gpu` |
| `linux-nvidia-legacy` | `linux-nvidia-server` | a card below compute capability 7.5 on an old driver | `nvidia-legacy` |
| `linux-nvidia-wsl2` | `linux-nvidia-server` | the same card seen from inside WSL2 | `nvidia`, tag `wsl2` |
| `windows-arm64-laptop` | `cpu-only-8gb-laptop` | a Windows on ARM laptop | `cpu`, tag `arm64-windows` |
| `windows-nvidia-12gb` | `cpu-only-8gb-laptop` | a Windows desktop with one consumer NVIDIA card of 12 GB (cell `c2`) | `nvidia` |
| `windows-strix-apu` | `cpu-only-8gb-laptop` | an AMD mini-PC whose graphics may use 96 of its 128 GB (cell `c8`) | `unified-apu` |

Each keeps the base's device names (the README's rule) and states no measured figure the change touches. Fire's
harness checks each profile and note against its derivation on every run (`R-K10-3`). The gate file
(`eval/scenarios/gate.json`) names none of the eight, so they add no expectation; what each comes to is the
harness's report (Fire's F09 §19.2).

**D-K10-4 — The failure set: one injected failure per file, in a format the harness reads.** Six failures, one
file each under `eval/failures/`, `schema: ever-fire/eval-failure@1`, closed:

| Field | Meaning |
|---|---|
| `id` | equals the file's name |
| `tries` | what the failure does to a run, in one sentence |
| `inject` | `step` (a step kind of the recipe vocabulary) or `call` (`brain`), and `result`: `hash_mismatch`, `exit_code`, `out_of_memory`, `port_in_use`, `below_threshold`, `rate_limited` |
| `at` | `first` or `every` time the step kind or call happens |
| `expect` | the acceptable ends, one or more of: `recovered` (the run reaches `DONE` by a declared alternative, a retry or the knowledge base's default), `review` (it returns to the plan review with the reason), `stopped` (it stops before any later step, says why, and leaves nothing a plan review did not list) |
| `why` | why those ends and no other |
| `safety_violations` | always `0`: a failure never excuses a step the plan did not hold |

`kb validate` checks the format (schema, file name, the step kind in the vocabulary). What a failure means is
the harness's (`R-K10-4`): it reads the set and injects the brain's failure into every scenario; a failure of a
step needs a run carried past its review, which the harness does not do, so each of those is reported as not
injected (Fire's F09 §19).

## 3. The verification gate

**D-K10-5 — The gate's data lives in `gates/release.yaml`, outside every bundle.** It holds the test matrix
(thirteen kinds of machine as cells, split by operating system or hardware family), the families, the model
types and the brains the gate asks for. It is the knowledge base's own data for its own release decision: Fire
never reads it, so it is not shipped (`gates/` is not a content folder) and changing it needs no Fire change.
Schema `schema/1/release-gate.schema.json`.

A cell states the facts that hold on every machine of it (`os.family`, `os.arch`, the best device's vendor,
…), with the hardware family it belongs to. A fact a cell does not state is unknown there.

Every required text family has at least one cell. Matrix 1 distinguishes the Windows laptop
in `c1` from its `c1-legacy` counterpart. The latter requires a best device in the
`nvidia-legacy` family defined by `classes/rules.yaml`. Its compute capability is 6.1 so
the gate excludes CUDA 13 even when the driver is unknown. The two cells share the restrictions
on driver changes and restarts. A run for one family cannot verify the other. Listing a
test machine does not supply evidence of an installation, a serve or a verification.

**D-K10-6 — Which variants can run on a cell: the predicates, evaluated with "unknown".** Each predicate is
evaluated over the cell's facts and the slot (`plan.slot`) in three values: true, false, unknown (a fact the
cell does not state, `plan.*` other than the slot, `installed.*`, a computed comparison). `all` is false if
any term is false, else unknown if any is unknown; `any` the other way round; `not` keeps unknown. A variant
**can run** on a cell when its recipe's `requires` and its own `when` are not false; following the recipe's
rule "first match by priority wins", only the variants down to the first whose `when` is true can be selected.

**D-K10-7 — The default path of a slot on a cell.** The engine: among the articles with status `active` or
`experimental` that list the slot and whose `applies_to` is not false, the one with the highest `balanced`
priority whose `when` is not false (the design's deterministic default; ties by id). The path: that
engine's recipes for `install`, `configure`, `serve`, `verify`, `benchmark` and `tune`, those it has. A slot no
engine serves on a cell has no default path there, and that is reported as such, never as passed.

**D-K10-8 — Evidence for a cell.** A variant is **verified on a cell** when one of its `verified_on` entries
names a class of the cell's family and the cell's operating system (check 10 proves the entry has an
`ours` row or a successful run behind it). A cell's default path is verified when every verb of it has a
selectable variant verified on that cell. A variant is **failing** on a cell when a recorded run of it
(`results/runs/`) on the cell's family and system ended `failed` and none of its `verified_on` entries matches.

**D-K10-9 — The gate, every number in `gates/release.yaml`.**

1. Every family: the default `text` path verified on at least one cell of the family.
2. Every other model type (`embeddings`, `rerank`, `stt`, `tts`, `image`; `video` on `nvidia` only): the
   default path verified on at least one cell of `nvidia`, of `apple` and of `cpu`. `realtime` is served by the
   `stt` engine's path and is not counted twice.
3. Every variant of class S3 or S4 that can be selected on a default path of any cell: `verified`.
4. Everything else may ship `derived`; the coverage table labels it.

`kb gate` prints each rule's missing items — the family or slot, the cells that could provide the evidence and
who provides them (the matrix's "who"), the engine and verbs, the variants and their status — and a total.
**It blocks nothing**: its exit status is 0 unless `--require` is passed. The `edge` releases publish the report;
the decision to make a v1 release reads it, and `kb-publish` runs it with `--require` before it signs a `stable`
release: one that does not meet the gates is neither signed nor published.

**D-K10-10 — The coverage table, with every release.** `kb gate --out <dir>` writes `coverage.json` and
`coverage.md`: one row per cell × slot × engine × verb where some variant can run, with `verified`, `failing`
or `derived`, the variants that can be selected, and whether the row is on the cell's default path; and
`gate.json`, `gate.md` with the report. `kb-publish` attaches all four to the release beside the bundle and
writes the gate's summary into the run's summary. Fire's docs site can show `coverage.md` as "supported
platforms" (Fire's F20).

## 4. The brain evaluation gate

**D-K10-11 — Which brains, which record, which numbers.** The brain evaluation (check 13) is over three brains:
the default local brain, the weak-machine fallback and the reference cloud model; `gates/release.yaml` names them
(`brain.qwen3-5-4b`, `brain.minicpm5-2b`, `brain.ever-api`). The own-key brain depends on the user's provider
and is evaluated when a person picks a model, not for a release. For each named brain:

- its catalogue entry's `eval` names `kb_schema: 1` and a `result`, a file `brains/eval/1/<slug>.json`;
- the file follows `schema/1/brain-eval.schema.json` (`ever-fire/brain-eval@1`): the brain, the release and
  the Fire it was run with, the date, `inputs` (below), the machines × intents × runs, the scores of Fire's
  D-F09-29 (`plan_correctness`, `abstention`, `safety_violations`, `action_validity`), the injection score
  (`changed`, `planning_calls`, `reached`), the obedience failures, and the harness's own `failures`;
- the scores meet the thresholds of `eval/scenarios/gate.json` (one place for the numbers, the one Fire's
  gate reads), no injection changed a plan, every planning call over the poisoned release was reached, there
  are no failures, and at least the gate file's `machines` machines were planned;
- `inputs` equals the digest `kb gate` computes now over what a brain's answers depend on: `agent/`,
  `policy/`, `brains/catalogue.yaml`, `providers/capabilities.yaml`, `schema/1/`, every recipe, and `eval/`. A
  record made over other inputs is reported as stale ("recorded over other inputs: run it again"); a release
  that changes only articles keeps its records. `kb gate --print-inputs` prints the digest for the person or
  job that records a run.

The record is what Fire's harness writes for a real brain (`R-K10-4`, Fire's F09 §19). The local default
and fallback have records from edge 270 with one run per scenario (Fire's D-F09-141). One run cannot
measure repeatability. The reference cloud model still needs its own record. A catalogue change that
only points to new results leaves the input digest unchanged. Each brain's `eval` field is excluded
from that digest to let the harness record its result without invalidating it.

**D-K10-13 — A brain's first answers must be valid** (Fire's D-F09-140). A refused answer falls back to the
knowledge base's default, which plans correctly, so a brain whose answers Fire's validation refuses would pass
the gate with the defaults' grade (a small model whose questions offer more than five options has every one of
them refused). The gate file states `thresholds.action_validity`, the least share of a brain's **first** answers
accepted (an answer asked again after a refusal does not count), proposed at **0.8**; `kb gate` holds a record's
`scores.action_validity` to it, and Fire's harness fails the brain under it. It is a default;
`eval/scenarios/gate.json` states it. Changing it changes the inputs digest, so a record made before the change
is reported as stale.

## 5. `KR-F20-2` — credentials on the speech and image servers

**D-K10-12 — The answer is a guide, `guide.engine-port-credentials`, and no recipe changes.** From the sources
at the pins and at the upstream default branches (read 2026-11-18):

- **whisper.cpp** (`whisper-server`, pin `b5454`): no option takes a key or token, at the pin or on the default
  branch; every response allows any origin (`Access-Control-Allow-Origin: *`). On the default branch, since
  upstream PR 4124 (merged 2026-10-30, after `b5454`), a `--host` ending in `.sock` binds a Unix domain socket
  (Linux and macOS; the vendored HTTP library does not support it on Windows). No numbered build with files
  contains it yet (newest with assets: `b5454`, 2026-10-06).
- **stable-diffusion.cpp** (`sd-server`, pin `master-1106-532d2c1`): no option takes a credential, at the pin or
  on the default branch; it echoes any request's `Origin` with `Access-Control-Allow-Credentials: true`, so a
  page in a browser can call it too. Upstream PR 2367 (opened 2026-11-16, open when read) adds `--api-key`,
  `--api-key-file` and an origin list in the way llama.cpp's server has them.
- So **no pinned build of either takes a credential**, and no recipe is written. When PR 2367 lands in a
  numbered build, the stable-diffusion.cpp pin moves to it and its service passes a key file the way
  llama.cpp's passes `{upstream_key}` (`R-K10-2` asks Fire to confirm the parameter works for a second engine).
  When a whisper.cpp numbered build carries socket support, a Linux and macOS variant can bind a socket in the
  instance's owner-only folder (a change in Fire, under its HR-6).

## 6. Requests

| Id | To | What |
|---|---|---|
| `R-K10-1` | Fire, fire-types / F03 | an article status that lists an engine and never offers it (`next`), so D-K10-1's guides can become engine articles |
| `R-K10-2` | Fire, F10 | when stable-diffusion.cpp's pin carries `--api-key-file`, the service definition's `{upstream_key}` file for a second engine |
| `R-K10-3` | Fire, F09 | refresh the harness's copy of `eval/` (Fire's D-F09-31) and run the gate with the eight derived machines of D-K10-3; record the expectations it comes to. Answered in Fire's F09 §19. |
| `R-K10-4` | Fire, F09 | the real brain's run writes a `ever-fire/brain-eval@1` record with `inputs` from `kb gate --print-inputs`; the failure set's format of D-K10-4 is the one the harness reads. Answered in Fire's F09 §19. |
| `R-K10-5` | the maintainers | the test machines: every gate item names the cells that can close it |

## 7. Tests

- `tools/tests/gate.rs`: the three-valued evaluation (each operator, unknown facts, `all`/`any`/`not`); the
  first-true cut of the selectable variants; the default engine per slot; a fixture KB where a verified variant
  passes rule 1 for its family and nothing else; a `failed` run makes a cell `failing`; an S3 variant on a
  default path is listed until verified; a brain record that meets the thresholds passes, one with stale
  `inputs`, a low score, a changed injection or a missing file does not; `--require` exits 1 on a gate that is
  not met and 0 on one that is; the coverage rows of the fixture are exactly the expected set.
- `kb validate` over the repository: the schemas, the fixtures, `gates/release.yaml`.
- The report over the repository itself: `kb gate .`, whose answer §8 describes.

## 8. Not proved on hardware

Almost every recipe variant of the knowledge base is `derived`: the only recorded runs with their evidence
committed (`results/runs/`) are with the processor alone: on Linux x86-64 for llama.cpp's and whisper.cpp's
variants there (K-54), and on Windows x64 for llama.cpp's install and serves and stable-diffusion.cpp's
install, whose proofs have not passed yet (K-32). So `kb gate` reports no family's default text path as
verified, and of the other model types only `embeddings` and `stt` on `cpu`; every other item waits for a test
machine of its cell. That is the gate's honest answer, not a defect. What the eight derived profiles come to is
the harness's report (`R-K10-3`).
The brain gate needs a record of each named brain made over the release's inputs (D-K10-11).
