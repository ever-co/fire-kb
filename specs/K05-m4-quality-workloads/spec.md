# K05 — Quality for the task, workloads, the offload margin (M4)

K02 gives every model a quality score per task and asks Fire to compare them (`R-K02-4`) and for a
`workloads` block with a margin rule (`R-K02-7`). Fire's F06 §13 (D-F06-44 to D-F06-49) says what it
reads; this spec writes it: the shapes in the schema, the numbers in the policy, a `basis` on every
quality row. It also covers the facts Fire's probe writes for a run that installs (`KR-57`, §6), and
what the elevated steps for the Visual C++ runtime and the Vulkan loader are keyed on (`R-K01-6`,
§7).

A spec of its own beside K02 (the probe's facts), K03 (devices) and K04 (the recipe rules): its
subject, how the catalogue is ranked for what it is used for, is none of theirs. Decisions are
`D-K05-n`; requests are `R-K05-n`. Fire's wording is its F06 §13.

## 1. Scope

In: `schema/1/policy-intents.schema.json` (workloads, the quality block, three keys of an intent);
`schema/1/article-model.schema.json` (`basis` on a quality row); `policy/intents.yaml`; the `basis` of
every quality row under `models/**`; `guides/intents.md`; the validator's checks of these shapes;
`schema/1/machine-profile.schema.json` (`KR-57`); `eval/profiles/`, the copy of Fire's fixtures
(D-K02-2); what the Visual C++ runtime and Vulkan loader steps are keyed on (`R-K01-6`).

Out: Fire's code (F06 §13); `engines/llama-cpp/recipes/`: what its serve recipe needs for more than
one sequence is `R-K05-1`, and the shared-runtime variants are `R-K05-2` (both written by spec K06).

## 2. Workloads

**D-K05-1 — Three workloads, in the intents policy.** A workload is what the model is for. It names the
task its quality is judged on and the floor every plan for it keeps, whatever the intent:

| Workload | `task` | `min_context` | `sequences` | `requires_tools` | |
|---|---|---|---|---|---|
| `chat` | `chat` | — | — | — | `default` |
| `coding` | `coding` | 65,536 | 2 | yes | |
| `agent` | `chat` | 65,536 | 2 | yes | |

`chat` states no floor: it keeps the intent's, so no ranking moves for it. `coding` and `agent` keep a
working window of 64 Ki tokens shared by two sequences — one for the tool loop and one for a side task
or a second client — and need tool calling. Basis: this project's research into a working agent
setup, which found that window enough, twice it no better, and a second
slot needed by its own sessions. Proposal: neither number is tested against Fire's users.

`agent` is judged on `chat`: no tool-use benchmark is reported in comparable settings for eight or
more of the ten entries (D-K02-9), and GPQA Diamond, the general reasoning score every entry has,
stands in until one is. Recorded as a proposal.

They live in `policy/intents.yaml` (`workloads:`), not a file of their own: the policy is one index
block Fire reads in one piece, and an intent's floor and a workload's are combined there (the larger
applies).

## 3. Quality for the task

**D-K05-2 — One metric per task, and what a score is taken at.** A top-level `quality` block:

- `metrics`: `chat: gpqa_diamond`, `coding: livecodebench_v6` — the benchmark D-K02-9 chooses per
  task (the tasks of the other model types are spec K07's). A row on another metric (the two
  `aa_intelligence_index` rows) is not compared.
- `basis_factors`: `publisher: 1.0`, `measured: 1.0`, `third_party: 0.95`. A score one publisher
  measured of another's model is taken at 95 per cent. Why a factor and not a rule "below every
  publisher's score": the strict rule would put a 2B model's own 51.6 above a 117B model's 82.7 measured
  by another publisher. 0.95 moves a third-party score by about four points on these scales — enough to
  give a near tie to the publisher's own figure, not enough to reverse models far apart. Proposal.
  `measured` is this project's own measurement; no text model's row has one.
- `retention_metrics`: `published_score_retention`, the build rows of D-K02-9: a share of the model's
  score its build keeps (gpt-oss MXFP4: 1.0; Gemma's QAT builds: `null`, not known).

**D-K05-3 — `basis` on every quality row.** `publisher` (the model's maker, on its card or paper),
`third_party` (anyone else: another publisher's card, an independent index), `measured` (ours). The
schema requires it on a row with a `task`. In the catalogue: every GPQA Diamond and LiveCodeBench row is
`publisher` except gpt-oss's two LiveCodeBench rows, read from Qwen's cards (`third_party`); the two
index rows are `third_party`; the build rows are `publisher`.

**D-K05-4 — `smartest` ranks by quality for the task, and only it.** `quality_by_task: true` and
`speed_cap_tps: 15` on `smartest` (Fire's D-F06-45a): above 15 tokens a second a candidate counts as
fast enough, so among those the task's quality decides — without the cap a model ten times faster
outranks one three points better even at these weights, and the smallest build of a model always
beats its larger ones. 15 is the pace of fast reading the policy names for its speed floor. The other
four intents keep the entry authors' suggestion leading (Fire's D-F06-24); turning quality on for one
is one line, once its speed and quality weights are checked against a ranking by score.

## 4. The offload margin

**D-K05-5 — Three points under `smartest`, never first under `fastest`.** `offload_margin: 3` on
`smartest`: a plan that keeps part of the model in system memory beside a card stands before the best
plan that runs whole on the card only when its quality for the task is at least three points higher
(on the benchmark's 0–100 scale, after D-K05-2's factors). Three points is the band this project's
research found a stream-from-memory engine had to clear to be worth its slowness.
`offload_never_first: true` on `fastest`. Proposal.

## 5. Validation

**D-K05-6 — What the validator checks beyond the schema.** Workload ids are unique
(`C05_WORKLOAD_DUPLICATE`) and exactly one is `default` (`C05_WORKLOAD_DEFAULT`), both errors; a
workload's `task` that no model scores (`C05_WORKLOAD_TASK_UNSCORED`) and a `quality.metrics` entry no
model states a score on (`C05_QUALITY_METRIC_UNSCORED`) are warnings, because a new task has to start
somewhere. A factor is above nought and at most 1, and a task row with a score states its `basis`
(schema, `C01_FRONTMATTER_SCHEMA`).

## 6. The probe's facts for a run that installs (`KR-57`)

**KR-57** (Fire's F02 §8, F04). The machine profile's schema states the facts of Fire's F02 D-F02-54
to D-F02-56 (`os.boot`, `os.package_managers`, `os.container.installed`, `os.runtimes`), so that
`requires` and `when` may read them and the drift test holds, and the evaluation copy of the profiles
carries them; which minimum of a runtime an engine needs is the knowledge base's to say.

**D-K05-7 — The fact table states what the probe writes for a run that installs** (Fire's F02 §8):
`os.boot` (text: Linux's boot id, or the boot time on Windows and macOS), `os.package_managers` (a list
of `apt`, `dnf`, `zypper`, `pacman`, `winget`, `brew`), `os.container.installed` (a list of the
container runtimes found), `os.runtimes.vc_runtime` and `os.runtimes.vulkan_loader` (each `status`,
`present` or `missing`, and `version`), and `memory.stall` (Linux's pressure-stall shares, Fire's F02
D-F02-61). Names and enumerations are Fire's, member for member: Fire's drift test compares them
(Fire's F03 D-F03-45). `eval/profiles/` is the copy of Fire's fixtures (D-K02-2); each of these fields
is omitted when empty, so a profile without them reads the same.

## 7. The shared runtimes (`R-K01-6`)

**D-K05-8 — The Visual C++ runtime and the Vulkan loader, elevated, and only where missing.** Each is a
step keyed on its fact (`os.runtimes.vc_runtime.status`, `os.runtimes.vulkan_loader.status`: `missing`),
of class S3, with `why_elevated` stated (K04, D-K04-13): no build of the engine this knowledge base pins
carries either beside its program, so there is no way without an administrator at the same priority.
Where that changes (a build that carries them), the unelevated variant comes first.

*Where the steps go.* Fire plans a runtime only as part of the recipe that needs it, so each step is
in the variants of `engines/llama-cpp/recipes/install.yaml` (`R-K05-2`), written by spec K06: on
Windows a twin of each variant, `when` the Visual C++ runtime is `missing`, one priority above it,
that runs Microsoft's redistributable at a pinned version (D-K06-4); on Linux a Vulkan variant `when`
the loader is `missing`, with a `pkg` step through `apt` (`libvulkan1`) or `dnf` (`vulkan-loader`) at
the version of each distribution release it keys on (D-K06-5). Both are S3 and state `why_elevated`.
On a machine no such variant covers, the install's first verification fails cleanly (K01 §2).

## 8. Requests

| Id | To | What |
|---|---|---|
| R-K05-1 | the serve recipe here (`engines/llama-cpp/recipes/serve.yaml`; spec K06, D-K06-1) | Fire's F06 D-F06-47a settles that a plan's context is the cache its sequences share: the `sequences` range reaches 2, and the server is started with `--parallel {sequences}` and one unified cache (`--kv-unified`). With a range of 1 to 1, a plan for `coding` or `agent` is ranked and its serve step refused by the range. Fire's `AR-F06-6`. |
| R-K05-2 | the install recipe here (`engines/llama-cpp/recipes/install.yaml`; spec K06, D-K06-4 and D-K06-5) | The shared-runtime variants of D-K05-8 (`R-K01-6`), keyed on `os.runtimes.*.status`, with `why_elevated`. |
| R-K05-3 | Fire (the estimator, F06 §13) | Read the shapes of §2 to §4. |

## 9. Tests that prove it

1. `kb validate . --base origin/develop --denylist <list>`: no error, no class rise; tools tests for
   these checks.
2. `kb compile`, `kb sign` with a throw-away key, `kb verify`.
3. Fire's drift test, `FIRE_KB_SCHEMA_DIR` at this checkout: every contract point agrees.
4. Fire's planner, `fire plan --intent smartest --brain none` on every profile of `eval/profiles/`,
   on a release without these shapes and on one with them (a Fire that reads F06 §13): which model
   wins, and why.

## 10. Not proved on hardware

The quality scores are the publishers' own, measured in settings that differ between publishers; the
basis factor and the margin are proposals. Two sequences on one shared cache, and an offloaded plan's
speed, wait for a test machine with a card.

## 11. M5 — each workload in a person's words (Fire's `KR-63`)

**KR-63** (Fire's F12 §9.6, F13 D-F13-38). Each of `policy/intents.yaml`'s `workloads` states a
`title` and a `summary`, and Fire's setup page draws them.

Fire's setup page asks "what will you use it for?" and lists the release's workloads (Fire's F13
D-F13-38; F12, D-F12-63's `GET /fire/v1/workloads`). It names each by the release's own words, so that
no sentence about a workload is written into Fire's code (AGENTS.md: facts in code, knowledge in the
knowledge base).

**D-K05-9 — Every workload states a `title` and a `summary`.** Both are in
`schema/1/policy-intents.schema.json`, and the validator requires both on every workload
(`C05_WORKLOAD_WORDS`, an error). The schema does not list them as `required`: Fire's drift test compares
that list with its own type's (F03, D-F03-24), and Fire's type cannot require them, because it reads a
release from before them too.

- `title` — what a person reads to choose it, in a few plain words, at most 40 characters: "Chat and everyday
  help", "Coding", "Agents and automation".
- `summary` — one plain sentence on what it is for, at most 200 characters, with no figure: the page shows the
  figures of `min_context`, `sequences` and `requires_tools` beside it, formatted from the fields (F13,
  D-F13-16), so a number in the sentence would say the same thing twice and could disagree with it.

They are words, not facts: no source is cited for them, and they change nothing a plan ranks. English only, as
every article is; a translation is the page's business when Fire has a second language (F12, Q-F12-17).

*Order across the two repositories.* Fire reads them as `WorkloadPolicy.title` and `.summary` (F06's type in
`fire-types`), optional there so that a release from before them still reads. A release states them only
where a Fire that reads them plans against it without `RECIPE_INVALID`: Fire's types come first.

**D-K05-10 — Two workloads are not given one title.** A person chooses by the title, so the validator refuses two
that read the same, compared without case and with runs of spaces as one (`C05_WORKLOAD_TITLE_DUPLICATE`, an
error). An empty title or summary, or one too long, is the schema's (`C01_DATA_SCHEMA`); a missing or blank one
is `C05_WORKLOAD_WORDS`.

- *Tests:* `tools/tests/fixtures/invalid/c05-workload-title-duplicate` and `c05-workload-words-missing`; the
  other two workload fixtures state their words, so each fails for its own reason alone.
- *Not proved:* that the words help a person choose; that is the setup page's usability test (Fire's F13).
