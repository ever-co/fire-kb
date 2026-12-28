# DECISIONS.md — why the knowledge base is shaped the way it is

A register of decisions about **content**: what the rules say, what a boundary rests on and what
was rejected. Each entry states a rule and its reason, and stands here because a reader would
otherwise have to guess it, or would be tempted to undo it. Decisions about the tools live in
[tools/DECISIONS.md](tools/DECISIONS.md). Entries keep their numbers: other files of this
repository and the Fire repository cite them by id.

## K-01 — Which device is best is knowledge, not a probed fact

`classes/rules.yaml` reads `summary.best_device_id` in almost every family rule and `gpus[best]`
throughout. Fire's probe deliberately does not decide which device that is, and Fire's client says
the same: *which card is best is the probe's and the class rules' business, not this crate's*.
Both are right to refuse, so the rule is here.

Preferring a card with memory of its own over a slice of system RAM, or the one with the most free
memory, is a judgement. It changes with hardware, it is wrong on some machines, and it is exactly
the kind of thing that must be correctable without shipping a new Fire. So it is a signed rule set
like the family rules, in a `best_device` section evaluated before everything else.

### The rule language

The section is a `fallback` device id and an ordered list of `prefer` rules, each with a `when`
predicate and a `rank_by`. Each rule is tried against each card, in the probe's order; the first
rule that claims any card wins; `rank_by` chooses between the cards that rule claimed; a card no
rule claims is not usable, and when none is claimed the answer is `fallback`, which is `cpu`.

Two forms are not in the predicate grammar, and both are there because **choosing** is not
**testing**:

- **`gpus[candidate]`** names the one card a rule is being evaluated against. A predicate tests a
  condition over the whole profile and has no way to say which of several cards it means, and
  `gpus[best]` cannot be used because it is the answer this section computes. Check 4 refuses it
  anywhere but under `best_device` (`C04_CANDIDATE_OUTSIDE_BEST_DEVICE`).
- **`rank_by: {fact, order}`** orders the cards a rule claimed. A predicate answers yes or no, so it
  cannot separate two cards that both answer yes. Its fact must be numeric, which check 4 enforces
  as it does for `value.from`.

Nothing else is added. `when` is an ordinary predicate, and every boundary is a plain number in the
file. Rejected alternatives: a dedicated mini-language of kinds and tie-breaks (further from the
vocabulary, and a second thing to learn); a `gte` that compares two fact paths, which would let a
rule say *the card's pool is larger than system memory* (a real change to the grammar, for one
rule); and letting the probe decide, which would put a size threshold in Fire's Rust code, which
Fire's D-F03-31 forbids.

### The rules ask about size, not about kind

The obvious rules key on `gpus[candidate].kind`. They would not fire. On Windows the display
interface cannot tell a card with memory of its own from processor graphics that reserve a small
carve-out, so the probe honestly reports `unknown` for every adapter an NVIDIA library did not
describe; one Intel desktop reports `kind: unknown`, 32 MiB dedicated and a 1.72 GiB shared pool.
The probe is right to refuse to guess — the distinction it would need is a size threshold, and
that belongs here.

So the rules test `vram_total_bytes` and `shared_memory_bytes`, which every platform reports, and
use `kind` only to rule a card out where the platform does know it. The same reasoning is why
`usable_model_memory`, `families` and the `vgpu` tag key on `summary.best_device_rule` — the id of
the rule that claimed the card — instead of asking `kind` again. One place decides what counts as a
card and what counts as processor graphics.

### The two boundaries, and how weak they are

Both are proposals, like every other number in the file.

- **2 GiB of dedicated memory** separates a card from a carve-out. Processor graphics reserve tens of
  megabytes; the smallest discrete cards still sold carry 2 GiB. It is also the floor below which
  such a card holds nothing useful, because `policy/thresholds.yaml` keeps `headroom.vram_gib` of
  1 GiB free on every device. Weakness: a board configured in firmware to carve a large unified
  aperture out of system RAM is read as a card.
- **8 GiB of shared pool** is where processor graphics are worth using. The `integrated-shared` rule
  holds the larger of 4 GiB and 15 per cent back for the desktop, so 8 GiB is the smallest pool that
  leaves the model as much as the margin took. Below it the processor has the whole of system RAM.
  Weakness: this is the number that decides whether a machine with a small shared pool is `cpu` or
  a GPU family, and nothing has measured it. It is the first boundary results should move.

  It is checked the one way a boundary can be checked without hardware: by moving it. On the Intel
  desktop above — a 1.72 GiB pool beside 15 GiB of available RAM — the rules as written give
  `cpu.s` with 11.16 GiB of usable model memory. Lowering this line to 1 GiB, so that the rules do
  claim the graphics, gives `intel-gpu.xs` with **0.00 GiB**: the `integrated-shared` rule's own
  margin is larger than the whole pool. A class that can hold nothing is the wrong answer, and the
  arithmetic says so without anyone having to benchmark the card. That is evidence for the
  direction of the boundary, not for 8 GiB rather than 6 or 12.

## K-02 — What the rule language still cannot say

Stated so that the next reader does not spend an afternoon finding out:

- **`hybrid-graphics` cannot hold where the platform does not label its adapters.** The tag asks for
  one `integrated` and one `discrete` card among `gpus[any]`. Saying it by size instead would need a
  term that compares one adapter with another, and a term compares a fact with a literal. The tag is
  left as it is rather than quietly weakened.
- **No rule can count devices.** `multi-gpu` and `mixed-vendor` are in the intended taxonomy and
  cannot be written: `gpus[any]` and `gpus[all]` quantify, they do not count, and the fact table has
  no fact that carries the number of cards. The way out is a fact rather than a new operator —
  Fire's machine profile reserves `summary.gpu_count` and `summary.gpu_vendors` for this, and
  publishing them needs no judgement, only the array that is already there. With them both tags
  become ordinary terms.
- **A margin cannot be read from another file.** `policy/thresholds.yaml` holds `headroom.vram_gib`
  and the `discrete-gpu` rule's 0.5 GiB is chosen to sit under it, but the rule restates the number
  rather than referring to it, so the two can drift.

## K-03 — Facts are named where the probe reports them

`machine-profile.schema.json` is the provisional table check 4 lints every `fact:` path against. Its
names are the probe's, because a fact path that no profile can answer is a rule that silently never
fires (K-22 holds the whole table to the probe as built):

- The node count is `cpu.numa_nodes`, and the `numa` tag reads it: the probe reports it beside the
  rest of the processor topology. There is no `memory.numa_nodes`, which nothing in the probe fills
  (K-22).
- A card's `kind` may be `unknown`, which is what the probe reports when the platform cannot tell.
- `isa` is the probe's own flag names. It reports each AVX-512 and AMX subset separately rather than
  one coarse flag, so the `avx512` and `amx` tags ask for the foundation flag of each — `avx512f`
  and `amx_tile`. Which flag means *this machine has AVX-512 at all* is a judgement, and it is
  written here rather than in the adapter that reads the profile.

## K-04 — The first catalogue: whose builds are pinned

The first catalogue is ten text models in five families, on 31 pins. Every size and digest is
written by a script from the model host's API records (`size` and the LFS `sha256`, asked with
`blobs=true`) at the commit the API reported (read 2026-11-13); none is typed and no file is
downloaded for it.

- **One publisher per model, where one publisher offers the whole ladder.** The Qwen families have
  no GGUF from their own publisher. The engine maintainers publish conversions of three of the six
  Qwen models, with two rungs each, and their four-bit files are markedly larger than the community
  quantiser's (19.4 GB against 16.6 GB for the 27B model). Mixing the two would give a ladder that
  does not fall monotonically in size, so each Qwen model takes all its rungs from the one
  community publisher and says `trust: community`.
- **The publisher's own build where it exists.** Gemma 4's four-bit builds are Google's own files;
  gpt-oss has no GGUF from its publisher, so its one build is the engine maintainers' conversion.
- **The four-bit build of Qwen3.5 4B is the brain's pin**, `qwen3-5-4b.gguf.q4-k-m`, not a second
  pin of the same file. A pin is a file; two ids for one file would make the store hold it twice.
- **`QAT-Q4_0` is this project's label.** The publisher's four-bit-trained file is stored in the
  engine's plain `Q4_0` type, which a plain conversion of ordinary weights also carries. The prefix
  keeps a build trained for four bits apart from one merely rounded to them.
- **Labels are the publishers' otherwise**, including the `UD-` prefix of one publisher's mixed
  builds. Normalising them away would make an entry disagree with the file it names.

## K-05 — Which numbers in a model entry are published and which are computed

Published, read from the publisher's configuration, card or the host's API at a fixed revision:
layer counts and kinds, heads, head widths, windows, vocabulary, context limits, expert counts,
licence, gating, file sizes, digests, and parameter counts.

Published as well: `quality`. A score is the publisher's own figure on the one benchmark per task
that the publishers report (K-23). A cited public index is used where one states a score: the one
index consulted (read 2026-11-13) does for two of the ten models, and those two rows stand after
the publishers' rows, where a ranker that reads the first row per task does not read them.

Computed here, and to be read as such:

- **`state_bytes_per_seq`** of a linear-attention group: value heads x key width x value width x
  4 bytes x layers, from the configuration (the state is 32-bit by the configuration's own field).
  The short convolution state, a few per cent, is left out. No engine log has confirmed it. It is a
  total for the group, as in the design's example, not a figure per layer.
- **`bpw`**: file bytes x 8 over the parameter count in that file's own metadata as the host
  reports it. It is higher than the nominal figure for the label because some tensors, the large
  vocabulary table above all, are kept at more bits.
- **`params`**: for dense models the host's tensor total for the publisher's repository, which
  includes the vision encoder the text files do not carry. For mixture-of-experts models the card's
  total and active figures, except gpt-oss, where the total is the host's count and the active
  figure the card's. `active_b` equals `total_b` for a dense model.
- **`expert_layers`**: the layer count, because every published configuration switches the expert
  block on for the whole stack and none excludes a layer.

Judgements, not facts: `size_class` (boundaries stated in `policy/intents.yaml`) and `intents_hint`.

Deliberately absent:

- **`kv_bytes_per_token_f16`**. The architecture reserves it for a measured figure where no closed
  form exists. Every entry here has a closed form, and a computed value in that field would pass
  for a measurement.
- **Image, audio and video input.** `modalities` and `capabilities.vision` describe what the pinned
  files can serve through the listed engine, which is text. The published models take more; the
  prose of each entry says so.

## K-06 — What could not be pinned or established

- **The four-bit and larger builds of Qwen3.5 122B-A10B.** They are published only as files split
  into three to five parts. A pin is one file with one digest, a model entry's artifact names one
  pin, and no shape enters a GGUF build split into numbered files (K-08 item 2), so only the two
  single-file builds are entered, both under four bits. The quantisation floors therefore admit
  this model for `smarter` and `smartest` only.
- **Projector files.** Every family here needs one for image input. They exist, with published
  sizes and digests, and are not pinned: a pin nothing uses fails validation, and no entry names
  one as a part of its build (`parts`, K-08 item 3).
- **`engine_support.since`.** The source of the pinned build lists the architecture names the
  pinned files declare (`qwen35`, `qwen35moe`, `gemma4`, `gpt-oss`), which shows the pinned build
  knows them. The first build that loaded each family is not established, and writing the pinned
  build there would turn "verified on" into "since". The field is left out.
- **A score from a public index for eight models.** The one index consulted states none for them
  (K-05); their scores are the publishers' own (K-23).
- **The expert share of a mixture-of-experts file.** Not published; readable from the file's own
  tensor list. A build states it as `expert_bytes_per_layer` (K-08 item 5); no entry does, and until
  one does the planner cannot size an expert placement before download.

The first catalogue adds no download host: every pin of it is on a host `policy/hosts.yaml` lists
without it.

## K-07 — The floors stop at the two-bit K build, and the ladder is data

No floor of `policy/intents.yaml` goes below `Q2_K`: under `smartest` the floors of `large` and
`xl-moe` are both `Q2_K`. The source of the floors (read 2026-11-13) places the drop there:
multi-token agreement with the unquantised model falls from about 25 per cent to under 10 between
its two-bit K build and the next build down, and it reports looping and broken tool calling below
that build. On its own 27B table `IQ2_M` loses five points and `IQ2_XXS` twelve. So `IQ2_M` for
`large` and `IQ2_XXS` for `xl-moe` are rejected: they rest on reading the source as advising only
against one-bit weights for tool calling, and both sit on the wrong side of the drop. Holding the
two floors at `Q2_K` removes nothing a higher floor allows.

The policy names floors by label and model entries name builds by label, and Fire's code may not
hold the order of the labels. So the order is data beside the floors it serves: `quant_ladder` in
the intents policy, one ordered list, best first (K-10). A build is at or above a floor when its
label stands at or before the floor's. Native four-bit labels stand before the plain four-bit ones
so that a four-bit floor admits them; a `UD-` label stands just before its plain label. A label
missing from the list is below every floor.

Carrying the order as a guide rule is rejected: an ordered `prefer` list as the first rule of
`guide.quantisation-ladder`, compiled into `index/articles.json`, is a workaround that keeps the
order away from the floors, where nothing checks one against the other (K-10). The guide keeps the
one rule that names the labels below the ladder.

## K-08 — What schema major 1 could not express

Eight things the first catalogue needs and schema major 1 has no shape for, each with the shape
proposed for it and what stands in the schema. Items 1, 6 and 7 are built (K-10, K-13); items 2, 3
and 5 are built in another shape, named on each; items 4 and 8 are not built.

1. **The ladder.** `policy-intents`: a top-level `quant_ladder`, an ordered list of labels, read
   with `quant_floors`, in place of an ordered rule in a guide (K-07). **Built: K-10.**
2. **A build made of several files.** `article-model` artifacts: allow `artifact` to be a list of
   pin ids in order, or add `parts`. Needed for every build over the host's per-file limit.
   **Built for a build an engine loads as a folder**: `folder`, each file by path and each a pin
   (K-43). A GGUF build split into numbered files is not entered (K-06).
3. **Companion files.** `article-model` artifacts: `projector` and `draft`, each a pin id. Needed
   before any model here can take an image or be sped up by speculative decoding. **Built as
   `parts`**: a build's other files, each a role and a pin (spec K07, D-K07-14). No projector is
   pinned (K-06).
4. **Keys and values as one tensor.** `architecture.attention` items: `kv_tensors: 1 | 2`,
   default 2. Without it Gemma 4's full layers are counted twice. **Not built.**
5. **Expert bytes.** `article-model` artifacts: `expert_bytes`, the bytes of routed-expert tensors
   in that file. The planner's expert placement and the estimator's bytes per token both need it.
   **Built as `expert_bytes_per_layer`**, the bytes of one layer's routed experts in a build's
   file; no entry states it.
6. **The engine's buffers.** Proposed: `policy-thresholds`, a `buffers` block with
   `physical_batch` and `scratch_gib`, or the batch on the engine's service definition, on the
   reading that the logits buffer is vocabulary x physical batch x 4 bytes and the batch an engine
   default (512 for the pinned build). **Built: K-13**, on the engine's article, and without the
   physical batch: the pinned server does not multiply the logits by it.
7. **The estimator's priors.** A bundle carries them as `priors` in `index/results.json`.
   Proposed: a source file `results/priors.yaml` with `sources` and `reviewed`, compiled into
   `priors`, one item per key: `{ id, when, coefficient, value, p10, p90, rows, basis }`, where
   `when` is a predicate over the profile and the plan and `coefficient` is one of
   `achieved_gbps`, `bandwidth_fraction`, `moe_factor`, `pp_reference_tps`, `pp_depth_slope`. The
   first values are in K-09. **Built: K-10**, with a row shape that differs from this sketch where
   the sketch is too thin.
8. **What the fidelity term reads.** The weights exist; the input does not. Until builds carry a
   measured divergence the only per-build figure is `bpw`, and how it maps to 0..1 would be a
   number in code. Proposed: `policy-intents` `fidelity: { from: bpw, full_at: 8.5 }`. **Not
   built.**

Not a gap, but easy to trip on: a build's size is not in `index/models.json`. It is the `bytes` of
the pin in `index/artifacts.json`, joined on the artifact id.

## K-09 — First prior figures for the speed estimator

Proposals, derived from published tables: the first rows of `results/priors.yaml` (K-10). That
file is the authority where it and this register differ, and it holds more rows than these. Every
figure is this project's arithmetic over rows published by others; no row is copied here.

Achieved bandwidth is generation speed times bytes read per token. The tables run one dense file
of 3.56 GiB (3.82 GB), flash attention on, on many devices.

| Key | Rows | Median | p10 to p90 | From |
|---|---|---|---|---|
| NVIDIA, CUDA, total memory less 1.5 GiB under 6 GiB | 5 | 108 GB/s | 68 to 142 | CUDA table |
| the same, 6 to 12 GiB | 14 | 270 GB/s | 132 to 472 | CUDA table |
| the same, 12 to 24 GiB | 23 | 508 GB/s | 196 to 704 | CUDA table |
| the same, 24 to 48 GiB | 8 | 571 GB/s | 457 to 825 | CUDA table |
| the same, 48 to 96 GiB | 3 | 1,073 GB/s | 768 to 1,075 (range) | CUDA table |
| AMD cards, Vulkan | 31 | 313 GB/s | 154 to 477 | Vulkan table |
| Intel cards, Vulkan | 8 | 198 GB/s | 173 to 322 | Vulkan table |
| unified memory, Metal: fraction of rated bandwidth | 38 | 0.69 | 0.44 to 0.82 | Apple table |

Prompt processing for that file (6.74 billion parameters), tokens per second, median and p10 to
p90: NVIDIA by the same groups 312 (162 to 443), 1,978 (608 to 5,040), 4,552 (1,126 to 9,478),
6,457 (3,029 to 11,895), 11,263; AMD cards 1,024 (211 to 3,228); Intel cards 573 (299 to 2,157).

From one machine's published depth sweep of the two gpt-oss models, on the build its page names:

- **Mixture-of-experts factor 0.78** (0.75 and 0.80): achieved bandwidth with bytes per token taken
  as file x active over total, against the same machine's dense figure. The table's general row
  is 0.57, from files people shared, while the estimate has no term for the fixed cost of a token,
  and returns to 0.78 with that term (K-45).
- **Cache read**: with the entries' 36 and 24 KiB per token, the predicted speed at a depth of
  32,768 is within 5 per cent of the measured one for both models.
- **Prompt processing depth slope**: 56 and 68 per cent more time per token at 32,768 than at 0.
- **Prompt processing of a mixture of experts**: 0.51 and 0.66 of what scaling the dense reference
  by active parameters predicts.

With no published basis at all: **0.6** as the fraction of measured system-memory bandwidth a
processor achieves. It is set a little under the unified-memory median and nothing has measured it.

Weaknesses. The NVIDIA groups are keyed by memory size because that is what a profile carries, and
within a group the ninetieth percentile is two to four times the tenth and the fastest card three
to ten times the slowest; a table keyed by card would be far tighter and would mean publishing
rows whose licence is not stated. The AMD and Intel groups are split from integrated graphics by
device name, by eye. One row of the CUDA table repeats its generation figure in the prompt column
and is left out. The unified-memory fraction falls as rated bandwidth rises, from about 0.8 on the
smallest chips to 0.4 to 0.55 on the largest, so one pooled number over-predicts the large ones;
four of the 38 rows are one chip on different builds. The dense prompt-processing reference was
measured with a batch of 512 and the depth sweep with 2,048. The rows span engine builds from
several years.

Sources, all read 2026-11-13: <https://github.com/ggml-org/llama.cpp/discussions/15013> (CUDA
table), <https://github.com/ggml-org/llama.cpp/discussions/10879> (Vulkan table),
<https://github.com/ggml-org/llama.cpp/discussions/4167> (Apple table) and
<https://github.com/ggml-org/llama.cpp/blob/b12287/benches/dgx-spark/dgx-spark.md> (depth sweep).

## K-10 — The ladder and the prior table become data

Two of the eight gaps of K-08 block the speed estimator and the ranking, and both are closed inside
schema major 1: items 1 and 7.

### What it states

- **`policy/intents.yaml` carries `quant_ladder`**: the quantisation labels in order, best first.
  A build is at or above a floor when its label stands at or before the floor's. The order is not
  a guide's rule (K-07): `guide.quantisation-ladder` keeps only the one rule that names the labels
  below the ladder. The order reaches Fire in `index/policy.json` under `intents.quant_ladder`.
- **`results/priors.yaml` is the estimator's prior table**, with its own schema
  (`result-priors.schema.json`), and compiles into `index/results.json` `priors`, unchanged and in
  file order. Its first rows are the figures of K-09.

### Why both are additive

A Fire that knows neither must accept a bundle that carries them. So nothing is renamed, removed
or tightened: `quant_ladder` is an optional property, and `priors` is a list of typed items with
no upper bound. Such a Fire reads the intents policy as an open object and `priors` as a list of
open objects, so both parse with no change on its side. Neither moves any of the contract points
Fire's drift check compares.

### What the validator refuses

The point of making the ladder data is that it can be checked. With the order in a guide, a floor
naming a label that no build carries, or a build carrying a label no floor could be read against,
passes silently.

- `C05_FLOOR_NOT_ON_LADDER`: a floor names a label that is not on the ladder.
- `C05_QUANT_NOT_ON_LADDER`: a model entry's artifact names a `quant` that is not on the ladder.
- `C05_NO_QUANT_LADDER`: the policy names floors and carries no ladder.
- `C01_PRIOR_RANGE`: a prior's `low`, `value` and `high` are not in that order.
- The prior table also goes through the existing checks: its schema (check 1), duplicate ids, the
  predicate lint on every `when` and on the fact a fraction is taken `of` (check 4), and future
  dates, which include a row's `derived` date (check 7).

Not checked, and worth knowing: a guide rule that prefers a label not on the ladder. The two
guides that decide a quantisation prefer only labels that are on it.

### The shape of a prior row, and why

A row is one coefficient for one group of machines: `id`, `coefficient`, a key, a `value` with
`low` and `high`, and its evidence. Decisions that are not obvious:

- **The key is a predicate, a backend list and a pool.** `when` is an ordinary predicate over the
  profile and the plan, so the table needs no key vocabulary of its own and check 4 lints it. The
  backend is a list on the row, matched against the backend a candidate would run on, so that the
  table needs no fact for it. `pool` says which memory a bandwidth figure describes (`vram`,
  `unified`, `ram`), because one plan can keep part of a model on a card and part in system memory
  and needs a figure for each.
- **First match in file order, and no match is an answer.** For one coefficient the first row that
  applies is the prior and its `id` is what the estimate names; when none applies the estimator
  has no prior and says so. That is why the compiler keeps the file's order instead of sorting by
  id as it does elsewhere. Where two rows of one coefficient can apply to the same machine and
  backend the order decides: the row for a card whose rated bandwidth is known stands before the
  rows by memory size and by vendor (K-44).
- **A fraction names the fact it is a fraction of.** `bandwidth_fraction` carries `of`, a numeric
  fact path, so the row for unified memory is a fraction of rated bandwidth and the row for a
  processor a fraction of measured bandwidth, and neither meaning lives in Fire.
