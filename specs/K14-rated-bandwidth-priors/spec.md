# K14 — Priors from open measured data: rated bandwidth, a size term, derived rows

The speed estimator's prior table (`results/priors.yaml`, K-09 and K-10) says of itself where it is weakest: the
NVIDIA rows are grouped by a card's memory size, a group holds cards whose speeds differ up to tenfold, the table
has no term for the fixed cost of a token, one factor serves every mixture-of-experts model, and several machine
kinds have no row or a proposal with nothing behind it.

Set against measured rows that people shared in the open under a permissive licence (the source
`shared-benchmark-files` of `policy/citable-sources.yaml`, read 2026-11-19: 610 usable rows on 43 machines), the
table shows the same weaknesses with numbers on them, and a rated-bandwidth fact per card removes most of the
spread. So the method is knowledge written here in our own words, rows are derived from those open rows where
ours are only proposals, and the data's source is named in exactly one kind of place: the address of a source
on a row derived from it.

Decisions are `D-K14-n`; what Fire has to do before a piece of it is used is a request, `R-K14-n`. **Nothing
here is measured by this project**: every figure of this spec is `derived` or a `proposal`, and `measured` stays
what K09 makes it, rows of our own and rows people shared with us.

Status: built, but for the row `prior.token-overhead` (§4), which the table does not hold yet, and `R-K14-8`,
which Fire has not built (§11).

## 1. Scope

In:

1. The naming rule's one exception: a reviewed list of citable sources, and the checks that hold a listed name to
   the address fields of derived rows (§2).
2. A rated memory-bandwidth fact per graphics card, as a table keyed by what the probe already reports, and the
   prior for NVIDIA and AMD cards as a fraction of it (§3).
3. A fixed cost per token as a coefficient of the prior table (§4).
4. Derived rows: mixture-of-experts factors per family, the NVIDIA machine whose card shares system memory, small
   corrections to Apple rows (§5).
5. Memory a firmware setting hides on a large-memory APU, and a label for how full a plan is (§6).
6. whisper.cpp on Windows: the processor build offered beside a card it has no build for (§7).

Out: Fire's code (requests only); the model entries and the candidates tier (spec K13); any `measured` row;
anything keyed by a backend the open rows do not record.

Item 1 comes first (§2, D-K14-1 to D-K14-8): every later item that cites the open rows rests on it.

## 2. Names in addresses: the citable sources

The naming rule (AGENTS.md rule 4, check 9) refuses a deny-listed term anywhere: in every line of every text file
and in every file and folder name. A row derived from someone's published data must cite it (AGENTS.md rule 1),
and the address of that data can hold a name the rule refuses. Without an exception the two rules cannot both
be kept.

This section holds for a source that is cited and not credited. A source used with credit is cited more widely, and
its address is shipped: spec K19, which changes D-K14-1, D-K14-9 and D-K14-10 for such a source and no other.

**D-K14-1 — One exception, and how narrow it is.** A deny-listed name is accepted in one kind of place:

- the `url` of an entry of `sources`,
- of a row that states `basis: derived` (an item of a list, as a row of the prior table is),
- in a file that a listed source names in `cited_in`,
- where the address starts with that source's `url_prefix`.

All four hold, or the line fails like any other. So a name stays refused in a comment, a `note`, a title, an
article's text, a file-level `sources` list, a row that is a `proposal`, a spec, a file name, a commit message
and a pull request's text. The exception is for a data citation and nothing else: an engine Fire runs is named
plainly and needs none (AGENTS.md rule 4).

**D-K14-2 — The list is `policy/citable-sources.yaml`.** Reviewed like every file under `policy/` (two
reviewers), validated against `schema/1/policy-citable-sources.schema.json`, and **not shipped**: Fire never reads
it, and it is no member of `index/policy.json`.

| Field | Type | What |
|---|---|---|
| `citable_version` | integer ≥ 1 | 1 |
| `sources` | list, may be empty | the citable sources |
| `sources[].id` | `[a-z0-9]+(-[a-z0-9]+)*`, unique | how specs, notes and pull requests speak of the source; never its name |
| `sources[].kind` | one word of a closed list | what the data is; what a compiled bundle carries in place of the address (D-K14-9) |
| `sources[].url_prefix` | an `https://` address ending in `/`, with a host and at least one path segment | every citation of the source starts with it |
| `sources[].licence` | SPDX expression | the licence the data is published under |
| `sources[].what` | short text | what the data is, in our words |
| `sources[].cited_in` | list of repository paths, at least one | the files whose derived rows may cite it |
| `sources[].decided` | date | the day it was allowed |
| `sources[].by` | short text | who allowed it |
| `reviewed` | date | the day the whole list was last checked |

The list may be empty. An entry is added in the pull request that adds the first rows citing it (D-K14-8); the
list held one, `shared-benchmark-files`, which is credited since 2026-12-13 (spec K19, §3).

**D-K14-3 — What is forgiven inside an accepted address is what the prefix itself spells.** The path segments of
`url_prefix` are the names the list allows; where the rest of the address repeats one of them as a whole word
(a folder named after the repository, say) it is forgiven too. Any other deny-listed term in the same address
still fails. *Why no separate field for the name:* the list would then write it twice, and a prefix that did not
hold its own term would be a second thing to check.

**D-K14-4 — The list's own `url_prefix` is the one other place.** A list of what may be cited has to say what
it lists. In `policy/citable-sources.yaml`, the value of `sources[].url_prefix` is accepted for the names it
spells; every other line of that file is checked as any line is, `what` and the comments included.

**D-K14-5 — `kb validate` reads the structure; it is the authority.** With a deny-list, check 9 parses each file
the list names (and the list) and accepts an address only at the pointer D-K14-1 describes: the parsed value,
on the line of its key, in a row whose `basis` it has read. Everything else in those files, and every other
file, is scanned like any text. A file that does not parse gets no exception.

