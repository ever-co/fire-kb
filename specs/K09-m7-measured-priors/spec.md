# K09 — Shared rows become measured priors (M7)

Three requests of Fire's F18 (stats sharing; Fire's F18 D-F18-18, D-F18-20 and §8, and D-F18-45 … D-F18-53):

- `KR-80` — a result row has an optional `coefficients` object, and a row a person shared carries its licence,
  CC BY 4.0 (D-K09-2).
- `KR-81` — a generator (`kb results`) gives a prior `basis: measured` from rows measured by this project or
  shared by people; `policy/thresholds.yaml` holds the numbers it pools by; `basis` has the word `measured`.
- `KR-82` — CI merges a pull request labelled `stats-rows` by itself when it touches only the rows and the
  generated file, and passes.

Status: built. Decisions are `D-K09-n`. How rows become a measured prior — minimum rows, outliers both too fast
and too slow, per hardware group — is D-K09-4.

## 1. Scope

In: `schema/1/result-row.schema.json` (`KR-80`); `schema/1/result-priors.schema.json`,
`schema/1/result-measured.schema.json`, `schema/1/policy-thresholds.schema.json` and `policy/thresholds.yaml`
(`KR-81`); `tools/` (`kb results`, the stale check, the compile overlay, `kb stats-rows-check`); `.github/workflows/ci.yml`
(`KR-82`); `results/README.md`, `CONTRIBUTING.md`.

Out: Fire's code (Fire's F18 D-F18-45 writes the coefficients; F06 reads `measured`, D-F18-28); the ingest and
its daily job (Fire's `services/stats-ingest`, F18 D-F18-18), which calls `kb results` and `kb validate`; the
generated result articles (`results/summaries/`, D-K09-7).

## 2. A row's coefficients (`KR-80`)

**D-K09-1 — `coefficients`: what the row implies for the prior table, and which of its rows.** Optional on every
row, closed:

| Field | Type | What |
|---|---|---|
| `estimator_version` | integer ≥ 1, required | the version of Fire's estimator whose arithmetic made the figures (Fire's `ESTIMATOR_VERSION`; the one pooled is `stats.estimator_version`, D-K09-3) |
| `pool` | `vram`, `unified`, `ram`, required | the memory pool the weights were read from |
| `achieved_gbps` | number > 0 | gigabytes read per second during generation |
| `bandwidth_fraction` | number > 0 | the same as a fraction of the fact the applying fraction row names in `of` |
| `pp_reference_tps` | number > 0 | prompt tokens per second at no depth, scaled to the `reference_params_b` of the applying `pp_reference_tps` row |
| `priors` | object | for each of the three coefficients above that is stated and that a row of the table applied to, that row's `id` (the prior table's id pattern); a key requires its coefficient |

The figures are Fire's own arithmetic run backwards on the machine that measured them (Fire's F18 D-F18-45, F06
D-F06-91). *Why the prior's id is in the row:* a group of the prior table is defined by a predicate over the
machine's facts (`gpus[best].vram_total_bytes`, `summary.best_device_rule`, an Apple chip's generation, …), and a
shared row does not carry those facts — Fire's scrub keeps only the coarse hardware (Fire's F18 D-F18-12). Fire
evaluates the predicate where the facts are and names the row that applied; the knowledge base pools by that name
and never evaluates a predicate over a row. One arithmetic, in one place.

