# K17 — Candidates that are folders

The unverified tier (spec K13) holds builds that are one GGUF file. With one line for each model and the whole
GGUF listing read, it holds 5,053 of the 19,187 names of a public model list; 12,221 are named by no listed
GGUF repository, and no depth, limit or licence row of that tier reaches them (K13 §11). Fire's store lays a
build out as a folder and hands it to an engine whole (`R-K12-7`; Fire's D-F05-34, D-F04-175). This spec is the
tier's side: what a folder candidate is, the shape of its line, which of those names it reaches, and what that
costs.

Decisions are `D-K17-n`; what Fire has to do is a request, `R-K17-n`. **Nothing here has run, and no folder line
is generated**: the schema states the shape, the generator writes single-file lines only, and
`candidates/sources.yaml` holds no folder listing, file list or engine list (§7). A folder candidate is served
only by an engine whose `serve` recipe takes a folder (§6). Every count is from the hub's metadata, read
2026-11-21 — one record of each name's own repository, and the listings of folder repositories by downloads; no
file is downloaded for a count.

*The counts of §1 and §3 are of every name*, not of a sample: all 12,186 matched by listing tags (the coverage
tool's 12,221 also counts 35 names it finds through records), one record each, 11,970 requests in four hours.

## 1. What the far names are

| The name's own repository | Of the 12,186 |
|---|---|
| safetensors weights (a folder) | 9,342 |
| the MLX framework's layout (a folder) | 2,312 |
| a GGUF repository below the listing's depth (the single-file tier's) | 46 |
| weights only in a pickle format (`.bin`, `.pt`), never taken | 92 |
| ONNX only, or no weights | 29 |
| not given to a caller without an account (gated), private or gone | 365 |

**The far names are folders** — 96 % of them. Of the folders:

| | Of the 11,654 folders |
|---|---|
| an engine of the knowledge base reads it (D-K17-5) | **6,749** |
| — and the licence table holds its licence | 4,707 |
| no engine here reads its architecture | 2,628 — text to speech the most (`vits` 1,054), then encoder–decoder models |
| its configuration asks for code of its own (`auto_map`) | 1,983 |
| a quantisation the pinned vLLM does not load (`exl3`, `auto-round`) | 286 |
| weights in a subfolder only, or a weights file with no published SHA-256 | 8 |

By engine, of the 6,749: vLLM 4,799 (223 of them gated), mlx-lm 1,695 (6), text-embeddings-inference 255 (2).
By label: no quantisation stated 4,753, compressed tensors 869, NVIDIA's ModelOpt 274, FP8 231, GPTQ 211,
AWQ 185, bitsandbytes 147, the rest 35 or fewer each. The licensed, open ones have a median size of 16 GB on
vLLM, 17 GB on mlx-lm and 0.5 GB for embeddings, and a median of 7 to 12 files a folder; the largest folder
has 1,620.

## 2. A folder candidate

**D-K17-1 — One repository at one commit, its weights at the root, as one build that is a folder.** A folder
candidate is a hub repository whose weights are safetensors files at its root, with the files an engine reads
beside them. Two formats, by what the hub says the repository is: `mlx` where it carries the MLX framework's
tag, `safetensors` otherwise. A repository that also holds GGUF files is the single-file tier's and is not read
here.

**D-K17-2 — The line states `folder`; nothing else of its shape differs.** A build of a folder candidate states,
beside what every build states, `folder`: every file of it, `{ path, bytes, sha256 }`, in the paths' byte order.
The build's own `file`, `bytes` and `sha256` are its first weights file's, and that file is in `folder` once —
the rule `artifacts[].folder` has for a curated build (K-43, `KR-FREQ-8`) — so that Fire makes a folder
candidate's pins and folder the way it makes a single file's (Fire's F05 D-F05-40): one pin
`candidate.<sha256>` for each file, and the folder from their paths, held to the paths' form Fire's store
enforces (Fire's D-F05-34). `format` takes `safetensors` and `mlx`; `slot` takes `embeddings` beside `text`
(D-K17-5); `quant` is D-K17-6's label. A line whose build is one file is the same bytes under this shape.

**D-K17-3 — Which files: a list, by name, at the root.** The files of a folder build are, of the repository's
root, the weights (`*.safetensors` and their index), the configuration (`config.json`,
`generation_config.json`), the tokenizer's files (`tokenizer.json`, `tokenizer_config.json`,
`special_tokens_map.json`, `tokenizer.model`, `vocab.json`, `merges.txt`, `vocab.txt`, `added_tokens.json`),
the chat template (`chat_template.jinja`, `chat_template.json`), an image model's processor configuration, and
for an embedding model the sentence-transformers configuration and its pooling folder. The list is data, and
its place is `candidates/sources.yaml`. Never taken, and counted: weights in a pickle format, which run code when loaded; a
configuration that asks for code of its own (`auto_map`), which an engine runs only when told to trust it;
weights only in a subfolder.

**D-K17-4 — Every file has a SHA-256, and the small ones are hashed by reading them.** The hub publishes the
SHA-256 of each large-file record — every weights file. The small files it keeps in git — configuration,
tokenizer, template — have only git's own object id, a SHA-1. Fire downloads only what a pin states by size and
SHA-256, and that stays. So the generator reads each small file of a build once and writes its digest. A file is
known by its git object id, so the same tokenizer in a hundred fine-tunes is read once, and a refresh reads only
the files whose object id changed.

**These are the only files the generator reads**; K13 rules reading a file out for the single-file tier. It is
never a weights file — a weights file the hub keeps in git, with no digest of its own, leaves its repository out
(one of the 12,186) — and it runs only in the weekly job (`kb-candidates.yml`), under a byte budget.
`kb candidates fetch --files` is the switch; without it a folder build whose small files are not hashed is left
out and counted (`not-hashed`). Measured: the 6,749 readable folders hold 16,025 distinct small files, 4.78 GB,
about 0.7 MB a folder once shared files are counted once; a first folder set (§3) reads about 20 GB, once.

**D-K17-5 — The engine, by format, task and architecture, held to the pinned engine's own list.**

| Format | Hub task | Engine (its pin) | Slot | The list, read from the engine's source at its pin |
|---|---|---|---|---|
| `mlx` | text generation, image-and-text | mlx-lm 0.32.2 (Apple silicon) | text | the 129 model types of `mlx_lm/models/` |
| `safetensors` | text generation, image-and-text, none | vLLM 0.34.0 (Linux, an NVIDIA or AMD card) | text | the 426 architectures of its model registry, and its 32 quantisation methods |
| `safetensors` | feature extraction, sentence similarity | text-embeddings-inference 1.9.4 (Linux) | embeddings | the 19 model types its candle backend reads |

The lists are data, and their place is `candidates/sources.yaml`, beside the GGUF architecture list of
D-K13-18; they are read again when an engine's pin moves (`kb validate` warns, as `C05_CANDIDATE_ARCHITECTURES`
does). A repository whose
architecture, model type or quantisation method is not on its engine's list is left out and counted
(`architecture`, `quantisation`). Speech, images and the rest have no folder engine here.

**D-K17-6 — A folder build's label.** `quant` is the configuration's quantisation, its method and bits
(`AWQ-4bit`, `GPTQ-Int4`, `FP8`, `MLX-4bit` …), or with none the type the hub counts the weights' parameters in
(`BF16`, `F16`, `F32`). The ladder's order is the knowledge base's to know, so the knowledge base places the
folder labels on `quant_ladder` (`policy/intents.yaml`), and Fire needs no change (`R-K17-3`; Fire's
D-F06-102): a build whose label is not on the ladder is kept out (`QUANT_FLOOR_UNRESOLVED`). The unquantised
types are on it (DECISIONS.md K-61): `F32`, `BF16` and `F16` stand first, and a GGUF build is never labelled
with one. The quantised labels' rows go with the first folder data that carries them, as a change under
`policy/` with two reviewers.

**D-K17-7 — One line for each model, and the single file first.** `limits.per_base` (D-K13-22) counts across
both kinds: a folder candidate is written only for a model no
single-file candidate holds, and of a model's folder repositories the most downloaded that passes the rules. A
GGUF file runs on a processor and on every card the knowledge base installs; a folder runs on fewer machines. So
the folder tier reaches what the single-file tier cannot and never doubles a model. Its listings are read like
the GGUF ones (D-K13-9), most downloaded first: the MLX listing whole (29,463 repositories), the safetensors
listings of text generation 120,000 deep, image-and-text whole (37,321), feature extraction and sentence
similarity whole.

*What the rule costs, and what comes after it* — most far names are fine-tunes of a model the tier holds, and
one line for each model folds them into it (§3). This is rule A of §3 (D-K17-9): it keeps `per_base` and the
limit of the single-file tier. Rule C, a folder line for each repository, is the next step when the limit is
raised (§9).

**D-K17-8 — Licence and gating as the single-file tier.** The same table (`candidates/licences.yaml`), the
stricter licence (D-K13-24), the held rows, `gated` as the hub states it. A publisher's own repository is the
model, so the licence on the line is the publisher's claim, not a converter's.

## 3. What a first folder set takes

The listings name 10,686 of the 12,186 far names (88 %): MLX 2,278, safetensors text generation 6,489,
image-and-text 2,503, feature extraction 609 (some in two). Under the rules of §2, three ways of counting a
model:

| Rule | Far names it reaches (of 4,404 readable, licensed and listed) | Folder lines, about | With the 38,132 single-file lines |
|---|---|---|---|
| **A — one line for each model, single file first (D-K17-7)** | **1,001** | 28,000 | 66,000: inside the limit of 70,000 |
| B — one folder line for each model, beside its single-file line | 1,279 | 33,000 | 71,000: at the limit |
| C — a folder line for each repository | 4,404 | 79,000 | 117,000: past the limit |

"Folder lines" scales the listed repositories that pass the licence tag (47,835 for A, 56,373 for B, 136,431
for C) by the share of read folders an engine here reads (58 %). The records a first set under A reads: 50,903,
about eight and a half hours at the hub's limit for a caller with no account, so three runs of the weekly job at
its budget of 25,000 requests; then a few minutes a week.

So the default reaches 1,001 more names; a line for each repository would reach 4,404, at nearly three times
the lines. Coverage would then be 6,054 of 19,187 (32 %) under A, 9,457 (49 %) under C. The other half of the
list is speech models, models that need code of their own, licences the table does not hold, and
the gated — none of them a matter of the tier's shape.

## 4. Size

A folder line is a single-file line plus about 110 bytes for each file of the folder: a median of 2.1 kB, a
mean of 3.7 kB (the median folder has 9 files, the 90th percentile 53). Under rule A, 28,000 lines are about
100 MB of shards and, at the third the single-file tier compresses to, about 34 MB of archive — beside the
single-file tier's 16.8 MB, past the 32 MB accepted for the tier's archive and under the 64 MiB
ceiling. `archives` is a list (D-K13-11), so the folder lines go in an archive of their own, fetched only when
a person asks for a model of a format the machine can serve.

## 5. Requests to Fire

| Id | Request |
|---|---|
| `R-K17-1` | **Read `folder` on a candidate's build**: a pin `candidate.<sha256>` for each file, from the line's `repo`, `revision` and the file's `path` in the manifest block's URL form, and the build's folder from those pins, as Fire's D-F05-40 and D-F05-34 make them for a single file and for a curated folder. A line of a format or slot the Fire does not read is passed over, not refused. Taken by Fire (Fire's D-F01-61, D-F05-44) |
| `R-K17-2` | **`format` `safetensors` and `mlx`, `slot` `embeddings` on a candidate**: new words in the candidate schema's closed lists. The schema here states them first; the generator writes none until a Fire that reads them is on edge (K-52). Taken by Fire (Fire's D-F01-61) |
| `R-K17-3` | **How a folder build meets a quantisation floor**: its label is not GGUF's. Say whether `quant_ladder` should carry folder labels, and where, or whether a floor is read from bits per weight, which a folder's size over its parameter count gives. Fire's answer (Fire's D-F06-102): no change to Fire; the knowledge base places the labels on `quant_ladder` (D-K17-6) |
| `R-K17-4` | **Plan a folder candidate's memory**: the weights are the folder's sum; the context cache needs the layer and head counts, which the hub states for a folder repository in its metadata (`config`) without a download, so a folder line can carry `arch`, the member spec K13 reserves. Taken by Fire (Fire's D-F06-103) |
| `R-K17-5` | **A second candidates archive, by kind**: the manifest's `archives` list with an archive that holds folder lines only, so that a machine with no folder engine never fetches it. The schema states it: `archives[].kind` `folder`, holding `candidates/folders/<xx>.jsonl`, named `kb-<n>-<channel>-<release>-candidates-folders(-<xx>).tar.zst`. Taken by Fire (Fire's D-F03-62) |

