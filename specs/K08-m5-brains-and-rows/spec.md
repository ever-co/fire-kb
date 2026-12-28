# K08 — How each brain is reached; a row's conditions not known (M5)

Two requests of Fire's M5 (Fire's F07 §3, F12 §9.14):

- **KR-83** (Fire's F07 D-F07-23, F12 D-F12-86). Each brain states how it is reached. Without it, Fire tells
  the hosted brain from the own-key brain by the hosted gateway's id, `brain.ever-api`, because the catalogue
  says only `kind: cloud` of both.
- **KR-84** (Fire's F12 D-F12-89). `on_ac` and `thermal_throttle` of a result row are nullable, because Fire
  writes `null` when the machine cannot tell.

Status: built. A spec of its own (K08) and not a section of K05: neither subject is a workload's or a
ranking's. Decisions are `D-K08-n`.

## 1. Scope

In: `schema/1/brains-catalogue.schema.json` and `brains/catalogue.yaml` (`KR-83`); the tools' tests for a row
with `on_ac: null` (`KR-84`); `brains/README.md`.

Out: Fire's code (Fire's F07 D-F07-24, which reads the field); the result-row schema, which says what `KR-84`
asks (D-K08-2).

## 2. How a brain is reached (`KR-83`)

**D-K08-1 — Every brain entry states `reach`.** One of three words, required on every entry of
`brains/catalogue.yaml`:

| `reach` | What choosing the brain is | `kind` it goes with |
|---|---|---|
| `local` | a model the user's machine runs, under the sidecar the entry's `engine` names | `local` |
| `ever` | the hosted brain, reached with an Ever sign-in, within the account's budget | `cloud` |
| `byok` | a provider reached with a key the user holds, billed to them | `cloud` |

The words are the ones Fire's choice of a brain takes (`fire brain set <kind>`, Fire's F07 D-F07-2), because
that is all the field says: which choice the entry is. `kind` stays — it says where the model runs, which the
brain card and the minimum read — and the schema refuses a `reach` its `kind` contradicts: `local` with `kind:
cloud`, and `ever` or `byok` with `kind: local` (`C01_DATA_SCHEMA`). Required, not optional: an entry that does
not say how it is reached leaves Fire to guess, which is what `KR-83` asks to end.

The catalogue: `brain.qwen3-5-4b` and `brain.minicpm5-2b` are `local`; `brain.ever-api` is `ever`;
`brain.own-key` is `byok`.

*Why not `access: sign_in | own_key`, the wording of the request:* a local brain would state nothing, and an
absence would have to be read as "here"; and Fire would need a second map from those words to its choices.
Fire's F07 D-F07-24 takes `reach` under this name.

*Order across the two repositories.* An older Fire keeps a field it does not know on a brain entry (F07's
`BrainEntry` keeps the rest) and maps the four entries by `kind` and the gateway's id to the same choices, so the
field breaks nothing there. All the same, the field enters the catalogue only after a Fire that reads it exists
(Fire's F07 D-F07-24) and plans against a release that carries it without `RECIPE_INVALID`: the rule of
CONTRIBUTING.md, "Fire reads it first". No recipe changes, so no class rises and no S3 variant is added.

## 3. A row's conditions not known (`KR-84`)

**D-K08-2 — Answered by K-18; the proof covers both conditions.** `conditions.on_ac` and
`conditions.thermal_throttle` are required and `["boolean", "null"]` in `schema/1/result-row.schema.json`
(K-18): a row with either `null` is accepted under `results/rows` and counted in no median of
`index/results.json` (`compile.rs`, `checks/schema.rs`). Fire's D-F12-89 concerns Fire's own copy of the
schema; the knowledge base's states it as asked. The test, `tools/tests/release.rs`
`a_row_with_a_condition_not_known_is_kept_and_enters_no_median`, proves it for each of the two alone and for
both at once: the row validates, is counted in `rows_total`, and enters no median.

## 4. Tests that prove it

1. `kb validate .`: no error. `tools/tests/fixtures/invalid/c01-brain-reach-missing` and
   `c01-brain-reach-against-kind`: each `C01_DATA_SCHEMA`. The base fixture's brain states `reach`.
2. `tools/tests/release.rs`: D-K08-2's three rows.
3. `kb compile`, `kb sign` with a throw-away key, `kb verify`; `fire plan --intent balanced --brain none` from a
   Fire that reads the field, against that release: no `RECIPE_INVALID`; `fire brain list --json`: each row's
   `choice` is its `reach`.
4. Fire's drift test, with `FIRE_KB_SCHEMA_DIR` at this repository's `schema/1`: every contract point agrees
   (the catalogue is not one of them; the result row is, and this spec does not change it).

## 5. Not proved on hardware

Nothing here needs a machine: the field is read as data, and the row's conditions are a schema's.