**D-K09-2 — A row a person shared carries `CC-BY-4.0`.** Shared and project-measured rows are published under
CC BY 4.0 (Fire's F18 D-F18-17, D-F18-33): with `source: user-shared` the schema requires `licence: CC-BY-4.0`.
A deployment that wants another licence changes this rule first.

*Order across the two repositories.* Fire reads no row from a bundle (rows are not shipped), and Fire's drift test
reads its own copy of this schema, so the field breaks nothing in a Fire that does not know it. The schema carries
the field before Fire writes it (Fire's F18 D-F18-53), because a shared row the signed schema refused would be
`ROW_SCHEMA` at the ingest.

## 3. Measured priors (`KR-81`)

**D-K09-3 — The numbers are policy, in `policy/thresholds.yaml` `stats`:**

| Key | Proposed | What it does |
|---|---|---|
| `bucket_min_rows` | 5 | the ingest's daily outlier rule (Fire's F18 D-F18-35) moves nothing out of a bucket smaller than this |
| `outlier_mad` | 3 | a figure further than this many median absolute deviations from its group's median is an outlier, on either side — for the ingest's buckets and for a prior's group alike |
| `min_rows_for_measured_prior` | 8 | the fewest hardware configurations (D-K09-4) a group needs before its measured value replaces the prior |
| `estimator_version` | 1 | the only `coefficients.estimator_version` pooled |
| `basis` | `proposal` | as `tuning` says: `proposal` with a `note` saying what replaces the numbers, or `measured` |

All are proposals: 3 deviations is the usual cut for a robust outlier rule and the design's figure; 5 is the
smallest group whose median absolute deviation means something; 8 is the proposal of Fire's F18 Q-F18-5. What
replaces them: the spread of the first hundred pooled groups. A change to them is a `policy/` change (two
reviewers).

**D-K09-4 — How rows become one measured prior.** For each row of `results/priors.yaml` (its `id`, its
`coefficient` *c*):

1. **Rows that count.** Under `results/rows/`, `source` `ours` or `user-shared`; `conditions.on_ac` `true`,
   `thermal_throttle` `false`, `require_held` not `false` (the rule the compiled medians apply); a
   `coefficients` object whose `estimator_version` is `stats.estimator_version`, whose `priors.<c>` is the prior's
   `id`, whose `<c>` is stated, whose `pool` is the prior's `pool` when it names one, and whose `engine.backend` is
   among the prior's `backends` when it names any. The last two are checks of Fire's own choice, not a second
   choice: a row that fails them is left out and counted.
2. **One hardware configuration, one vote.** The rows of one `hardware.fingerprint` (the coarse fingerprint of
   Fire's F18 D-F18-12, shared by machines alike in every pooled field) are reduced to their median first. One
   machine that shares a hundred rows weighs what one machine that shares one does; "measured on N machines like
   this one" (Fire's F18 D-F18-28) counts configurations, which is what it can honestly count.
3. **Outliers, too fast and too slow.** When the group holds at least `stats.bucket_min_rows` votes and their
   median absolute deviation is above nought, a vote further than `stats.outlier_mad` deviations from the
   median — above it or below it — is left out. Too fast matters as much as too slow: a mis-timed or forged row
   that is fast would lift every estimate of its group, and a busy machine's slow one would lower it.
4. **Enough, or nothing.** With at least `stats.min_rows_for_measured_prior` votes left, the prior is measured:
   `value` the median of the votes, `low` and `high` their tenth and ninetieth percentile by linear interpolation
   between closest ranks (`spread: p10-p90`), `rows` the votes, `derived` the newest `submitted` day among the rows
   pooled. With fewer, the table's own row stands, unchanged, and the group is listed as pending with its count.
5. **Per hardware group.** The groups are the prior table's: by vendor, backend, a card's memory size or an Apple
   chip, as `results/priors.yaml` draws them. A finer group (per card, per class) is a new row of that table — a
   reviewed change with an id — which shared rows then fill; the generator never makes a group.

The result is deterministic: the same rows give the same file, byte for byte, whenever it runs.

**D-K09-5 — The measured values live in a generated file, laid over the table at compile time.** `kb results`
writes `results/measured.json` (`result-measured.schema.json`): per prior that reached the minimum, its `id`,
`coefficient`, `value`, `low`, `high`, `spread`, `rows`, `derived`, and what was left out; per group that did not,
its `id` and count. `kb compile` lays each measured entry over the prior of the same `id` in `results/priors.yaml`
— `value`, `low`, `high`, `spread`, `rows`, `derived` replaced, `basis: measured`, `sources` dropped, `note` a
generated sentence — and keeps the table's order, `backends`, `pool`, `when`, `of` and references, so an
estimate's evidence id never changes under it (Fire's F18 D-F18-20, item 2). *Why not rewrite `priors.yaml`:* it
is the hand-written, two-reviewer table with comments that say why each group exists; a daily pull request that
rewrote it could not be merged without review (`KR-82`), and its comments would not survive a generated rewrite.
The schema of a prior has `basis: measured`, which requires `low`, `high`, `spread`, `derived` and `rows` ≥ 1, as
`derived` does, and no `sources`.

*Order across the two repositories.* Fire's `PriorBasis` reads `measured` (Fire's F18 D-F18-28), and it keeps
fields a newer release adds. No measured entry exists until shared rows reach the minimum: until then a release
compiles the table's own `priors`.