**D-K14-6 — `kb naming-check --citable <file>` reads the shape of a line; it is the check before a push.** A
contributor pipes a diff into `kb naming-check -`. A diff has no structure to parse, so with `--citable` the tool accepts, in
the sections of a diff that belong to a file the list names, a line that is no comment and holds `url:` followed
by an address of a listed prefix (in the list's own section, `url_prefix:`). It cannot see whether the row is
`derived`; `kb validate` can, and CI runs it. Text that is not a section of such a file — a commit message, a
pull request's text, any other file's section, the diff's own header lines — gets no exception. A path given on
the command line is read as `kb validate` reads it when it is, or ends in, a path the list names. **Without
`--citable` the command makes no exception**, so the product repository's use of it is not affected.
The flag is never taken from the environment. A list that does not match its schema is refused whole (exit 2).

**D-K14-7 — Codes.** A refused line is `C09_NAMING`, and never shows the term. The list itself is held by the
codes of the checks it falls under, and has none of its own: its shape is `C01_DATA_SCHEMA`, a `cited_in` path
that is no text file of this repository is `C05_UNRESOLVED_REF`, two entries with one `id` are
`C05_DUPLICATE_ID`, and a `decided` or `reviewed` day that has not come is `C07_FUTURE_DATE`.

**D-K14-8 — Order.** The mechanism comes first, with an empty list, while a name it is for appears nowhere. For
a new source, its name goes onto the deny-list and the copies CI reads, so that the checks guard everything
outside the accepted fields. The entry of the list and the first rows that cite it come after that, in one
pull request.

**D-K14-9 — No cited address in a bundle** (the name stays in the knowledge base's citation fields and never
reaches Fire's code, tests, documentation or screen). `kb compile` takes every
`sources` entry whose `url` starts with a listed `url_prefix` out of the compiled row and writes a neutral
reference beside the row's `sources`, in `source_refs`:

| Field | What |
|---|---|
| `kind` | the listed source's `kind`: one word for what the data is. One word exists, `open-community-data` |
| `ref` | the row's own `id`: where the full citation stands in this repository |
| `read` | the day the source was read |

No address and no name. A row whose every source was cited has no `sources` in the index, so the schema of a
derived row asks for `sources` or `source_refs`. `source_refs` is written by `kb compile` only: in
`results/priors.yaml` it is `C01_PRIOR_REFS_BY_HAND`. The listed source states `kind` for this (required).

*Why beside `sources` and not inside it:* Fire's type of a source requires an address (`url`, `read`), so an
entry without one would make every prior unreadable to a Fire that does not know the shape. A member Fire does
not know on a prior is kept and not read, which that same type states.

**D-K14-10 — The bundle is scanned, strictly.** With a deny-list, `kb compile` scans every file it is about to
pack and the manifest, with no exception at all, and refuses to write a bundle that holds a deny-listed term:
it names the file and the line, never the term. The pull-request job's dry-run compile and the publishing job both
compile with the deny-list, so no release can carry a name whatever a later change to the list or the compiler
does.

### Requests to Fire

| Id | Request | Blocks |
|---|---|---|
| `R-K14-1` | **Say what a prior rests on without an address**: where a prior carries `source_refs`, the plan may say "derived from open community measurements" for `kind: open-community-data`, with the row's `rows` count; it never shows an address for it. The member is optional and absent on most rows | saying where such an estimate comes from; nothing breaks without it |
| `R-K14-2` | **Read `source_refs` typed** (`kind`, `ref`, `read`), with Fire's copy of `result-priors.schema.json`; a Fire that does not type it keeps it among a prior's unread members | `R-K14-1` |

### Tests that prove it

1. `tools/tests/` fixtures, each a throw-away list and a throw-away term:
   - **accepted**: a derived row of `results/priors.yaml` citing a listed source — no `C09_NAMING`;
   - **refused, each `C09_NAMING`**: the same address in a comment; in a `note`; in the file-level `sources`; on a
     `proposal` row; in a file `cited_in` does not name; an address of another prefix that holds the name; a
     second deny-listed term inside an accepted address; the name in the list's own `what`; a file named for it.
   - `C05_UNRESOLVED_REF`, `C05_DUPLICATE_ID`, `C07_FUTURE_DATE`, and a list whose prefix has no path segment
     (`C01_DATA_SCHEMA`).
2. Unit tests of the two readers: structure and line shape, both sides.
3. `kb naming-check` through the binary: a diff with an accepted line passes with `--citable` and fails without;
   the same line in a commit message fails with it; a diff section of another file fails with it; the output
   never holds the term.
4. `kb validate .` on this repository with the deny-list: 0 errors.
5. `kb compile` of the fixture tree: `policy/citable-sources.yaml` is in no index and no file of the bundle.
6. D-K14-9: the compiled prior has `source_refs` and not the address; a row with a second, ordinary source keeps
   it; no file of the bundle and not the manifest holds the term; `source_refs` written by hand fails.
7. D-K14-10: a compile whose output would hold a term fails and names the file, with the list's exception
   switched off for the scan.

## 3. Rated bandwidth per card

Generation is bound by how fast memory is read, and a card's maker publishes how fast its memory can be read. A
profile carries a card's memory size and not its bandwidth, so without a table of that figure the NVIDIA rows
are groups by size. On 12 machines with a card of known rated bandwidth, achieved over rated was 0.73 at the
median, 0.64 to 0.80 from the tenth to the ninetieth percentile, NVIDIA and AMD alike (0.74 over six, 0.72 over
six). Predicting each machine from the other eleven with that one constant was wrong by a factor of 1.11 at the
median and 1.28 at worst; the size groups, on the same machines, by 1.42 and 2.29.

**D-K14-11 — The table is `classes/cards.yaml`** (`schema/1/class-cards.schema.json`), compiled into
`index/classes.json` as `cards`. A row:

| Field | What |
|---|---|
| `pci.vendor_id`, `pci.device_ids` | four hexadecimal digits each, lower case, as the probe writes them (`gpus[].pci.*`); every device id the part is sold under |
| `vram_gib` | optional `{ min, max }` over the card's total memory in GiB, at least `min` and below `max`: only where one device id answers for memories of different rated bandwidth |
| `name` | the maker's name of the part, or of each part the row answers for |
| `form` | `desktop`, `laptop` or `workstation` |
| `memory` | `{ type, bus_bits, gbps_per_pin }`, each where a source of the row states it |
| `rated_bandwidth_gbps` | GB/s |
| `basis` | `published`: the maker of the graphics processor prints the bandwidth of the part. `computed`: bus width times data rate over eight, both that maker's. `reported`: the bus width is that maker's and the data rate is a board maker's, read from its specification of a card of that name; the row's `note` says whose |
| `sources`, `note` | as everywhere: the pages the row's memory was read on |

Two rows may not answer for one card: where two rows name one pair of ids and are for the same kind of machine
(D-K14-12), their `vram_gib` ranges do not meet (`C05_CARD_OVERLAP`). A range that holds nothing is
`C01_CARD_RANGE`. A row that states its bus width and its data rate states a figure that is their product over
eight (`C01_CARD_BANDWIDTH`), so a slip in one of the three is caught before it reaches a machine. The device ids
are read from the PCI ID repository, cited once, in the file's own `sources`.

*Three things in a row's shape follow from the makers' pages.* **A list of device ids, not one:** a part is
sold under up to six ids, and a row per id would repeat its memory, its sources and its note six times, each to
be corrected by itself. **`reported` names its second source:** NVIDIA's comparison page prints a
bandwidth for the RTX 50 series only and a bus width for the series before it; the data rate of those is read
from a board maker's own specification of a card of that name and cited on the row, which is firmer than a speed
grade "as widely reported". **`vram_gib` is for any two memories of one id whose figures differ**, by bus width
or by data rate (one Intel card is sold at two rates on one width). The band of a nominal size runs from halfway
to the next size below to halfway to the next above, because a card reports a little less than its nominal size.

**D-K14-12 — A laptop part is a row of its own, or no row.** A laptop part shares a name with a desktop card and
not its memory: an 8 GB laptop part read 215 GB/s where the desktop card of that name read 514. It gets a row
only where its maker publishes its memory; without one a laptop card falls to the size groups.

A laptop part of NVIDIA or Intel has a device id of its own and so never meets a desktop row. That does not hold
for AMD, several of whose laptop parts share a device id, and a memory size, with a desktop card. So **`form` is
part of how a row answers**: a `laptop` row answers only on a machine whose `power.form_factor` is `laptop`, and
a row of another form never answers there. The table holds laptop rows for Intel's Arc A-series, whose maker
prints their memory, and for the NVIDIA laptop parts whose maker prints the bandwidth itself on other pages
(spec K15, D-K15-15). NVIDIA's comparison page is no source for a row: it gives the memory type and the bus
width of the RTX 50 and RTX 40 laptop parts and no data rate, no board maker sells one, and for older laptop
parts the page gives neither. And there is no row for an AMD laptop part: no page of the maker's could be read.

**D-K14-24 — One id, one size, several parts: the lowest figure, or no row.** The probe reports a vendor id and
a device id and nothing finer. AMD gives one device id to parts whose memories run at different rates, and one
NVIDIA name was sold with two memory types. Where the highest of such parts' figures is no more than a fifth
above the lowest, one row names the parts and states the lowest, with each part's own figure in its `note`. No
estimate is then fast because of the table, the faster part's is low by an eighth at most, and the range shown
still meets the range the faster part would have had. Where they are further apart there is no row: the GeForce
GTX 1650 was sold with memories rated 128 and 192 GB/s. *Why not no row for all of them:* the alternative is the
size groups, wrong by a factor of 1.42 at the median on the cards measured. Five rows are of this kind.

**D-K14-13 — The fact is `summary.best_device_rated_bandwidth_gbps`.** It is knowledge laid over the probe's
facts, as `summary.best_device_rule` is, so it sits under `summary` and not under `gpus`. Absent when no row
answers for the best device. The fact table (`machine-profile.schema.json`) states it, so that a predicate may
name it.

**D-K14-14 — The prior is `prior.card.rated.fraction`**, first in the file:

```yaml
- id: prior.card.rated.fraction
  coefficient: bandwidth_fraction
  pool: vram
  of: summary.best_device_rated_bandwidth_gbps
  when:
    all:
      - { fact: summary.best_device_rule, eq: discrete }
      - { fact: "gpus[best].vendor", in: [nvidia, amd] }
      - { fact: summary.best_device_rated_bandwidth_gbps, exists: true }
      - { fact: power.form_factor, ne: laptop }
  value: 0.73
  low: 0.64
  high: 0.80
  spread: p10-p90
  rows: 12
  basis: derived
```

- *`exists`, and why it is not optional.* Fire does not search past a row that applies and cannot be used: it
  answers `BANDWIDTH_UNKNOWN` (Fire's D-F06-17). Without the term the row would apply to every card and silence the
  size groups. With it, the row applies only where the fact is there; on a Fire that has no lookup the fact is
  never there, the term does not hold, and the size groups answer. So the row is safe for a Fire without
  `R-K14-3`.
- *No backend named.* No shared file records the backend it ran on, so the row cannot be laid on one. It is a
  fraction of a physical limit, applied to every backend as a proposal, as the mixture-of-experts factor is; the
  note says so. The size groups and the per-vendor Vulkan rows stay, after it, for a card the table does not hold.
- *Not on a laptop.* The fourth term keeps the row to what it is derived on: the twelve are desktop and
  workstation cards. It is stated on the row and not left to the table, so that a laptop row of an NVIDIA or AMD
  part does not inherit a constant nobody derived for it. A machine that states no form factor does not get the
  row either (an absent fact makes its term not hold) and falls to the groups.
- *The twelve cards' rated figures* are the makers' (read 2026-11-20): each is a row of the table, and the
  fraction is derived with those figures.
- *What it does not fix.* A file under about 3.5 GB (§4), a laptop part (D-K14-12), and the quantisation: the
  constant is a four-bit constant (one 16-bit build read 1.5 times the four-bit rate on one card).

**What the table holds** (100 rows, 150 device ids; every page read 2026-11-20):

| Maker | Covered | From | Owed |
|---|---|---|---|
| NVIDIA | GeForce RTX 50 series, desktop (7 names) | the maker's comparison page prints the bandwidth | cards sold in one market only; a name the page does not list yet |
| NVIDIA | GeForce RTX 40 and RTX 30 series, desktop (9 and 10 names) | bus width: the maker's comparison page; data rate: a board maker's page of a card of each name | the RTX 3050 with 4 GB, the RTX 3070 with GDDR6X and other variants the page does not list |
| NVIDIA | GeForce RTX 20 series and GTX 16 series, desktop (7 and 5 names) | bus width: the maker's comparison page; data rate and bandwidth: a board maker's page | the GTX 1650 (D-K14-24); the GTX 10 series and older, which the page gives no memory for |
| NVIDIA | RTX PRO Blackwell desktop workstation cards (7 names) | the maker's page of each prints the bandwidth | every other workstation card |
| NVIDIA | GeForce RTX 50 series laptop parts (6 names); professional laptop parts of the RTX PRO Blackwell and RTX Ada generations (13 names): spec K15, D-K15-15 | the maker's page of the series, and its comparison page of professional laptop parts, print the bandwidth | **every other laptop part** (D-K14-12; K15 §6 says of each family what the maker prints and why it is not enough) |
| AMD | Radeon RX 9000, 7000 and 6000 series, desktop (25 names in 18 rows, one of them shared with the Radeon PRO W7600) | the maker's page of each prints the bandwidth | the RX 9060 (its device id is not in the PCI ID repository); the second id of the RX 6900 XT; the RX 7400 and below; **every laptop part**; other workstation cards |
| Intel | Arc A-series and B-series, desktop (8 rows); Arc A-series laptop parts (7) | the maker's specification page of each prints the bandwidth | Arc Pro cards. No prior reads the Intel rows: the fraction is derived on NVIDIA and AMD cards |

The table's header says the same and is kept true with each change (`classes/README.md`).

| Id | Request | Blocks |
|---|---|---|
| `R-K14-3` | **The lookup.** After the class rules have chosen the best device, find the row of `index/classes.json` `cards` whose `pci.vendor_id` is the device's, whose `pci.device_ids` hold the device's id, whose `vram_gib`, if it states one, holds the device's total memory in GiB (at least `min`, below `max`), and whose `form` fits the machine (a `laptop` row only where `power.form_factor` is `laptop`; a row of another form never there); state its `rated_bandwidth_gbps` as `summary.best_device_rated_bandwidth_gbps`, with the row as its source. No row: no fact. The lookup reads those four members and the figure; a row's other members are kept and not typed closed (`memory.type` will gain values). Nothing else changes: the estimator already multiplies a `bandwidth_fraction` by the fact its row names | using the table at all |
| `R-K14-8` | **A finer id of a card as a probed fact**, most likely the PCI revision id (`gpus[].pci.revision_id`): parts that share a device id and a memory size may differ by it. Not verified here: no source that maps a revision to a part was read, and it has to be before this is built. With it the five rows of D-K14-24 can each become one row per part | exact figures on those five rows; nothing else |

*What Fire's lookup must know of the table* (Fire's F03, D-F03-49): a row's `pci.device_ids` is a list, and a
`laptop` row answers only on a laptop while no other row answers there. Where two rows answer, Fire states no
fact and warns; `kb validate` refuses such a table before it ships. The row's schema is closed and states no
`amd_gfx`: the member Fire's same decision reads for `R-K11-7` is added with the rows that state it.

## 4. A fixed cost per token

The estimate is bytes read per token over a bandwidth, and has no term that does not shrink with the file. Seven
machines with enough shared rows each fit `time per token = a + bytes / B` to 2 to 8 per cent at the median, with
`a` from 0.45 to 4.3 ms, median 2.2. Beside the same machine's rows near the file the prior table was derived
from (3.82 GB), a four-bit dense file of 1 to 2 GB reached 0.72 of the bandwidth and one of 2 to 3.5 GB 0.82
(250 rows). That is why a small file, and a mixture of experts, is predicted too fast.

**D-K14-15 — The coefficient is `token_overhead_ms`**, with `reference_gb` and `max_share` on its row. The
bandwidth rows were all derived at one file size, so each already holds the fixed cost at that size. The term
is therefore written as a correction around that size, and no bandwidth row has to be derived again:

```text
t_token = A / B + c × (1 − A / A_ref)
A      the bytes one token reads (Fire's D-F06-15)        A_ref = reference_gb
B      the achieved bandwidth
c      min(the row's value, max_share × A_ref / B), in seconds
```

At the reference size the estimate is what it is without the term; below it a token costs more than its bytes,
above it less. `max_share` caps the fixed cost at a share of the reference file's own token time: a pooled figure laid
on a fast card could otherwise exceed the whole time that card needs. Among the seven machines the largest share
is 0.26; the proposal is 0.3. The range is the widest of the two ends of the coefficient.

The row to come (`rows` counts machines):

```yaml
- id: prior.token-overhead
  coefficient: token_overhead_ms
  reference_gb: 3.82
  max_share: 0.3
  value: 2.2
  low: 0.45
  high: 4.3
  spread: range
  rows: 7
  basis: derived
```

**D-K14-16 — The schema states the word before the table holds a row of it.** Fire reads a prior's
`coefficient` as a closed list, so a row with a word it does not know would make the whole table unreadable to
it. The schema's list states `token_overhead_ms` (and the two fields); the row is added only for a Fire that
answers `R-K14-4` (DECISIONS.md K-45, K-52), and the table holds none yet.
*The value is weak and the form is not:* the fixed cost follows the host processor more than the card (two cards
on one processor: 1.8 and 2.3 ms), and for a server that times the whole request it also holds the prompt's time.

`result-priors.schema.json` knows `token_overhead_ms`, asks a row of it for `reference_gb` (GB, a thousand
million bytes) and `max_share` (above nought and below one), and refuses either member on a row of another
coefficient. `kb validate` warns of a row of it (`C01_PRIOR_OVERHEAD`): the word is the one thing in the table
that a Fire from before it cannot pass over. Fire takes `R-K14-4` with this formula (Fire's F06, D-F06-92),
reads `reference_gb` as GB, and does not apply a row whose `max_share` is outside those bounds.

| Id | Request | Blocks |
|---|---|---|
| `R-K14-4` | **The second term of D-K14-15**, for a model held whole in one pool; `token_overhead_ms`, `reference_gb` and `max_share` in the prior's type. A split between a card and system memory is left as it is | the row `prior.token-overhead`; with it `prior.moe.factor` is 0.78 (D-K14-17) |

## 5. Rows derived from the open rows

Each cites the listed source (D-K14-1) and states its count; a count is machines, one vote each, as K09 counts.

**D-K14-17 — Mixture of experts.** In Fire's formula without the fixed-cost term, the factor the rows imply is
lower than 0.78 and differs by model, most of it the fixed cost of §4 weighing on a model that reads 0.6 to 3 GB
per token. Against a dense read of the same bytes on the same machine, nine of fourteen families sit at 0.69 to
0.84, which is 0.78: that figure is right for the cost of scattered reads alone, and is derived on the one
machine whose fixed cost is smallest. While the table holds no `prior.token-overhead` row:

| Row | Key | Value | Evidence |
|---|---|---|---|
| `prior.moe.gpt-oss-20b.factor` | `plan.model` | 0.62, range 0.50 to 0.65 | 8 machines, 11 rows |
| `prior.moe.qwen3-6-35b-a3b.factor` | `plan.model` | 0.52, range 0.46 to 0.63 | 3 machines, 11 rows of that family and its tunes |
| `prior.moe.gemma-4-26b-a4b.factor` | `plan.model` | 0.76, range 0.51 to 0.77 | 3 machines, 5 rows that read at the plain rate (§8) |
| `prior.moe.factor` (every other) | `plan.size_class` | 0.57, p10 to p90 0.41 to 0.72 | 37 votes of a machine and a family |

The three rows stand before the general one. A row keyed by model needs no change in Fire: `plan.model` is a
fact of a candidate. With the row `prior.token-overhead` (`R-K14-4`) the general row is 0.78 and the three are
derived again against a same-size dense read.

**D-K14-18 — The NVIDIA machine whose card shares system memory** has a row of its own. One shared machine of
that kind (16 rows near the reference size) read 208 GB/s, and the bench the engine publishes for that machine,
which the mixture-of-experts factor cites as well, gives 217: `prior.nvidia-shared.achieved`, `achieved_gbps`,
pool `unified`, CUDA, where the class rules chose an NVIDIA device that shares system memory (the `integrated` or
the `unified` rule). Two rows gave 212 (208 to 217); with the owners' runs of D-K14-25 it is 213 (208 to 226),
four rows.

**D-K14-19 — Apple rows.** Eight shared machines read 1.09 times the value their chip's row has without them, at
the median (0.96 to 1.18), and no chip contradicts its row. Each shared machine is pooled as one more row of
its chip:

| Row | Value [range], rows |
|---|---|
| `prior.apple.m2-pro.achieved` | 153 [145–198], 3 rows |
| `prior.apple.m3-pro.achieved` | 118 [112–157], 4 rows |
| `prior.apple.m4.achieved` | 98 [92–123], 3 rows |
| `prior.apple.m4-pro.achieved` | 203 [190–259], 3 rows |
| `prior.apple.m5-pro.achieved` | 265 [254–283], 3 rows |

`prior.apple.m5-max.achieved` keeps its one row (one shared machine read 400 against 401). No other chip has a
usable shared row.

**D-K14-20 — What is not derived, and why.** An AMD card on the vendor's own backend (three machines, the backend
inferred, not recorded); a processor's share of measured bandwidth (no shared file carries a measured bandwidth:
against the platform's *rated* figure twelve machines sit at 0.50, 0.27 to 0.85, which the note of
`prior.ram-cpu.fraction` says); a laptop card; anything about prompt processing, depth or another model type.
Nothing here is `measured`.

**D-K14-25 — Two machine kinds with one large shared memory, from their owners' runs** (2026-12-13). Under the
three published tables people post their own runs of the same 3.56 GiB file, with the backend, the build and the
device the engine saw. That is what the shared files of D-K14-17 to D-K14-20 lacked, so these rows name a backend.
A run counts when it names its build, says flash attention was on, as the tables' do, and when the device line and the
backend are this machine's own. An owner has one vote, the median of their runs on that backend; the row is the median of the
votes, and its range the lowest and the highest.

AMD Ryzen AI Max, Vulkan: `prior.amd-ryzen-ai-max-vulkan.achieved` 201 (186 to 209) and `.pp` 1,208 (951 to 1,394).

| Tokens per second | GB/s | Prompt, tokens per second | Runs |
|---|---|---|---|
| 48.62 | 186 | 1,138 | [1](https://github.com/ggml-org/llama.cpp/discussions/10879#discussioncomment-14130537) |
| 51.71 | 198 | 951 | [1](https://github.com/ggml-org/llama.cpp/discussions/10879#discussioncomment-14366456) |
| 52.36 | 200 | 1,275 | [1](https://github.com/ggml-org/llama.cpp/discussions/10879#discussioncomment-14768745) |
| 53.00 | 202 | 1,357 | [1](https://github.com/ggml-org/llama.cpp/discussions/10879#discussioncomment-14467315) |
| 53.88 | 206 | 1,394 | [1](https://github.com/ggml-org/llama.cpp/discussions/10879#discussioncomment-14950915), [2](https://github.com/ggml-org/llama.cpp/discussions/10879#discussioncomment-18711544) |
| 54.69 | 209 | 1,141 | [1](https://github.com/ggml-org/llama.cpp/discussions/10879#discussioncomment-14767089), [2](https://github.com/ggml-org/llama.cpp/discussions/10879#discussioncomment-15006740), [3](https://github.com/ggml-org/llama.cpp/discussions/10879#discussioncomment-15089606), [4](https://github.com/ggml-org/llama.cpp/discussions/10879#discussioncomment-15234450) |

AMD Ryzen AI Max, ROCm: `prior.amd-ryzen-ai-max-rocm.achieved` 192 (188 to 195) and `.pp` 1,119 (554 to 1,476).

| Tokens per second | GB/s | Prompt, tokens per second | Runs |
|---|---|---|---|
| 49.10 | 188 | 1,144 | [1](https://github.com/ggml-org/llama.cpp/discussions/15021#discussioncomment-17979194) |
| 49.13 | 188 | 665 | [1](https://github.com/ggml-org/llama.cpp/discussions/15021#discussioncomment-14482499), [2](https://github.com/ggml-org/llama.cpp/discussions/15021#discussioncomment-14492991) |
| 49.50 | 189 | 1,223 | [1](https://github.com/ggml-org/llama.cpp/discussions/15021#discussioncomment-16436823) |
| 49.87 | 191 | 1,004 | [1](https://github.com/ggml-org/llama.cpp/discussions/15021#discussioncomment-14671120) |
| 50.30 | 192 | 999 | [1](https://github.com/ggml-org/llama.cpp/discussions/15021#discussioncomment-15304050) |
| 50.35 | 192 | 1,476 | [1](https://github.com/ggml-org/llama.cpp/discussions/15021#discussioncomment-15257105), [2](https://github.com/ggml-org/llama.cpp/discussions/15021#discussioncomment-15926380) |
| 50.58 | 193 | 1,295 | [1](https://github.com/ggml-org/llama.cpp/discussions/15021#discussioncomment-15089622), [2](https://github.com/ggml-org/llama.cpp/discussions/15021#discussioncomment-15234500) |
| 50.75 | 194 | 1,119 | [1](https://github.com/ggml-org/llama.cpp/discussions/10879#discussioncomment-14977811), [2](https://github.com/ggml-org/llama.cpp/discussions/10879#discussioncomment-18711544) |
| 50.95 | 195 | 554 | [1](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-15671492) |

NVIDIA GB10, CUDA: these three and the shared machine of D-K14-18 make `prior.nvidia-shared.achieved`;
`prior.nvidia-shared.pp` is 3,921 (3,661 to 3,955).

| Tokens per second | GB/s | Prompt, tokens per second | Runs |
|---|---|---|---|
| 54.91 | 210 | 3,921 | [1](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-16376369) |
| 56.74 | 217 | 3,661 | [1](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-14687095) |
| 59.05 | 226 | 3,955 | [1](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-15827423), [2](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-16376603), [3](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-16378182) |

- **The AMD chip is recognised by its PCI device id, `1586`, and at least eight cores.** The same id is on a part with
  six cores, the Ryzen AI Max PRO 380, whose maker states a 128-bit bus where the others have 256
  ([its page](https://www.amd.com/en/products/processors/laptop/ryzen-pro/ai-max-pro-300-series/amd-ryzen-ai-max-pro-380.html)):
  these figures are above what its memory is rated for, so no row answers for it.
- **They stand before `prior.integrated-vulkan.fraction`**, which takes the processor's measured bandwidth as it is. On
  this chip the graphics read nearly twice that (one owner ran the file on both, [53.4 tokens per second against
  29.3](https://github.com/ggml-org/llama.cpp/discussions/10879#discussioncomment-14950915)), and without a full probe the old row gave no
  estimate at all.
- **What the votes have in common:** the part with 40 graphics cores, and Linux. The rows answer for the part with 32
  and for Windows too. The memory is the same there; a prompt is read more slowly with fewer cores. One vote of the
  ROCm table is a laptop held to 70 W; without it the medians are 192 and 1,061.
- **The GB10's prompt row is for its device id, `2e12`; its bandwidth row is for every NVIDIA machine of the kind**, as
  before. A Jetson AGX Thor posted there reads [206 GB/s and 1,762](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-15264717)
  tokens per second of prompt, an AGX Orin [137 and 1,172](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-14910965).
- **Before Fire D-F02-85 no Linux GB10 reaches its rows**, by reading the code: the probe does not say that the card shares
  the memory, so the class rules plan the machine on its processor. Nothing here could be tried on one.
- **Left out:** runs that do not say whether flash attention was on; one owner's
  [Vulkan run](https://github.com/ggml-org/llama.cpp/discussions/10879#discussioncomment-13459475), which names no device, and their
  [ROCm run](https://github.com/ggml-org/llama.cpp/discussions/10879#discussioncomment-13461427), which names no build; and another owner's two runs at
  171 and 176 tokens per second, which list this chip's graphics but ran on another card of the same machine.
- **Set against other files.** Four dense models of 14 to 43 GB on one such machine read 199 to 222 GB/s with
  Vulkan (the rows `pub.*.ryzen-ai-max-395.*` under `results/published/amd/`), so the small file does not flatter this chip.
- **A prompt on the GB10 is the engine's figure.** The votes are llama.cpp's. For a dense 27B model on one GB10, at a
  depth of 8,000, others published 1,418 to 1,969 tokens per second with TensorFold and with vLLM, where this row comes
  to about 850. One coefficient serves every engine, and the lower figure is the safe one.

**D-K14-26 — How fast two cards read a prompt** (2026-12-13). The rows by memory size hold cards of many years, and a
prompt is read at the pace of the card's own cores, so for the newest card of a group they are far too low. The same
rule of one vote an owner, with runs on one card only, gives `prior.nvidia-rtx-5090.pp` 15,632 (14,932 to 16,195), where
the group's row says 6,457, and `prior.nvidia-rtx-pro-6000.pp` 13,933 (12,232 to 16,636), where it says 11,263. Both stand
before the groups.

| Card | Prompt, tokens per second | Runs |
|---|---|---|
| RTX 5090 | 14,932 | [1](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-13965500), [2](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-13968120) |
| RTX 5090 | 15,506 | [1](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-15209171) |
| RTX 5090 | 15,759 | [1](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-14761847), [2](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-14901568), [3](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-14905268), [4](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-14905345), [5](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-14911245), [6](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-15160999) |
| RTX 5090 | 16,195 | [1](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-14525481) |
| RTX PRO 6000 Max-Q | 12,232 | [1](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-15568954) |
| RTX PRO 6000 Max-Q | 13,404 | [1](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-16854411) |
| RTX PRO 6000 Max-Q | 14,463 | [1](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-17259436) |
| RTX PRO 6000 Workstation | 16,636 | [1](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-14075193), [2](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-14323205) |

- **Left out:** [one owner's run](https://github.com/ggml-org/llama.cpp/discussions/15013#discussioncomment-16420189) spread over four cards.
- *Not derived: generation on these cards.* The same runs read 0.62 of the RTX 5090's rated bandwidth, 0.61 of the
  RTX PRO 6000's and 0.70 of the RTX 3090's, where `prior.card.rated.fraction` says 0.73. But a file of 3.8 GB is read
  in three thousandths of a second there, and what a token costs besides weighs most on it. A 27B model of 21.3 GiB on
  an RTX 5090 reads [0.70 of rated](../../results/published/nvidia/2026-12.jsonl) (`pub.qwen3.8-27b.rtx5090.vllm.202`). A row from the small file
  would be right for models nobody buys these cards for and too low for the others. It waits for a term for the fixed
  cost of a token.
- *Nor the Apple M4 Max:* the new figures are one author's, 257 to 372 GB/s beside its row's 267 to 423.

## 6. Memory a firmware setting hides, and how full a plan is

**D-K14-21 — The class article says how the hidden part is found; it does not claim it is.** On a large-memory
APU a firmware setting can give part of the installed memory to the graphics processor before the system starts;
the system then reports less memory than is installed, and the driver reports a card memory that is that part
and not what the machine can give. `class.unified-apu` states the two readings that show it — the sum of the
installed modules against what the system reports, and the card's own memory figure — and that neither is
confirmed on a machine of ours.

The article's Limits section says it, with a source for each sentence: the maker's own account of the firmware
setting and of its default on a 128 GB machine; the maker's advice for compute on Linux, where the driver maps
system memory on demand up to about half of it by default; the system's own documentation that installed
memory is read from the firmware's tables and may exceed what the system reports; and the two drivers'
documentation of a card's dedicated and shared memory figures. The article names no setting, no menu and no
command, and says that nothing is confirmed on a machine.

| Id | Request | Blocks |
|---|---|---|
| `R-K14-5` | **Two facts from the probe**: `memory.installed_bytes`, the sum of the installed modules as the firmware's tables state them; and, derived, `memory.firmware_reserved_bytes`, installed less what the system reports. A class rule can then give the pool of such a machine as installed memory less the system's share | a class rule for the real pool; one machine of this kind to prove it |

**D-K14-22 — The label is policy data.** `policy/thresholds.yaml` states `fill_labels`: an ordered list of
`{ id, below }` over the share of a device's usable memory a plan fills, the last without `below`. The values
are a proposal: `room` below 0.70, `snug` below 0.90, `tight` from there. The words a user reads are Fire's;
the thresholds are here. *Why these:* usable memory is what is left after the class rule's and the policy's
margins, so a plan may fill all of it; under 0.70 a context twice as long usually still fits, and above 0.90 a
change the user did not ask for (a longer context, a second slot) does not. Nothing is measured.

`fill_labels` is a list and carries no `basis` or `note`: Fire reads it as a list (Fire's F06, D-F06-94), and
the two words would need a second key beside it. The comment above the list says that it is a proposal, as the
comments of `headroom` and `re_estimate_margin_percent` do for theirs. `below` is a share, above nought and at
most one; `kb validate` holds the list to its order (`C01_FILL_LABELS`): every entry but the last states
`below`, each higher than the one before, and the last states none.

| Id | Request | Blocks |
|---|---|---|
| `R-K14-6` | **Show the label**: per device of a plan, planned bytes over usable bytes, and the first `fill_labels` entry it is below. Fire reads the thresholds file with members it does not know kept, so the key is safe for a Fire that does not show it | the label on a plan |

## 7. whisper.cpp on Windows beside a card it has no build for

Upstream publishes one card build of the pinned release for Windows: CUDA 12.4, for NVIDIA compute capability
5.0 up to and not including 12.0. The processor variants ask for the processor to be the best device, so a
Windows machine whose best device is an AMD or Intel card, or an NVIDIA card of the newest capability, has no
speech-to-text candidate at all.

The release's asset list (read 2026-11-20) holds more card builds than the one pinned: CUDA 11.8 for x86-64, and
CUDA 13.4 and an OpenCL build for Adreno graphics, both for 64-bit ARM. None serves an AMD or Intel card or an
NVIDIA card of capability 12 on x86-64, and none is pinned for 64-bit ARM, so the finding holds for both
architectures.

**D-K14-23 — The processor build is offered there, and says it runs on the processor.** Two variants per
architecture, `windows-x64-cpu-beside-card` and `windows-arm64-cpu-beside-card`, each with the twin that
installs the Visual C++ runtime first: Windows, the best device not the processor, and not the conditions of
the CUDA variant. `backend: cpu`, which is what Fire shows and what selects the processor's prior. Below the
CUDA variant's priority, though the two never match one machine. The article says it.

The four variants are in `engines/whisper-cpp/recipes/install.yaml`, priorities 60 and 61 (the processor
variants are 50 and 51, the CUDA ones 70 and 71). On x86-64 the complement of the CUDA variant is written as
`not` over its five card terms, word for word: Fire reads `all` of a false term and an unknown one as false, so
on an AMD or Intel card the `not` holds whatever an NVIDIA fact would say; on a machine where one of those
terms cannot be answered and none is false, neither variant matches. 64-bit ARM has no pinned card build and
needs no `not`. The two `-vcrt` twins are S3, with the installer, the arguments, the reason and the "not
undone" of the recipe's three other such variants; a change that adds one carries the `raises privilege`
label. They are offered because a machine of this kind without the runtime otherwise gets a server that cannot
start, and each has its S1 twin one priority below for every machine that has the runtime.

| Id | Request | Blocks |
|---|---|---|
| `R-K14-7` | **A candidate whose install variant states `backend: cpu` is planned in system memory**, also where the class rules chose a card as the best device, and shown as running on the processor | a true memory plan for that candidate |

## 7a. GPU inference on a GB10 through Vulkan

**D-K14-27** (2026-12-20, Fire KR-FPROBE-10). The GB10 shares the machine's memory.
Its existing CUDA estimates cannot describe the Vulkan build used with the original driver.
Both new estimates require NVIDIA device `2e12`, a shared pool and the Vulkan backend.
The reserve still comes from `gb10-shared`. Discrete cards and other shared chips keep
their previous estimates.

The [Vulkan reference results](https://github.com/ggml-org/llama.cpp/discussions/10879)
were read on 20 December 2026. One GB10 on build `657e011` ran the 3.82 GB reference
file with flash attention on and off. Count one contributor. Use the enabled result
as the estimate and the two settings for the range. For generation, multiply the
file size by 60.39 and 58.51 tokens per second and round to 231 and 224 GB/s.
For prompt processing round 3321.91 and 2789.51 tokens per second to 3322 and 2790.
These are derived figures for planning. Neither counts as a verified installation
or a measurement by Fire.

## 8. An open question: faster than one read per token

Nine shared rows on six machines, of three model families whose publishers ship builds with a second prediction
head, imply more bytes per second than the machine's memory is rated to move: 1.3 to 3 times the plain rate, on
some servers and not on others. Two of the families are in this catalogue. The sentence the estimate is built on,
that every token passes through the weights once, is then no upper bound for them, and
`guide.speed-physics`'s check would refuse a true figure. **Not modelled here.** What decides it is one run of
ours of such a model on the pinned build; without it the three models' rows above are those that read at the
plain rate.

## 9. Order across the two repositories

| What a release carries | What a Fire that does not know it does | So |
|---|---|---|
| `source_refs` on a compiled prior; `fill_labels` in the thresholds; `cards` in the classes index | a member it does not know is kept or ignored | safe for any Fire |
| a fact name it does not know in a `when` or an `of` | a fact path is checked for its shape only, and a fact that is absent makes its term not hold | safe behind `exists` (D-K14-14) |
| rows keyed by `plan.model`; other values | read by every Fire | changes estimates at once |
| a word it does not know in `coefficient` | a closed list: the whole table is unreadable | the schema only; the row for a Fire that answers `R-K14-4` |
| one more install variant of an engine | read by every Fire | safe for any Fire |

The check that proves it is a release compiled from the tree, read by a Fire binary, with no `RECIPE_INVALID`
(CONTRIBUTING.md, "The two repositories: Fire reads it first"; DECISIONS.md K-52).

## 10. Not proved on hardware

The exception and the bundle scan are proven by fixtures and by this repository's own validation. Every figure
of §3 to §5 is arithmetic over rows other people measured, on machines this project has not seen; the backend of
every one of those rows is unknown, but for the runs of D-K14-25 and D-K14-26, which state it. The rated figures are the makers', read on their pages and not measured;
no row of the cards table has met a machine, so that the probe's ids and memory sizes select the row the table
means is proven on fixtures only, and waits for a machine with a card. Nothing of §6 and §7 has run: a
large-memory APU, a Windows machine with an AMD or Intel card, and one with an NVIDIA card of capability 12
each wait for a test machine.

## 11. What Fire built

Fire has built seven of the eight requests, and keeps a copy of this repository's `result-priors`, `class-cards`
and `policy-thresholds` schemas that it compares on every run.

| Id | State in Fire | How Fire reads it |
|---|---|---|
| `R-K14-1` | built (Fire's F06 D-F06-93, F13 D-F13-98) | a speed's basis names each row's kind with its `rows`; the plan, the terminal and the page say "derived from open community measurements" for `open-community-data`, and nothing for a kind they have no words for; no address anywhere |
| `R-K14-2` | built (Fire's F03 D-F03-48) | `source_refs` typed; `kind` read as a word, so a kind Fire does not know is kept and never makes the table unreadable |
| `R-K14-3` | built (Fire's F03 D-F03-49) | as the request states it, the list of device ids and `form` included; two rows that answer state no fact and warn `KB_CARD_ROWS_OVERLAP`; a machine whose form factor is not known is taken for no laptop and warns `KB_FORM_FACTOR_UNKNOWN` |
| `R-K14-4` | built (Fire's F06 D-F06-92) | for a model held whole in one pool; a row whose `max_share` is not above nought and below one, or that states no `reference_gb`, is not applied (`OVERHEAD_ROW_UNUSABLE`). The row `prior.token-overhead` is not in the table yet (D-K14-16) |
| `R-K14-5` | built (Fire's F02 D-F02-77, §14) | its facts as Fire's F02 §14 states them (`KR-FPROBE-1`) |
| `R-K14-6` | built (Fire's F06 D-F06-94, F13 D-F13-98) | the share is what is held on the device — the plan's and what the plan's earlier slots hold there — over the usable bytes; the words are Fire's: *room to spare*, *snug*, *tight* |
| `R-K14-7` | built (Fire's F06 D-F06-95) | a `cpu` candidate is planned on the class rules' own path for their fallback device — main memory, the processor's margin and prior — and the plan says it runs on the processor (`RUNS_ON_PROCESSOR`) |
| `R-K14-8` | not built: it waits for a source that maps a revision to a part | |