- **Evidence travels with the row.** `rows`, `spread`, `basis`, `sources` and `derived` are on each
  row, not only on the file, because the index carries rows and not the file's header. In the
  file `basis` is `derived` (this project's arithmetic over rows others published) or `proposal`
  (nothing measured); the schema requires a range, sources and a date of the first and a `note`
  and zero rows of the second. A third, `measured`, is written only by the compiler (K-33).
- **A row may name no backend.** The mixture-of-experts factor and the two prompt-processing rows
  taken from the same depth sweep rest on one backend. Restricting them to it would leave every
  other backend with no estimate for a mixture-of-experts model at all, so they apply everywhere,
  and the table says that carrying them over is a proposal.

### What a reader of the index has to do

Nothing, to keep working. To use the data typed: read `intents.quant_ladder` as a list of
strings and compare positions; read each item of `priors` with the properties of
`result-priors.schema.json#/$defs/prior`, try rows of the wanted coefficient in order, and report
the row's `id`, `rows`, `basis` and range, or the absence of a row.

## K-11 — On the processor path the class rule's margin is the margin

### One margin, kept twice

One margin written down in two places is subtracted in both. The `cpu` rule of
`classes/rules.yaml` keeps the larger of 4 GiB and 15 per cent out of available memory, for the
desktop. `headroom.ram_gib: 4` of `policy/thresholds.yaml` is the same share, for the same purpose.
A planner that keeps it on the processor path takes the share a second time: the class rule takes
it before the tier is read, the planner again from what is left.

A real machine shows it. A desktop with 31.9 GiB installed and 11.6 GiB available gets 7.58 GiB of
usable model memory from the class rule, which is tier `s`, the tier that means 6 to 12 GiB. The
planner then has 3.58 GiB. A 5.29 GiB four-bit file that needs 6.34 GiB with its working context is
refused for being 2.76 GiB short, on a machine whose class says it holds twice that. **The class
and the plan describe two different machines.** By the same arithmetic a 16 GiB laptop with 10 GiB
available is left about 2 GiB and runs nothing.

The card path does not have this by accident: the `discrete-gpu` rule keeps 0.5 GiB for the display
and says in its comment that the planner adds the engine's 1 GiB on top. Those are two margins for
two things, a designed stack. On the processor path it is one margin counted twice.

### The decision

On the processor path the class rule's margin is the margin. `usable_model_memory` is what the
model may occupy, the tier is derived from that same number, and the planner plans inside it with
no second deduction.

It is expressed as data. `headroom` states **`processor_gib`**: the memory left unused in system
memory when the processor is the device the model runs on. It is **0**, because the class rule has
already kept the desktop's share. `ram_gib` has one meaning: system memory a model uses beside a
card, when part of it is kept off the card. There no class rule has kept anything, because the
split reads available memory directly, so the desktop's share is kept there.

Zero is a proposal like its neighbours. If an engine turns out to need a fit margin of its own in
system memory, as it does on a card, this key is where that goes, and the class rule's margin stays
what it is: the desktop's.

### Why a key, and not a smaller `ram_gib` or a looser rule

- **Not `ram_gib: 0`.** That key is also the margin beside a card, where nothing else keeps the
  desktop's share. Zero there would let a split fill system memory to the last byte.
- **Not a smaller margin in the `cpu` rule.** The tier is read from that rule's result. Moving the
  margin into the planner would raise the tier of every processor machine without one of them
  holding a byte more, and the tier boundaries are set against the number as it is.
- **A key says which path it is for.** Which key belongs to which path is structure, and it is in the
  schema's description of `headroom`; how much each keeps is a number, and it is here.

### Additive, and what a bundle without the key means

`processor_gib` is an optional property; nothing is renamed, removed or tightened. A Fire that does
not know the key reads the thresholds policy as an open object and does not look for it, so it
keeps subtracting `ram_gib` on the processor path, and the Fire that reads the key corrects that. A
Fire that reads it and meets a bundle without it falls back to `ram_gib` on the processor path.
**The absence of the key is not zero**, so no published bundle changes its meaning.

### What the validator refuses

`C05_PROCESSOR_MARGIN_TWICE`: the usable-memory rule for the fallback device keeps a margin, the
thresholds policy states a `ram_gib` above zero, and it states no `processor_gib`. That is the
combination in which a planner keeps one share twice. Only that combination fails: a processor
rule that keeps nothing, a policy with no `headroom`, and a `processor_gib` of any value are an
author's stated choice.

### What this does not settle

The same shape exists on a card that shares system memory. The `apple-unified` rule keeps 4 GiB for
the system and the `integrated-shared` rule the larger of 4 GiB and 15 per cent; a planner that
keeps `ram_gib` on that device as well makes such a machine give up about 8 GiB. Whether the second
margin there is the desktop's share again, the engine's 1 GiB per device, or nothing is not decided
by the rule for the processor: no number is measured for that path, and a decision taken for one
path is not stretched over another. It has its own key (K-12).

## K-12 — One margin per place, named for the place

### The same margin, one place over

A card that shares system memory has the defect K-11 closes for the processor. The `apple-unified`
rule of `classes/rules.yaml` keeps 4 GiB for the system and the `integrated-shared` rule the larger
of 4 GiB and 15 per cent, before the tier is read. A planner that keeps `headroom.ram_gib` on that
device as well takes the share twice: a recorded machine with 36 GiB of such memory gets 32 GiB
from its rule, which is tier `l`, and the planner has 28 GiB. The class describes one machine and
the plan another.

### The decision

**Where a class rule has already kept the margin, that is the margin.** `headroom` states
**`unified_gib`**, the memory left unused in memory a card shares with the system, and it is **0**.

The rule for every value in `headroom` is one sentence, and it is the first thing the policy's
comment says: where a class rule has kept a margin out of the number the tier is read from, the key
is zero; where no class rule has kept anything, the margin is kept in the key.

### The shape: four places, four keys

There are four places a model, or a part of one, can sit, and each has exactly one key:

| Place | Key | A class rule has kept a margin? | Value |
|---|---|---|---|
| a card's own memory | `vram_gib` | 0.5 GiB for the display; the engine's own fit margin is a second thing | 1.0 |
| memory a card shares with the system | `unified_gib` | yes: the system's share | 0 |
| system memory, the processor being the device | `processor_gib` | yes: the desktop's share | 0 |
| system memory beside a card | `ram_gib` | no | 4 |

Three other shapes are rejected.

- **A map keyed by pool** (`vram`, `unified`, `ram`). A pool is not enough. System memory is one
  pool and two places, budgeted in two ways that are not alike: as the device, out of
  `usable_model_memory`, and beside a card, out of available memory. That difference is the whole
  of K-11.
- **A block keyed by place, beside the flat keys.** The flat keys cannot be renamed or removed:
  bundles that carry them are published, and an older Fire reads them. A block would therefore
  state each number a second time in the same file, with a validator to keep the two equal. One
  number written in two places is the defect K-11 and K-12 close; it is not introduced again to
  tidy the names.
- **No key, and `ram_gib: 0`.** `ram_gib` is the margin beside a card, where nothing else keeps
  the desktop's share.

So the shape is the flat one, completed: one key per place, named for the place. The names follow
the vocabulary the schema publishes: the prior table calls the three pools `vram`, `unified` and
`ram`, and `vram_gib` and `unified_gib` are the margins of the first two. System memory needs two
names because it is two places: `processor_gib` for the device, and `ram_gib` for what is left
beside a card.

### Additive, and what a bundle without the key means

`unified_gib` is an optional property, and the schema's description of `headroom` names four keys.
A Fire that does not know the key does not look for it and keeps `ram_gib` in shared memory. A
Fire that reads it and meets a bundle without it falls back to `ram_gib` there. **The absence of
the key is not zero.**

### What the validator refuses

`C05_UNIFIED_MARGIN_TWICE`: a usable-memory rule for a card that reads anything but the card's own
memory keeps a margin, the policy states a `ram_gib` above zero, and it states no `unified_gib`.
The rules are picked the way a planner picks the pool, so the check refuses exactly the trees a
planner would count twice. It refuses the omission and not the value.

### What this does not settle

- **The engine's own fit margin in these two places.** On a card the engine keeps 1,024 MiB per
  device when it fits a model, and `vram_gib` matches it. With `unified_gib` and `processor_gib` at
  zero, nothing matches it in shared memory or on the processor: what the engine needs there beyond
  weights, cache and state is its buffers, which K-13 makes data. If a load is ever refused by the
  engine's fitter for want of its margin, these two keys are where that margin goes.
- **No number here is measured.** The shares the class rules keep are proposals, and so are the
  zeros that follow from them.

## K-13 — The engine's buffers are data, on the engine's article

### Why the buffers are data

With K-11 and K-12 the planner fills exactly the usable model memory on the processor and in
shared memory. With nothing set aside for the engine's own working memory, a plan can sit 0.01 GiB
under its budget, which is a plan that fails the moment anything runs. A formula in the prose of
`guide.memory-planner` is nothing a planner reads, so the buffers are data (K-08, item 6).

### Where it lives

On the **engine's article**, as an optional `buffers` list. It is the engine's cost, at the build
the article pins, and it is reviewed when the pin moves. A planner has the engine's id for every
candidate, so it reads the article it already names.

Set aside, with the reason:

- **The thresholds policy** (K-08's first proposal). A policy value holds for every engine; this
  one is a property of one engine at one build.
- **The tuning article.** It lists the knobs a tuning run sweeps and their order. The buffers are
  not a knob, and a planner would reach them only through the `engine` field of another article.
- **The model entry.** The vocabulary is the model's and is already there; what an engine does with
  it is not the model's.

### The shape

A list of terms, each in one shape, each with what it rests on. The two shapes of the first terms
(K-20 and K-29 add one each; K-16 adds the basis `measured`):

| Field | Meaning |
|---|---|
| `id` | the term's name |
| `gib` | a fixed size |
| `bytes_per_vocab_entry`, `rows_per_sequence` | a size that follows from the model: the two multiplied by the vocabulary of the model entry, for every sequence served at once |
| `basis` | `published`: the engine's documentation or source at the pinned build states it, and the address is in `sources`. `proposal`: this project's |
| `note` | required for a proposal: what it rests on |

A planner adds every term to every plan for the engine (a term that names `slots`, to the plans of
those slots), on the device the model's layers run on, and on the best device where a plan divides
a model between two. The schema's description says so, because where a term is planned is
structure. How large each term is, is here.

### What the pinned build says

Read at the pinned build `b12287` (commit `459ab1c`; read 2026-11-13), in the files the engine
article lists under `sources`.

1. `tools/server/README.md`: the physical batch (`-ub`) defaults to 512 and the logical batch to
   2,048; the number of slots (`-np`) defaults to automatic; the fitter is on by default, keeps
   1,024 MiB per device and will not take a context below 4,096.
2. `src/llama-context.cpp`: at load the engine reserves a worst-case graph for one physical batch,
   the smaller of the context and the physical batch in rows, with outputs for the smaller of those
   rows and the context's output cap. It then prints the compute buffer size per device, and an
   output buffer of four bytes per vocabulary entry per output.
3. `include/llama.h`: the output cap, when unset, is the logical batch.
4. `tools/server/server-context.cpp` and `common/speculative.cpp`: the server sets the cap to the
   number of slots times one plus the tokens it may draft ahead. `common/common.h`: nothing is
   drafted by default.
5. `tools/server/server.cpp`: automatic slots are four, sharing one context cache.

So for the server with one slot and nothing drafted, **one row gets an output**. The logits are
four bytes per vocabulary entry, per sequence: about 1 MiB for the vocabularies in this knowledge
base. That is the `logits` term, and it is `published`.

### The logits are not multiplied by the batch

Taking the logits to be the vocabulary times the physical batch times four bytes (K-08, item 6)
gives 0.47 GiB for one model of the guide's examples. That is what the engine's library reserves
when nothing caps the outputs. It is not what the pinned server reserves, which caps them at one
per slot: the figure is about 500 times too large. So `guide.memory-planner` counts one output row
a sequence, and there is no `physical_batch` field, because the logits are not multiplied by it.

### The proposal, and what it rests on

The engine publishes no figure and no formula for the rest of its working memory. It sizes it when
a model loads and prints it. So the `scratch` term is this project's proposal: **0.5 GiB**, the
same for every model. Nothing measured stands behind it. With the logits out of it, it is meant to
cover the working tensors of a 512-row batch with room to spare, and whether it does is exactly
what the first recorded load answers: the engine prints the true size per device, and that figure
replaces this one.

### Additive

`buffers` is an optional property of the engine article. A Fire that does not know it reads
articles as open data and does not look for it. An engine article without it states no buffers,
and a planner then plans none and says so.

### What the schema cannot say

- **How the buffers divide between two devices.** When a model is split between a card and system
  memory the engine keeps a compute buffer on each. The terms are planned once, on the best device;
  the share that lands beside it is covered there by `ram_gib` and nothing else.
- **Attention without the fast path.** Where a backend does not take the flash-attention path the
  engine materialises the attention scores, which grow with the context. No term here depends on
  the context, so that case is under-counted; the serve recipe leaves flash attention automatic,
  and a tuning tries only switching it on (K-59).
- **A second model.** A projector or a draft model has buffers of its own; neither is pinned.

Slots and drafting are not the article's to say. `rows_per_sequence` is one because one row a
sequence gets an output when nothing is drafted. The server's own default is four slots sharing
one cache, so a recipe that does not pass the number of slots runs something other than the plan.
The number of slots and the draft length are a recipe's to state and the planner's to read: the
serve recipe passes the plan's sequences (K-17, K-28), and a tuning that drafts counts the rows it
adds (K-59).

## K-14 — A parameter says what it reads; a reference and a value have one shape each

Fire's specs for its third milestone ask this knowledge base for nineteen things, numbered `KR-1`
to `KR-19` (Fire's F04 §9, F10 §9, F11 §9). The first three, which Fire's recipe type rests on,
are answered here; the others in K-15 and K-16.

### KR-1 — a name is not a source

A parameter `threads`, `type: int`, `from: profile`, whose `describe` says it is "normally the
physical core count", does not say which fact that is. A reader then has two choices: give the
name `threads` a meaning in code, or leave the parameter without a value. The first puts half of a
recipe's meaning in another repository, which is how one margin comes to be counted twice (K-11);
the second is what Fire's spec chooses, and it means no recipe with such a parameter can run.

### The decision: one source per parameter, stated in the recipe

A parameter states `fact`, a fact path, and every parameter has exactly one place its value comes
from:

| `from` | Type | The value is |
|---|---|---|
| `plan` or `profile` | `enum`, `int`, `bool`, `ref: artifact` | the fact named by `fact` |
| `plan` | `ref: fire_path` | its `default`, with the built-in references filled in |
| `plan` | `ref: model`, `ref: port`, `ref: service` | the one thing that kind means: the stored file of the model the recipe runs for, the port chosen at start, the service registered for the slot |
| `brain`, `user` | `enum`, `int`, `bool` | an answer of that name, else the `default` |

The request asks for `fact` to be required in the first row. Four rules go beyond it, each because
the alternative leaves a field that reads as if it did something:

- **`fact` is refused everywhere else.** On a `brain` parameter, or on a `ref: model`, nothing
  would read it.
- **A parameter that reads a fact has no `default`.** A fact the machine does not report leaves
  the parameter without a value and the recipe is not offered. A default there would be a second
  source, used exactly when the first is unknown, and "unknown" would turn into a number nobody
  chose for that machine.
- **A `ref: fire_path` parameter requires its `default`**, and the default is itself a path under
  the roots. Without one it has no source at all.
- **A `ref` parameter is never `from: brain` or `from: user`**, and only `ref: artifact` may be
  `from: profile`. A path, a port and a service are not things an answer can supply.

`from` and `fact` must agree: `from: plan` reads a `plan.*` fact, `from: profile` any other root.
They are two statements of one thing, and the validator holds them together rather than letting
one be dropped: `from` is what a plan review shows a person.

### The fact `threads` reads

In the sidecar's verify recipe (`runtimes/llama-server-sidecar/recipes/verify.yaml`) `threads`
reads `cpu.cores.physical`. The probe reports that count beside the performance, efficiency and
logical ones, and the provisional fact table (`machine-profile.schema.json`) lists it where the
probe reports it (K-03). Where a platform does not report it the verify recipe is not offered and
says why, which is the intended behaviour and not a gap to be filled with the logical count: on a
processor with two threads per core the two differ by a factor of two.

### KR-2 — the built-in references

The schema names the built-ins as a closed list, `builtin_ref`: `{pin.build}` and `{pin.version}`,
the two fields of the subject article's own pin. A path's pattern admits a brace only as one whole
reference, a parameter or one of those two. They stand only inside a path — a step's path or the
default of a `fire_path` parameter — never as an argument, and a recipe may use only the one its
subject states. Any other reference with a dot in it is refused, `{pin.pinned}` included: a path
pattern that merely allows braces and dots would let any `{pin.<field>}` the subject's pin carries
pass.

### KR-3 — a value is a literal or one whole parameter

The schema names `literal` (no brace) and `value` (a literal, or exactly one `{param}`), and an
argument array and an environment are made of values, in a step, in a container's run and in a
service's `exec`: neither an argument nor an environment value mixes text and a parameter. A
conditional argument adds one value, a literal or one whole reference, and nothing else (K-24).

**The typed pair for `--name=value` is an object beside `value`, never string joining.** The
request asks for one "if an engine needs it". The program the first recipes start takes each
option and its value as two elements and needs none, and a shape with no recipe to prove it is not
added for no user. Where an engine takes only the joined form, the value is `prefixed`: a literal
followed by exactly one reference, handed over as one value (K-43).

### What the validator refuses

- `C02_PARAM_NO_FACT`: a `plan` or `profile` parameter of a fact-reading type with no `fact`.
- `C02_PARAM_FACT`: a fact on the wrong side of `from`; of the wrong kind for the parameter (an
  `int` reads a whole number, a `bool` a boolean, an `enum` and a `ref: artifact` a string); or one
  that names a value per card (`gpus[any]`, `gpus[all]`, `gpus[candidate]`).
- `C04_UNKNOWN_FACT`, `C04_ENUM_VALUE`: a fact the table does not know; an `enum` value the fact
  can never take.
- `C02_BUILTIN_REF`: a dotted reference outside the list, a built-in outside a path, a built-in
  whose field the subject's pin does not state.
- `C02_ARGV_CONCAT`: an argument, an environment value or a conditional argument that mixes text
  and a parameter.
- By the schema alone (`C02_RECIPE_SCHEMA`): `fact` where nothing reads it, a `default` beside a
  `fact`, a path parameter with no default, a `ref` parameter from an answer.

### This tightens the recipe schema, once

The rule of schema major 1 is that a change is additive, so that an older Fire reads a newer
release. These rules are not additive: a recipe that validates without them may not validate with
them. They are allowed once, because they come before any Fire reads a recipe through a type: a
Fire older than that carries the recipe of `index/recipes.json` as an open object and runs none,
and the first Fire that types a recipe is written against this schema. From there the additive
rule holds for recipes as for everything else, and a change of this kind needs a new major.

The rules are in `recipe.schema.json` and the provisional fact table and nowhere else. A service's
`exec` shares the definitions of `argv`, `env` and a path, so a service definition is held to the
same shapes.

### What this does not settle

- **Which facts a plan carries.** `plan.context` is in the fact table; the number of sequences a
  plan is for is `plan.sequences`, which comes with the rule that a `serve` recipe must pass both
  (KR-9, K-15).
- **A fallback between facts.** A recipe cannot say "the physical count, else the logical one".
  If a platform turns out not to report a fact a recipe needs, the answer is a second variant
  whose `when` asks whether the fact exists, not a default.

## K-15 — What a reader may assume about a step, a pin and a service

The answers to `KR-4` … `KR-11`, `KR-13`, `KR-15` … `KR-19` of Fire's M3 specs. `KR-12` and `KR-14`
move a contract point Fire compares with this schema, and are answered apart (K-16).

One rule runs through all of them: **what is not stated is not known, and a reader must never have
to guess it.** So either the knowledge base states it, or the schema says what its absence means.

### The answers

| Request | Answer | Where |
|---|---|---|
| **KR-4** a captured value is never substituted | Accepted. The schema says so on `run_expect`; the validator refuses a reference to a capture, a capture named like a parameter, and an `assert` on a value its own step did not capture | `recipe.schema.json`; `C02_CAPTURE` |
| **KR-5** `write_file.format`, and the placeholder syntax | Accepted, and `format` is required: a file's format is stated, never guessed from a name. The syntax is written on the step: `{name}`, `{{` and `}}` for a literal brace, any other brace an error. The validator reads the template and refuses a placeholder that is neither the step's own value nor a parameter | `recipe.schema.json`; `C02_TEMPLATE_PLACEHOLDER` |
| **KR-6** an unpacked pin states `format`; optional `unpacked_bytes`, `entries` | Accepted. An `engine-archive` and a `runtime-archive` require an archive format; the two counts are allowed on an archive only; an `unpack` of a pin that is no archive is refused | `artifacts.schema.json`; `C06_PIN_INCOMPLETE`, `C06_UNPACK_FORMAT` |
| **KR-7** `http_expect.json.eq` accepts a reference | Accepted: `eq` is a number, a boolean or one `value` | `recipe.schema.json` |
| **KR-8** what `download_bytes` means by "artifact parameter" | Answered, and a hole closed: see below | `index-recipes.schema.json`; `C02_ARTIFACT_PARAM` |
| **KR-9** a `serve` recipe passes the plan's context and sequences | Accepted, for an engine's `serve` recipe: see below | `C02_PLAN_FACT_NOT_APPLIED`; `plan.sequences` in the fact table |
| **KR-10** `{port}`, `{upstream_key}`, `api.auth` | Accepted, with a third reference for the secret as a file: see below | `service.schema.json`; `C02_SERVICE_REF`, `C02_SERVICE_AUTH`, `C02_RESERVED_NAME` |
| **KR-11** required `timeout_s`, `grace_s`, restart limit; `self_update: off` | Accepted, and a `proof` probe states its `timeout_s` as a `ready` probe does: a request with no bound is a start that can hang, whichever list it is in | `service.schema.json` |
| **KR-13** a result row carries what a load held and cost | Accepted: `engine.context`, `engine.sequences`, and a `process` block with the three figures, the scope and the counter each came from | `result-row.schema.json` |
| **KR-15** a runtime may carry a service definition | Accepted: `runtimes/<runtime>/service.yaml` | layout; `index-data.schema.json` |
| **KR-16** one statement of an engine's routes | The adapter file: see below | `C05_NO_ADAPTER`, `C05_ROUTES_DISAGREE`, `C05_ROUTE_NOT_OFFERED` |
| **KR-17** a service can be given the model's id | Accepted as a parameter kind, `ref: model_id` | `recipe.schema.json` |
| **KR-18** an adapter names the engine's token-counting route | **Recorded, not built**, as the request says it is not needed yet. When it is: one optional property of the adapter, a path under the engine's own prefix | — |
| **KR-19** what an absent `requires_acceptance`, `gated`, `restricted` mean | Both halves of the request: the schema says absent is not known, and the validator requires all three of every pin that is downloaded | `artifacts.schema.json`; `C06_PIN_NOT_STATED` |

### KR-8 — the index counts nothing for a parameter it cannot expand

The compiler expands an artifact reference that is a parameter only when the parameter is an
`enum` whose values are pin ids, and counts the largest. That is what "the largest value of each
artifact parameter" means. A `ref: artifact` parameter has no values: it names its pin on the
machine, from a fact. The compiler can count nothing for it, so a variant that fetched through one
would be indexed as downloading nothing, with no consent flag.

So a `ref: artifact` parameter is refused wherever a step names its artifact. The index's figure
then holds for every machine, and no shape of the index changes. The kind stays in the vocabulary
— Fire's types list it — and has no use until a step field reads an artifact without downloading
it. A slot's model is not fetched by a recipe step at all; Fire fetches it itself.

### KR-9 — which recipes, which facts, and what "reads" means

Every service a `serve` variant of an **engine** registers or starts must use, as one whole
argument or environment value of its `exec`, a parameter whose `fact` is `plan.context`, and one
whose `fact` is `plan.sequences` unless the engine's article states `capabilities.batching: none`.

- **`plan.sequences` stands in the fact table beside `plan.concurrency`.** They are two things:
  how many sequences the memory plan was computed for, and the concurrency a plan was asked for,
  which a guide reads to choose an engine. Only the first is what an engine is started with.
- **A runtime's `serve` recipe is not held to this.** A runtime is not a slot of a plan, so there
  is no planned context for it to pass.
- **Nothing checks the option the value is passed under.** The validator knows that the plan's
  number reaches the program, not that it reaches the right option. That is a reviewer's reading
  of the engine's documentation, and the recipe's provenance cites it.

### KR-10 — three references Fire fills in, and why three

A definition has no parameters of its own, and two values do not exist until a process is
started. So `service_ref` names what a definition may use besides its recipe's parameters:

| Reference | Is | May stand as |
|---|---|---|
| `{port}` | the loopback port Fire chose for this start | one whole argument or environment value |
| `{upstream_key}` | a secret Fire made for this start | one whole environment value, never an argument |
| `{upstream_key_file}` | the path of a file, under the instance's folder and readable only by its owner, that holds that secret | one whole argument or environment value |

The request names the first two and says the secret may also be handed over "as a file the
definition names". A file needs a shape, and the smallest one is a reference whose value is the
path: the definition asks for the file by using it, and Fire, which owns the instance's folder,
decides where it is. A field naming a path would let a definition choose a place outside that
folder. (A fourth reference, `{state_dir}`, is K-43's.)

`api.auth` is `bearer` exactly when `exec` uses one of the two secret references, and `none`
otherwise; the validator holds the two together, because a credential a program was handed and
no request presents is as wrong as the reverse. A managed definition must use `{port}`. No recipe
parameter is named `upstream_key` or `upstream_key_file`, and one named `port` is a `ref: port`:
Fire finds these by name, and a name that meant two things would be the defect K-14 closes.

A definition's other references are read against **the recipe that registers it**, not against
any recipe of the subject: a reference to a parameter of another recipe has nothing to fill it
when the service is registered.

### KR-16 — the adapter file is the statement

An engine's routes are written in three places: the article's `api`, the service definition's
`api.routes`, and the adapter file. Fire reads the adapter first and the service definition when
there is no adapter, and serves nothing when the two differ.

The adapter file is the one statement. It is the document about what Fire's router does with an
engine — the shape, the prefix, the routes, the field maps — and it is the one Fire reads first.
The validator holds the others to it:

- an engine with a managed service definition has an adapter file (`C05_NO_ADAPTER`), so the
  fallback is never the only statement;
- the definition's `api.adapter` and `api.routes` equal the adapter's `kind` and `routes`
  (`C05_ROUTES_DISAGREE`), so the two can never disagree in a release;
- every route of the adapter is one the article's `api` says the engine offers
  (`C05_ROUTE_NOT_OFFERED`). The article's list is wider on purpose: it describes the engine, and
  the adapter says what Fire serves through it.

`api` stays on the definition because it carries `auth`, and because a runtime's server has no
adapter file: nothing routes to it.

### KR-19 — stated on every download

Fire's rule is that an absent value is not known and is never read as "no". The schema says so
for each of the three. That alone would leave every plan saying "not known" about facts the
authors of this knowledge base know, so `kb validate` also requires the three of every pin that
is downloaded (a file shipped inside the release needs none). They are required by the validator
and not by the schema's `required` list, which Fire compares with its own type.

Every downloaded pin states them. For the model files of the first catalogue the value is what
the file's reviewed header says in prose, as data: none is gated or restricted and none needs an
acceptance step. The six archives of the brain's sidecar are release assets of an MIT-licensed
project, fetched without an account.

### What an older Fire does with a release that carries it

| File | What it states | An older Fire |
|---|---|---|
| `recipe.schema.json` | tightened (K-14 says why this is allowed once) | carries a recipe as an open object |
| `service.schema.json` | tightened: required fields, `api.auth`, the three references | carries a definition as an open object |
| `artifacts.schema.json` | two optional properties; `format` required of an archive, which every archive pin states | reads a pin through a type that keeps unknown properties; the required list it compares is unchanged |
| the pins | the three statements on every downloaded pin | reads all three as optional typed fields; a stated "no" raises no flag, as an absent value raises none |
| `result-row.schema.json` | optional properties | does not read raw rows; the index's aggregates are unchanged |
| `index-data.schema.json` | `engine` of a service entry may be a runtime's id | reads the key as a string |
| `index-recipes.schema.json` | a description | — |
| the provisional fact table | `plan.sequences` | not one of its contract points; not shipped |

### What this does not settle

- **What a `format` does to a value.** The schema says a value is encoded for the file's format;
  the encoding itself — a string in JSON, a quoted scalar in YAML — is Fire's code, and the first
  recipe that writes a file will be the first test of it. No recipe writes one.
- **The names an environment may not set.** Fire refuses a definition that sets a variable which
  changes what code a process loads. That list is the operating system's, so it is Fire's, and
  the validator does not carry a copy.
- **A service definition for the local brain's sidecar.** The place for it exists (KR-15). Writing
  it needs a `serve` recipe for the runtime, and the facts such a recipe would read — the context
  a brain is served with — are not facts of a plan.
- **The classes and flags the validator computes differ from Fire's own table in four places.**
  Stopping an external service is S4 here and S2 or S3 there; the `licence` flag is also raised
  here for a gated pin; `metered_network` is raised here for every download and there only on a
  metered connection; and `large_download` compares the variant's total here and each pin there.
  Fire computes its own and accepts an index that agrees or is stricter, so none of the four
  refuses a recipe. Where Fire's table is the stricter one this table follows it: switching the
  power plan is S3 in both (K-26). Which table is right in the four is not decided here.

## K-16 — Two requests that move what Fire compares

`KR-12` and `KR-14` of Fire's M3 specs. Each moves a point of this schema that Fire's types are
compared with, so they are answered together and apart from the rest, and **each has a guard that
keeps it from reaching a Fire that cannot read it**.

### KR-12 — how busy the machine was is a fact, for one reader

A speed measured on a busy machine is evidence of the load, not of the hardware, and whether a
figure is "busy" is a threshold. Thresholds are data. So:

- **The fact path has the root `load`**, with the two facts the request names:
  `load.cpu_other_percent`, the share of all logical processors' time used by everything but the
  engine being measured, and `load.memory_available_bytes`.
- **A result row's `conditions` carry `cpu_other_percent` and `memory_available_gib`**, both
  optional: absent means the counter could not be read, and is never written as nought.
- **Only the `require` of a benchmark profile may read `load`** (`C04_LOAD_OUTSIDE_BENCH`). The
  load is sampled around a measurement. It does not exist when a profile is taken, when a plan is
  made or when a variant is selected, so a condition over it anywhere else could never hold, and
  a parameter that read it would have no value.

The threshold itself is a profile's to state, as a proposal until rows exist to set it by.

That one rule is also the guard. A Fire that does not know the root reads a fact path through a
pattern without `load`, and reads articles, the class rules and the prior table through types: a
`load` condition in any of them would make that Fire unable to read the whole index file. A
benchmark profile reaches it as an open object, and such a Fire runs no benchmark. So nothing a
typed reader reads can carry the root.

### KR-14 — a buffer term may be measured

A term's `basis` may be `measured`, with `rows`: how many recorded loads the figure rests on.
`rows` is required of a measured term and refused on any other. This is what the proposal for the
engine's working memory (K-13) is to be replaced by.

**No article uses it, and the first one that does needs a decision.** A Fire that reads `basis`
through a closed list of two treats a term with a word or a property it does not know as a term
it cannot size. An article with one measured term is, to that Fire, an engine it cannot read:
every candidate on that engine becomes impossible to plan. That is the reader's stated behaviour
and it is the safe one; it means the word cannot simply be used.

So the schema allows it, and the validator warns where it is used (`C01_BUFFER_MEASURED`): a
release that carries a measured term must name the Fire it needs
(`kb compile --min-fire-version`).

### What moves, and what an older Fire sees

| Point Fire compares | Without them | With them |
|---|---|---|
| the pattern of a fact path (`predicate.schema.json`) | the other plain roots | the same and `load` |
| the members of a buffer term's basis (`article-engine.schema.json`) | `published`, `proposal` | the same and `measured` |

Fire's own comparison of the two repositories reports such a point until its types follow. No
article, rule, prior or recipe uses either: `load` stands only in the `require` of the benchmark
profiles, and no term is measured. Result rows are not shipped raw.

### What this does not settle

- **`load.cpu_busy_percent` and the total memory.** Fire's sample has both. The request names two
  facts and the root has those two; a third is one line when a profile needs it.
- **What a busy row is worth.** Kept, marked, not shared, not allowed to replace a prior: that is
  the estimator's rule over a profile's threshold, and nothing here decides it.

## K-17 — The first path: the processor build on 64-bit Windows

The first recipes of an engine: `install`, `serve` and `verify` of `engine.llama-cpp`, its service
definition, its adapter, the body of its proof and the benchmark profile of the text slot, for one
machine shape: 64-bit Windows, with the processor as the device the model runs on. The variant of
each recipe for that shape needs no elevation and changes nothing outside Fire's own folder: the
computed classes are S1, S1 and S0. The other systems and the card builds are K-21, K-24 and K-25;
where the system lacks the Visual C++ runtime an elevated twin of the install applies (K-28).

### Which archive runs on a processor without AVX2

The first machine this path runs on has AVX and F16C and neither AVX2 nor FMA. Whether the pinned
archive runs there is read from the publisher, not guessed.

- **There is one processor archive for 64-bit Windows.** The release of the pinned build lists 38
  assets; `llama-b12287-bin-win-cpu-x64.zip` is the only processor build for that platform. There
  is no separate asset per instruction set to choose between.
- **It is built for every level at once.** The release workflow builds it with the native tuning
  off, loadable backends on and every processor variant on, with a toolchain file that names the
  compiler and no instruction set. The build files then make one processor library per level:
  plain x86-64, SSE4.2, AVX, AVX with F16C, AVX with F16C and FMA, AVX2 with BMI2, and the AVX-512
  and later levels. Each library is compiled with its own level's flags.
- **The engine chooses when it starts.** It loads each processor library, asks it for a score,
  and keeps the highest. A library scores nothing when the processor lacks any feature it was
  built for, and more for each feature it uses.
- **The archive holds them.** Its listing has fourteen `ggml-cpu-*.dll`, the one for AVX with F16C
  among them. The listing is read from the archive itself, downloaded once and matched against the
  pin's size and digest; nothing in it is run for that.

So the pinned archive does not need AVX2, a processor with AVX and F16C gets the library built
for exactly that, and **no condition on `cpu.isa` is written**. What this is not: a run. The
variant says `derived`: this project has recorded no load on such a processor. The install's own
verification — listing the engine's devices, which loads its libraries — is where a build the
processor cannot run would stop, before any model is fetched.

### One pin for one file

The archive is the file the local brain's sidecar pins as
`llama-server-sidecar.b12287.win-x64.cpu`. K-04's rule holds: a pin is a file. The engine's
recipe names that pin, and the two installs are separate folders, `engines/llama-cpp/b12287` and
`engines/llama-server-sidecar/b12287`. The pin's id and kind say "sidecar" and "runtime"; renaming
either would change an id other things name, for no change in what is downloaded. The pin states
what the archive becomes: 64,501,533 bytes in 52 files.

The sidecar's own install recipe asks for four times the archive's size of free room: counted, the
archive and what it unpacks to are 3.6 times its size, so three times is too little.

### What a variant asks, and what it must not ask

`os.family`, `os.arch` and `summary.best_device_id eq cpu`. The third is what keeps a processor
build off a machine whose plan puts layers on a card; such a machine takes a card variant (K-21,
K-24).

Two things a recipe of this kind would naturally ask are left out, each because it cannot hold
while a plan is made:

- **"The engine is installed."** A plan lists install, serve and verify together, before anything
  is installed. A `serve` that required it could never be planned beside the install it follows.
- **Room on the disk, as a multiple of the download.** What the archive becomes is on its pin, so
  the room is counted with the plan's other downloads. A second condition here would count it
  twice, and a Fire that cannot evaluate a computed bound while planning would find the condition
  unknown and refuse every candidate on the engine.

### What the server is started with

Everything the plan was computed for, and the plan's name for the model:

| Argument | Value | Why |
|---|---|---|
| `--host` | `127.0.0.1` | loopback only |
| `--port` | `{port}` | Fire's choice |
| `--model`, `--alias` | the stored file; the model's id | so that no answer carries a path |
| `--ctx-size` | `plan.context` | the context the memory was planned for |
| `--parallel` | `plan.sequences` | unset, the server takes four that share one cache |
| `--threads` | `cpu.cores.performance` | what the engine's own default counts: the fast cores |
| `--fit off`, `--cache-ram 0` | literals | below |
| `--ctx-checkpoints` | the parameter `ctx_checkpoints`, one | below, and K-20 |
| `--no-webui`, `--offline` | literals | no page of its own, and no fetching by itself |

The key is an environment value, `LLAMA_API_KEY`, never an argument, and `api.auth` is `bearer`.
The definition also passes `--kv-unified` and `--jinja` (K-28), the layer count of a plan that
splits a model (K-24) and five tuning knobs at the pinned build's own defaults (K-59).

**`sequences` is held to what the plan counts, by its range.** The server divides the context it
is given among its sequences unless they share one cache: with two sequences the same `--ctx-size`
is half the context each, or the whole on a shared cache, and a plan's context has to mean one of
the two. It means the cache the sequences share: the server is started with one shared cache and
the range is one or two (K-28). A plan for more is refused by the parameter's range instead of
being served as something else.

**Two things are switched off and one is limited, and each is a proposal.** A plan's memory is the
weights, the context cache, the fixed state and the engine's buffers. The server holds more by
default: it adjusts what was left unset to fit free memory; it keeps a cache of finished prompts
in system memory, up to 8,192 MiB; and it saves up to 32 states of a sequence, which a model that
keeps a fixed state per layer pays for at that state's size each. The plan this path is first
made for leaves about 32 MiB spare, so nothing a plan does not count is left on: the fitting and
the prompt cache are off, and one state is saved, which the engine's article counts as a buffer
term (K-20). The cost of the prompt cache's absence is speed: a request that does not continue the
conversation the slot holds is read again from the start, and so is the turn after it. What
replaces each is a term the planner can count, or the figure of the first recorded loads.

### What is read back

`verify` asks the running server for its properties. The number of sequences and the model's name
are compared exactly. The context is compared as "at least": the engine rounds the context it is
given up to a multiple of 256 tokens, so a plan for a number that is not one is served a little
more, and an exact comparison would fail a server that does as it was told.

The proof and the serve recipe's real turn ask that tokens were generated, not that the answer is
not empty. A model that thinks first can spend eight tokens thinking and answer nothing, with the
engine working as it should. The verify recipe's last step asks a question with a known one-word
answer, found in the answer or in the model's reasoning (K-25).

### The benchmark profile

`bench.text-default`: the load, the time to the first token, prompt processing over 512 tokens
and generation over 64, three times after one warm-up, on mains power and with other programs
using at most a fifth of the processor's time. No `benchmark` or `tune` recipe is written: a run
does what is Fire's own in those states, and the profile is what it reads.

### Every proposal, in one place

| Where | Value | Replaced by |
|---|---|---|
| service `ready` | 900 s | the first recorded load times |
| service `proof` | 600 s | the first recorded proof times |
| service `stop.grace_s` | 10 s | the first recorded stops |
| service `restart.max_in_10_min` | 3 | the first recorded restarts |
| `--fit off`, `--cache-ram 0` | off | a term the planner counts, or a measured figure |
| proof body `max_tokens` | 8 | the same proof times |
| profile `tg` tokens | 64 | the spread of the first rows |
| profile `ttft` prompt | 32 tokens | the same rows |
| profile `repetitions`, `warmup` | 3, 1 | the same rows |
| profile `load.cpu_other_percent` | at most 20 | rows of one machine at several loads |

The one context checkpoint is a proposal as well; what it rests on is in K-20. Published, not
proposed: the pin's size and digest; the archive's unpacked size and entries (counted); the
options and their defaults; the routes.

### What an older Fire does with a release that carries them

A Fire that carries a recipe, a definition, an adapter and a profile as open objects reads them
as it reads the rest of a release: no shape it reads through a type changes. What changes is what
it plans. That Fire turns each recipe an engine's article declares into a step, and refuses a
candidate when a recipe has no variant for the machine:

- on 64-bit Windows with the processor as the best device, its plan lists three steps;
- **on a machine no variant applies to, its plan is incomplete.** That is the honest answer —
  there is no way to set such a machine up — and it holds for each machine shape until that shape
  has variants (K-21, K-24, K-25).

### What this path asks of the schema

- **A program path per platform.** The Windows archive holds the server as an `.exe` at its root;
  the Linux and macOS archives hold it under a folder named after the build and without the
  suffix. A parameter cannot carry the path: a parameter has one default, and a recipe's
  parameters are not per variant. So a definition's `exec.bin` names a path per system (K-24).
- **Memory that grows with the model's fixed state.** A context checkpoint costs the model's
  state size, which neither a fixed size nor a size per vocabulary entry says. A buffer term has
  a shape for it, and the one checkpoint is planned (K-20).
- **What a plan's context means for several sequences**: the cache they share (K-28).

### Written elsewhere, and not written

Written elsewhere: the engine's card builds and its processor builds for Windows on ARM, Linux
and macOS (K-21, K-24, K-25); the cache type and flash attention as parameters a tuning run
varies (K-59). Not written: a service definition for the sidecar; `uninstall` (removing is Fire's
undo of the install); a troubleshooting article for a processor the build cannot run.

## K-18 — The time box of a tuning, and what a row and a profile say about load

Three things Fire's measurement work asks for. One of them needs no new place.

### The time box, and what it rests on

The time box of a tuning is `tuning.budget_seconds: 300` in `policy/thresholds.yaml`. It compiles
into `index/policy.json` at `thresholds.tuning.budget_seconds`, and Fire's type for the thresholds
policy reads it by that name. Two keys stand beside the figure: `basis`, which is `proposal` or
`measured`, and for a proposal a `note` saying what replaces it. Both travel into the index beside
the number, because a comment that calls the figure a proposal does not reach a release.

- **A policy, not the engine's tuning article.** The article lists an engine's knobs and their
  order. How long a setup may spend is a judgement about the person waiting, which is the same
  for every engine, and the article says so itself: its own `budget.seconds` is null, "so the
  thresholds policy decides". An engine that needs another figure states it there, and that one
  then holds for it; none does.
- **One figure, not one per intent or class.** The box is the run's: a slow machine tries fewer
  settings, it does not run longer. A figure per hardware class would be a second way of saying
  how slow a machine is, with nothing measured behind either.
- **What the validator refuses.** A `tuning` block that does not state its `basis`, a proposal
  without a note, and — `C05_NO_TUNING_BUDGET` — a tuning article that leaves its time box to a
  policy that states none: Fire holds no such number, so a run would tune nothing.

**What 300 seconds means on the first path.** The text profile generates 64 tokens three times
after one warm-up. On a machine that generates half a token a second that alone is more than
eight minutes, so the box ends inside the first setting and a tuning there measures what the plan
started and nothing else. That is the box working as written, and it is also the first thing the
recorded tunings will show: whether the box, the profile or both are wrong for a slow machine.

### What a row may say

All optional; no other field of a row is renamed or tightened.

| Field | Says |
|---|---|
| `conditions.load_window_ms` | how long the window was that the row's load figures cover |
| `conditions.cpu_busy_percent`, `conditions.logical_processors` | everything's share of the processor, the engine included, and how many processors the percentages are of |
| `conditions.require_held` | whether the profile's `require` held while the row was measured |
| `measurements[].engine_prompt_tokens`, `engine_completion_tokens` | the counts the engine itself stated, beside `tokens` and `prompt_tokens`, which are what the profile asked for |
| `measurements[].prompt_sizing` | `estimate` when the input was sized with the release's token estimator, so that the asked figure is an estimate; `engine` when the engine's own tokeniser sized it |
| `measurements[].in_flight`, `queued_ms` | what else the engine was serving, and how long the request waited |
| `estimate_at_time.ttft_ms`, `load_ms` | what the plan showed for the time to the first token and for the load time |

Neither count corrects the other: a row states what was asked and what the engine says it read,
and a reader sees both. A row carries no time of day, so the moment of a load sample is not in it.

**A row with `require_held: false` is refused under `results/rows`**, as a row measured on battery
is. It is evidence of the load and not of the hardware; it stays on the machine that measured it.
The field exists so that such a row can be told apart there.

None of these enters `index/results.json`: its medians are computed from the same figures with or
without them, and a test compiles one tree with the fields and one without and compares the file.

### A condition may be not known

A row states `conditions.on_ac` and `conditions.thermal_throttle`. A probe cannot always tell
either, and Fire never writes "not known" as `false`. Were both required as booleans, a machine
whose system does not report its thermal state could state no row at all — and the machine the
first path runs on is one: its recorded profile has no thermal state.

So both are required and both may be `null`. A row always says something about the two conditions
it is accepted on, and `null` is the statement that the machine could not tell.

| Value | Under `results/rows` | In a median of `index/results.json` |
|---|---|---|
| on mains and not throttled, both known | accepted | counted |
| on battery, or throttled | refused | — |
| either one `null` | accepted | not counted |

Not known is its own value. It is not "no", so the row is not refused; it is not "yes", so no
median rests on it: the compiler's rule asks for each condition to be known to be good. The row is
counted in `rows_total`, and is there for whoever derives a prior by hand to weigh.

A row with two booleans validates and compiles the same. No Fire reads raw rows, and
`index/results.json` keeps its shape.

**What it does not settle.** On a platform that never reports a thermal state, no row enters a
median. That is the honest reading of what is known, and it is a real cost: an estimate at the
level of exact hits cannot come from such machines. The way out is a signal the probe can read
there, or a rule that accepts a row whose own spread shows it was steady. Neither is written
here, because neither has been measured.

### Two loads, kept apart

A full probe records, beside each of its own measurements, the load that measurement ran under:
`measurements.entries[].load`. The provisional fact table lists it as the probe writes it.

It is **not** the fact root `load`. The root is the load a benchmark is running under at the
moment it runs, and only a benchmark profile's `require` reads it (K-16). A measurement's load is
a record in a profile, of something that is over. No predicate can name it — `measurements` is
not a root of a fact path — and nothing reads it. When something does, it will be a rule about
whether a recorded bandwidth may be believed, and it gets its own decision then.

## K-19 — The second engine: TensorFold, installable and not yet served

*Since 2026-12-13 the engine has a `serve` recipe and its pin is 1.4.2: K-64. What follows is the state before it.*

TensorFold is one of the engines Fire installs. **Nothing of it has been run**: no machine of this
project has a card the engine supports, so every variant is `derived`, and every figure the engine
does not publish itself is a proposal. Everything is read from the release API, the documentation
at the release tag, and the three archives, which are read once to be hashed and listed and never
unpacked or run (read 2026-11-19).

The engine has an article, an adapter, an `install` recipe of three variants
(`engines/tensorfold/`) and three pins (`artifacts/tensorfold.yaml`). It has no `serve`, no
`verify`, no service definition with its proof body, and no model build. The reason is one fact,
below.

### The pinned build: 1.2.10

Tag `v1.2.10` is an annotated tag on commit `2a674b552498739e783a31c2573fc9ccf4d8cc0d`, tagged
2026-11-18, and is not a prerelease (K-40). The project publishes a numbered release most days, 14
of them between 2026-10-25 and 2026-11-13, and its default branch moves past each one at once, so
following the newest would mean a different engine every other day; the pin is a choice, reviewed
when it moves.

Each archive's digest is stated three times and the three agree: the release API's `digest`, the
publisher's checksum file beside the archive, and the SHA-256 of the archive's bytes. The
publisher's signature over the checksum file is not verified, and no statement rests on it (K-40).
The pin carries `version: "1.2.10"` and no `build`, because the project numbers releases that way;
the install recipe uses `{pin.version}`.

### Platforms

| Platform | Release asset | Variant | Why |
|---|---|---|---|
| macOS, Apple silicon | yes, Metal | `macos-arm64-metal` | built for the M1 instruction set and macOS 13; Metal comes with the system |
| Linux x86-64, NVIDIA | yes, CUDA 13 | `linux-x64-cuda` | |
| Linux 64-bit ARM, NVIDIA | yes, CUDA 13 | `linux-arm64-cuda` | the GB10 machines are this platform |
| Windows, NVIDIA or AMD | no: a source build only | none | Fire does not build engines |
| AMD (HIP) or Intel (Level Zero) graphics on Linux | no: source builds and local runs | none | the same |
| Processor alone, any system | no backend exists | none | nothing to run |

A Linux variant asks for an NVIDIA best card with compute capability 8.0, 8.6, 12.0 or 12.1 and a
driver of version 580 or newer. The release carries GPU code for exactly those four generations;
the publisher says 8.9 builds from source and no release image is qualified on it, so 8.9 is left
out although the vendor's binary rules would let the 8.6 code load there. The machine shape the
evaluation fixtures use for a Linux NVIDIA server is 8.9, so it has no variant, and that is the
honest answer for it. The driver floor is the publisher's: its code is built with CUDA 13 and it
refuses an older driver when it starts.

Two requirements are not asked by the variants: C library 2.28 or newer on Linux, and macOS 13 or
newer. The fact table holds both (`os.libc_version`, `os.version`; K-22) and the variants do not
read them. A system below either fails the install's first verification step, where the program
is loaded. That step and the next, `--version` and `capabilities --json`,
are what the publisher names as needing no card, driver or model. So the install proves that the
pinned program runs on the system and nothing about the card; the card is first used when the
engine serves.

### Why there is no `serve`

**The engine loads a model as a folder** — configuration, tokenizer, chat template and one or more
weight files, or a model host's cache holding them — and no model entry holds a folder build this
engine loads (a folder build is K-08 item 2's shape, K-43). So:

- No model entry names a build this engine loads, so no candidate names `engine.tensorfold` and
  the engine is never planned. The article's `recipes` is `[install]` and nothing more.
- A `serve` recipe hands the engine its folder through `ref: model_folder` (K-43), never through
  `ref: model`, which is "the stored file of the model": a second meaning for that parameter is
  what K-14 refuses. It waits for the first folder build of a model this engine loads.
- Its GGUF path does not help: the pinned build has a reader for GGUF headers for one family and
  refuses a GGUF model for serving.

**One rule follows for whoever adds the first build:** a model entry must not name
`engine.tensorfold` before the article declares `serve`. A Fire plans the recipes an engine's
article declares; with `install` alone a plan would install the engine, store the model and serve
nothing.

### What the service definition will hold

Read from the pinned build's documentation, for whoever writes it:

- `serve` with the model folder as its argument; `--host 127.0.0.1`, `--port {port}`; `--name` the
  model's id; `--context` the plan's context; `--parallel` the plan's sequences, which the engine
  refuses at start when that many do not fit; `--prompt-cache-gib 0`, because the default cache of
  earlier prompts is sized from what is left after loading and no plan counts it.
- The key from the environment variable `TENSORFOLD_API_KEY`, never an argument, so `auth: bearer`.
  A key file would also do, and the engine refuses one other users can read.
- `GET /health` answers without a key, only `{"status":"ok"}` when keys are set, and 503 when the
  engine reports itself unhealthy. Whether the server listens while the model is still loading is
  not stated, so what a readiness probe sees during a load is not established.
- A verification can read back the context from `/v1/models`: each entry carries `context_length`,
  the loaded engine's effective window after any fitting at start.

**What the plan's context means here.** `--context` bounds one request's prompt and reply, and the
engine must fit every parallel stream at that context beside the weights. So for this engine a
plan's context is per sequence, and memory grows with the number of sequences. For llama.cpp the
sequences share one context (K-17). No article field says which an engine does; request 4 below.

### Memory, with its basis

| What | Basis | Where it stands |
|---|---|---|
| The engine's working memory | **proposal**: 1 GiB | the article's one buffer term. The engine prices prompt-chunk activations and draft rows itself at load and publishes no size; on a card, the driver context and the kernels loaded with it sit beside the model. Twice llama.cpp's proposal for that reason. Replaced by the first recorded load |
| Cache precision | published | activations bf16 and linear-attention state fp32 for the smallest Qwen3.5 model: the same sizes the model entries compute with. On CUDA the Qwen3.8 27B model can keep an FP8 cache instead |
| When the cache is taken | published | the smallest Qwen3.5 model sizes its cache per request; the Qwen3.8 27B model reserves its streams' caches and prompt scratch at start |
| Cache of earlier prompts | published | on by default for most families: half the room left after streams on Metal and unified CUDA machines, 8 GiB of system memory beside a discrete card; the smallest Qwen3.5 model keeps none unless asked. `--prompt-cache-gib 0` turns it off |
| Fitting at start | published | the engine reduces the context to what fits and says so on its memory route; it refuses a stream count that does not fit |

### Builds of catalogue models that exist, not pinned

Checkpoints the publisher's documentation names, read at release 1.2.8, for models this knowledge
base carries. Sizes are the model host's per-file `size` at the revision; every repository is
Apache-2.0 and not gated. The host publishes a SHA-256 only for its large files, so pinning a
folder also means hashing the small ones once.

| Model entry | Checkpoint at revision | Files, bytes | Checked by the publisher on |
|---|---|---|---|
| `model.qwen3-5-2b` | `mlx-community/Qwen3.5-2B-MLX-4bit` at `93760be4f1f69842a46bc13dbdc0f19e291392a3` | 12, 1,749,083,534 | one M5 Max Mac; one GB10 |
| `model.qwen3-8-27b` | `TensorFold/Qwen3.8-27B-MLX-4bit` at `22d8d538154e0e5b6f8dcb1fcc74a60a0798104c` | 17 (three weight files), 16,081,520,999 | M5 Max and M3 Ultra Macs; one GB10 |
| (its drafter, optional) | `z-lab/Qwen3.8-27B-DFlash2` at `50307d4c4cde6860d4eee73e2547cd786fe8e8a4` | 5, 3,849,113,002 | the same |
| `model.qwen3-6-35b-a3b` | `TensorFold/Qwen3.6-35B-A3B-MLX-4bit-MTP` at `81169a9bc511a27c1b4eedb77a2cd98ced431847` | 18, 20,904,565,440 | one GB10; the Mac path is not documented as native |
| `model.qwen3-6-35b-a3b` | `nvidia/Qwen3.6-35B-A3B-NVFP4` at `1355db6a052410cfd62085d94b58866fd0f2c3c5` | 17, 23,462,477,857 | one GB10 |

The others have no build this engine serves natively at 1.2.8: Gemma 4 12B needs a conversion that
runs Python first; the Gemma 4 26B mixture-of-experts model is documented as Python-only; the 4B
and 9B Qwen3.5 models have no qualified loader (the smallest model's loader accepts its own size
only); the 122B Qwen3.5 model and both gpt-oss models are not listed.

### The other fields

- **`capabilities.batching: continuous`.** Parallel requests decode together in shared rounds,
  prompts are filled a chunk at a time between those rounds, and each request holds its own
  window rather than a share of one, which is not what `slots` describes for llama.cpp.
- **`vision: native`** for the families whose checkpoints carry an image tower; on CUDA it also
  needs a vendor library the archive does not ship. **`multi_gpu: tensor-parallel`**: ranked
  families split across two to eight cards or machines. **`moe_offload: false`**: there is no
  processor backend to hold experts.
- **`priority`**: 60 for the two speed intents and 50 for the rest, on Linux and macOS with a card
  as the best device. Below llama.cpp everywhere, because nothing of this one is measured
  here; a little higher for speed because speed on these cards is the publisher's case. A
  proposal, replaced by measured rows.
- **`hardening`**: the program has no updater of its own (its update-check switch is accepted
  only so old command lines keep working; updates go through a package manager or a new archive),
  uploads a benchmark only when told to publish one, and sends searches out only in an opt-in
  research mode. It downloads no model when it starts. Read, not observed.
- **Licence.** Apache-2.0. The archives' third-party notices also carry two model vendors'
  licences and one hardware vendor's; the notices name them for configuration fixtures, test files
  and reference ports in the source tree's HIP, Intel and test code, none of which the CUDA and
  Metal releases are built from. So no pin is marked restricted. That reading is of the notices,
  not of the binaries.
- **Not pinned:** a second macOS asset of the release, a separate engine archive the documentation
  does not describe, published with no checksum file.

### Naming

An engine Fire installs is named plainly, with its repository and its publisher. Every release
asset's address and the article's required `upstream` field name the account that owns the
engine's repository, so neither the engine's name nor that account stands on the naming
deny-list: with either on it, nothing for the engine passes the naming check.

### What an older Fire does with a release that carries it

- **The install recipe**: a recipe it reads as it reads the others. No candidate names the engine,
  so no plan lists it.
- **The pins**: kind `engine-archive`, format `tar.gz`, every field one that Fire's pin type
  reads, required fields unchanged.
- **The article**: Fire types an engine's `buffers` and keeps the rest open. The one term has the
  shape and basis llama.cpp's fixed terms have; a `pin` with `version` and no `build` is in the
  open part.
- **The adapter**: the same kind and routes as llama.cpp's. Nothing routes to it.
- **Hosts**: unchanged. A release asset on `github.com` is allowed.

### Requests to Fire

1. **A model build made of several files, stored as one folder**, with a parameter kind that hands
   an engine that folder. It is K-08 item 2 seen from the engine side, and every `serve` for this
   engine needs it. **Built**: a build's `folder`, one pin for each file, and `ref: model_folder`
   (K-43).
2. **The C library's version on Linux and a comparable macOS version as facts**, so an install can
   be refused while planning rather than failing at its first verification step. **Built**:
   `os.libc_version` and `os.version` are versions in the fact table (K-22).
3. **An Apple GPU generation the conditions can compare.** Several families need the tensor units
   of the M5 generation. `gpus[].compute.metal_family` is a fact; whether its values separate M5
   from earlier chips is not written down, and a `serve` variant needs it.
4. **What a plan's context covers.** For this engine each sequence holds the whole context; for
   llama.cpp the sequences share it. The planner needs that per engine, from an article field,
   before a plan for more than one sequence can be served by this engine.
5. **A companion for a build that is a folder of its own**: the Qwen3.8 27B model's speed case on
   this engine rests on a separate drafter folder, and a build's `parts` are single files (K-08
   item 3). **Not needed for this one**: the drafter's files stand inside the model's folder (K-70).

## K-20 — One context checkpoint, counted as a buffer

### What no checkpoint costs

Without a context checkpoint a hybrid model reads its whole prompt again at every turn. The first
path's model (K-17), Qwen3.5 2B, is hybrid: 18 of its 24 layers keep a fixed state that cannot be
rolled back. Measured through Fire's `/v1` on the pinned build started with `--ctx-checkpoints 0`,
two turns of one conversation: the second turn's 693 prompt tokens are all read again, none from
cache, 17.0 s of prompt for a turn that adds about twenty tokens. At that machine's speed of
reading a prompt, a conversation of 10,000 tokens waits more than three minutes before every
answer.

### What the engine does

Read at the pinned build `b12287`, as text (read 2026-11-15). Paths are the engine's repository;
line numbers are at that tag.

1. **What the option is.** `common/arg.cpp:1669-1675`: `--ctx-checkpoints N` is the most context
   checkpoints kept **per slot**; `common/common.h:654` makes it 32 by default. Beside it,
   `--checkpoint-min-step` (`common/common.h:656`, 8,192 tokens) spaces checkpoints in a long
   prompt, and `--cache-ram` (`common/common.h:657`, 8,192 MiB) sizes the prompt cache.
2. **Which models take checkpoints.** At start the server tries to remove the last token of a
   test sequence (`common/common.cpp:1584-1622`). A model whose memory can be cut back anywhere is
   `PART`; one that can only be cleared whole, a recurrent or hybrid one, is `FULL`
   (`common/common.h:1072-1075`). A checkpoint is taken only for a completion, and only when the
   model is `FULL`, keeps bounded rollback snapshots (`RS`), or has sliding-window layers
   (`tools/server/server-context.cpp:4414-4427`). **A model with full attention only takes
   none.**
3. **What one checkpoint holds.** The server saves the sequence's state with the flag
   `PARTIAL_ONLY` (`server-context.cpp:2783`; `include/llama.h:929`) into a buffer in system
   memory (`common/common.h:1325-1340`, `common/common.cpp:2444-2459`). With that flag a cache
   without a window writes nothing (`src/llama-kv-cache.cpp:2239-2241`), a cache with a window
   writes only the cells inside the window (`llama-kv-cache.cpp:2262-2266`), and the recurrent
   part writes the sequence's whole cell: one row of the convolution history and one of the
   state per layer (`src/llama-memory-recurrent.cpp:102-104`, `783-862`). A hybrid model writes
   both parts (`src/llama-memory-hybrid.cpp:191-194`). So **one checkpoint is the fixed state of
   the linear layers plus the window of the sliding layers**, whatever the context, and nothing of
   the full layers.
4. **When one is taken.** A prompt is split so that a batch ends at the start of the last user
   message and 4 + 512 and 4 tokens before the prompt's end (`server-context.cpp:4525-4554`;
   512 is the physical batch, `common/common.h:473`). Before each such batch is decoded the state
   is saved (`server-context.cpp:4580-4611`). The last one saved is four tokens before the end:
   the tokens a chat template adds to open the answer, which it renders differently once the
   answer is history.
5. **When one is restored.** The next request first keeps what it shares with the slot's tokens
   (`server-context.cpp:4123`). If the memory cannot be cut back to that point, the newest
   checkpoint at or before it is loaded and only what follows is read
   (`server-context.cpp:4270-4313`); with none, the whole prompt is read again
   (`server-context.cpp:4315-4320`), which is what the measurement shows. Checkpoints past the
   shared part are dropped (`server-context.cpp:4324-4335`).
6. **How the list is kept.** When it is full, a checkpoint from an earlier request that lies
   within the minimum step of an older one goes first, then the oldest
   (`server-context.cpp:2727-2758`); one at the same position is replaced
   (`server-context.cpp:2760-2771`).
7. **The prompt cache is something else.** `--cache-ram` keeps whole states of earlier prompts
   in system memory (`server-context.cpp:1597-1608`) and is used when a request is given a slot
   (`server-context.cpp:1880-1900`). With one slot, the slot keeps its own tokens and checkpoints
   between requests without it. **Reuse within one conversation does not need it.**

### The number: one

A list of one always holds the newest checkpoint, and the newest is the one four tokens before
the end of the last prompt, which is the one the conversation's next turn restores (items 4 to
6). One is therefore the smallest number that gives reuse across a chat. A second copy would
serve one more case, an edited or regenerated last question, at the state's size again; no
request asks for it, and the first path's plan (K-17) has about 32 MiB to spare.

The serve recipe passes it as the parameter `ctx_checkpoints`, a stated value: `default: 1`,
`from: user`, `range` one to one. The range is a guard, as the range of `sequences` is (K-17): the
engine's article counts exactly one copy, so any other number would start something the plan does
not count, and is refused. It is a **proposal**, with what it rests on in the recipe and in the
term's note.

`--cache-ram` stays 0 (item 7), and so does `--fit`.

### The term

On the engine's article: `checkpoints`, `snapshots_per_sequence: 1`, `basis: proposal`. A term
needs a shape that grows with the model's state, and neither a fixed size nor a size that follows
from the vocabulary does (K-13), so the buffer term has a **third shape**:

| Field | Meaning |
|---|---|
| `snapshots_per_sequence` | that many copies, for every sequence served at once, of the part of a sequence that cannot be cut back: the `state_bytes_per_seq` of the model entry's `linear` groups, plus the cache of its `sliding` groups at their `window` |

A model with full groups only has none, so the term is nought for it, as the engine takes no
checkpoint for it (item 2). The schema allows exactly one shape on a term.

**For Qwen3.5 2B** the term adds 18,874,368 bytes (18 MiB) to every plan of the model on this
engine, whatever the context: beside the weights, the cache, 18 MiB of state and the engine's
other buffers, the plan carries the state a second time.

### What it does not count, and where it errs

- **The convolution history.** The model entries leave out the short convolution state beside a
  linear layer's state (`guide.hybrid-attention-and-kv`). The engine copies both (item 3). For
  the 2B model a copy is 20,201,472 bytes, 7 % more than the entry's state; the term inherits the
  entry's figure, and the entry is where it is to be corrected.
- **Where the copies live.** In system memory (item 3). A planner places buffers on the best
  device, so a plan with layers on a card counts them there: over on the card, under in system
  memory, by the copy's size.
- **The prompt cache's absence.** A request that does not continue the conversation the slot
  holds drops its checkpoints (item 5), so that request and the conversation's next turn are read
  in full. Clients that send a side request between turns, a title for instance, pay that.

### What a second turn costs with one checkpoint

The same two turns: the second restores the checkpoint at 674 tokens (678 less the four the
template drops), keeps them from cache and reads the 19 new ones: at the measured speed about
half a second, against 17.0 s without one. That is computed, not measured. It rests on the
template dropping no more than those four tokens; if it drops more, one checkpoint does not reach
and the turn is read in full.

### What an older Fire does with a release that carries it

A Fire from before the shape reads a buffer term with a property it does not know as a term it
cannot size. To that Fire the engine article cannot be planned on: every candidate on the engine
is refused with `BUFFERS_UNKNOWN`, naming the term. That is its stated, safe behaviour, the same
as for a measured term (K-16), and the validator warns where the shape is used
(`C01_BUFFER_SNAPSHOTS`). A release that carries the shape names the Fire it needs in its
manifest's `min_fire_version` (K-52). The recipe's parameter is read by every Fire: a stated value
is its default.

## K-21 — Every hardware family, for text: what is installed and what cannot be yet

Spec K01 (`specs/K01-m4-families/spec.md`) holds the detail: the table of archives, every
condition and the requests to Fire. The rules a reader would otherwise have to rediscover are here;
K-24 and K-25 state what the further shapes add.

### An archive is installed only when its backend can load under Fire

Fire starts a program with an environment built from nothing: on Windows no search path at all, on
Linux and macOS `/usr/bin:/bin`, and no loader variable anywhere. A backend library is loaded by the
engine at start; if a library it imports is neither in the program's folder nor in the system's, the
backend is skipped **without an error** and the engine runs on the processor. So what an archive
holds is read, not assumed: the import tables, run paths and links of the processor, Vulkan and
Metal archives are read as data from one download of each, hashed (each digest equal to the release
API's). K-24 says what the CUDA archives rest on.

On 64-bit Windows the processor and Vulkan builds import only what is in the archive, the Visual
C++ runtime, and `vulkan-1.dll`, which every current GPU driver installs in the system folder.
CUDA's backend imports `cublas64_13.dll` and `cublasLt64_13.dll`, which are in a second archive
meant to be unpacked beside it: it loads only when both archives are unpacked into one folder
(K-24). HIP's imports `hipblas.dll`, which the release expects on the search path of a developer
install; SYCL's imports `libimalloc.dll` and `mkl_intel_thread.3.dll`, which the archive does not
hold. Neither is installed: **an AMD or Intel card on Windows is served through Vulkan**, and so is
an NVIDIA card that neither CUDA variant accepts.

### The article's backend list starts with what Fire installs

Fire takes a candidate's backend from the install variant the machine selects, which states it
(spec R-K01-4, K-24). The article's `platforms` list is read only where no variant is selected: the
first listed backend the best device can run. A list that names CUDA first would make every NVIDIA
estimate a CUDA estimate for a machine that gets the Vulkan build. So the list starts with what
Fire installs, in the order it prefers there: Vulkan on a card, the processor build otherwise,
Metal on Apple silicon. CUDA stays after Vulkan, so an NVIDIA card no variant applies to keeps a
CUDA estimate. HIP, SYCL and OpenVINO are not listed, because no variant installs them and no prior
describes them.

### Unknown is not a yes

A Vulkan variant asks for `gpus[best].backends.vulkan eq ok`, the probe's statement that the Vulkan
loader enumerated the card. A profile that says `unknown` there gets **no Vulkan variant**. The
alternative, trusting the install's own device listing to catch a missing driver as K-17 trusts it
with the processor's instruction sets, is rejected: a missing instruction set has no fact to ask, a
missing Vulkan driver has one, and Fire's own choice of a backend refuses `unknown` too.

The install's verification proves the backend as well: it lists the engine's devices and requires
one of its own (`Vulkan0:`, `MTL0:`), so a backend that is skipped stops the install before any
model is fetched.

### Linux and macOS: links in the archive, and the program in a folder

Every Linux and macOS archive holds links from a library's name to its versioned file (10 on Linux,
16 and 18 on macOS), so Fire's unpack accepts a link whose target is a plain name in the same
folder (spec R-K01-0); the brain sidecar's Linux and macOS install variants need the same. The
Windows archives keep the server at their root; the other systems keep it in a folder named after
the build, without a suffix, so the one service definition names a program per system (spec
R-K01-1, K-24). With both, these systems have install, serve and verify variants; none has run
(K-24).

### On a card, every layer goes on the card

The one service definition starts the Vulkan build with the processor build's arguments. With
`--fit off` and no layer count the pinned build puts every layer on the card, and flash attention
stays automatic. That is the plan when the plan places the whole model on the card. A plan that
splits a model between card and system memory states it, and the server is then told the plan's
layer count (spec R-K01-3, K-24). A split start without the count fails to allocate and ends before
it serves; it does not run silently slower.

### Priors, and the chip table

- **NVIDIA on Vulkan**, derived: the Vulkan table's flash-attention rows of NVIDIA cards with memory of
  their own, 42 rows pooled like the AMD and Intel rows. Median 299 GB/s, p10 to p90 109 to 656.
- **One row per Apple chip**, derived, M1 to M6: no profile carries an Apple chip's rated bandwidth,
  because the probe does not report it on macOS, so the fraction row cannot be used on a real Mac. A
  chip table is knowledge-base data (Fire's F02), and these rows are it; K-22 says what each is keyed
  on. They name no backend: on Apple silicon the GPU is reached through Metal and nothing else. The
  M1 to M4 rows are from a 2023 build; the table shows one chip a third faster on a later one, so
  their `high` is widened by that third.
- **Processor graphics on Vulkan**, proposal: the measured memory bandwidth as it is.

### Classes

`cpu-total` keeps the processor path plannable where available memory is not reported (macOS): total
less the larger of 8 GiB and half, a proposal. No card on macOS is claimed but Apple's unified
device: the Intel Mac build has its GPU backend off, so such a machine is a processor machine.

`apple-wired` stands before the other Apple rules: where the user has set the graphics wired-memory
limit, the limit less 1 GiB is the GPU's budget. The probe reads `iogpu.wired_limit_mb` and reports
it only when it is set; the fact stands in the fact table where the probe reports it (K-03). At the
system's default the next rule applies: `apple-working-set`, the budget Metal itself states (K-22),
and `apple-unified`, the device's share of memory less 4 GiB, only where neither figure is read.
`apple-unified` alone overstates the budget on larger Macs, where the system's own budget is a
share of memory well under the total less 4 GiB.

## K-22 — The fact table follows the probe as built

Spec K02 (`specs/K02-m4-probe-facts/spec.md`, D-K02-1 to D-K02-7) holds the detail.

### The table is the probe's, name for name

`schema/1/machine-profile.schema.json` is the table check 4 lints every fact path against (K-03).
Fire's probe writes the profile, and Fire generates its own schema of it. The table takes Fire's
names and closed enumerations, the backend states and the facts of Fire's F02 §7 among them. It
holds no name the probe never writes (`memory.type`, `pci.bus_id`, `os.distro.id`, `pcie.gen`,
`os.wsl.version`, `memory.numa_nodes`): a rule naming one is unknown on every machine, silently. It
differs from Fire's schema only in the three arrangements Fire's adapter gives the rules (`cpu.isa`
as a list, `storage[<role>]`, `summary.warnings`).

Fire's cross-repository drift test (`fire-types/tests/kb_schema_drift.rs`) compares the table's
enumerations with the probe's own (spec R-K02-1, Fire's F03 D-F03-45; K-27), so the two cannot drift
apart unseen.

### Which Apple chip, from what

A generation token is the accelerator's registry class; the Linux kernel's device trees say which
generation each number is (g13 the M1 family, g14 the M2's), and the class collapses Pro, Max and Ultra
into one letter, so the core count, which Apple publishes, tells them apart. Nothing citable maps the
M3 to M6 tokens, so those rows keep the GPU's name, which is Metal's own name for the device and a fact
the probe reads. The M1 and M2 rows take either, so a failed registry read loses nothing. Keying every
row on the name alone is rejected: it ties the table to a string, and the token is the probe's stable
reading of the hardware.

### Metal's working set is the GPU's budget at the default

`apple-unified` alone overstates the budget on larger Macs (K-21). The probe reads the system's own
budget, Metal's recommended maximum working set, and `apple-working-set` takes it, with the same
1 GiB kept for the display as `apple-wired`. It stands between the user's wired limit and
`apple-unified`.

### AMD's target on Windows is a table here

The probe cannot read the gfx target on Windows and leaves the map to the knowledge base. Fire has no
place to fill a fact from a table, so the table is the family rule's second branch, a list of PCI device
ids, limited to the targets the compute release supports on Windows and to ids AMD's own device table
states and no other source contradicts. It moves the family and the article, never the build: an AMD
card on Windows is served through Vulkan (K-21), whichever family it is in.

### What a plan shows

`fire plan` on what-if profiles, which are not in the repository, shows each rule doing what it
says: an M2 Max by token gets the M2 Max row where the name alone gives the M3 Pro's, the working
set gives 25 GiB where the share gives 32, an AMD card with id `744c` on Windows is `amd-rocm.m` and
`73bf` stays `amd-vulkan.m`, and the tags `vulkan-missing` and `memory-pressed` (D-K02-6) appear
where their facts say.

## K-23 — Engine knowledge for M4: devices, quality, and five claims checked

Spec K02 (`specs/K02-m4-probe-facts/spec.md`, D-K02-8 to D-K02-12).

### How the engine numbers devices: a guide, and the definition's `devices`

Fire never passes an engine's device number taken from the profile's order; it maps the plan's stable
id, from data the knowledge base keeps (Fire's F02 D-F02-53). That data is the service definition's
`devices` (spec R-K02-3, K-25), and `guide.llama-cpp-devices` holds what it is read from: the pinned
source, with file and line. The finding that shapes the field: the engine exposes a card's bus
address for Vulkan, CUDA and HIP but prints it in its load log and not in `--list-devices`, and SYCL
and Metal expose none. For CUDA the runtime itself takes the card's UUID, which the probe reads, so
CUDA needs no listing at all.

### Quality: one published benchmark per task

The ranker compares quality only when every candidate has a score for the task on one metric, so a mix
of sources is worth nothing to it. The one benchmark every publisher reports for every entry is GPQA
Diamond, which is `chat`; LiveCodeBench v6, reported for nine, is `coding`. No tool-use benchmark is
reported widely enough or in settings close enough to be `agent`. Each figure is the publisher's own,
from the card at the pinned revision (gpt-oss's from its model card, at high reasoning effort; its
LiveCodeBench figures from Qwen's cards, which is the only primary source that gives them). Two
caveats: Qwen3.5 2B's figure is labelled GPQA, not GPQA Diamond, and is measured in thinking mode,
which is not that model's default; and the settings differ between publishers. The scale is the
benchmark's percentage, which a weighted geometric mean needs no conversion of. The two
`aa_intelligence_index` rows stand after these: the ranker reads the first row per task, so they are
not read, and their figures are not checked against a primary source.

A build of a model shares the model's score; how much a build loses is the fidelity term's, and a build
row is written only where a primary source states the build's own figure (gpt-oss's MXFP4 is the build
its publisher evaluated; Google's four-bit QAT builds are said to stay close, with no number). Fire
reads the task and the build rows where it ranks by quality (spec R-K02-4, K-27).

### Five claims, checked against the pinned source

Two confirmed and recorded: a mixed K and V cache on Metal runs attention on the processor
(`fix.metal-mixed-kv-types`), and the context is padded to a multiple of 256. One confirmed in part: the
CUDA build compiles flash attention for equal q4_0, q8_0, f16, bf16 and f8 pairs and converts any other
pair to f16 on the card; it does not fall back to the processor. Two refuted and not recorded as facts:
CUDA graphs are switched off below compute capability 7.0 only, on every system; and the number of
context checkpoints has no Apple-specific default (K-20's one stays).

### What needs a shape of its own

The served context is checked against the plan's. Judging an answer's content across the answer and
its reasoning is a check that finds a word in one of several members (spec R-K02-5, K-25). A context
floor per workload and the margin rule are the intents policy's `workloads` and `offload_margin`
(spec R-K02-7, K-27). Counting restarts while waiting for readiness is asked of Fire (spec R-K02-6).

## K-24 — Every family runs a whole plan: a program per system, the CUDA build from two archives, the split passed

Spec K01 §9 (`specs/K01-m4-families/spec.md`). Fire carries what K-21 needs of it: links in an
archive (R-K01-0), a program per system (R-K01-1), several archives into one folder (R-K01-2), the
plan's layer placement as two facts (R-K01-3) and a candidate's backend from the variant the machine
selects (R-K01-4). The schema holds the four shapes.

### One definition, a program per system

The Windows archives keep the server at their root, the Linux and macOS archives in a folder named
after the build. A second definition would repeat every argument, probe and policy for one string,
so `exec.bin` names a path per system and Fire takes the one for the machine the plan is for. A
variant fixed to a system whose definition names no program for it is refused by the validator.
**A Fire that predates the shape cannot read the service index of a release that carries it**: such
a release is for a Fire that carries the four shapes.

### The CUDA build on Windows: two archives into one folder

The release ships the CUDA backend on Windows inside the processor archive and the toolkit's runtime
libraries in a second archive with no folder of its own, meant to sit beside the program. Unpacked as
one step into one folder, the backend finds them where the system's loader looks first. On Linux the
runtime archive keeps its files in a folder of its own name, so it would land beside the engine's
folder and not inside it; that takes one more shape (R-K01-7), which K-25 uses.

Which CUDA build a card gets follows from the code each build carries: the 13.5 build has code for
compute capability 7.5 and up, the 12.4 build for 5.0 and up, and both carry the lowest of these only
as code the driver compiles when it loads, which needs a driver at least as new as the toolkit. So
13.5 goes to the `nvidia` class with a driver for 13.5, 12.4 to the `nvidia-legacy` class with a
driver for 12.4, and anything else to Vulkan. A new card is not offered the old build: the class
article records why an old build on a new card is not trusted.

The four archives are pinned by the size and digest the release API publishes, **without a download**:
what the runtime archive holds is read from the release workflow, so `entries` and `unpacked_bytes` are
not stated and the install's own device listing (`CUDA0:`) is what proves the backend loaded. The
runtime libraries are NVIDIA's, under the CUDA Toolkit's licence for its redistributable files, and
are named as such: not an open-source licence, and not one that restricts what the result is used for.

### A split is passed, and one layer is counted differently

A plan that places part of a model in system memory reaches the engine as `--n-gpu-layers` and the
plan's layer count, added only in a split, so a full placement starts with no layer count. The
pinned build counts the output layer as one of those layers and fills the card from the last one
down: the card gets the output layer and one block fewer than the plan counts. The plan sizes every
layer alike, so the two differ by about one layer's worth; the first recorded split measures it.

### The system a build needs is asked

The Linux archives need the C library at 2.34 (x86-64) or 2.38 (64-bit ARM), the macOS ones macOS
13.3: the highest symbol version and the minimum system the binaries state. The probe states both
(K-22), and every Linux and macOS variant asks for them, so a machine below them gets no variant and
its plan says so, instead of an install that fails its first check.

### The backend is the variant's

Every install variant states its backend, and Fire ranks a candidate on it wherever the variant is
selected, so the estimate is the estimate of what is installed. The article's backend list (K-21) is
read only where no variant is selected, and keeps its order for that.

### Not proved on hardware

Nothing of this has run on macOS or on a card: each waits for a test machine of that family. On
Linux the processor build's install and serve are `verified` by recorded runs (K-54). `fire plan` on
a profile of each family gives a whole plan with the right build, backend and archives; that is the
proof a planner can give.

## K-25 — One card named, a check that reads the answer, the Linux CUDA build

Spec K03 (`specs/K03-m4-devices/spec.md`). Three shapes of Fire (its F04 §12a, F10 §10.2) and of
the schema: a service definition's `devices`, a check that finds a word in one of several members,
and a further archive's one folder unpacked into a folder of the destination.

### The plan's card, named to the engine

Handed no device, the server uses every card it sees; a plan is made for one. The selector is the
service definition's and not the engine article's, because Fire maps it when it starts the engine,
and what it starts from is the definition. Per backend: CUDA by the card's UUID in the runtime's own
variable; Vulkan by the position Fire reads in the loader's list at every start, found by the card's
Vulkan UUID, with the loader's implicit layers off for the reading and the engine alike so both list
the devices in one order; Metal, one device. Every serve variant states its backend, and a serve on a
machine with two cards whose backend has no selector is refused at plan time rather than started on
both. A position is never kept: a driver, a card or a layer moves it.

### The verification asks a question

The last verification step asks for the capital of France in one word, at most 256 tokens and
temperature 0, and passes when the answer **or** the model's reasoning names the city in any letter
case: a thinking model may spend its turn thinking, and a model that loads and answers nonsense fails
before anyone uses it. It implies "one token or more", so no step asks for that alone. That the
served context is at least the plan's is a step of its own. The token budget is a proposal until
recorded proofs time it.

### The CUDA build on Linux

The release's Linux CUDA runtime archive holds three libraries in a folder named after itself. The
install unpacks that folder into the engine's `llama-<build>/`, where the backend library's run path
looks. Three variants: CUDA 13.5 on x86-64 and 64-bit ARM for compute capability 7.5 and newer with a
driver for 13.5; CUDA 12.8 on x86-64 for 5.0 up to 12.1 with a driver for 12.8, at a lower priority.
Unlike Windows, where the 12.4 build stops at 9.0 and only older cards get it, the Linux 12.8 build
carries device code for 8.6, 8.9 and 12.0, so it is offered to new cards whose driver is between 12.8
and 13.4 — the written Linux server's 13.0 among them — which would otherwise get nothing. All ask the
C library at 2.39, the build image's: the archives are pinned from the release API and not read. The
runtime archives are NVIDIA's, named `custom:NVIDIA CUDA Toolkit EULA` as the Windows ones are.

Nothing of this has run on a card: it waits for a test machine with one.

## K-26 — The recipe rules Fire's elevated steps need

Spec K04 (`specs/K04-m4-recipe-rules/spec.md`). Fire carries out the steps that need an
administrator and three more kinds of step, and its spec F04 asks thirteen things of the knowledge
base (`KR-40` to `KR-52`) so that what a recipe may say is what Fire can carry out and undo. Each is
an optional schema addition or a validator rule: no recipe becomes invalid by them, and no safety
class rises.

### Rules in the validator, not in the schema

An `os_setting`'s key and value differ by setting: a variable's name, a registry path and value name,
a `systemd` unit's option, a boot parameter, a group, one of three power plans, a user name. They are
checked by the validator and written in the schema's descriptions, so the step stays one object that
Fire types once. A value is always a literal, and its text cannot end a line or open a section of the
file it lands in.

### `repo` withdrawn, kept in the schema

A `pkg` step's `repo` names a repository's key with no repository. Nothing uses it, the real
needs (the Vulkan loader, the Visual C++ runtime) come from repositories that need no key, and a
repository's index cannot be pinned by size and hash. It is refused by the validator, as `pacman` is,
and both stay in schema major 1: taking a property out of a published major breaks it.

### Elevation is the exception

A step that needs an administrator may say why no other way fits (`why_elevated`, a sentence of
`agent/reasons.yaml`). A variant that needs an administrator may share a priority with one that
needs none, and Fire then takes the one that needs none; above it, the validator warns unless each
elevated step says why. A warning, not an error: whether two variants give the same result is a
reviewer's judgement, and a processor build is a lesser result, not the same one another way.

### What the index says

An installer that nothing can undo (no rollback steps, no `uninstall` recipe, not a package file) is
marked `irreversible` in the compiled index, and each variant counts the restarts its steps can ask
for. The class table follows Fire's where Fire's is stricter: a power plan is S3, an image fetched
into a container runtime and a container that is kept are S2.

### Not proved on hardware

No step here has run: each setting's key waits to be proven against the real system on a test
machine.

## K-27 — What a model is for, and Smartest ranked by quality for it

Spec K05 (`specs/K05-m4-quality-workloads/spec.md`) and Fire's spec F06 §13. Every model has a
quality score per task (K-23). Without a task named in the plan Fire cannot compare them, and the
entry authors' suggestion would lead every ranking.

### Workloads

`policy/intents.yaml` holds `workloads`: `chat` (the default, no floor of its own), `coding` and
`agent` (a working window of 64 Ki tokens shared by two sequences, and tool calling). A workload names
the task quality is judged on and sets a floor every intent keeps, so a plan for coding never offers
a model that cannot call tools or hold a working session. `agent` is judged on `chat` until a tool-use
benchmark is reported in comparable settings. The person names the workload (`fire plan --workload`).

### Smartest ranks by quality for the task

Only Smartest ranks by the score (`quality_by_task`): the one metric per task in `quality.metrics`,
taken at its basis (`basis` on every quality row: `publisher`, `third_party`, `measured`; a third
party's score at 0.95) and at what its build keeps where a build row says. A model without a score
for the task ranks after every model with one, and says so. Above 15 tokens a second a candidate
counts as fast enough (`speed_cap_tps`): without it a model ten times faster outranks one three
points better even at Smartest's weights, and the smallest build of a model always wins. The other
four intents rank by their weights alone, until those weights are checked against a ranking by
score.

### The offload margin

A plan that keeps part of a model in system memory beside a card leads the best plan that runs whole
on the card only with a quality score three points higher (`offload_margin`, Smartest), and never
under Fastest (`offload_never_first`).

### The probe's facts of the boot, the packages and the runtimes

The fact table holds what Fire's probe writes of them: the boot's identity, the package managers,
the container runtimes installed, and the Visual C++ runtime and the Vulkan loader with their status
(Fire's `KR-57`). Fire's drift test compares the table's enumerations with the probe's own, so they
cannot drift apart unseen (Fire's F03 D-F03-45, spec `R-K02-1`).

### Not proved on hardware

Every number is a proposal. Two sequences on one shared cache and a split plan's speed wait for a
test machine with a card. The llama.cpp serve recipe serves the workload's two sequences (`R-K05-1`,
K-28).

## K-28 — Two sequences on one shared cache, tools, and the runtimes the engine loads

Spec K06 (`specs/K06-m4-workloads-serve/spec.md`), which holds what is read from the engine with
file and line. It answers K05's `R-K05-1` and `R-K05-2` (`R-K01-6`).

### Two sequences share the plan's context

The server is started with `--parallel {sequences}` and `--kv-unified`, and the serve and verify
recipes take one or two sequences. With one shared cache each sequence reaches the whole context and
together they never hold more, which is what Fire means by a plan for two (its D-F06-47a); with two
separate streams, the pinned build's default for an explicit count, each would reach half. At one
sequence the option allocates the same, so it is passed always. The verification proves it: the
slot's reach that `/props` reports is the whole context only on a shared cache.

Counted term by term against Fire's estimator: the full cache once, the windows, the state and the
checkpoints once per sequence, as the engine allocates them. Two more are stated and counted: the
output row of each further sequence (about 1 MiB; the article's `rows_per_sequence`, which Fire
counts for every sequence, `R-K06-1`, Fire's D-F06-61) and the physical batch every sliding cache
keeps beyond its windows (160 MiB on Gemma 4 12B, at one sequence too; the article's `sliding_batch`
term, `R-K06-2`, K-29).

### Tools need the template engine, and nothing more

`--jinja` is passed, though it is the pinned build's default: tool calls are a floor of two
workloads. Every pinned model file carries a chat template the pinned build has a dedicated parser
for (Qwen3-Coder XML for the three Qwen families, GPT-OSS's channels, Gemma 4's current template), so
no template is overridden.

### The Visual C++ runtime: elevated, because no other way is published

No engine archive carries the runtime's DLLs, and Microsoft limits placing them beside a program to
Visual Studio licensees, publishing no archive of them. So each Windows install variant has an
elevated twin, one priority above, where the probe says the runtime is `missing`: Microsoft's
redistributable, pinned at the versioned address its permalink resolves to (the file's SHA-256 is in
the path, and the package manifest of that version states the same), run quietly, not undone. Its
download host stands in `policy/hosts.yaml`, where a host takes two reviewers. Whether Ever should
publish the DLLs itself, so that no administrator is needed, is not decided (Q-K06-1).

### The Vulkan loader: the distribution's package, per release

Where the loader is `missing` (and so every card's Vulkan status), a twin of each Linux Vulkan variant
installs `libvulkan1` or `vulkan-loader` at the version of the release's own repository, for Ubuntu
22.04, 24.04, 26.04, Debian 12, 13 and Fedora 44, 45 (64-bit ARM where its C library allows), and the
serve and verify recipes have a twin for the same machine. Fedora 43, whose life ended on
2026-12-02, is left out: the install recipe holds 31 of the 32 variants a recipe may have. The
card's own Vulkan driver is not installed; the device listing stops an install without one.

### The engine states its network

Fire keeps an engine off the network by its definition's `hardening.network`, and reads an unstated one
as `none` on Linux and macOS but adds no firewall rule on Windows (its D-F10-65). So every managed
definition states it (`C02_SERVICE_NETWORK`, Fire's KR-62), and `llama-server` states `none`: it is
started `--offline` with a local model file, and every feature of the pinned server that connects out
(built-in tools, MCP servers and proxy, a tunnel, a remote image for a projector) is off unless an option
the definition does not pass turns it on.

### What a plan shows

`fire plan` on the evaluation profiles, `smartest`: every profile that plans `chat` plans `coding`
and `agent` too, each with the install, the model, serve with `--parallel 2 --kv-unified --jinja`
and verify, and with two sequences in its memory; the others are refused for the reasons `chat` is.
On what-if profiles the runtime twins are selected with a grant of S3. Two things a plan shows are
Fire's, and Fire carries both: on a machine with more than one card and no loader, the Vulkan build
names its card by the bus address, found in the loader's list at every start (`R-K06-3`, Fire's
D-F04-145, D-F10-85); and a recipe that selects nothing only for want of a grant says
`CLASS_NOT_ALLOWED` and which grant selects which variant (`R-K06-4`, Fire's D-F04-146, D-F09-93).

### What an older Fire does with a release that carries it

`why_elevated` on a step is read only by a Fire that carries K-26's recipe rules. An older one
refuses the install recipe as invalid, so every llama.cpp candidate is refused: such a release names
the Fire it needs in its manifest's `min_fire_version` (K-52).

### Not proved on hardware

Two sequences on one shared cache and a tool call through Fire wait for a recorded run, the memory
of two sequences for a test machine with a card; the redistributable for a fresh Windows install;
the loader packages for a Debian-family and a Fedora-family machine.

## K-29 — The cells a sliding cache keeps beyond its windows, stated as a buffer term

Answers K06's `R-K06-2` (Fire's D-F06-62). Read at the pinned build `b12287` as text,
`raw.githubusercontent.com/ggml-org/llama.cpp/b12287/<path>`, line numbers at that tag.

### What the engine holds

Each sliding-window cache is sized `GGML_PAD(min(size_base, n_swa * (unified ? n_seq_max : 1) +
n_ubatch), 256)` cells (`src/llama-kv-cache-iswa.cpp:69-73`). With the shared cache the serve recipe
asks for (D-K06-1), that is the windows of every sequence, plus one physical batch, rounded up to a
multiple of 256, and never more than the whole context. The batch is `n_ubatch`, 512 by default
(`common/common.h:473`), capped by `n_batch` and the context (`src/llama-context.cpp:367-369`); the
serve recipe's `ubatch` parameter defaults to it.

### What is stated, and where

The batch and the rounding are the engine's facts at its pin, so they are stated where its other
costs are: a fourth shape of buffer term, `tokens_per_sliding_cache` (the cells beyond the windows)
with an optional `sliding_cache_multiple` (the rounding of windows and cells together), sized per
sliding group at the group's cost per token. The llama.cpp article states `sliding_batch: 512, 256,
published`. The schema refuses the shape beside any other, and the multiple without the cells; the
validator warns where it is used (`C01_BUFFER_SLIDING`).

What a plan gains: Gemma 4 12B 160 MiB, 26B-A4B 100 MiB, at one sequence or two; gpt-oss 20B 15 MiB
at one (640 cells: the batch and 128 of rounding) and 12 MiB at two; gpt-oss 120B 22.5 and 18 MiB;
nought for every model without sliding layers. The term does not cap at the context as the engine
does, so below about 2,560 tokens it counts more than the engine holds, never less.

Fire counts the logits term for every sequence (`R-K06-1`, its D-F06-61): no term states that
separately, since `rows_per_sequence` says so.

### What an older Fire does with a release that carries it

It reads a term with a property it does not know as a term it cannot size, so every candidate on
llama.cpp is refused with `BUFFERS_UNKNOWN`, as with the checkpoints term (K-20). So a shape stands
in the schema before any article states it, and an article states it only in a release for a Fire
that reads it.

### Not proved on hardware

The figures are read, not measured: the first recorded load of a Gemma 4 or gpt-oss model on a
card confirms them in the engine's own log (`llama_kv_cache: size = … cells`).

## K-30 — Each brain says how it is reached; a row's conditions not known, proved for both

Answers Fire's `KR-83` and `KR-84` (Fire's F07 D-F07-23, F12 D-F12-89); spec K08.

### How a brain is reached

Every entry of `brains/catalogue.yaml` states `reach`: `local` (the two brains that run here), `ever`
(the hosted brain, with an Ever sign-in) or `byok` (a key the user holds). The last two both say
`kind: cloud`, so without the field only the hosted gateway's id, `brain.ever-api`, tells them apart.
The words are the ones Fire's choice of a brain takes, since that is all the field says. Required on
every entry, and refused against a `kind` it contradicts (`C01_DATA_SCHEMA`; fixtures
`c01-brain-reach-missing` and `c01-brain-reach-against-kind`).

### A row's conditions not known

`on_ac` and `thermal_throttle` are nullable (K-18).
`a_row_with_a_condition_not_known_is_kept_and_enters_no_median` proves each alone and both at once,
against a control row that a median rests on.

### What an older Fire does with a release that carries it

It keeps a field of a brain entry it does not know, and maps the four entries by `kind` and the
gateway's id to the same choices `reach` states: nothing changes for it (Fire's F07 D-F07-24). No
recipe changes, so no safety class rises.

### Not proved on hardware

Nothing here needs a machine.

## K-31 — A tuning varies what Fire can vary, and says what each knob rests on

Spec K07 §15 (D-K07-37). A tuning whose article names only knobs Fire cannot vary ends
`NOTHING_TO_TUNE`.

### A knob is a parameter of the serve recipe

Fire varies a knob only when it is a parameter of the recipe that registers the slot's instance
(its D-F06-41): a configuration is values of those parameters. A knob that is no parameter of
`engine.llama-cpp/serve`, one that names bounds Fire does not compute, and one whose list of values
is the plan's own value alone each give a tuning nothing to try. So:

- The article lists only parameters of the serve recipe that a tuning can vary without leaving the
  plan its memory is counted for: `threads`, and the five knobs of K-59. What a tuning does not try
  (the context, the sequences, the layers on a card, expert weights in system memory, drafting from
  a second model) is said in the article's Notes, with why.
- Every knob states `basis` — `published`, or `proposal` with a `note` — as a buffer term and the
  tuning box do (K-18). Refused without (`C01_FRONTMATTER_SCHEMA`; fixtures `c01-knob-basis-missing`,
  `c01-knob-proposal-without-note`).
- `values_from` and a `range` bound name a list Fire computes (`profile.physical_core_options`,
  `profile.thread_options`, both defined in the schema) or a fact path holding one whole number,
  which Fire reads as the fact.
- Three rules, each a fixture: `C05_KNOB_NOT_A_PARAMETER`, `C05_KNOB_PLAN_PARAMETER` (a parameter with
  `from: plan`), `C05_KNOB_VALUES` (a literal the parameter's type or range cannot take). An article
  that names what Fire cannot vary fails the first two, so it is caught here and not by a tuning
  that has nothing to try.

### The thread counts a tuning tries

`threads` reads `profile.thread_options` (K07's `R-K07-9`, Fire's D-F06-79): the plan's count less
one first, then the counts of whole cores the probe states, then every logical processor where there
are more. So a processor of one kind has something to try too, where `profile.physical_core_options`
alone is the plan's own count.

### What an older Fire does with a release that carries it

Fire reads a tuning article as data, and one that does not read `basis` ignores it. A Fire that
does not compute `profile.thread_options` has no list for `threads`; the release names the Fire it
needs in its manifest's `min_fire_version` (K-52, K-59).

### Not proved on hardware

A tuning on a real engine: on a card it waits for a test machine with one; on the processor, for a
recorded run of Fire's path test.

## K-32 — Every model type on this machine: the path-test set

Spec K07 §15 (D-K07-35, D-K07-36, D-K07-38): the set Fire's M6 path test runs on a Windows x64
processor, one model of every type.

### What is entered

Two engines, each with a Windows x64 processor build: whisper.cpp `b5454` for speech to text and
stable-diffusion.cpp `master-1106-532d2c1` for images (K-37 says what stands beyond that build).
llama.cpp serves embeddings and speech too, one definition per slot under `services/`, and one
variant per slot on `plan.slot` in its serve and verify recipes. Four entries: Qwen3-Embedding 0.6B
(639 MB), Whisper base (148 MB), Soprano 1.1 80M with its codec as a part (146 MB), Segmind-Vega
(3.29 GB) — 3.94 GiB, over the 3 GB aimed for, by the image (K07 D-K07-35 says why no smaller one).
A benchmark profile per slot, three clips (the recording, its first three seconds, an image of our
own), and a processor prior row per coefficient of the other slots, all proposals.

### Why the steps of an image are the engine's

stable-diffusion.cpp's OpenAI-style routes take no steps member at the pin; a request sets them only
inside the prompt, in the engine's own block. So the entry states the steps the engine runs as
started (its default, 20). Starting it with the model's own steps takes a plan fact Fire does not
have (`R-K07-10`).

### What an older Fire does with a release that carries it

It cannot read the modalities or the adapter's members, and refuses a recipe that uses `model_part`,
`expect.body` or a proof's form: llama.cpp's serve recipe among them, which stops every text plan.
So a release that carries them is for a Fire that reads each, and names it in its manifest's
`min_fire_version` (K-52).

### Not proved on hardware

On Windows x64 with the processor alone, one busy machine (Windows Server 2025, a four-core
processor with AVX2, its cores held by other work) has recorded runs of the set: llama.cpp's
install, its text, embeddings and speech serves, and stable-diffusion.cpp's install are `verified`
by them. No proof passed there. The text proof found its engine left stopping by a tuning restart
that waited longer than Fire's five seconds for the old process to end; the embeddings and speech
proofs found their engines unloaded, or could not load them back in time; one image draw of one
step took about 1440 s, and a check has 600 s. Those proofs, whisper.cpp's Windows install and
every prior wait for a quieter machine, and the path test proves or replaces them. On Linux the
processor variants of llama.cpp's embeddings and of whisper.cpp's speech are `verified` by recorded
runs of the test models (K-54). Cards, macOS, ARM64 and video wait for test machines.

## K-33 — Shared rows become measured priors, and the daily rows merge themselves

Answers Fire's `KR-80`, `KR-81` and `KR-82` (Fire's F18 D-F18-18, D-F18-20, D-F18-45); spec K09.

### What a row says about the prior table

A row may state `coefficients`: the bandwidth achieved in the pool the weights sat in, the same as a
fraction, and the prompt speed at a reference size — Fire's estimator's own arithmetic run backwards on
the machine that measured it — with the id of the prior table's row that applied to that machine for
each (D-K09-1). The knowledge base pools by that id and never evaluates a prior's predicate over a row:
a shared row does not carry the facts the predicate reads. A row a person shared is `CC-BY-4.0`
(D-K09-2).

### How rows are pooled

`kb results` writes `results/measured.json` (D-K09-4, D-K09-5). Per prior: the rows of this project and
of people, on mains, not throttled, their requirement held, of the policy's estimator version; one vote
per hardware configuration (its fingerprint), the median of its rows; votes beyond three median absolute
deviations on either side left out once a group holds five; with eight votes left, the median and the
tenth and ninetieth percentile, `basis: measured`. The numbers are proposals in `policy/thresholds.yaml`
`stats`. `kb compile` lays each measured entry over its prior in place, so an estimate's evidence id
never changes; `results/priors.yaml` is never rewritten and never says `measured` by hand
(`C01_PRIOR_MEASURED_BY_HAND`). A stale or hand-edited `measured.json` is `C05_RESULTS_STALE`.

### The daily pull request

CI's `stats-rows-merge` job merges a `stats-rows` pull request from a `stats/` branch when
`kb stats-rows-check` finds it only appends rows and regenerates `measured.json`; anything else waits
for a reviewer (D-K09-8). The merge needs a token of its own (`STATS_ROWS_MERGE_TOKEN`). The job's
token is not provisioned, so the job says so and the merge is done by hand.

### What an older Fire does with a release that carries it

Fire reads `basis: measured` (its F18 D-F18-28) and keeps a thresholds key it does not know, so the
policy's `stats` and an empty `measured.json` change nothing it plans. A release with nine rows
naming `prior.ram-cpu.fraction` plans "measured on 9 machines like this one".

### Not proved on hardware

The job's merge, which waits for its token; a real shared row, which waits for a deployed ingest.
`results/measured.json` holds no measured entry, and the policy numbers are untested proposals until
rows exist.

## K-34 — The last entries: engines that stay "next" as guides, NPUs, public sources, port credentials

Spec K10 (`specs/K10-m8-release-gates/`); design §10 entries 91–95 and Fire's `KR-F20-2`.

- **Entries 91–93 are guides, not engine articles** (D-K10-1): an engine article is offered by Fire
  whenever its status is `active` or `experimental`, the status vocabulary has no "next", and one of the
  three engines fits none of the four supply-chain levels. `guide.next-engine-project-maya`,
  `guide.next-engine-freetoken` and `guide.layer-by-layer-loading` hold the facts a later engine article
  needs; `R-K10-1` asks Fire for a status that lists an engine without offering it.
- **`guide.npus`** (entry 94): per vendor, the runtime that reaches the NPU and its limits for language
  models. Fire's probe reports every NPU; no engine Fire installs uses one, and Fire claims none
  without the engine's runtime and a recipe for it in the release: an Intel NPU through OpenVINO
  Model Server where its recipe is verified, the others stay "next".
- **`guide.public-benchmark-sources`** (entry 95, D-K10-2): per source, its data licence as read and one
  use — import, cite one figure at a time, or link. Every source read is cite or link: none states a
  reuse licence on its own data.
- **`guide.engine-port-credentials`** (`KR-F20-2`, D-K10-12): neither whisper.cpp's server (pin and
  default branch) nor stable-diffusion.cpp's takes a credential in any build (read 2026-11-18);
  upstream changes that would let Fire close the gap are named, and no recipe changes.

## K-35 — Colibri: installable on three systems, not yet served

Design §10 entry 63. **Nothing of it has been run**: every variant is `derived`. What is stated is
read from the release API, the publisher's checksum file, the documentation and sources at tag
`v2.1.0` (an annotated tag on commit `704a3f68184b78367a04cb5526e428dc2f90f05b`, tagged 2026-10-31,
not a prerelease), and the four archives, each read once into memory to be hashed and listed and to
have its programs' library tables read as data; none was written to disk or run (read 2026-11-19).

The engine has an article, an adapter, an `install` recipe of five variants (`engines/colibri/`) and
three pins (`artifacts/colibri.yaml`). It has no `serve`, no service definition and no model build.

### What the archives are, and what they ask of the system

| Archive | Programs | Carries | Needs from the system |
|---|---|---|---|
| Windows x86-64 (zip, 141 entries) | 13, processor and Vulkan in each | the launcher and its Python modules, shaders | the universal C runtime of Windows 10 and later; `vulkan-1.dll` only when a card is used |
| Linux x86-64 (tar.gz, 140 entries) | the same 13 | the same | C library **2.43** (the maths library's highest symbol version), `libgomp.so.1`; `libvulkan.so.1` only when a card is used |
| macOS arm64 (tar.gz, 70 entries) | the same 13, Metal in three | the same, no shaders | macOS **26.0**, and `libomp.dylib` at the Homebrew package manager's own path, which every program loads by its full path |
| Windows CUDA 12 (zip, 8 files) | three of the 13, rebuilt to load a CUDA library | that library, NVIDIA's `cudart64_12.dll` | made to be unpacked over the first archive, replacing three programs |

All x86-64 programs are built for AVX2, FMA and BMI2 and check the processor before anything runs.
No archive holds a link, and each is flat. Each of the three digests is stated three times, and the
three agree: the release API, the publisher's `SHA256SUMS.txt`, and the bytes read. Nothing is signed.

### Variants

| Platform, device | Variant | Asks |
|---|---|---|
| Windows x86-64, processor / a card through Vulkan | `windows-x64-cpu`, `windows-x64-vulkan` | AVX2 and FMA; the card's Vulkan status `ok` |
| Linux x86-64, processor / a card through Vulkan | `linux-x64-cpu`, `linux-x64-vulkan` | the same, and C library 2.43 |
| macOS, Apple silicon | `macos-arm64` | macOS 26, the package manager present |
| Windows, NVIDIA through CUDA 12 | **not written** | request 1 |
| Linux, NVIDIA through CUDA; AMD through the vendor's compute stack, either system | none | source builds only; Fire never builds from source on a user's machine |
| 64-bit ARM Linux or Windows, Intel Mac | none | no archive is published |

The install proves one thing: the first program is started with no model, and its source says it
then writes that it "was started without a model" and ends with status 1. That needs every library
the loader must find and the processor check; a card is first used when a model is served.

### Why there is no `serve`

1. **The HTTP server is a Python script**, started by a launcher that is another. Both use the
   standard library only and ask for Python 3.10. No archive carries an interpreter, and Fire starts a
   program that an unpack wrote, never a script.
2. **A model it loads is a folder.** A GGUF file becomes one through the launcher's import step
   (configuration, tokenizer, template and a pointer to the file); the publisher's own containers
   and the split files of the models this engine exists for are folders or several files (K-06).
3. **Its case is a model that does not fit**, and Fire's fit rule refuses one.

Read for whoever writes it: the server takes the model folder, the engine program's path, host,
port, `--model-id`, `--ctx`, `--kv-slots` (sequences, at most 16, decoded together) and the key from
the environment variable `COLI_API_KEY`; `GET /health` answers 503 while a model process starts
again, which the server does by itself when one dies; the model process is a child of the server.

### Requests to Fire

1. **R-K11-1 — an unpack that lays one archive over another.** `also` refuses a name two archives
   hold. The Windows CUDA archive replaces three programs of the main one by design. Needed: a stated
   overlay, the later archive's file taking the place of the earlier, whole or not at all. **The
   schema states it**: `over` on an unpack (KR-FREQ-1, K-43). The CUDA archive is not pinned and its
   variant is not written.
2. **R-K11-2 — a Python interpreter as a program, and a script as its argument.** A runtime entry
   whose archive is a self-contained interpreter is ordinary content; what Fire must state is whether
   a service may start a program of another subject's folder with a script of the engine's folder
   as an argument, what the confinement lets that interpreter read, and that an engine's install
   follows the runtime's.
3. **R-K11-3 — a model folder made by a step from the stored file**, and a parameter kind that
   hands it to a service; with K-19's request 1 (a build of several files stored as one folder).
   **The schema states both**: a step's working folder kept as a model's folder (`keep_as`,
   KR-FREQ-7) and `ref: model_folder` (KR-FREQ-4), K-43.
4. **R-K11-4 — a fit rule per engine.** For this engine the dense part, the cache and a minimum
   expert cache must fit; the routed experts need not. It needs the expert bytes of a build (K-08
   item 5), and an estimate bounded by the model store's measured read speed.
5. **R-K11-5 — two facts**: a `bmi2` flag among `cpu.isa`, and the presence of a named shared
   library (`libgomp.so.1`; `libomp.dylib` at the package manager's path), as `os.runtimes` states
   the Vulkan loader's. **The fact table holds both**: `bmi2` (K-57) and `found.libraries` (K-56).
   The variants ask for neither.

### Not proved on hardware

Every variant waits for a test machine. In particular: that the bare start ends with status 1 and
the stated words under Fire's launcher on each system (the Windows program pauses for a key when it
owns its console; Fire gives it no input, so the pause should end at once); and that a Mac with the
package manager but without its OpenMP package fails that step cleanly.

## K-36 — Strata: twelve engine packages pinned from a signed feed, not yet served

Design §10 entry 62. **Nothing of it has been run**: every variant is `derived`. What is stated is
read from the release API, the publisher's signed feed and checksum file, the documentation at tag
`v0.2.16` (published 2026-11-18, not a prerelease) and the packages' own file lists (read
2026-11-19).

The engine has an article, an adapter, an `install` recipe of twelve variants (`engines/strata/`)
and twelve pins (`artifacts/strata.yaml`). It has no `serve`, no service definition and no model
build.

### The engine package is what is installed, and its number is the pin

A release of this project is four things with three version numbers: a desktop app (0.2.16), a
launcher with an HTTP server and a Python of its own ("Control", 0.1.62), one engine package per kind
of card (0.1.62), and a second engine for one model family that stays at 0.1.59. Fire installs the
engine package. The app is not installed: it carries a coding agent with shell and file access. The
article pins `version: "0.1.62"`, the engines' own number; the release tag is the app's.

### The feed is the source of pins, and it verifies

`strata-feed.json` states, for each engine package, its size, SHA-256, unpacked size, the GPU code
inside (`archs`) and the oldest driver (`min_driver`). `strata-feed.json.sig` is an Ed25519 signature
over the feed's exact bytes. Checked against the public key the repository publishes at the tag (key
id `5d1bc23abbeffd0d`, in `terminal/strata_control/update_keys.json`), with a verifier written for
the purpose and tried first on the standard's own test vector, the signature is **valid**, for the
main feed (sequence 128) and for the separate 64-bit ARM feed (sequence 124) (read 2026-11-19). For
all sixteen engine and launcher packages the feed, the release API and the publisher's
`SHA256SUMS.txt` state the same size and digest. Hence `supply_chain: signed-feed`, the only engine
here at that level.

**What Fire does with the feed: nothing.** A pin is a digest and Fire checks the digest. The feed's
value is for whoever moves the pin: the next release's sizes, digests, GPU code and driver floors are
in one signed file, and the key id above is the one to expect. A feed carries a sequence number and
may carry an expiry (this one states none).

### Do the AMD packages carry their runtime? Yes

Each Linux package begins with a build record and a signed list of every file with its digest, and
only that first megabyte is read. The three Linux AMD packages that are pinned hold the HIP and HSA
runtimes, the BLAS libraries with their kernels for the package's gfx targets, and the code-object
compiler with its LLVM: 283 to 830 files, 1.06 to 2.31 GB unpacked. The
publisher's AMD guide says the same in words: only the display driver on Windows and the kernel's
`amdgpu` driver on Linux, **no ROCm install**. The Windows AMD packages are built from ROCm 10.2
wheels and carry the ROCm libraries likewise (their file lists sit deeper in the archives and are
not read; the statement is the publisher's). The NVIDIA packages carry NVIDIA's three runtime
libraries; the Intel one carries the SYCL runtime and maths libraries and needs the system's Level
Zero driver.

### Variants

| Platform | Card | Variant | Asks |
|---|---|---|---|
| Windows x86-64 | NVIDIA | `windows-x64-cuda13`, `windows-x64-cuda12` | compute capability the build has machine code for; driver 580.65 / 576.02 |
| Windows x86-64 | AMD gfx1200, gfx1201 | `windows-x64-hip-rx9070` | the card's PCI device id (K02, D-K02-5) |
| Windows x86-64 | AMD gfx1100 to gfx1102, gfx1151 | `windows-x64-hip-rdna3` | the same |
| Linux x86-64 | NVIDIA | `linux-x64-cuda13`, `linux-x64-cuda12` | as on Windows; driver 580.65 / 575.51 |
| Linux x86-64 | AMD gfx1200, gfx1201 / gfx1100 to gfx1102 / gfx1151 | `linux-x64-hip-rx9070`, `-rx7900`, `-halo` | the kernel's gfx target; the `render` group |
| Linux x86-64 | Intel Arc | `linux-x64-sycl` | SYCL `ok`, a card with its own memory, C library 2.39, the `render` group |
| Linux 64-bit ARM | NVIDIA GB10 | `linux-arm64-cuda13` | compute capability 12.1, driver 580.65, C library 2.39 |
| macOS, Apple silicon | | `macos-arm64-metal` | macOS 15 |
| Windows and Linux | AMD gfx1030 to gfx1032 | **not offered** | the packages' own records: built, never run on such a card |
| any | processor alone | none | no package exists |
| Windows | Intel Arc | none | no package exists |

The CUDA 12 build is the publisher's "experimental" one and stands below the CUDA 13 build, so a
card both fit gets CUDA 13, as the publisher's installer chooses. A compute capability is asked
exactly: the publisher's own rule for a capability between two listed ones is not read.

### Why there is no `serve`

1. **The HTTP server is in the launcher's archive**, a Python program with its own interpreter. It
   is started with the engine program's path, a run configuration file and a port.
2. **A model is several files**: the GGUF files, a draft layer fetched apart, and for one family a
   lookup table of about 28 GB.
3. **The run configuration is a file** the launcher's setup writes; its shape is not read.

Read for whoever writes it: the server binds the loopback address; `GET /health` answers only once
the model is loaded; the server stops its engine when it is asked to end; context and the number of
requests served at once (1 to 8) are launch options; an update check runs unless
`STRATA_UPDATE_CHECK=0`; the engine program itself sends nothing.

### Requests to Fire

Colibri's `R-K11-2` (a bundled interpreter as the program, a script as its argument) and `R-K11-3`
(a build of several files) are the same two gaps seen from this engine. Two more:

6. **R-K11-6 — a signed feed as a pin's source.** `supply_chain: signed-feed` names a level and
   nothing reads a feed. Either Fire checks a feed's signature against a key the knowledge base
   states when it downloads, or the level means only "the pin's author verified one" and the
   schema's description says so. It means the second.
7. **R-K11-7 — an AMD card's gfx target on Windows as a fact.** Two variants repeat a table of PCI
   device ids that `classes/rules.yaml` already holds, because a predicate cannot name a table.

### Not proved on hardware

Every variant waits for a test machine: an NVIDIA card of each capability group on both systems, an
AMD card of each target group on both systems, an Arc card on Linux, a GB10, an Apple silicon Mac.
In particular that `--version` ends with status 0 under Fire's launcher with no search path, on
Windows above all, and which C library the Linux x86-64 packages need.

## K-37 — whisper.cpp and stable-diffusion.cpp beyond the processor build on Windows

Beside the 64-bit Windows processor build of each engine (K-32) stand the other archives of the same
pinned releases (whisper.cpp `b5454`, stable-diffusion.cpp `master-1106-532d2c1`). **Of these only
whisper.cpp's Linux processor build has run** (K-54): every other variant is `derived`. Sizes and
digests are the release API's. Each archive is listed, and none is unpacked or run: a zip by range
requests on its central directory, the small Linux and macOS ones read once into memory for what
their programs ask of the system.

### What upstream publishes, and what is written

| Engine | Platform, device | Published | Variant |
|---|---|---|---|
| whisper.cpp | Windows 64-bit ARM, processor | yes | `windows-arm64-cpu` (+ runtime twin) |
| whisper.cpp | Windows x86-64, NVIDIA, CUDA 12.4 | yes, runtime libraries inside | `windows-x64-cuda12` (+ twin): compute capability 5.0 to below 12.0 |
| whisper.cpp | Linux x86-64, processor | yes | `linux-x64-cpu`, served by `stt-linux-x64` |
| whisper.cpp | Linux 64-bit ARM, processor | yes | **not written**: R-K11-8 |
| whisper.cpp | Windows, CUDA 11.8 | yes | none: the 12.4 build covers the same cards |
| whisper.cpp | any, Vulkan | **no** | none |
| whisper.cpp | macOS | **no program**: a library for app developers only | none |
| stable-diffusion.cpp | Windows x86-64, a card through Vulkan | yes | `windows-x64-vulkan` (+ twin) |
| stable-diffusion.cpp | Linux x86-64, processor / Vulkan | yes | `linux-x64-cpu`, `linux-x64-vulkan`, served by `image-linux` |
| stable-diffusion.cpp | macOS, Apple silicon, Metal | yes | `macos-arm64-metal`, served by `image-macos` |
| stable-diffusion.cpp | Windows, NVIDIA, CUDA 12 | yes, in two archives | **not written**: Vulkan serves the card; the build is 976 MB of downloads and its device code is not read |
| stable-diffusion.cpp | Windows and Linux, AMD, ROCm 10.1 | yes | **not written**: whether the archives carry their runtime is not read |
| stable-diffusion.cpp | 64-bit ARM Windows or Linux | **no** | none |

Fire never builds from source on a user's machine, so where upstream publishes no program there is
no variant, and the engine articles say so.

### What the archives ask of the system

- whisper.cpp, Linux x86-64: C library 2.34; the system's `libstdc++.so.6` and `libgomp.so.1`; eight
  links inside the archive; everything in one folder named after the archive.
- stable-diffusion.cpp, Linux x86-64: C library **2.43** (the build image's); the same two system
  runtimes; flat, no link, mode bits set in the zip.
- stable-diffusion.cpp, macOS: **macOS 26**; the system's frameworks only.
- The Windows builds come from the same workflows as the processor builds, which import the Visual
  C++ runtime, so each has a twin that installs it first where the probe says it is missing.

### A card build cannot prove the card is used

A backend library that does not load is skipped without an error (K-21), so `--help` proves the
program loads and the serve proof passes on the processor too. whisper.cpp's server lists no
devices: its CUDA variants are offered on that footing, and say so, and so is stable-diffusion.cpp's
Metal variant. stable-diffusion.cpp's Vulkan variants prove more, as llama.cpp's do: the server
lists its devices and the install requires a Vulkan one (K-51). On a machine with two NVIDIA cards
whisper.cpp's server takes its device 0, which need not be the plan's: its service definition has
no device selector (request 10).

### Three S3 variants, labelled

`windows-arm64-cpu-vcrt`, `windows-x64-cuda12-vcrt` (whisper.cpp) and `windows-x64-vulkan-vcrt`
(stable-diffusion.cpp) run Microsoft's redistributable as an administrator, exactly as llama.cpp's
twins do (K-28), with the same pinned installer, exit codes and reason. A change that adds such a
variant carries the `raises privilege` label and a second approval; without the label CI fails with
`C03_SAFETY_CLASS_ROSE`.

### Requests to Fire

8. **R-K11-8 — a program path per system and architecture, or an unpack that drops an archive's
   one top folder.** whisper.cpp's two Linux archives differ only in the name of that folder, and a
   service definition names one path per system. **The schema states the second**: `drop_top_folder`
   on an unpack (KR-FREQ-2, K-43). The 64-bit ARM Linux variant is not written.
9. **R-K11-9 — a proof that a card build runs on the card**: a check over the service's own log
   for the backend's line, or the device a model was loaded on as a fact of a start.
10. **R-K11-10 — a device selector for whisper.cpp's and stable-diffusion.cpp's servers**, as
    `engine.llama-cpp`'s definition has per backend.

### Not proved on hardware

Every variant here but whisper.cpp's Linux processor build waits for a test machine: a 64-bit ARM
Windows machine, an NVIDIA card on Windows, any card with Vulkan on Windows and Linux, a Linux
machine with C library 2.43, an Apple silicon Mac on macOS 26.

## K-38 — The known-bad register, and what `known_bad` on an engine means

Design §10 entries 20, 21 and 48, and the part of entry 50 about a forced compute target.

### The register

`fix.known-bad-combinations` is the register of the seven fix articles under `fixes/`:
`fix.cuda12-build-on-newest-gpu`, `fix.model-block-unknown-to-build`,
`fix.small-vram-card-restart-loop`, `fix.amd-gfx-override-freeze`,
`fix.nvidia-driver-library-mismatch`, `fix.colibri-processor-without-avx2` and
`fix.metal-mixed-kv-types` (K-23). `engine.llama-cpp` names four of them in `known_bad` and
`engine.colibri` one.

### Where each fact comes from

A cause is stated only where a primary source states it, and each article cites it: the build files
of the pinned llama.cpp for which card generations a CUDA build has machine code for; its loader's
source for the two messages of a file it cannot read; its build guide and AMD's documentation for
the compute-target override; the driver vendor's and a distribution's documentation for the version
mismatch; Colibri's own check for the processor.

That a combination **was seen to fail in the field** is another kind of statement. Five of the
articles carry one, each marked in its Notes as reported and not reproduced by this project. They
are kept because the cause they point at is verified from the build's own files, and a register that
waits for this project's own machines is empty. An entry is confirmed, or withdrawn, by the first
recorded run on such a machine.

### What `known_bad` means, so that it is not read as a ban

A fix article's `applies_to` is a predicate over the machine. A known-bad combination is narrower
than a machine: it is one **build** of an engine, or one setting, or one model file, on that kind of
machine. So:

- `known_bad` on an engine article lists the fix articles that are about that engine's builds.
- A listed fix that applies to a machine does **not** make the engine unusable there. What keeps the
  bad build off the machine is the `when` of an install variant; the fix says why the condition is
  there, and what to tell a person who forced it.
- The one entry that is true of every build of an engine on a machine is
  `fix.colibri-processor-without-avx2`, because that engine has one build per system.

Fire keeps no engine out of a candidate set by `known_bad` (its F03 D-F03-47): a filter on it would
be wrong for six of the seven fix articles.

### Request to Fire

11. **R-K11-11 — a known-bad combination needs a subject narrower than the engine.** Either a
    variant names the fix it guards against (`guards: [fix.…]` on a recipe variant, shown in the
    plan review as the reason a build is not offered), or a model entry names the fix for a file an
    engine build cannot read. Filtering a whole engine by an article's `applies_to` would take
    llama.cpp off every machine with a new NVIDIA card. **The schema states both**: `guards` on a
    variant (KR-FREQ-12) and `issues` on a model build (KR-FREQ-14), K-43.

## K-39 — Tuning: a file is checked first, options are sorted by what they do to the answer

Three rules for tuning llama.cpp beyond thread counts, in `guide.llama-cpp-tuning-candidates` and
in the Order and Notes of `tuning.llama-cpp`. The knobs themselves are K-31's and K-59's.

- **A tensor-type check before a load.** The pinned build knows tensor type numbers 0 to 43. A file
  with another number fails late; a file made by a modified build can use a number the pinned build
  gives another layout, which loads and computes nonsense. The types are in the file's header.
- **Two groups of options.** One leaves the answer as it is; the other may change it and is never in
  a default tuning. Membership of the first group is earned by a token comparison at temperature 0,
  per backend, not asserted: where layers run and the batch size change the order of the arithmetic,
  so they are in the second group until measured. No comparison is recorded, so every knob states
  `may_change` and is checked with a known question (K-59).
- **Drafting from the text itself** (`--spec-type ngram-simple` at the pinned build) is the first
  candidate beyond threads: no second file, and no memory beyond the output rows it adds (K-13's
  `logits` term). What to measure is in the guide: the intent's own prompts, with a run without
  drafting as the control.

### Requests to Fire

12. **R-K11-12 — serve parameters a tuning can vary**: the draft type and its three lengths, the
    cache's number type, flash attention, the physical batch; each with the plan fact it must agree
    with (K-31). **Built**, but for the draft lengths: five parameters of the serve recipe and their
    knobs (K-59).
13. **R-K11-13 — a model entry's tensor types as data**, and a check of a file's header against the
    pinned build's list before the download is counted as usable (with K-08).
14. **R-K11-14 — a result row says which drafting was on**, so that a drafted speed is never read
    as a plain one.

## K-40 — TensorFold is pinned at 1.2.10

The pin is 1.2.10: tag `v1.2.10`, an annotated tag on commit
`2a674b552498739e783a31c2573fc9ccf4d8cc0d`, tagged 2026-11-18, not a prerelease (read 2026-11-19).
It is two releases past 1.2.8, the release K-19's table of checkpoints is read at.

### What the recipe and the article rest on, at the pinned tag

Everything is read in the documentation at `v1.2.10`: the three archives and nothing for Windows;
C library 2.28 and driver R580 on Linux, macOS 13 and the M1 instruction set on a Mac; GPU code for
compute capability 8.0, 8.6, 12.0 and 12.1 and no other; `--version` and `capabilities --json` as
the two checks that need no card; the key from an environment variable, the open health route, the
loopback default, the switch that turns the cache of earlier prompts off; the loader of the smallest
Qwen3.5 model; and that a GGUF model is refused for serving. The publisher's packaging notes and its
trust file are byte for byte the same at 1.2.8 and at 1.2.10.

The archives have one layout at both releases: one folder named after the version and the platform,
the program under `bin/`, 28 entries each. So the recipe and the pins of one release differ from
the other's in the version alone, and K-19 holds at this pin as it is written. There is no `serve`,
for K-19's reason.

What differs between the two releases and matters to no recipe: the server also answers a second
vendor's request shapes; from 1.2.9 on it refuses, by name and at its start, a card it has no code
for, which is what the Linux variants' condition on compute capability keeps from happening.

### The publisher's signature is not verified

The publisher puts an Ed25519 signature beside each checksum file and a public key in
`packaging/runtime-trust.json`. As a plain Ed25519 signature over the checksum file's bytes with
that key, none of the three signatures of 1.2.10 verifies, and neither does the macOS one of 1.2.8,
with a verifier that passes the standard's own test vector and verifies another publisher's feed
(K-36) (read 2026-11-19). Either the key or the signed message is other than the documentation
suggests; which, is not established. So no statement rests on the signature, and the pin file says
it is not verified. The pins rest on the digests: each is stated by the release API, by the
publisher's checksum file and by the bytes read, and those three agree for all three archives.

## K-41 — PolyStrata enters as a "next" guide, with two switches any recipe keeps off

Spec K11 (D-K11-11). PolyStrata is in the knowledge base as `guide.next-engine-polystrata`, named as
every engine Fire runs is: with its repository and its publisher (K-19). **Nothing of it has been
run.** What is stated is read from the release API, the documentation at tag `v0.1.45-poly.10` (a
tag on commit `3e1642161198c50ff1abed4046f4e4f476099dbb`, published 2026-11-18) and the release's
one file, whose central directory and build record are read by range requests (72 KB of 170 MB)
(read 2026-11-19).

### What it is beside `engine.strata`

Strata's package kept whole, its history and releases merged in, with a second engine,
`strata-poly`, for eleven mixture-of-experts models Strata's own engine does not run. Published by
simplexai-labs; MIT, with Strata's copyright line beside its own. Its engines stay at Strata's 0.1.45
while `engine.strata` pins 0.1.62.

### Why a guide and not an engine entry

| Asked of an install-only entry (D-K11-3) | What the release holds |
|---|---|
| an archive that is whole by itself | two Windows programs and a build record; no server, no CUDA runtime (the publisher's installer takes NVIDIA's libraries as Python packages) |
| a digest the publisher states | none: the release API's is the only one. The file's name carries a hash of the source it was built from |
| a program started with a known result | not established: the programs speak a private protocol to a Python server that is in the source tree only |
| more than one platform | Windows x86-64 with NVIDIA only; Linux, AMD and Apple silicon are builds on the machine, which Fire never makes |

And an engine article is offered by Fire as soon as its status is `experimental` (K-34), so the form
that states the facts without offering anything is the guide, as for the other "next" engines.

The file, for the day it becomes a pin: `strata-poly-windows-x64-3a95fb8cdef41631.zip`, 170,203,826
bytes, digest `36e684e6f0d8f162845313f58c3c9663413dbfe87e53d0d6d70313dba588d260` (the release API's),
three entries, 373,059,774 bytes unpacked; CUDA 13.0, compute capability 7.5, 8.0, 8.6, 8.9 and 12.0.

### The two switches

- **The "experimental speed projection" is kept off and never offered.** Its own notice in the source
  tree says what it is: a direction removed from the model so that it declines far fewer requests. It
  is asked about at setup under a name that says speed, and defaults to off. A recipe passes
  `--experimental-speed-projection off` and loads nothing of it at start.
- **`--tail-skip` is kept off** (`STRATA_ROUTE_TAIL_SKIP=0`). The installer starts one model family
  with it on by default; it skips low-ranked experts that are not on the card, which changes the
  answers. It is an option of the second group of K-39, and is not a default here.

Both are the guide's first two rules, so that a recipe written from the guide carries them.

### Requests to Fire

15. **R-K11-15 — switches that must stay off, as data.** For this engine the rule is prose in a
    guide. An engine article should state them (`pinned_off: [{ option, why }]`), the validator
    should refuse a recipe or a service definition that sets one otherwise, the plan review should
    show them, and a tuning should never try them. **The schema states it**: `pinned_off` on an
    engine article (KR-FREQ-13, K-43). No article states one.
16. **R-K11-16 — prebuilt programs that belong with one commit of a source tree.** The server this
    engine needs is not in its release. Either a source archive at a commit can be a pin (the hosts
    policy excludes those paths on purpose, because no digest is published for them), or such an
    engine waits for a release that carries its server, under the rule for builds: Fire never
    builds from source on a user's machine, and such an engine stays "next".

With `R-K10-1` (a status that lists an engine without offering it) and `R-K11-2` (a Python
interpreter as the program), these are what an engine entry waits for.

## K-42 — Model candidates: an unverified tier beside the curated entries

Spec K13. Beside the curated entries stands a tier of its own: models this project's generator pins from the
model hub, that nobody here has run, shown as "not yet tested" and never chosen by default. It is how Fire
covers the models people name without an article written for each; a public model list of about nineteen
thousand names is the measure (below). **No candidate has run**; that is what the tier means.

### What a candidate is, and why it is not a model entry

One line of JSON per hub repository at a commit, in `candidates/hub/<xx>.jsonl`: the repository, the commit,
per single-file GGUF build its file, size and SHA-256 as the hub publishes them, the licence as tagged and as
`candidates/licences.yaml` maps it, the gate, the repository it says it was made from, and the curated entry
it is a conversion of where there is one (`like`, exact or absent). No file is downloaded to write a line and
no URL is stored.

A model entry is an article a small model reads, with a layer list, a source per fact and two dates of
review; a generated line has none of that, tens of thousands of them would bury the few that were reviewed,
and a Fire that does not know the tier ranks whatever `index/models.json` holds. So the tier is in no index
and not in the bundle: `kb compile` packs the shards into an archive beside it, and the signed manifest names
that archive with its hash in a top-level `candidates` block. A release with no candidate has no block.
Fire's manifest type keeps and ignores a top-level field it does not know, so a Fire that does not read the
tier reads the release as it reads any other.

### Which repositories are taken

`candidates/sources.yaml` is what the generator asks the hub: widening the tier is a change to that file and a
refresh, never to code (spec D-K13-9).

- **One listing, whatever the task** (D-K13-17): the most downloaded repositories that hold GGUF files. Seven
  in ten of them carry no task, so a listing of the text-generation task alone misses most conversions. Of
  what is listed under a task, the tier takes text generation and image-and-text, whose language-model files
  are builds and whose projector is not; every other task is counted, task by task, and waits for a slot of
  its own.
- **A repository with no task is taken by its file's architecture** (D-K13-18). Nothing the hub says tells a
  chat model from a picture model among them. The file does: the hub reports the architecture name its GGUF
  metadata declares. `candidates/sources.yaml` lists the names the pinned llama.cpp build loads (the 173 of
  its `LLM_ARCH_NAMES` at b12287), less its placeholder for an unknown one and 24 it cannot serve as a model
  that answers in text: embedding and encoder models, a speech decoder and the diffusion language models (it
  keeps no sequence state for those sixteen), the encoder with no decoder, three it reads through an encoder
  first, the projector, and three whose names say speech or embeddings. A name off the list is a model this
  build does not know; it is counted, so the next names to read are known. The rule is not applied under a
  task: the hub reports one file's metadata, and for an image-and-text model that is often the projector's.
  A name on the list does not prove the build loads the file.
- **A build is one file whose name ends in a label of `quant_ladder`** (D-K13-5): a label that is not on the
  ladder can be compared with no floor. Split files, projectors and every serialisation that can run code
  when opened are not builds. A build that is a folder of files is K-58's.
- **One line for each model** (`limits.per_base: 1`, D-K13-22): of the conversions of a model, and its own
  repository, the most downloaded that holds a build stands for it. Nearly half of the repositories that
  pass the rules are a second or later conversion of a model another one already converts, so the limit
  holds models and not several conversions of the most converted ones.
- **`limits.candidates` is 70,000** (D-K13-16): at 440 bytes a candidate the archive stays near 31 MB, under
  its ceiling of 64 MiB, and it is fetched only on demand, never with a default sync. The listings give
  fewer lines than that (below), so the limit cuts nothing: it is room for them to grow.

### The generator reads the hub with the system's `curl`

`kb candidates fetch` is the tools' one verb that opens a connection (D-K13-13, D-K13-14). `tools/deny.toml`
refuses HTTP and TLS crates so that validation, compilation and verification cannot reach a network, and that
stands: the verb starts `curl`, the program the pipeline already fetches its own pinned tools with, and every
URL begins with the API address written in `candidates/sources.yaml`. It asks for metadata only, paces itself
by the hub's `RateLimit` header (500 requests per five minutes without an account), needs no token, and can
be stopped and run again. Records are asked in batches on one connection: opening a connection costs 0.75 s
and a record 0.15 s, so one `curl` per record would read 35 a minute of the 100 the hub allows. One start of
`curl` asks up to twenty records, each with the same fixed arguments, never more than the hub says its
window has left. A listing whose `take` is raised goes on from its next page. `kb candidates build` is
offline and gives the same bytes for the same cache and checkout.

### The licence of a candidate

A repository with no licence tag, or with a tag `candidates/licences.yaml` does not hold, is left out and
counted in `candidates/summary.json`, the unmapped tags one by one (D-K13-6, D-K13-8). The table's rules
(D-K13-19 to D-K13-25):

1. **A class is named for what it restricts.** `copyleft`, `use-policy`, `business-restricted` and
   `research-only` stand in `policy/licences.yaml` beside `permissive`, `revenue-capped`, `non-commercial`
   and `territorial`, which means places only. Every row but a permissive one says its restriction in our
   own words, and Fire shows those words.
2. **The tag `other` is no licence**: the hub has no tag for the one the uploader means, and the
   repository's card names it. One in eight of the most downloaded GGUF repositories carries that tag, so
   the generator reads the name (D-K13-21): a first listing asks the repositories under the tag with their
   cards, and a row of the table may carry a `name` beside the tag. A name is free text. Two spellings of one
   licence are two rows, and a word that could mean several licences is not mapped: `qwen`, the most
   frequent name left out, is one — its publisher has three licences. A name that is merely the name of a
   well-known licence is not mapped without the text its repositories link.
3. **A row may be held**: read, mapped, counted, and no candidate written. The Llama versions whose use
   policy shuts out the European Union are held until a licence review settles them.
4. **The stricter licence holds.** The tag is the uploader's, and it is often wrong in the unsafe direction
   (below). A candidate that points to a model whose licence is known — by the repository it says it was
   made from, or by the architecture its file declares — is offered under the stricter of that licence and
   the claimed one; where that cannot be told it is left out. `kb validate` recomputes every line's licence
   from the line's own fields.
5. **One sentence for every candidate**, in the signed manifest: the licence is the uploader's claim, it was
   not checked, the model's own may be stricter.
6. **A licence row needs two independent reads** of the licence at its source; the stricter verdict stands;
   a contested row stays out (CONTRIBUTING.md).

What the two reads come to, row by row, in this project's words:

| Rows | What the licence asks | Class |
|---|---|---|
| `cc-by-sa-4.0`, `gpl-3.0`, `lgpl-3.0`, `agpl-3.0`, `mpl-2.0` | Nothing of a person who runs the model, but not "no restriction": duties fall on passing it on or changing it | `copyleft`, with a notice |
| `gemma` (three rows) | A prohibited-use policy that passes on; no territory; commercial use not limited | `use-policy` |
| `llama2`, `llama3`, `llama3.1` (five rows) | Use-policy licences | `use-policy` |
| `llama3.2`, `llama4` (four rows) | No rights in the multimodal models for people or companies of the European Union, so acceptance is not enough | `territorial`, **held** |
| `llama3.3` | Its use policy carries the same sentence about the European Union as those of 3.2 and 4 (it has no multimodal model, so the sentence bites nothing yet). One read took it for a use-policy licence with nothing territorial; the readings differ, and the stricter stands | `territorial`, **held** |
| `nvidia-open-model-license` | Guardrail, trustworthy-AI and sanctions terms | `use-policy` |
| `qwen-community-1.0` (two rows) | No territory; a model-as-a-service or AI work-assistant business needs a licence of its own for commercial use | `business-restricted` |
| `qwen-research` | Research or evaluation only | `research-only` |
| `lfm1.0` (two rows) | Commercial use licensed to a legal entity under US$10 million of annual revenue | `revenue-capped` |
| `openmdw-1.1` (two rows) | Every dealing granted "without restriction" | `permissive` |
| `other` + `bsd-3-clause` | **No row**: the candidates link a text that is that licence plus a ban on use in the European Union and on any use but academic | — |
| `other` + `apache-2.0` | **No row**: of seven candidates three link the real text, one a publisher's own document, three nothing; a name behind `other` is no proof of the text | — |

**Why the tag is not trusted.** Counted on one generated set of 10,937 candidates, by each candidate's own
fields: a permissive tag sits on 101 of the 426 whose file declares a Gemma architecture of the generations
under the Gemma terms, on 15 of 105 conversions of a Llama model, on 14 of 140 of an LFM model; and 14 models
made from a Llama model are classed under a second publisher's licence alone. And nearly every candidate is
an ungated conversion of a model its publisher gates, so Fire's own step is the only one a user meets.

### Requests to Fire

`R-K13-1` to `R-K13-7`, in the spec: read the tier on demand and check the archive against the signed
manifest; never a default; say "not yet tested" and "as its uploader tagged it"; download a build like a pin,
with a consent of its own and the user's hub token for a gated one; plan one with `like` or from what it
states; `fire plan --model <hub repository>` over both tiers; name what ran, so a run can promote.

### What the tier holds

`candidates/summary.json` counts the set and everything left out of it, and every refresh rewrites it. The
figures here are of the hub's listings read 2026-11-20; the limits above rest on them.

| | Count |
|---|---|
| Listed | 152,095 different repositories: the whole listing of GGUF repositories the hub gives by downloads (151,989; the last has 32 downloads in thirty days) and 11,200 under the tag `other`, of which 106 are not among those |
| Candidates | **38,132**, each a different model, with **220,297** builds (5.8 a candidate), in 256 shards |
| By the hub's task | no task 30,019 · text generation 7,016 · image-and-text 1,095 · 2 of the 106 |
| By licence class | `permissive` 29,671 · `use-policy` 5,223 · `non-commercial` 2,218 · `revenue-capped` 480 · `copyleft` 407 · `research-only` 114 · `business-restricted` 19 |
| Under the model's licence and not the tag's | 1,087: by architecture 871 to the Gemma terms and 212 to the LFM licence; by base 2 and 2 |
| Gated | 63 (45 `manual`, 18 `auto`) |
| With `base` | 27,986, each naming a different repository; 10,146 name none and stand for themselves; with `like` 11 |
| Left out: another line holds the model | 39,363 (`base-held`); their records are never asked for |
| Left out: task | 6,874 (speech recognition 867, text to image 728, text to speech 643, feature extraction 630, translation 592, a task the hub calls reinforcement learning 563, the rest 2,851) |
| Left out: licence | 52,376 with no tag; 8,885 with a tag the table lacks — `other` 7,546 (3,800 of them name a licence the table lacks, in 510 words; 3,746 name none); 1,885 held (llama3.2 1,336, llama3.3 513, llama4 36); 52 where the licence that holds cannot be told |
| Left out: architecture | 1,126 with no task and an architecture the list lacks (215 names); 187 that state none |
| Left out: the rest | 3,138 read and holding no build · 61 the naming rule refuses · 16 curated already · none past the limit |
| Files that are no build | 313,934 with a label the ladder lacks or none, 68,388 parts of split files, 6,642 projectors, 2,278 second files of a label, 166 with a path outside the form, 163 with no digest, 45 curated |

**Size.** A line is 1,432 bytes on average; `candidates/hub/` is 54.6 MB, 213 kB a shard; the archive is
16.8 MB (31 % of the shards, 440 bytes a candidate: digests do not compress); the manifest's block is 467
bytes; the bundle is the same bytes with the tier as without it.

**The fetch.** 42,604 records and 164 listing pages: 42,768 requests, seven hours at the hub's limit for a
caller with no account. Depth is bought with time only.

### What the tier reaches, and what it cannot

The measure is a public model list of 19,187 distinct repository names, kept outside the repository and read
by `kb candidates coverage` (D-K13-26): **5,053 are held, 26.3 %** — 12 as a curated entry, 119 as a
candidate's own repository, 4,922 as the repository a candidate says it was made from. The other 14,134,
counted two ways by `kb candidates coverage --cache`:

| | Names | What reaches them |
|---|---|---|
| A listed repository is the name, or says it was made from it, and is left out | 1,913 | a row of the licence table, an architecture name, or nothing here |
| — no licence tag | 585 | nothing: a repository that states no licence is never a candidate |
| — a licence tag the table lacks | 561 | two reads of the licence and a row (CONTRIBUTING.md) |
| — read, and holds no build | 277 | split files wait with the folders; a label off the ladder, nothing |
| — another task | 176 | their own slots — speech, embeddings, images |
| — another line holds its model | 156 | already held: the name is one conversion, and a more downloaded one stands for the model |
| — held | 78 | the licence review |
| — an architecture the list lacks | 73 | a name on the list, after the engine is known to load it |
| — the licence that holds cannot be told | 7 | nothing, until the repository says which version it is |
| **No listed repository is the name or says it was made from it** | **12,221** | **not this tier.** No single-file GGUF conversion of these is among the 152,095: they wait for builds that are folders of files (K-58, `R-K12-7`) and for a tier that reads the hub live (`R-K13-6`) |

So the single-file GGUF tier is at what the listings give it: of the 6,954 names a listed repository is, or
says it was made from, 5,041 are held (and 12 more are curated), 156 are held under another conversion's name,
and 1,757 wait for a licence, an architecture, a slot or a build. The other 12,221 — nearly two names in three
— are not a matter of depth, limit or licence: with every licence taken, tag or none, and every task, the
whole listing names 6,965 of the 19,187 (36 %), and its last 52,000 repositories add 519.

### What has not run

No candidate has been run here. The weekly refresh job is inert without its token (`KB_CANDIDATES_PR_TOKEN`); without
it the refresh is run by hand.

## K-43 — The shapes Fire asked the schema to state, first batch

Fire's recipe, service, adapter and pin types are closed mirrors of this schema, so a shape exists in Fire
only once the schema states it. Of the 48 requests of K11 to K14, each shape Fire accepts comes back as a
request, `KR-FREQ-n` (Fire's `specs/README.md`, "The knowledge base's requests (K11 … K14) — the triage";
Fire's spec F01 §7.2). The first batch is the fourteen members that let an engine Fire starts itself serve a
model that is a folder, and that give a known-bad combination a subject narrower than its engine. **The
schema and the validator state every member; content states only some of them**: vLLM's and
text-embeddings-inference's `serve` recipes read `ref: model_folder`, vLLM's service definition states
`shm_mib`, and the test catalogue's two folder models state `folder`. No file states the others.

### The order across the two repositories

1. The schema states optional members, and the validator the rules about their shape. A release compiled
   from a tree in which nothing states a member is byte for byte what it is without them, so every Fire
   reads it.
2. Fire copies these schema files and reads the members, then builds what each does. Until a member's
   behaviour is built, Fire passes over a variant that states it (Fire's D-F01-57).
3. Content that uses a member merges here only after a Fire carries it out: a release compiled from the
   content's branch is planned by that Fire with no `RECIPE_INVALID` (K-52).

### The members

| Id | Where | What | Answers |
|---|---|---|---|
| `KR-FREQ-1` | `recipe.schema.json`, `step_unpack.over` | archives laid over what `artifact` and `also` unpacked: a file of the same name is replaced | `R-K11-1` |
| `KR-FREQ-2` | `step_unpack.drop_top_folder` | `artifact`'s one top folder is dropped | `R-K11-8` |
| `KR-FREQ-3` | `$defs/prefixed`, in `argv` and `env` | a literal followed by one reference, as one value: `{ prefix, ref }` | `R-K12-3` |
| `KR-FREQ-4` | `param.ref: model_folder` | the folder of a model whose build states one | `R-K12-7`, `R-K11-3` |
| `KR-FREQ-5` | `step_py_env.interpreter`, `interpreter_bin` | the pinned interpreter an environment is built on | `R-K12-6` |
| `KR-FREQ-6` | `article-runtime.schema.json`, `py_env.program`, and `{interpreter}` in `py_env.args` | the tool's program by name; the interpreter's path | `R-K12-5`, `R-K12-6` |
| `KR-FREQ-7` | `step_run.keep_as` | the step's working folder, kept as a model's folder | `R-K11-3` |
| `KR-FREQ-8` | `article-model.schema.json`, `artifacts[].folder` | a build that is a folder: each file by path, each a pin | `R-K12-7`, `R-K12-13`, K-19's request 1 |
| `KR-FREQ-9` | `service.schema.json`, `service_ref` `{state_dir}` | a folder of the instance's own that its program may write | `R-K12-18` |
| `KR-FREQ-10` | `exec.container.shm_mib` | a container's shared-memory size | `R-K12-10` |
| `KR-FREQ-11` | `machine-profile.schema.json`, `os.container.gpu_vendors` | whether the runtime can give a container the cards | `R-K12-9` |
| `KR-FREQ-12` | `recipe.schema.json`, `variant.guards` | the known-bad combinations a variant's `when` keeps off | `R-K11-11` |
| `KR-FREQ-13` | `article-engine.schema.json`, `pinned_off` | switches that must stay off | `R-K11-15` |
| `KR-FREQ-14` | `article-model.schema.json`, `artifacts[].issues` | a build's known problem with one engine | `R-K11-11` |

### What the validator checks beside the shape

- `C02_UNPACK_OVER`: an archive of `over` is `artifact` or one of `also`. Its pin is resolved, counted among
  the variant's downloads and held to an archive format, as `also`'s are.
- `C02_PREFIXED`: a prefixed value's reference is `{upstream_key}`, a `bool`, or the service of the slot.
  A reference after a prefix is otherwise read as any reference is: declared, and counted as told to a
  service (`{port}` after a prefix is a port told).
- `C02_KEEP_AS`: `keep_as` is not under `models/`. It is a path like `dest`, so it is also held to Fire's
  roots (`C02_PATH_OUTSIDE_ROOTS`).
- `C02_RESERVED_NAME`: a recipe parameter named `state_dir`.
- `C05_MODEL_FOLDER`: a folder whose build's own artifact is not one of its files exactly once, a file that
  is not a pin of kind `model-file`, two paths that are one but for letter case, a path that is a folder of
  another, a path deeper than eight components. Each file's pin resolves (`C05_UNRESOLVED_REF`) and counts
  as used.
- `C05_MODEL_ISSUE`: an issue whose engine is not one of the build's `engines`. Its fix resolves.
- `C06_UNPACK_FORMAT`: an `interpreter` whose pin states no archive format.
- A `guards` entry resolves to a fix article (`C05_UNRESOLVED_REF`).

`$defs/folder_path` (recipe.schema.json) is the one form of a path inside a folder Fire made, shared by
`interpreter_bin`, `py_env.program` and a folder's `path`: relative, each component starting with a letter,
a digit or an underscore, so it can neither leave the folder nor name a hidden file.

### What is not checked here, and why

That no recipe or definition of an engine sets one of its `pinned_off` switches. The rule needs the reading
of an argument array that Fire's own check makes again at every plan (Fire's D-F04-178), and no engine states
a switch; the rule is added with the first article that does. That a `ref: model_folder` parameter is used
only by an engine some model's folder build names is not checked either.

### What Fire answers in another shape, or declines

Fire's answers are in its `specs/README.md`. In short: no "interpreter" kind of service (an install variant
unpacks the interpreter's archive, `exec.bin` names it, the script is a `ref: fire_path` argument); a folder
a step makes is `keep_as`, handed on by a `ref: fire_path` parameter; `R-K12-18`'s read-only half exists in
Fire; a signed feed is not checked at download (`R-K11-6`); device selectors for two more servers are this
repository's to write (`R-K11-10`); a source archive at a commit is no pin (`R-K11-16`); a model inside an
image and a format that runs code when opened are no build (`R-K12-11`).

### What has not run

Everything a member is for. The shapes are proven by the tools' tests over the fixture tree
(`tools/tests/shapes_for_fire.rs`): every member written as meant validates and compiles into its index,
and each rule above is refused with its code.

## K-44 — What a card's memory is rated for, as a table by PCI id

Spec K14 §3 (D-K14-11 to D-K14-14, D-K14-24). The prior table groups NVIDIA cards by memory size because a
profile carries a card's size and not its bandwidth, and says of those groups that they are its weakest part.
`classes/cards.yaml` is the fact they lack: per card, the GB per second its maker rates its memory for.
**Nothing in it is measured.** Every figure is read on a maker's page and cited on its row with the day it
was read; the device ids are the PCI ID repository's.

### What a row rests on

Three kinds of page, and `basis` says which. NVIDIA's comparison page prints a bandwidth for the RTX 50 series
and, for the four series before it, the memory type and the bus width only. AMD's and Intel's page of each
part, and NVIDIA's page of each RTX PRO Blackwell card, print the bandwidth (`published`). For the older
GeForce series the data rate is read from a board maker's specification of a card of that name: MSI for the
RTX 40 and 30 series, PNY for the RTX 20 and GTX 16 series, whose pages print the bandwidth as well
(`reported`). A third-party list of cards would be one source for all of it, and is not used: it is
somebody's compilation, and a figure in it has no maker behind it that a reviewer can open.

A page is read as its own text, row by row, and not through a summary of it: a row holds nothing that is not
seen there, and where a figure can be checked against two others on the same page (width times rate over
eight) it is.

### One id is not one card

A row is not one device id, for two reasons the PCI ID repository shows. A card name has up to six ids, so a
row lists them. And AMD gives one id to several parts: where their memory sizes differ, the size decides
(`vram_gib`); where one size holds two parts no more than a fifth apart, the row names both and states the
lower figure (five rows); where they are further apart there is no row. Several AMD laptop parts share an id
and a size with a desktop card, so a row's `form` is part of how it answers and no desktop row answers on a
laptop.

### What the validator holds a row to

`C05_CARD_OVERLAP`: no two rows answer for one device. `C01_CARD_RANGE`: a memory range holds something.
`C01_CARD_BANDWIDTH`: where a row states the bus width and the data rate, its figure is their product over
eight. The last finds nothing in this table and is there for the next hand that types a figure.

### The prior, and why a Fire that does not read the table is safe with it

`prior.card.rated.fraction`, first in `results/priors.yaml`: 0.73 of the rated figure, 0.64 to 0.80, twelve
shared machines. Its `when` asks that the fact exists, so on a Fire with no lookup the row is silent and the
size groups answer (`R-K14-3`). The twelve machines' cards are all rows of the table, and the fraction is
derived with the figures of those rows.

### Owed

The GeForce RTX 40 and RTX 30 laptop parts and the older laptop parts (K-50); AMD's laptop parts; the GeForce
GTX 1650; the second device id of the Radeon RX 6900 XT; the Radeon RX 9060; workstation cards beyond those
named; older series. The table's header lists them and `classes/README.md` says how a card is added.

## K-45 — The fixed cost per token is a word of the prior table before it is a row

Spec K14 §4 (D-K14-15, D-K14-16). The estimate is bytes read per token over a bandwidth and has no term that
does not shrink with the file, which is why a small file and a mixture of experts are predicted too fast. The
term is `token_overhead_ms`, a correction around the 3.82 GB the bandwidth rows are derived at, so that no
bandwidth row has to be derived again.

**The schema states the word, and the table holds no row of it.** Fire reads a prior's `coefficient` as a
closed list: a row with a word it does not know makes the whole table unreadable to it, and with the table
every estimate. So the order is the schema here, then a Fire that reads the word (Fire's F06, D-F06-92, which
takes `R-K14-4` with the same formula), then the row (K-52). The schema states the word and its two members,
`reference_gb` and `max_share`; `kb validate` warns of a row of it (`C01_PRIOR_OVERHEAD`);
`results/priors.yaml` says in its header that it has none. With no row, a release is the bytes it is without
the word.

The row to come is in the spec: 2.2 ms, 0.45 to 4.3, seven shared machines, capped at 0.3 of the reference
file's own token time. With it `prior.moe.factor` goes from 0.57 to 0.78 and the three rows keyed by model
are derived again. Nothing here is measured.

## K-46 — Memory a firmware setting holds back, and a word for how full a plan is

Spec K14 §6 (D-K14-21, D-K14-22). Two small things that make a plan on a large-memory APU, and a plan
anywhere, easier to believe. **Neither is measured, and neither has met a machine.**

**The class article says how hidden memory is found, and does not claim it is.** On a large-memory APU a
firmware setting can give part of the installed memory to the graphics processor before the system starts;
the system then reports less than is installed, and the driver reports a card memory that is that part.
`class.unified-apu` says so from the makers' own pages (five sources, read 2026-11-20) and names the two
readings that show it: installed memory in the firmware's tables against what the system reports, and a
card's dedicated memory beside its shared memory. It names no setting to change. The pool of such a machine
is what the driver says; a rule for the real pool waits on two probed facts (`R-K14-5`, K-55) and one machine
of this kind.

**`fill_labels` is policy data.** `policy/thresholds.yaml` holds an ordered list over the share of a device's
usable memory a plan fills: `room` below 0.70, `snug` below 0.90, `tight` from there. The words a person reads
are Fire's (`R-K14-6`). A proposal: usable memory is what is left after every margin, so a plan may fill all
of it and no label is a warning; the two lines mean "a context twice as long usually still fits" and "a
change nobody asked for does not", and neither is checked on a plan. The list has no `basis` of its own
because Fire reads it as a list; its comment says what it is.

## K-47 — whisper.cpp on Windows: the processor build beside a card it has no build for

Spec K14 §7 (D-K14-23). **Nothing here has run on a machine.**

The pinned release has card builds for Windows on CUDA only, and its processor variants ask for the processor
to be the best device. With those alone, a Windows machine whose best device is an AMD or Intel card, or an
NVIDIA card the CUDA variant does not take, has no speech-to-text candidate at all: the class rules choose a
card, and nothing is offered for it. Four variants (`…-cpu-beside-card`) give such a machine the processor
build, with the archive, the steps and the check of the processor variants, and `backend: cpu`: speech runs
on the processor, and the plan says so.

*Why variants and not a looser `when` on the processor variants:* a variant states one backend, and the two
situations differ in what Fire must plan. Beside a card, the model belongs in system memory while the class
rules point at the card (`R-K14-7`, Fire's D-F06-95). A Fire without that counts the model on the card it
never touches; the speed, and the words "on the processor", are right either way. Its plan errs by the size
of the speech model, on the side of the card.

*Two of the four are S3:* the twins that install Microsoft's Visual C++ runtime first, exactly as the
recipe's three other such variants. Nothing more is elevated than on a processor machine or a CUDA machine:
the same step is offered beside another card. Each S3 variant has an S1 twin one priority below, and a
change that adds an S3 variant carries the `raises privilege` label (CONTRIBUTING.md).

Not proved on hardware: a Windows machine with an AMD or Intel card, and one with an NVIDIA card of compute
capability 12, wait for a test machine.

## K-48 — Drivers: six articles, a check each, and no recipe that changes one

Spec K15 §2 and §3 (D-K15-1 to D-K15-9). **Nothing here has run on a machine.**

`drivers/` holds one article per maker and system (NVIDIA, AMD and Intel, on Windows and on Linux), each with
a `verify` recipe of probes (class S0) and, in its body, what a person does by hand. None has an `update`
recipe, and that is the decision: a recipe downloads only a pin, a pin is a SHA-256 its maker publishes, and
on the makers' pages (read 2026-11-20) NVIDIA publishes none for its Windows installer, Intel a SHA-512, and
AMD's pages cannot be read by an automated reader; a distribution's driver packages move with its updates and
are built again for every kernel, so a stated version does not hold; and on Linux the AMD and Intel drivers
are the kernel's and Mesa's, where there is nothing to install. No installer is downloaded to be hashed.

*What the validator holds:* a driver is changed only by its own recipe. Another subject's recipe that runs
an installer on, or fetches, a pin of a driver's recipe, or installs a package a driver's recipe installs, is
refused (`C03_DRIVER_OUTSIDE_ITS_RECIPE`); so is a failed step's alternative that names a driver's recipe
(`C02_BAD_ALTERNATIVE`), because Fire carries out a switch without a new approval where the classes allow. A
derived variant of a driver's recipe that needs an administrator is named to its reviewers
(`C10_DERIVED_DRIVER_CHANGE`, a notice). What no bundle can hold, that a policy which approves without a click
does not approve a derived driver change, and that a driver's recipe is offered and never planned, is asked of
Fire (`R-K15-1`, `R-K15-2`).

*`backend_gates`:* the schema asks for a row, and three of the six subjects have no maker's figure for a backend
the builds here use. Each row says in a comment what its figure is; the spec's D-K15-7 lists them. Fire reads
no gate.

Not proved on hardware: each check on its family and system, with an old driver and a current one, and one
instruction followed by a person, wait for test machines.

## K-49 — The floor of each card build, and a tool call proved in two requests

Spec K15 §4 and §5 (D-K15-10 to D-K15-14). **Nothing here has run on a machine.**

*Floors.* Every card build of every engine is read at its pinned tag for what it needs of the driver. The
CUDA builds ask the driver what CUDA it supports, or a driver number from their publisher's own feed, and
nothing is missing there. The Vulkan builds of llama.cpp, stable-diffusion.cpp and Colibri need a Vulkan 1.2
driver (the first two also 16-bit storage buffers on the device, the third subgroup arithmetic in shaders),
and each recipe states that floor with its source lines.

For llama.cpp the floor is a condition: the four install variants that ask for the card's Vulkan status ask
for the driver's Vulkan version too, 1.2 or newer. A machine under the floor is turned away before anything
is downloaded, and Fire's reason names the condition (`R-K15-11`). The condition is safe only because Fire's
probe states the version wherever it states the status `ok`, as an invariant it tests (`R-K15-5`, Fire's
D-F02-78): Fire's predicates are three-valued, and a condition on a fact no profile states takes its variant
off every machine. For stable-diffusion.cpp and Colibri the floor is not a condition yet; the install's
device listing holds it (K-51), as it holds llama.cpp's loader twins and the 16-bit storage buffers.

One more condition stands: the kernel that Strata's publisher asks for its RX 9070 build on Linux. Two builds
have no floor that any source states: Strata's AMD build on Windows and its SYCL build.

*The proof.* `engine.llama-cpp/verify` has a variant `tools`: a request that must come back as a call of one
declared function with the argument the turn names, then the conversation sent back with that call and a
tool's result, whose answer must hold a word only the result holds. The second request carries a call written
in the proof, not the one the model made, because a step never passes on what it captured; what is proved is
the build's template and that the model reads a result. A plan states no workload, so the variant is selected
by the plan's two sequences, which only the two workloads that require tools have; `C05_TOOLS_STAND_IN` fails
the tree if that stops being true while a variant reads the count (`R-K15-7`).

Not proved on hardware: one run of Fire with the `coding` workload on any machine, the processor alone
included, with the smallest model that states tools.

## K-50 — The laptop parts a maker prints a memory bandwidth for

Spec K15 §6 (D-K15-15). NVIDIA's comparison page prints a bus width for its laptop parts and no data rate
(K-44), but the maker prints the memory bandwidth itself for two families, on other pages. Nineteen rows of
the rated-bandwidth table come from those pages, each `form: laptop` and `published`: the six GeForce RTX 50
laptop parts and thirteen professional laptop parts of the RTX PRO Blackwell and RTX Ada generations. A row
states the type, the width and the printed bandwidth, and no data rate.

*What stays owed, and why it is not a matter of looking harder:* the GeForce RTX 40 and RTX 30 laptop parts
have a size, a type and a width on the maker's pages and nothing more, and a memory maker's catalogue cannot
stand in, because the laptop's builder chooses the memory part: the maker's own line card says the peak varies
by system, and it prints parts of one width and one memory type at four different bandwidths. AMD's laptop
parts have pages that an automated reader cannot read (tried 2026-11-20); a search index's extract of a page
is not a reading of it, so no row is written from one.

*What a row changes:* a fact on a laptop. No estimate moves, because the one prior that reads the fact is kept
off laptops by its own condition (K-44): its constant is derived on desktop cards.

## K-51 — stable-diffusion.cpp's Vulkan install asks the server which devices it found

Spec K15 §4 (D-K15-10). **Nothing here has run on a machine.**

Without a device listing nothing at install proves that a Vulkan build has found its card: a backend library
that does not load is skipped without an error, and the server then draws on the processor while the plan
says the card. At the pinned build the server has a listing (`--list-devices`): one device to a line, a name
and a description, and the library names a Vulkan device `Vulkan` and a number. The three Vulkan variants run
it as their last verification step and require such a device, as llama.cpp's install does. The listing is
also what holds the driver's floor (Vulkan 1.2, 16-bit storage buffers) before a model is fetched, while no
condition of the recipe asks the probe's Vulkan version (K-49).

What it does not prove: that a model is drawn on the card. The serve proof passes on the processor too.

*A pattern both repositories read.* The listing step's pattern is a class holding a tab, not `\s`: Fire's
matcher has no class written with a letter, and a pattern it refuses makes the whole recipe invalid on every
machine. `C02_CAPTURE` holds the two rules that can be told without that matcher's parser: it refuses a
searched pattern that starts with `^` or writes a class with a letter. The validator does not hold the rest
of the grammar (`R-K15-10`); what shows the rest is K-52's check, a release compiled from the branch and read
by a Fire.

## K-52 — Fire reads it first: a new word in a list Fire reads closed

The licence classes of K-42 are four words in `policy/licences.yaml` and in the two shared lists of the
schema: `copyleft`, `use-policy`, `business-restricted`, `research-only`. Fire reads the licence policy with a
closed list of classes. A word it does not know makes the **whole policy** unreadable to it, and such a Fire
then keeps every curated model whose licence restricts anything out of its plans. A release that carries a
word before a Fire reads it breaks the contract between the two repositories, even when no plan loses a
model: every licence statement of the curated models and their files says `restricted: none`.

### Why a plan that looks right proves nothing

A Fire that verifies a release compiled from a branch, unpacks it and plans from it, choosing what it chose
from the release before, has not shown that it reads the release:

- **The plan says so, and a check has to read it.** Every plan a Fire makes from a release whose policy it
  cannot read states `POLICY_UNREADABLE` among its problems and names the word. A check that compares what
  is chosen does not read what the plan says beside it.
- **Nothing in the tree makes the difference show.** With every curated model permissive, a Fire with no
  licence policy chooses what a Fire with one chooses. Put one curated model under a restriction and a Fire
  that does not know the four words does one of two things, both wrong: under a restriction it knows as a
  word (`revenue-capped`, `non-commercial`, `territorial`) the model is kept out with
  `LICENCE_CLASS_UNKNOWN`; under one of the four words the model's own entry does not fit the list Fire
  reads it with, and the model is **in no part of the plan** — not chosen, not kept out, not named.

That Fire unpacks a release does not prove that Fire reads what a change touches.

### The rule

A new word in any list Fire reads closed is a change to the contract between the repositories, whatever this
repository's own schema says of it: a value of a list in `schema/1/` that Fire types, a class or a key of a
file under `policy/`, a member or a kind in a recipe or a service definition. Such a change **merges only after
a Fire that reads it is on the channel the release goes to** — Fire reads it first — and the same pull request
raises the oldest Fire the tree asks for (below). The words of the candidates' own tier fall under the rule
like any other: Fire reads the tier (`R-K13-1`).

A word that is in a release before a Fire reads it is not taken out again while no curated model is
restricted by it: taking it out is a second change of the same list. The floor below is what keeps an older
Fire from half reading it.

### The check

`tools/fire-reads-it.sh <fire binary>` gives a Fire two kinds of release compiled from the tree: the tree as it
is, and the tree with one curated model put under each restricting class of `policy/licences.yaml` in turn. A
release is read when Fire verifies and unpacks it, plans from it, states no problem about something it could not
read (`POLICY_UNREADABLE`, `ENTRY_UNREADABLE` and their kin, `LICENCE_CLASS_UNKNOWN`, `RECIPE_INVALID`), and
**names the model under test in the plan**, chosen or kept out for a reason it gives; a model that is in the tree
and nowhere in the plan fails the check too.

A Fire that does not know the four words fails it on all eight releases: `POLICY_UNREADABLE` on each,
`LICENCE_CLASS_UNKNOWN` under the three restrictions it knows as words, and the model absent from the plan
under the four it does not. A Fire that knows them reads all eight — the tree as it is and one curated model
under each of the seven restricting classes — with no problem about an unread word and the model named in
every plan; a Fire older than the floor refuses the same release at its sync with `FIRE_TOO_OLD` and keeps
the one it has.

A check of this kind is only as good as the paths it walks and the lines it reads: when a change touches
something no plan of the tree as it is would read, the pull request adds the variant that makes Fire read it.

### The oldest Fire a release asks for

The manifest says it: `min_fire_version`. Fire compares it with its own version and refuses a release that
asks for a newer one, keeping the release it has — which is what an older Fire should do with a release it
cannot read. The value is stated in the tree, `min_fire_version` in `gates/release.yaml`, which no bundle
carries, and `kb compile` writes it into every manifest.

It is `0.4.0`. The number says something only because Fire's version moves with what Fire reads: were every
build the same version, no number could tell a Fire that reads a word from one that does not. So the Fire
change that first reads something a release may rely on carries a version of its own, and this number is
raised to it in the pull request that makes the tree need it. 0.2.0 is the first Fire that reads the four
licence words; 0.3.0 is the first that reads a tuning knob's `answer`, `memory`, `when` and `check` (K-59); 0.4.0 is
the first that reads a service definition's `key_file` (K-77).

Fire compares the three numbers `major.minor.patch` and nothing after them (Fire's F03 §14, D-F03-55): `0.4.0`,
`0.4.0-beta.<n>` and `0.4.0-edge.<n>` all read a release whose manifest asks for `0.4.0`, and every older Fire
of any channel refuses it (`FIRE_TOO_OLD`) and keeps the release it has. So the value is three plain numbers,
never a channel's suffix.

A floor reaches a channel only behind that channel's Fire: beta and stable carry it when the cascade to
`stage` and `main` has gone through Fire first, so that the Fires of those channels are at the floor before
their releases ask for it.

### A candidate's layer count (Fire's finding KR-FCAND-1)

The `serve` recipe of `engine.llama-cpp` reads `plan.layers_on_device`, which a plan can state only for a model
whose layer count it knows; a candidate with no `like` has none, so such a plan could be shown and not carried
out. Two ways are weighed, and neither is taken.

- *The tier carries the layer count.* It cannot, from what the generator may ask. The hub's API states for a
  conversion the parameter count, the architecture name and the context of its file, and for the model it was
  made from its architecture classes, model type and tokenizer — no layer count for either (read
  2026-11-20). The count is in the files only: the header of the GGUF file, or the configuration file of the
  base. The generator asks for no file (K-42). Were it allowed the base's configuration file, that is one more
  request per base model — hours at the hub's limit for a set of this size — and a gated base (the Llama and
  Gemma families among them) gives it to no one without an account, so the tier could state the count for
  some candidates and never for all. Fire has to plan a model with no layer count either way.
- *The recipe gives the parameter a default.* The schema here refuses a default on a parameter read from the
  plan, and Fire's binder never consults one for such a parameter: a fact of the plan is stated or the
  parameter is unresolved, by design. A default would change the shape of a recipe, which is the kind of
  change this decision says Fire reads first.

Neither makes every candidate servable. The two service definitions of the engine that name the parameter
(the text server's and the embeddings server's) name it in one argument, under `if: split`, and a split is
the one placement that needs the count: a model with no layer count can only be placed whole, where the
service is told nothing more. What would refuse the plan is a Fire that counts a parameter as used wherever a
definition names it, taken or not. So the request is to Fire, and this repository changes nothing (`R-K13-9`
in spec K13): a parameter named only in a conditional argument that is not taken is not used, and is not
refused for having no value. Fire takes it (Fire's D-F04-184). That makes every candidate servable in a whole
placement, with the tier as it is. A split of a candidate stays out of reach until its layer count is known,
which takes a decision to let the generator read a file.

## K-53 — A consent word for a model nobody has run

To read the candidates tier (`R-K13-1` … `R-K13-8`) Fire asks the schema for one word, its `KR-FCAND-2`:
`untested_model` in `consent_flag` (`schema/1/common.schema.json`). **Schema only: nothing in this repository
states the word.**

`R-K13-4` asks Fire to fetch a candidate build under "a consent of its own (`untested_model`)". In Fire a consent
is a flag of the download's own action, made by the one function that reads a pin for consent, checked by the
executor before the first byte and given, or not, by an approval. Fire's list of flags is a closed mirror of
this schema's, so the word has to stand here before Fire may read it. Fire raises it itself, for a build it
read out of the candidates archive (Fire's D-F05-41); no recipe, no pin and no licence class states it, and
Fire gives it to no automatic approval: a candidate is installed only when a person says so (`R-K13-2`).

*The order across the two repositories, and K-52's rule.* `consent_flag` is a list Fire reads closed, so a word
in it that a release carries has to be read by Fire first. The word is in the schema and in no file: no recipe
index entry, no pin and no licence class states it, so no release carries it and every Fire reads every
release. Fire reads the word and raises it itself; it never arrives from here. A change that makes a file of
this repository state the word is one K-52 holds back.

*Not checked by the validator:* that no recipe index entry or licence class lists the word. The compiler
computes a recipe's flags from its pins (`tools/src/safety.rs`) and never writes this one; a licence class that
listed it would be a reviewer's mistake, and Fire would then ask for it where the class is met.

## K-54 — A test catalogue that no public release carries

Spec K16 (`specs/K16-test-catalogue/`). Fire's nightly end-to-end run with real engines, on a Linux machine
without a card, needs four things of this repository (Fire's `KR-F20-3`): small pinned models of three types,
a proof a tiny model passes, benchmark requirements a server meets, and a place for all of it that a public
release never carries.

**The place is a folder laid over the catalogue, not a mark on an entry.** `test/` holds files at the paths they
would have in the catalogue; a test build is the catalogue with that folder laid over it, compiled with
`kb compile --test`. A mark on an entry would be a new word in a list Fire reads closed, and would have to
reach Fire before the first test model (K-52). A file that is not there needs nothing of Fire: a public build
walks past the folder and is the same bytes with it as without it, and a test build is a release in the shapes
Fire reads.

**Three locks between a test entry and a user.** The compiler's default; the mark a test build carries
(`files/test/README.md`), which `kb verify` refuses unless told `--allow-test` and the publishing workflow never
is; and the signature, a development key no released Fire trusts.

**What stands in place of a catalogue file is listed, and an edited copy is held to its original.**
`test/overlay.yaml` names each replacement with its reason and, for a copy, the digest of the catalogue's file
it was made from: when that file changes, validation fails until the change is carried over. The download hosts,
the licence policy and the list of citable sources are never replaced.

**Two rules hold for every release, because the opposite is wrong for every server**, not only for the
runner: a benchmark's requirement of mains power holds on a machine that reports no power supply at all, and
the processor build of llama.cpp for Linux x86-64 has a pin under the engine's own name, so that a run's
evidence is recorded against the engine and not against the setup brain's sidecar. K-04 and K-17 keep one pin
for one file; that stands for the other processor builds.

The spec has the decisions (`D-K16-1` … `D-K16-15`), the three models with their digests and the two reads of
each licence, and five requests to Fire (`R-K16-1` … `R-K16-5`).

**What has run.** The nightly's engines job, on a Linux runner with no card: the three test models are
planned, set up and answer, and the setup is undone whole. Seven run logs of it are in `results/runs/`, and
the repository's `verified` variants cite them: llama.cpp's Linux processor install and serve, its embeddings
serve and verify, whisper.cpp's Linux install and speech serve. The text proof that runs there is the test
build's stand-in, so the catalogue's own text verification on Linux stays `derived`; the gate cell `c6-linux`
has embeddings and speech, and the text path lacks that one step.

## K-55 — The probe's facts of the driver and memory requests, in the fact table first

Fire's probe closes its known gaps (Fire's F02 §14, decisions D-F02-76 … D-F02-82) with members of the fact
table, its `KR-FPROBE-1` … `6`, all in `schema/1/machine-profile.schema.json`. **The schema states them and
Fire's probe writes them; no article, recipe or class rule names one.** Of the evaluation profiles, only the
recorded probe `eval/profiles/this-machine.json` carries them.

| Fire's id | Member | Answers |
|---|---|---|
| `KR-FPROBE-1` | `memory.installed_bytes`, `memory.firmware_reserved_bytes` | `R-K14-5` |
| `KR-FPROBE-2` | `os.user_in_video_group` | `R-K15-6` |
| `KR-FPROBE-3` | `os.compute_device_access` | `R-K15-6`, `R-K12-17` |
| `KR-FPROBE-4` | `os.runtimes.rocm` | `R-K12-17` |
| `KR-FPROBE-5` | `gpus[].driver.packaging`, `gpus[].driver.provider` | `R-K15-9` |
| `KR-FPROBE-6` | `os.code_integrity.user_mode`, `os.code_integrity.smart_app_control` | Fire's own gap review |

Two requests are answered without a member of their own. `R-K15-5`: Fire's probe writes
`gpus[].driver.vulkan_api` wherever it writes `backends.vulkan: ok` (the same step sets both) and tests that
as an invariant, so this repository's evaluation profiles state it too. `R-K15-6`'s kernel version:
`os.kernel` compares as a version by `ver_gte` (Fire's F03 D-F03-28), and Fire tests that over distributions'
release strings. A release candidate (`6.8.0-rc3`) compares as at least its release.

*The order across the two repositories (K-52).* Every member is optional, and the enumerations are lists no
file of this repository uses: nothing a release carries changes with them, and every Fire reads every
release. Fire copies this schema, carries the members and compares its enumerations with it; only then may a
condition here name one. A condition on a member Fire does not write is unknown on every machine, and a rule
that needs it true takes its variant off every machine.

*Stated for the articles that will read them.* `provider: card_maker` says whose name the driver package
carries, not that it is the card maker's generic package: a computer maker's customised package often carries
the card maker's name. `code_integrity.smart_app_control: on` stops an engine nobody signed at its first start;
an article that tells a person to turn the setting off must say that it is turned on again only by reinstalling
Windows.

## K-56 — A library the system must provide: the shape, before any library is named

Spec K16's `R-K16-2`. whisper.cpp's Linux build loads the system's `libstdc++.so.6` and `libgomp.so.1`;
without them its install fails at its last step, after the download, so a fact has to say beforehand that
they are there. The shape of that fact is Fire's (Fire's F02 D-F02-83; its `KR-FPROBE-7` and `KR-FPROBE-8`):

- `scan.schema.json`: `kind: shared-library`, with `library`, one to four `{ os, file }` — the loader's name, a
  file name and never a path. `paths` is optional for the kind; `layout`, `formats`, `liveness` and
  `env_overrides` are refused on it, and `library` on every other kind. The other kinds keep `paths` and
  `layout` required.
- `machine-profile.schema.json` and the predicate roots: `found`, with `found.libraries` (the ids of the
  specifications whose library is there) and `found.libraries_missing` (those looked for and not there), so
  that "missing" is a fact. A variant asks `{ fact: found.libraries, has: scan.libgomp }`.

*Order (K-43, K-52).* The schema states the kind first, with no specification of the kind and no condition
on it, so a release is the bytes it is without the kind. Fire reads the kind and writes the two facts; only
then does the knowledge base write a specification and a condition.

*What is written.* The two specifications, `scan.libstdcxx` and `scan.libgomp`, and the condition:
`engine.whisper-cpp/install#linux-x64-cpu` asks `found.libraries` for both. A Linux machine without the C++
or the OpenMP runtime is not offered the speech engine's build, which would download and then fail its last
step.

## K-57 — `bmi2` among the processor's flags, in the fact table first

Fire's answer to `R-K11-5` (Fire's F02 D-F02-75) takes `bmi2` as asked: the second bit-manipulation set,
which some x86-64 engine builds are compiled for beside AVX2. The word stands in `$defs/isa` in
`schema/1/machine-profile.schema.json` and in no condition, so every release compiles to the bytes it is
without the word. Fire reports the flag, three-state like its neighbours (absent from the list where the
processor lacks it or the probe could not ask), and only then may a variant ask
`{ fact: cpu.isa, has: bmi2 }`.

## K-58 — Candidates that are folders

Spec K17 (`specs/K17-candidate-folders/`). Of the 12,221 names of the public model list that no GGUF
repository reaches (K-42), 96 % are folders — safetensors or MLX — and an engine of the knowledge base reads
6,749 of them. Fire's store lays a build out as a folder and hands it to an engine whole (`R-K12-7`; Fire's
D-F05-34, D-F04-175). The tier's side:

- **A folder build is one repository at one commit, its weights at the root, with the configuration, tokenizer
  and template beside them** (a list by name, data in `candidates/sources.yaml`). Never pickle weights, never a
  configuration that asks for code of its own.
- **The line states `folder`**, every file with its size and SHA-256, the build's own file among them once, as
  a curated folder build has it; `format` takes `safetensors` and `mlx`, `slot` takes `embeddings`.
- **Every file has a SHA-256.** The hub publishes one for each weights file and none for the small files it keeps
  in git, so the generator reads those and hashes them — the only files it reads, never a weights file, only
  in the weekly job, each file once by its git object id: about 20 GB the first time. The job's token is not
  provisioned, so it is run by hand.
- **One line for each model, the single file first** (D-K17-7; the spec's rule A, D-K17-9), as the limit of the
  single-file tier holds it (K-42): 1,001 more names in about 28,000 folder lines, about 66,000 in the tier,
  inside the limit. A line for each repository (the spec's rule C) would reach 4,404 in about 79,000, about
  117,000 in the tier: the next step when the limit is raised.
- **A folder candidate is served only by an engine whose `serve` recipe takes a folder.** vLLM's and
  text-embeddings-inference's do (K-43); mlx-lm has no recipe, which is work of its own.

**No folder line is generated.** The schema states the shape (`schema/1/candidate.schema.json`); the generator
writes single-file lines only, and `candidates/sources.yaml` holds no folder listing.

The counts are of every name, read 2026-11-21: one record of each of the 12,186.

## K-59 — Tuning beyond threads: five knobs, what each does to memory, and the floor at 0.3.0

Fire's F06 §21 (`R-F06-5`). llama.cpp's serve recipe has five parameters, each `from: user` with the pinned
build's own default, so a plan that sets none starts the server as the build starts itself: the cache's
number type (`f16`), flash attention (`auto`), the logical and the physical batch (2048, 512) and drafting
from the text itself (`none`). `tuning.llama-cpp` walks them beside `threads`:

- **Every knob states `may_change`** and the capital question as its `check`: the guide's first group (threads,
  drafting) counts as `same` only after a recorded token comparison, and none is recorded.
- **Memory, from the sources:** the cache type scales `kv` (a q8_0 block holds 32 values in 34 bytes, q4_0 in
  18, f16 in 64); drafting raises the `logits` rows from one a sequence to 49 (the draft length); the physical
  batch scales `scratch` in proportion (a proposal until a recorded load); flash attention and the logical batch
  hold no term of their own.
- **The four that change the arithmetic** (flash attention, cache type, both batches) are tried only for
  `fastest`, `faster` and `balanced`.
- **`answer` and `memory` are required on every knob**, and the validator holds memory to what Fire can
  weigh: a `buffers.<id>` the engine's article states (`C05_KNOB_MEMORY_TERM`), and a factor for the base and
  every listed value, keyed by the value's one canonical text (`C05_KNOB_MEMORY_VALUE`).
- **A check's files are the engine folder's**, as a service proof's are: the validator resolves each
  `body_ref` (and a form's `text_ref`) there, and `kb compile` ships the file and rewrites the reference to
  its path in the bundle, the only path Fire looks a check's body up by. Without the rewrite, a Fire that
  reads checks finds no body at `proof/capital.json` and leaves out every knob as `KNOB_NOT_UNDERSTOOD`; the
  release test asserts that each knob's check names a file the manifest lists under that exact path.

*The floor (K-52).* A 0.2.x Fire reads a knob's id and values only: its tuning space refuses no unknown field,
and never reads `answer`, `memory`, `when` and `check`. It would try these values as plain knobs: a cache type
without its check, a batch without weighing its memory. Fire 0.3.0 is the first that reads the four fields,
so `min_fire_version` is `0.3.0`. Any 0.3.0 build reads the release; every 0.2.x refuses it and keeps the one
it has.

## K-60 — `storage` in the fact table is the object Fire hands the rules, keyed by role

Fire's `KR-S5-4`. Fire validates the facts a predicate reads (its `profile_facts`) against
`schema/1/machine-profile.schema.json`. Its adapter hands the rules `storage` as an object keyed by what a
volume holds (`{"model_store": {…}, "state_root": {…}, "system": {…}}`, the first volume the probe lists for
each role), and not as the probe's list. Fire is the reader, so the table describes what Fire reads:

- `storage` is an object with one optional key per role (`system`, `state_root`, `model_store`, `temp`,
  Fire's `StorageRole`), each a `$defs/storage_volume`: the volume as the probe writes it, unchanged.
- The validator (check 4) resolves `storage[<role>]` through that key, not through `items`. A test holds the
  keys equal to the words of `holds`.
- No data depends on the list form. The five predicates that name a volume agree with Fire's evaluator
  (`JsonFacts::root`, which reads `storage.<role>` from that object), checked on 31 evaluation profiles. They
  are `storage[state_root].free_bytes` twice in `brains/catalogue.yaml` and once in the sidecar's install
  recipe, `storage[model_store].seq_read_mbps` in the `slow-disk` class rule, and `storage[model_store].bus`
  in colibri's article. Each resolves where the profile has a volume in that role and is absent where none
  holds it. `fire kb class --profile` tags `slow-disk` on `desktop-full-disk` (model store at 461.1 MB/s) and
  not on profiles with no model store or no measurement.

*For Fire's copy.* The three contract points of the volume are under the definition: `StorageMedia`,
`StorageBus` and `StorageRole` are at `/$defs/storage_volume/properties/{media,bus}/enum` and
`/$defs/storage_volume/properties/holds/items/enum`, not under `/properties/storage/items/`. Fire's drift
table reads them there.

## K-61 — The unquantised types on the ladder, so a folder build meets a floor

Spec K17's D-K17-6 (`R-K17-3`, which takes no change to Fire: Fire's D-F06-102). A folder build whose
configuration names no quantisation of its own is labelled by the type its weights are stored in, which the hub
counts a repository's parameters by: `F32`, `BF16` or `F16`. Every intent sets a floor, and Fire keeps a build
whose label is not on `quant_ladder` out (`QUANT_FLOOR_UNRESOLVED`). So the three labels are on the ladder:
without them no such folder build is offered, vLLM's among them.

- **They stand first**, before `Q8_0`: every GGUF label below is a lossy copy of weights stored in one of them.
  `F32` comes before the two 16-bit types on width alone; an `F32` upload of a model trained in `BF16` is an
  upcast, and nothing cited measures the difference. `BF16` before `F16` is a proposal, resting on an assumption
  no source here counts: that a `BF16` folder is more often stored in its training type and an `F16` one more
  often converted. The test catalogue's copy of the policy carries the same rows (C16, `made_from` restated).
- **A GGUF file is never read as one of them.** The unverified tier's generator matches a GGUF file's name
  against the ladder (D-K13-5), and an `F16` or `BF16` GGUF is kept off it (`candidates::UNQUANTISED`,
  tested), so the tier offers quantised GGUF builds only and its size does not move with the three labels;
  and `kb validate` refuses a GGUF candidate line labelled with one (`C05_CANDIDATE_QUANT`), so the validator
  holds the rule as well as the generator. Whether the tier should offer them is a decision of its own. When
  the quantised folder labels join the ladder, the exception list gives way to an explicit marker of the
  labels a GGUF name may carry.
- **The two check models' folder builds carry their type** (the test catalogue, K-54): SmolLM2-135M-Instruct
  `BF16` and bge-small-en-v1.5 `F32`, as the hub counts their parameters at the pinned revisions. With the
  labels on the ladder vLLM's folder build is offered: on a Linux NVIDIA profile with a container runtime,
  Fire ranks it second of 27 for `fastest`, after the same model's Q4_K_M GGUF.
- **No pick moves.** `fire plan` for every evaluation profile and every intent, on a release with the three
  labels and on one without, gives the same pick: 155 plans of 155, for the public release and for the test
  build alike. None of those profiles reports a container runtime, so one scratch profile that does (Linux
  NVIDIA with Docker) is planned too: every intent's default picks in the text and embeddings slots are the
  same, and the labels show only in vLLM's folder build, offered where it would be kept out.
- The quantised folder labels (`AWQ-4bit`, `GPTQ-Int4`, `FP8`, `MLX-4bit` …) wait for the first folder data, as
  D-K17-6 says: no build carries one.

## K-62 — Content of MIT and Apache-2.0 projects is used, with credit

Spec K19. The people who run these models on the machines Fire plans publish what they found: launch settings that
hold, figures, the start that froze a box and the setting that fixed it. Much of it is under the MIT or the
Apache-2.0 licence, which asks for the source to be named and little else. The rule was to study such projects and
name none. It kept good evidence out, and it left a reader of a derived figure no way to check it.

- **Two licences, and the project is named.** MIT and Apache-2.0 both go with this repository's own licence. From a
  project under a copyleft licence, a custom one or none, only single facts are taken, each with its address.
- **Credit stands in two places**: at the fact, as the address of its citation, and in `CREDITS.md`, with the
  licence, the holder, what was taken and the commit. The second is checked for every project the naming rule would
  otherwise refuse (`C11_CREDIT_MISSING`).
- **Prose stays neutral.** An article that reads "project X says" is about X. The fact is about a machine, and
  `sources` says who found it.
- **A repository is credited, never an owner.** One owner publishes recipes under Apache-2.0 beside others under a
  copyleft licence, and a prefix that covered the owner would let the second kind in unread.
- **A bundle carries the address.** A release that shipped the figure and hid its source would use the work without
  the credit. So a result row read at another project's page enters no median: the index cannot say where it comes
  from. A source that is cited and not credited keeps the neutral reference of spec K14.
- **A credited name excuses itself and nothing longer.** A refused term that holds it is another name, and stays
  refused in an address and in the credit files. This holds for spec K14's sources too.
- *Rejected:* a name accepted in article text (every article would need judging by eye), and one entry per owner.

## K-63 — What other projects measured has a record of its own

Spec K20. K-62 lets the knowledge base use the measurements others publish. The result row could not hold them: it
asks for the machine's fingerprint, the digest of the file and the profile that ran, and no page states those.

- **A second record, in its own folder.** The row's format is a contract with Fire, which writes and reads it. Making
  its members optional would weaken every row for the sake of figures that are never rows.
- **Nothing pools it.** The measured priors are the median of one method over many machines. Figures taken by a dozen
  methods would move that median and say nothing about it. They serve a person who derives a prior, and the articles.
- **Drafting, text and sampling are required.** Left out, the fastest figure of a page stands for the engine.
- *Rejected:* tables in articles only. An article is read by a small model and has room for three figures; the other
  thirty would have been read once and lost.

## K-64 — TensorFold serves a model folder

K-19 left the engine installable and not started, until a build could be a folder (K-43) and someone wrote the
service. This writes it, at a newer pin. **Nothing of it has run**: every variant is `derived`.

- **The pin is 1.4.2** (tag `v1.4.2` on commit `4781e2836f6fe6b01ac423480585fc4cad151317`, released 2026-12-09, the
  newest on the day it was read). Platforms, card generations, driver floor and C library are those of K-19. Each
  archive is read once as a stream, to be hashed and listed; its digest agrees in the three places K-19 names.
- **Two service definitions, one program each.** A definition holds one path per system, and the two Linux archives
  unpack to folders named after the processor. So 64-bit ARM has `services/tensorfold-server-arm64.yaml`, with the
  arguments of `service.yaml` and nothing else changed. *Rejected:* a path per system and processor in the schema,
  which every Fire that reads services would have to learn first.
- **One request at a time.** Each stream reserves the whole context at the start, and a plan counts the context once,
  for sequences that share it. Two would take twice what the plan holds, so the recipe's `sequences` is 1 and no
  other number. K-19's request 4 to Fire is what lifts it.
- **Three defaults are named, because no plan counts them.** `--prompt-cache-gib 0`: the cache of earlier prompts
  takes half the room left where the memory is shared, and 8 GiB of system memory beside a card. `--drafter none`: the 27B model pairs itself with a drafter it finds in the model host's
  cache on the machine. And the states the server writes to the disk by default since an earlier release, which hold
  the tokens of a conversation: the default is taken only with a prompt cache
  (`zig/src/server/engines.zig:113-127` at the tag), so the first option turns it off too. What it costs: most
  models read a turn again from its start. A cache the planner can count comes back with a figure for it.
- **The engine's own memory reserve stays.** A tenth of a shared memory and at least 4 GiB, a 32nd of a card and at
  least 1 GiB. It stands under the plan's margin and is not lowered: the documentation warns that a machine with
  shared memory can stop answering when the pool is used up.
- **No plan moves.** No model entry names a folder for the engine yet. Those builds come with their labels on
  `quant_ladder` and the plans compared before and after, in a change of their own. **That change is K-70**, which
  also replaces the prompt cache of 0 and `--drafter none`.

## K-65 — SGLang: installed and started from the publisher's image

The engine serves the same model folders as vLLM and is the other one people run on a GB10. It is a Python program,
and its publisher ships a container image, so it follows vLLM: `install` and `serve` by image digest, for Linux on
x86-64 with an NVIDIA card and for the GB10 (`cuda_cc` 12.1). **Nothing of it has run**: all four variants are
`derived`.

- **The pin is 1.0.0**, tag `v1.0.0` on commit `168f85b3a1d85935da845cef2dd7fdd777329db1`, released 2026-12-04, the
  newest on the day it was read. The image is `v1.0.0-cu130-runtime`: CUDA 13, so driver 580 or newer. The publisher
  ended its CUDA 12 images with 0.5.19, and an older driver gets no variant.
- **Every flag was read at that tag.** Published recipes are written for 0.5, and 1.0.0 stops on eight of its flags
  and several of its values. The recipe names only what the plan decides, the two parsers, and the share on a GB10.
- **The cache has the size of the plan's context** (`--max-total-tokens`). vLLM takes its whole share whatever the
  model needs; this engine can be told. It only warns, in its log, where the share holds less than the context.
  A recurrent model's state pool stays outside the flag and outside the plan: for a 27B model in 4 bits on a GB10
  it takes about 34 GiB.
- **A share of 0.75 on a GB10, offered only where 96 GiB are available.** With 0.5.19, one request at a time, the
  publisher ran 80 settings at 0.80 and lost 15 of 48 at 0.85 to the system's memory guard; the machine's maker
  gives 0.75 as its example. At 96 GiB
  that share leaves 14 for the system beside the engine's working memory. A proposal until a run measures it. It
  leaves out the 64 GB machine.
- **The port takes no key** (`auth: none`; it takes one since K-77). The engine reads one from its arguments, which
  every account can see, or from a YAML file, which Fire cannot write. The routes that change the engine stay refused
  without a second key; those that end a request or empty the cache do not.
  `guide.engine-port-credentials` lists it beside the engines that have none.
- **What the container gets.** Its own shared memory of 4 GiB and one published port, where the publisher's examples
  give the host's inter-process memory, and its compose file the host's network and full privileges too. Never
  `--trust-remote-code`.
- **Drafting is off.** The engine has eight methods, most with a folder or a head of their own that no plan counts.
- *Rejected:* naming the attention kernels (`--attention-backend flashinfer`), as the recipes for a GB10 do, because
  the engine's own choice at 1.0.0 is the same there for most models, and another where a model needs it. Keeping
  the kernels a start compiles in the instance's folder, because the container writes as its image's root and Fire
  could not remove the files.
- **No plan moves.** No model entry names a folder for the engine yet.

### Needed from Fire

1. A secret file in a form the definition states (`R-K18-3`). The port then takes a key. Taken: K-77.
2. A folder for compiled kernels that outlives a container and that Fire can remove. Without it every start
   compiles again, for minutes.
3. A plan that counts the state pool of a recurrent model and states its size (`R-K18-4`). The cache itself needs
   no new fact: the engine takes it in tokens.
4. The cards asked for in the form the container runtime is set up for (`R-K18-5`). Docker can be set up to take
   them as a named device only, and Fire always asks it for `--gpus all`.
5. The recipe's memory condition read again at every start, as K-67 asks.

## K-66 — ExLlamaV3: an article and no recipe

Published figures for consumer cards name this engine and its EXL3 format, so a reader has to find them here. **It is
described and cannot be installed or served**, for three reasons read at release 1.7.3 (commit
`cfb17699ac7a32108e6c60dd87b1c8b38c35e6e2`, MIT):

- **It is a Python library.** Its release carries compiled wheels that need a matching PyTorch beside them, and no
  image. A Python environment is owed for every engine of that kind (`specs/K12-mainstream-engines` §4).
- **It has no server.** The one its publisher recommends is another project's, under AGPL-3.0, and is not bundled.
  So the entry has no adapter and no `api`.
- **It has no wheel for 64-bit ARM.** On a GB10 its compiled part would be built on the machine, and nothing here is
  built from source.

The article says so, and says what would change it. *Rejected:* an `install` that fetches a wheel nothing could
load; a server written here, which would be a product and no recipe; and the wheels' digests in `artifacts/`, which
no recipe would use and which are superseded within days.

## K-67 — vLLM on a GB10: the publisher's ARM image, and a share set by hand

The machine's maker runs vLLM on it from the publisher's own image, and so do the publisher's recipes, each in
another release. The release pinned for x86-64 has that image for 64-bit ARM too, so the engine gains an `install` and a `serve` variant
for the GB10 (`cuda_cc` 12.1). **Nothing of it has run**: both are `derived`.

- **The same release, 0.34.0.** The newer 0.35.0 is built on CUDA 13.2 and asks for it, which the 580 driver
  branch does not offer. That is the branch the machine's maker ships, and the newer ones were seen to keep memory
  after an engine had ended (`fix.gb10-memory-held-after-stop`).
- **A share of 0.5, named in a definition of its own** (`services/vllm-server-gb10.yaml`). The engine's default is
  all the memory it finds free, and here that is the system's too. The publisher's recipe for this machine stops at
  0.5. Published starts went 34 GiB past a share of 0.70; the file shows the sum.
- **The largest image is not tried out at the start** (`--skip-mm-profiling`). At a share of 0.45 that step took a
  GB10 from 86 GiB available to none in 11 seconds, and the system ended the engine. A share alone does not bound it.
- **It is offered only where 98 GiB are available**: the share, the excess of those starts less what the system
  already held, and 8 GiB. That leaves out the 64 GB machine, where no share would both hold a useful model and pass.
- *Rejected:* the cache's size in bytes (`--kv-cache-memory-bytes`), which is the better tool, because no plan fact states
  it; and the maker's own build of the engine, whose registry would be a new host for an image the publisher has.

### Needed from Fire

1. A plan fact with the cache's size in bytes. The share would then follow from the plan, on every card.
2. The recipe's memory condition read again at every start. Fire reads it when it offers the recipe. A later load
   or a restart is checked against the plan's own claim only, which is less than this engine takes.

## K-68 — Two machine kinds and two cards get speed priors from their owners' runs

Spec K14 §5 (D-K14-25, D-K14-26). The prior table had a bare proposal for processor graphics, the processor's own
measured bandwidth taken as it is, and no figure at all for reading a prompt on a machine with one shared memory. Owners
of two such machines have posted runs of the very file the other rows were derived from, with the backend stated.

- **AMD Ryzen AI Max**: 201 GB/s through Vulkan (six owners) and 192 through ROCm (nine), with a prompt speed for
  each. The old row said about half of that after a full probe, and nothing without one.
- **NVIDIA GB10**: its bandwidth row rests on four machines instead of two and moves from 212 to 213. It gains a
  prompt speed, from three owners. Fire does not reach either on a GB10 yet: it plans the machine on its processor.
- **RTX 5090 and RTX PRO 6000**: a prompt speed each, from four owners. The row of their memory size said less than half
  of it for the first.
- **An owner has one vote.** One person posted four runs; counted singly they would outweigh three others.
- **A chip is not its device id.** One id covers the Ryzen AI Max parts with a 256-bit bus and one with half of it, so the
  rows ask for eight cores as well.
- *Rejected:* a row for every chip whose graphics share memory. For the others nobody posted a measured bandwidth
  beside the speed, so the proposal stands and says so. Pooling the two AMD backends: they differ by a twentieth in
  generation and a twelfth in reading a prompt, and the figures of each move with its own releases. And a row for
  generation on the two cards: the file is too small to speak for the models such a card is bought for.

## K-69 — Figures under CC BY 4.0 are used too, and keep their licence

Spec K19 (D-K19-6), K20 (D-K20-4). K-62 named two licences. Several projects put their code under MIT and their
measurements under CC BY 4.0, which says so in the README only. The best public record for an Intel Arc Pro B70 is one of
them, and this repository had no figure at all for an Intel card. The maintainers allowed the licence on 2026-12-13.

- **It asks for the author's name**, the address of the work, a link to the licence, a word on what was changed, and the
  notices the author gives, the one about warranties included. The first two stand in `CREDITS.md` and in the address of
  each line, the others in `NOTICE`.
- **What is taken stays under it.** A line says `CC-BY-4.0` and is not under this repository's Apache-2.0.
- **Only in `results/published/`**, which is not shipped. A bundle holds the address of a source and neither `NOTICE` nor
  `CREDITS.md`, so an article or a recipe cannot meet those terms yet, and takes single facts as from any other project.
- **No code.** The licence is not made for software, and a project that uses it has another one for its code.
- *Rejected:* its variants. `SA` would bind what is derived from a figure, `NC` and `ND` shut out uses Fire has.

## K-70 — TensorFold gets three builds, a drafter, a counted prompt cache and its own speeds

K-64 made the engine startable and named no build for it, so no plan could pick it. This names three, for the machines
its publisher ran them on. **Nothing of it has run here**: the files, the options and the figures are the publisher's.

- **The builds** are folders in the engine's even four-bit layout: Qwen3.8 27B, Qwen3.6 35B-A3B and Qwen3.5 2B. Only
  files the pinned build reads are pinned (`zig/src/core/checkpoint.zig`, `hf_text.zig`), and the licence where there is one.
- **The label `MLX-4bit` stands just below `Q4_K_M`.** It has 4.5 bits a weight, spread evenly, and scored lower than
  `Q4_K_M` in the one comparison found of the two on one model. So the four-bit floors keep it out: **only `smartest`
  offers the 27B and the 35B, and no intent offers the 2B**. *Rejected:* a place above the floor, which would say that
  the two are equal.
- **On a Mac the engine is offered, and no plan puts it first.** On those with room for it the 27B stands second to fifth under
  `smartest`. That intent counts no speed above 15 tokens a second, and of two builds that reach it the higher label
  leads, so a four-bit GGUF at 16 stands before this one at 68. Elsewhere the floor keeps it out. Letting it in there is
  one word in `quant_floors`, and by itself moves nothing: those intents rank by what an entry suggests and by speed,
  and a mixture of experts is faster still. What would put it first is a higher cap, which is a change to every plan of
  that intent and not made here. The plans were calculated with Fire's formulas, which give the 20 recorded plans of the
  Apple profiles exactly; no build of Fire read this release. None of the 31 evaluation machines is on the list below.
- **The second place on an M5 Pro is fragile.** The four-bit GGUF is predicted at 16.0 tokens a second there, against the
  cap of 15. If a calibration lowers that by more than 6%, the GGUF no longer reaches the cap and TensorFold leads.
- **On a GB10 planned on its graphics processor the engine is the default, and the owner accepted that on 2026-12-13.**
  Fire plans that machine on its processor until ever-co/fire#4. With the profile of that change `smartest` gives no plan
  without these builds, and with them it picks the 35B with TensorFold, the only engine ranked there. By calculation the
  `coding` workload gets the 27B instead, at 11 tokens a second, its drafter not counted. The engine leads because no
  other one has a speed row: with the driver the machine ships llama.cpp runs through Vulkan only, and the row of the
  device is for CUDA. Nobody of ours has run it. A row for llama.cpp on a GB10 can change the choice.
- **A build is kept to the machines its publisher ran it on**, by a fix article the three entries name in `known_issues`
  (`fix.tensorfold-build-not-checked-here`). Its condition reads the plan's engine and model, so a model's other builds
  stay. *Rejected for now:* `artifacts[].issues`, which is the narrower place (KR-FREQ-14) and which no part of Fire reads yet.
- **The drafter stands inside the 27B's folder**, so the plan fetches and counts it. The engine pairs that model with one
  drafter by itself, and looks for it where `HF_HUB_CACHE` says, in the hub's own folder layout
  (`zig/src/server/drafter.zig`, `hub.zig`). The service sets that variable to the planned folder, and the files stand
  there as the hub would lay them out. Weights are read from the folder's top only, so they do not disturb the model.
  For any other model the engine looks for none. *Rejected:* `--drafter` with a path, because a value is one whole
  reference and a `serve` variant cannot read `plan.model`; and naming the model's own folder, which would draft with the
  35B's head and stop the 2B from starting.
- **The 35B does not draft.** K-64 says that a head in the model's own folder still drafts; for this model that is wrong.
  Its CUDA loader opens the head only when `--drafter` names it, so its 475 MB are not pinned.
- **The prompt cache is 4 GiB, and a buffer term counts it.** With a cache of 0 every turn is read again whole. 4 GiB holds
  about 62,000 tokens of the 27B, nearly the window `coding` and `agent` keep. `--spill-gib 0` keeps the disk untouched
  with the cache on. On a Mac the engine refuses a cache named by size that is larger than 70% of the Mac's memory, less
  what the server holds once loaded and less 2 GiB (`cache_fit.zig`, `cache_budget.zig`). Fire's limit there is higher,
  and it grows a context up to it, so a plan that fits could be refused. The definition for a Mac therefore adds
  `--prompt-cache-over-cap`; the CUDA builds refuse that option.
- **One request at a time, and the article says `batching: none`.** `coding` and `agent` plan two conversations. The recipe
  took one and no other number, so such a plan was ranked and then refused. Now it starts, and the second request
  waits. Started for two, the engine would reserve the context twice, and the plan counts it once.
- **Four speed rows, for the 27B on four Apple chips**, as the bandwidth that would give the published drafted speed over
  the build's bytes, drafter included. Without them the engine gets the chip's plain bandwidth over a bigger folder and
  never shows what it is for. They read `plan.engine` and `plan.model`, which name one build, and speak for nothing else.
- **No row of its own for a GB10.** The figures for this build of the 27B there (50 to 58 tokens a second) come from the
  older engine; the pinned one has published only another build of the model. So the plain CUDA row of the device answers
  (`prior.nvidia-shared.achieved`), and a plan there predicts the 27B as if it did not draft.
- **`applies_to` on the article** repeats the install's conditions. Without it the engine is ranked where it cannot be
  installed. The install variants state their `backend`, so a candidate gets the backend its speed rows name.

### Needed from Fire

1. `artifacts[].issues` read when candidates are ranked, so that the limit moves from the model to the build.
2. Whether an engine's sequences share one context or each take a whole one (K-19, request 4).
3. `plan.model` in a `serve` variant's condition, or a value with a path after a reference. Either lets the 35B draft.
4. A drafted speed as a thing of its own, instead of a bandwidth no memory has.
5. A GB10 planned on its graphics processor (ever-co/fire#4). It asks this table for a Vulkan row of that device
   (`KR-FPROBE-10`), which also gives TensorFold a rival there.

## K-71 — A draft head is no build of the unverified tier

Spec K13, D-K13-27. The tier offered files that cannot answer: draft heads, which only make a larger model faster.
The one line that stood for GLM-5.2 was `mtp-GLM-5.2-Q8_0.gguf`, 12.6 GB, so Fire could propose it as the whole
model. The generator set aside split files and projectors and had no rule for these.

- **What left.** 251 files in 153 repositories, ten of them larger than 5 GB. 123 repositories held nothing else
  and have no line now; 30 keep theirs. Each of the 251 names was read, and none is a whole model.
- **What came back.** One label has one build, and the shorter path wins, so a head named `mtp-q8_0.gguf` had taken
  the place of its model's own file. Ten repositories have that file again. An eleventh, whose model is cut up by
  layer, shows its audio encoder instead, which is no model either: naming every part of a model is not this rule.
- **How.** The hub was not read again in full: that is 42,768 requests and seven hours. The records of the 153
  repositories were read at the commits their lines name, the old rule was shown to give each committed line, and
  the new rule was applied with the tool's own functions. Seven of the records are gone from the hub, closed or
  renamed, and for those the committed line was read alone. `files_left_out.draft-head` counts these repositories
  only, until the next refresh counts them all.
- **What moved.** 38,132 candidates to 38,009, 220,297 builds to 220,057. The figures of K-42 stay as they were
  measured.
- **What is owed.** A head that came first held its model's one line (D-K13-22), so 123 models have none until the
  next refresh reads their other conversions. Among them are `zai-org/GLM-5.2`, `zai-org/GLM-5.3-Flash`,
  `Qwen/Qwen3.8-Flash-Next` and `deepseek-ai/DeepSeek-V4.1-Flash-1017`.
- *Rejected:* leaving out every name with `mtp`, which drops whole models that carry the head inside; a limit on
  size, because the largest heads weigh more than most models; and the record's architecture alone, because the hub
  reads it from one file of a repository that often holds the head and the model.

## K-72 — A file that holds less than a model is no build, and no line speaks of one

Spec K13, D-K13-28 and D-K13-29. Two defects of the generated tier, found after the draft heads had left (D-K13-27).
It offered files no engine answers with: `Ektome-Qwen2.5-Coder-14B-Instruct-Q5_K_M.gguf` is a 14B model in 237,568
bytes, and `Mistral-Small-24B-Vore-Lora-Q8_0.gguf` an adapter of 74 MB. And a line could state the figures of
another file: `Jackrong/Qwen3.8-27B-MTP-GGUF` had the 460,730,096 parameters of its projector, so Fire planned a 27B
model as one of half a billion.

- **What left.** 68 files in 48 repositories, the largest 1.7 GB: vocabularies without weights, adapters, uploads
  that stopped, one encoder. 33 repositories held nothing else and have no line now; 15 keep theirs. Each of the 68
  was read from its own header, and none is a whole model.
- **What came back.** One label has one build, and the shorter path wins. `DavidAU/L3-Dark-Planet-8B-GGUF` has its
  whole Q6_K again, whose place a cut one had taken. `paperfun/rwkv` shows the 1.6B file of a set whose 3B file left;
  it is of the same kind, and its count is written `1B6`, which the rule does not read.
- **What is no longer said.** 106 lines state neither `params` nor `context`: 23 whose record is of a projector or a
  draft head, which lose `architecture` too, and 83 whose record is of an adapter, a vocabulary, a checkpoint or
  another model. None has a curated entry it is `like`, so Fire does not plan them until a record holds for a build,
  and says that the count is missing. Four of the 83 counts were right, of builds with unusual sizes.
- **What stays, and looked like leaving.** 544 files had less than one bit for each parameter that their own or their
  repository's name states. 492 of those are whole: the name is misread, or the count in it is another model's.
- **How.** As for the draft heads, the hub was not read again in full. The records of 252 repositories were read at
  the commits their lines name, and the old rule was shown to give each committed line. Three had no record that fits
  the line any more, two closed and one with the metadata of a later file, and there the line itself was judged. The
  other 37,757 lines were judged by what they state, and none changed. `files_left_out.fragment` counts these
  repositories only, until the next refresh.
- **What moved.** 38,009 candidates to 37,976, 220,057 builds to 219,991.
- *Rejected:* a limit on size, because whole models of 5 million parameters weigh less than the adapter of a large
  one; every name with `lora` or `adapter`, which 1,091 builds that stay have in theirs or their repository's; less
  than half the bits of the label, which takes whole models of two to four bits that carry a label of eight; and the
  count in the name in place of a record's that does not hold, because it is wrong in silence.

## K-73 — The untested models are read again, the whole listing this time

Spec K13, D-K13-9, D-K13-16, D-K13-22. The draft heads and the fragments had left the tier and 156 models had lost
their only line with them (K-71, K-72). So the hub was read again on 2026-12-13, and to the end of its listing, where
the set before stopped at the 152,000 most downloaded repositories.

- **Depth.** `take` went from 152,000 to 240,000, and from 11,200 to 15,000 under the tag `other`. Both are more than
  the hub has: its listing ended at 234,426 repositories, 14,978 of them under that tag. A deeper listing costs time
  and nothing else: 63,506 requests, eleven hours at the hub's limit.
- **What came back.** 20 of the 156 models have a line again: 19 of the 123 that a draft head had stood for, and 1 of
  the 33 of a fragment. `zai-org/GLM-5.2`, `zai-org/GLM-5.3-Flash` and `Qwen/Qwen3.8-Flash-Next` are among them, each
  by a conversion that says it was made from the model, which can be a smaller one cut from it.
- **What did not.** 136 models. For 67 of them every listed repository that names them holds parts and nothing else:
  most of these names are a head's or an adapter's own, such as `z-lab/Qwen3.6-35B-A3B-DFlash`, and have no line by
  right. For 22 a conversion is cut into several files, which wait for the candidates that are folders (K-58). The
  other 47 have no conversion with a whole file of a known type, or another line holds their model.
- **What left.** 3,908 of the 37,976 lines. For 3,810 the model has another line, nearly always because another
  conversion is the more downloaded one now. 98 models have none: the hub no longer lists the repository of 81; 10 say
  now that they were made from a model another line stands for; 4 changed their licence tag; one moved; one holds a
  copy of a curated file; and one is read as an architecture the engine lacks.
- **What is new.** 11,915 models, most of them past the old depth.
- **Split files.** 1,324,095 are counted, against 68,388 before. One uploader keeps each model as one file for each
  tensor, up to 1,810 files in a repository.
- **What was not done.** The names of the public model list were not counted again (spec §11), because the list was
  not at hand. Nothing of the set has run.

| | Count |
|---|---|
| Listed | 234,426 different repositories, 14,978 of them under the tag `other` |
| Candidates | **49,759**, each a different model, with **245,625** builds (4.9 a candidate), in 256 shards |
| By the hub's task | no task 39,372 · text generation 8,917 · image-and-text 1,470 |
| By licence class | `permissive` 39,426 · `use-policy` 6,474 · `non-commercial` 2,662 · `revenue-capped` 568 · `copyleft` 477 · `research-only` 134 · `business-restricted` 18 |
| Under the model's licence and not the tag's | 1,470: by architecture 1,226 to the Gemma terms and 240 to the LFM licence; by base 2 and 2 |
| Gated | 244 (120 `manual`, 124 `auto`) |
| With `base` | 32,188, each naming a different repository; 17,571 name none and stand for themselves; with `like` 11 |
| Left out: another line holds the model | 59,150 |
| Left out: task | 10,019 (speech recognition 1,630, translation 904, text to image 896, text to speech 886, the rest 5,703) |
| Left out: licence | 86,823 with no tag; 12,057 with a tag the table lacks, 10,155 of them `other`; 2,967 held; 73 where the licence that holds cannot be told |
| Left out: architecture | 1,991 with no task and an architecture the list lacks (323 names); 1,539 that state none |
| Left out: the rest | 9,924 read and holding no build · 88 the naming rule refuses · 31 curated already · 5 the hub did not give · none past the limit |
| Files that are no build | 336,500 with a label the ladder lacks or none, 1,324,095 parts of split files, 7,758 projectors, 2,636 second files of a label, 576 draft heads, 232 fragments, 272 with no digest, 269 with a path outside the form, 67 curated |
| Parts kept (D-K13-30) | 1,077 files in 637 repositories, the 375 of K-74 among them: 844 draft heads, 95 adapters, 62 without weights, 58 too small, 14 pieces, 4 encoders |

**Size.** A line is 1,273 bytes on average; `candidates/hub/` is 63.4 MB, 248 kB a shard; the archive is 19.3 MB
(30 % of the shards, 388 bytes a candidate); the manifest's block is 469 bytes. The limit of 70,000 cuts nothing.

## K-74 — What is no model is kept, with a label, and is in no release yet

Spec K13, D-K13-30. The draft heads and the fragments left the tier because none of them answers alone (K-71, K-72),
and nothing here recorded them any more. Yet a head makes its model answer faster once an engine is given both, and a
broken upload is a file to warn of. Storage is cheap, so what is known of such a file stays, as long as no search and
no sync reads more for it.

- **What is kept.** `candidates/parts.jsonl`: 375 files in 200 repositories, 139 kB. 297 draft heads, 17 adapters,
  2 encoders, 32 files without weights, 27 too small for their name. The 319 files of K-71 and K-72 are all among
  them, each with the size and digest its line had. The other 56 lay beside them and had never been written, because
  one label has one build.
- **How.** From the records read for K-71 and K-72, at the commits their lines name, with the tool's own `build`.
  Seven repositories have no record that fits the line, and for those the committed line of before K-71 was read.
- **What it costs.** Nothing to a person who runs Fire: the bundle, the candidates' archive and the manifest are byte
  for byte the same with the file and without it.
- **What stays.** A refresh reads one conversion of a model and passes over the rest, so most of these repositories
  will not be read again. Their lines stay as they stand until they are.
- **What is owed.** `R-K13-10`: no Fire reads the file, and no head has been tried with its model. The projectors and
  the parts of split files are still only counted.
- *Rejected:* a kind on each build of a candidate's line, because a Fire that does not know the field offers a head as
  a model again, and a head alone would need a line with no build; a second file for each kind, because one
  repository can hold several; and shipping the file now, which every search of the untested models would read for
  nothing.

## K-75 — A head is told by its own record, and a model cut in two is no build

Spec K13, D-K13-27, D-K13-28, D-K13-30. Reading the set of K-73 by name and by size showed 15 files in 13
repositories that were offered as models and are none: 7 draft heads, and 8 pieces of models cut in two.

- **The heads.** `GLM-5.3-Flash-DFly2-Q8_0.gguf` weighs 11 GB and states no count in its name that the rule could
  use, and `gemma4_assistant` was a spelling the list lacked. A record that states a head's own architecture, and is
  of this very file or of its name in another type, now settles it whatever the size. The list has 19 names, from the
  63,256 records of this read.
- **The pieces.** Some models have a table of embeddings for each layer, and some uploads keep it in a file beside the
  rest. `Qwen3.8-Flash-Next-PLE-Q8_0.gguf`, 54 GB, is such a table alone, and stood for `Qwen/Qwen3.8-Flash-Next`.
  They are kept as parts, with a kind of their own: `piece`.
- **Proof.** The set was built by the old rules and by the new ones from the same records. 76 files changed their
  kind: the 15, and 61 that no line offered, nearly all in repositories without one. None is a whole model. Twelve
  repositories lost their only line, and three models have the next conversion in its place. Nothing else in the
  candidates changed.
- **What is still missed.** `split-ple/IQ4_XS/Tonyukuk-1-IQ4_XS.gguf` is a model without its table, and only its
  folder says so. `zenlm/zen7-35b-a3b-GGUF` states its table's count of parameters. Two repositories of `kernelpool`
  offer an image encoder beside their model, as `MiMo-V2.6-Flash-Vision-Q8_0.gguf`. Some builds listed under a text
  task are encoders or adapters, and only their missing context says so.
- *Rejected:* the architecture alone, because the record is of one file of a repository that may hold the model too
  (K-71); the word `ple` or `ngram` alone, because whole models have it in their names.

## K-76 — Fire Live can try two servers with one model

[Spec K21](specs/K21-live-brain/spec.md), D-K21-1 through D-K21-3. A bootable drive has to
choose its first server before a model can answer. The builder can put one model and both
server archives on the drive. The graphics path needs a working Vulkan driver. If it cannot
use a hardware device, the processor build reads the same weights.

The release signs `files/brains/live.json`. Its launch arguments, device query, layer bounds
and memory reserves can be reviewed together. Check 5 ties the weights to the local catalogue
entry and each server to the installed, checked binary in the sidecar recipe. No new index
is required. The file is optional for releases that lack this facility.

We ruled out having a model construct its own launch command. It would leave the first launch
unresolved and put an unchecked command between the signed recipe and the machine.

## K-77 — SGLang's port takes a key

The draft used K-76 before the Live decision landed. K-76 stays with Fire Live.

K-65 left SGLang's port open: the engine reads its key from an argument, which every account can see, or from a
settings file, which Fire could not write. While it ran, any program on the machine could use it, and so could a web
page that found the port, because the server lets any origin read its answers. Nothing of it has run yet, and the two
definitions stay `derived`.

- **A definition may state the form of the secret's file** (`R-K18-3`): `exec.key_file: { text_before, name_ends }`,
  beside `{upstream_key_file}`. The file then holds the text and the secret, and its name ends as given. The text is
  one line of 1 to 64 printable characters without braces, so it can set nothing above the key and is no template.
- **SGLang's two definitions use it**: `--config {upstream_key_file}`, `api-key: ` and `.yaml`, with `auth: bearer`.
  Read in the source at the pin: the engine merges the file into its settings inside the process, starts no program
  with them, and leaves the key out of the line its log keeps of its arguments.
- **What still answers without the key:** paths that begin `/health`, `/ready` or `/metrics`. Fire's start check needs
  the first. `/health` and `/health_generate` make an idle engine write one token for whoever asks. Ending a request and emptying the
  cache, which K-65 found open, ask for the key now. The routes that change the engine stay refused.
- **The floor is 0.4.0**, the first Fire that reads the member (Fire's D-F10-142). A Fire without it was given a release
  compiled from this tree, with a folder model that names SGLang. It read the release and planned every other engine as
  before, and passed over SGLang alone (`unknown field "key_file"`). With the floor it refuses the release
  (`FIRE_TOO_OLD`) and keeps the one it has, which is K-52's rule.
- *Rejected:* the key as an argument, which Fire refuses; a shell in front of the server that reads the file, because
  it replaces the publisher's entrypoint; and a list of formats Fire knows by name, because each new one would wait
  for a Fire.
- **What is owed.** A run on a Linux machine with an NVIDIA card: the server refusing a request without the key.