**D-K09-6 — `kb results`, and a stale file fails validation.** `kb results [<root>]` writes
`results/measured.json` from the rows and the policy. `kb validate` computes the same and refuses a file that
differs (`C05_RESULTS_STALE`), or a measured entry whose `id` is not a row of the table
(`C05_MEASURED_UNKNOWN_PRIOR`). So a pull request that adds rows and does not run the generator, or edits the
generated file by hand, fails.

**D-K09-7 — No result articles yet.** `results/summaries/` is not written: nothing in Fire reads a result
article, the bundle's `exact` medians carry the per-device figures, and the rows that would fill the articles do
not exist. They come with the first reader that needs them.

## 4. The daily pull request merges itself (`KR-82`)

**D-K09-8 — CI merges a `stats-rows` pull request that only adds rows.** A job `stats-rows-merge` of
`.github/workflows/ci.yml`, after `tools` and `kb` pass, on a pull request into `develop` labelled `stats-rows`
whose head branch is `stats/<environment>/<day>` (Fire's F18 D-F18-18):

1. `kb stats-rows-check --base <base checkout>` confirms that every path the pull request changes is
   `results/rows/<family>/<yyyy-mm>.jsonl` or `results/measured.json`, and that every row file only gained lines
   at its end — no line of the base removed or changed. Anything else and it prints why and stops: the pull
   request waits for a reviewer, and the job still passes (a person's review is the answer, not a red check).
2. Then it merges the pull request (`gh pr merge --merge --delete-branch`) with the token the pipeline's runner
   is given for this (`STATS_ROWS_MERGE_TOKEN`, a token that may merge on this repository only). Without the token
   it says so and stops; the pull request waits for a person.

*Why a check of its own and not a label rule:* the label is set by the daily job's token, and anyone who can
label could otherwise merge anything; the path rule and the append-only rule are what make the merge safe.
Every other check — the schema of each row (`C01`), the stale file (D-K09-6) — runs in the `kb` job before it.

## 5. Tests that prove it

1. `kb validate .`: no error. Fixtures under `tools/tests/fixtures/`: a valid row with `coefficients`; a
   `priors` key without its coefficient, an unknown key, a `user-shared` row with another licence — each
   `C01_DATA_SCHEMA`.
2. `tools/tests/results.rs` (D-K09-4 … D-K09-6): below the minimum a group is pending and the table's row stands;
   at the minimum the value is the votes' median and the range their percentiles; one fingerprint's many rows are
   one vote; a vote far above and one far below are left out, and none is when the deviation is nought; a row of
   another estimator version, another pool, another backend, on battery or throttled is not pooled; the output is
   byte for byte the same twice; `kb compile` lays the entry over its prior in place with `basis: measured`; a
   stale or hand-edited file is `C05_RESULTS_STALE`.
3. `tools/tests/stats_rows.rs` (D-K09-8): rows appended pass; a changed line, a removed line, a file outside the
   two paths each stop the merge with the reason.
4. `kb compile`, `kb sign` with a throw-away key, `kb verify`; `fire plan` from a Fire that reads `measured`
   against that release, with a measured entry written by the test into a copy of the tree: no `RECIPE_INVALID`,
   and the plan says "measured on N machines like this one".
5. Fire's drift test with `FIRE_KB_SCHEMA_DIR` at this repository's `schema/1`: the row's contract points agree
   with Fire's copy, which carries `coefficients`.

## 6. Not proved yet

The job's first real merge waits for its token (without `STATS_ROWS_MERGE_TOKEN` the pull request waits for a
person) and for a deployed ingest (Fire's F18). The policy numbers are proposals until shared rows exist to test
them against.
