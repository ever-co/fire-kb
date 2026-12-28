# K20 — Published figures

People who run large models on the machines Fire plans publish what they measured: the speed at one request and at
sixteen, the memory the cache took, the prompt that still fitted. A result row cannot hold it. A row is a
measurement of ours or of a person who shared theirs: it has the machine's fingerprint, the digest of the file that
ran, the driver and the profile. A page of another project has none of these. This spec gives such figures a record
of their own.

Decisions are `D-K20-n`. The credit they need is spec K19's.

## 1. Scope

In: the record, where it stands, its checks. Out: the result row and the statistics over rows (K09), which do not
change; the prior table, which may cite a published figure in a derived row as it does today; anything Fire reads.

## 2. The record

**D-K20-1 — One line is one set-up.** `results/published/<vendor>/<yyyy-mm>.jsonl` holds one JSON object per line
(`published-figures.schema.json`): a machine, an engine, a model, the settings, how tokens were drafted, and the
figures measured on that set-up. Anything that changes a figure other than its load (another power limit, another
drafter, another cache type) is another line. The month is the one the source was read in, because many sources give
no day for a measurement; `measured` is there when they do.

**D-K20-2 — Drafting, text and sampling are always stated.** With a drafter the same machine writes code up to twice
as fast as prose, and greedy output faster than sampled. A speed that does not say which it is misleads whoever
compares it. `drafting.method` is required on a line, `text` and `sampling` on each figure of generation, and the
prompt's length on each figure of reading one. The first three have the value `unstated` for a source that does not
say. Figures that differ in one of the three are never pooled.

| Member | Holds |
|---|---|
| `hardware` | vendor, device, the machines and devices that served together, the power or clock limit |
| `engine` | the engine's id and version, and `patched` when the source changes its code |
| `model` | name, the weights' repository, quantisation, and `altered` for a build with its refusals removed |
| `settings` | window, requests served at once, type of the cache, memory left free |
| `drafting` | method, drafter, tokens per step, and `commercial: false` for a drafter that may not be used commercially |
| `memory` | what the source read while it served: weights, cache, tokens it held, bytes per token |
| `figures` | per load: tokens per second over all requests, of one request, time to the first token |
| `method` | how it was measured, in our words |

**D-K20-3 — Figures are copied as stated and never worked out.** A total is not divided to give the speed of one
request, and a speed is not read off a chart. What the source does not say is left out. A range it gives is `tps_low`
and `tps_high`. A total over the whole time counts the reading of the prompts and the speed of one request often does
not, so the total can be the smaller of the two. It is copied all the same, and `note` says what each counts.

**D-K20-4 — Only MIT, Apache-2.0 and CC BY 4.0, at a commit, with credit.** `source_url` names the file at a full commit on
GitHub, so the figure can be found again after the page has changed; a model hub's page is not taken yet. The project
has its section in `CREDITS.md` under the licence the line states, whether or not the naming rule knows its name. A
table of a project under any other licence is not copied here: one of its figures may be cited where it is used.

`licence` is the one of the figures: many projects put their code under MIT and their measurements under CC BY 4.0
(D-K19-6), and a line under that licence stays under it.

**D-K20-5 — It is evidence to read, and nothing is verified by it.** No recipe is verified by a published figure and
no model becomes an entry on one. `kb results` does not read the folder: another project's method is not ours, and a
median over both would be neither. A person may derive a prior from published figures, as the table has always
allowed, with `basis: derived`, the number of figures behind it and their addresses.

**D-K20-6 — It is not shipped.** A bundle has the articles and priors that rest on these figures, each with its
source's address. Fire needs no change.

## 3. Checks

| Code | Refuses |
|---|---|
| `C01_DATA_SCHEMA` | a line the schema does not accept |
| `C01_PUBLISHED_DATES` | a measurement dated after it was read |
| `C01_PUBLISHED_DRAFTING` | a drafter beside `none` or `unstated`; a method with a drafter of its own, without its name or a `note` |
| `C01_PUBLISHED_FIGURE` | a range upside down; without a `note`, one request faster than all together or more requests than the engine serves |
| `C05_DUPLICATE_ID` | an id used twice |
| `C05_ID_PATH_MISMATCH` | a line outside its vendor's file of the month it was read |
| `C07_FUTURE_DATE` | a line read tomorrow or later |
| `C11_PUBLISHED_SOURCE` | an address without a full commit or a file after it, or with `..` in its path; a project without its one section in `CREDITS.md`, or with another licence there |

`kb validate` counts the lines as `published`.

## 4. Acceptance

- [ ] A-K20-1 — A sound line is accepted and counted, and the count of result rows does not move
  (`tools/tests/published.rs`).
- [ ] A-K20-2 — Each code above is raised by a line that breaks its rule, and by no sound line.
- [ ] A-K20-3 — `results/measured.json` and a compiled bundle are the same with and without the folder.