## 6. What a folder candidate needs before it serves

A folder candidate is served only by an engine whose `serve` recipe takes a folder, through Fire's
`ref: model_folder`, the parameter a recipe hands the folder through. vLLM's and text-embeddings-inference's
recipes do (spec K18). OpenVINO Model Server has its install only, and mlx-lm has no recipe at all (K12,
`R-K12-7`). Such a recipe is knowledge-base work of its own — derived from the engine's documentation, held by
K-52's check — and without it a folder candidate of that engine is a line that can be listed, shown and
planned, and no more.

## 7. Order across the two repositories

1. The schema: `folder` on a candidate's build, the two formats, the slot, `arch` on a folder line, the folder
   archive's `kind` — optional members and new words, with no line using them, so a public release is the same
   bytes with them as without. The schema states them (`schema/1/candidate.schema.json`).
2. Fire copies the two schema files and reads them (`R-K17-1`, `R-K17-2`, `R-K17-4`, `R-K17-5`).
3. The generator: the folder listings, the file list, the hashing of small files (`--files`), the engine lists;
   the first folder set, generated by the weekly job. **Not built.** A release that holds folder lines is
   published only when a Fire reads it (`tools/fire-reads-it.sh`, and a plan of a folder candidate on a profile
   of each engine's platform).
4. The serve recipes of §6, each a pull request of its own.

## 8. Not proved on hardware

That vLLM, mlx-lm and text-embeddings-inference at their pins load the folders the rules pick; that an
architecture on an engine's list needs nothing its image or environment lacks; that the hub's large-file digests
are the files' bytes (they are for every single-file candidate that has been fetched).

## 9. Rule A, and rule C when the limit is raised

**D-K17-9 — Rule A.** The folder tier writes one line for each model, the single file first (D-K17-7): 1,001
more names, about 66,000 lines in the tier, inside the limit of 70,000. It is what the limit of the single-file
tier holds (D-K13-22, DECISIONS.md K-42): the limit holds models, and not several repositories of one.

*The next step, written here so that it is not measured twice:* rule C, a folder line for each repository,
reaches 4,404 far names with about 79,000 folder lines — about 117,000 in the tier, the limit raised to
about 120,000 and a folder archive of about 100 MB, fetched only on demand like the tier's other archive. It is
one switch of the generator (`limits.per_base` for the folder kind) and a raised limit, which is the
maintainers' decision. Rule B is between the two and buys little.
