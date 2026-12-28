# K13 — Model candidates: the unverified tier

The curated model entries are few. Each is a reviewed article with pinned files, a licence block, a layer list
and scores, and each has run. A person who asks "can this machine run model X?" about any other model gets no
answer from them. So Fire covers the models people name — the measure is a public model list of about nineteen
thousand names — with a tier of its own: models that **this project's own generator** pins from the model hub,
that nobody here has run, that a plan shows as "not yet tested", and that are **never chosen by default**.

This spec is that tier: its shape, what is left out, how it stays out of every default, how an entry leaves it for
the curated set, how large it may grow, how it is refreshed, and what Fire needs. Decisions are `D-K13-n`; what
Fire needs to do is a request, `R-K13-n`.

Status: built; the set in the repository is of the hub's listings read 2026-12-13, the whole of them (§10, §11,
K-73). Its draft heads and its fragments (D-K13-27, D-K13-28) stand in a file of their own (D-K13-30).

**Nothing in the tier has run.** That is what the tier means. The generator proves that a file exists on the hub
at a commit, with a size and a SHA-256 the hub publishes, under a licence its uploader tagged. It proves nothing
else: not that an engine loads the file, not its chat template, not its quality.

## 1. Scope

In: the content folder `candidates/` (§3); `schema/1/candidate.schema.json`, `candidate-parts.schema.json`,
`candidates-sources.schema.json`, `candidates-licences.schema.json`, `candidates-summary.schema.json`, and the
`candidates` block in `manifest.schema.json` (§6); `tools/` — `kb candidates fetch`, `build` and `coverage`, the
checks of §8, the archive of §6; `.github/workflows/kb-candidates.yml` (§9) and the lines of `kb-publish.yml`
that publish the archive; `README.md`, `CONTRIBUTING.md`, `DECISIONS.md`.

Out: Fire's code (§12); the curated entries under `models/` and their pins, which do not change; the public
model list itself, which is read outside every repository to count coverage and is never copied, quoted or named
here (§11); any file format but single-file GGUF (D-K13-5; a candidate that is a folder is spec K17's); any slot
but `text` (D-K13-4).

## 2. Three tiers

| Tier | What | Where | Chosen by default |
|---|---|---|---|
| Curated | reviewed, pinned, run | `models/`, `artifacts/` — the bundle's `index/models.json` and `index/artifacts.json` | yes |
| Candidate | generated, pinned, never run | `candidates/` — an archive beside the bundle, fetched on demand | **never** |
| On request | anything in neither, read live from the hub | nowhere here | never; not decided (`R-K13-6`) |

**D-K13-1 — A candidate is data, not an article.** One line of JSON per hub repository, in a folder of its own,
under a schema of its own. *Why not a model entry with a `status` of its own:* a model entry is an article a small
model reads, with dates of review and verification, a family article, a layer list and a source per fact — none of
which a generated line has; tens of thousands of them would bury the few that were reviewed in every retrieval;
and a Fire that does not know the tier ranks every entry it finds in `index/models.json`. A tier that such a Fire
cannot see at all is the only one it cannot choose from by accident.

## 3. The folder

| Path | What | Written by |
|---|---|---|
| `candidates/README.md` | what the folder is | hand |
| `candidates/sources.yaml` | what the generator asks the hub, and the tier's limits (D-K13-9) | hand; one reviewer |
| `candidates/licences.yaml` | hub licence tag → licence class (D-K13-6) | hand; **two reviewers**, as for `policy/` |
| `candidates/hub/<xx>.jsonl` | the candidates, 256 shards (D-K13-3) | `kb candidates build`, never by hand |
| `candidates/parts.jsonl` | files that are a part of a model and none themselves, each with what it is (D-K13-30) | `kb candidates build`, never by hand |
| `candidates/summary.json` | counts: what was written, what was left out and why (D-K13-8) | `kb candidates build` |

## 4. A candidate

**D-K13-2 — The fields.** `candidate.schema.json`, closed. A line is one hub repository at one commit.

| Field | Required | What |
|---|---|---|
| `repo` | yes | the hub repository, `owner/name`, in the hub's own spelling |
| `revision` | yes | the full commit id the repository's files were read at |
| `slot` | yes | `text` (D-K13-4) |
| `licence` | yes | `{ tag, spdx, class, commercial, restricted }`: the tag on the repository, and what `candidates/licences.yaml` maps it to (D-K13-6) |
| `gated` | yes | `false`, `auto` or `manual`, as the hub states it (D-K13-7) |
| `popularity` | yes | 0 to 9: the whole part of the base-ten logarithm of the repository's downloads over the hub's last thirty days, plus one, on the day it was read |
| `builds` | yes, at least one | per build `{ format, quant, file, bytes, sha256 }`, in the order of `quant_ladder` (D-K13-5) |
| `base` | no | the repository this one says it was made from (the hub's base-model tag), when it names exactly one |
| `like` | no | `model.<id>`: the curated entry whose hub repository is `base`, or is `repo` itself (D-K13-10) |
| `architecture` | no | the architecture name the file's own metadata declares, as the hub reports it; never a projector's or a draft head's (D-K13-29) |
| `params` | no | the parameter count the hub reports from the file's metadata, a whole number, where it holds for a build of the line (D-K13-29) |
| `context` | no | the native context the file's metadata declares, under the same condition |
| `arch` | no | `{ layers, kv_heads, head_dim, vocab }` from the base model's published configuration. **Reserved**: the schema states the field, and the single-file generator writes none |

*`arch` is reserved.* The schema states the field so that a candidate with no `like` can carry the layer facts
that size its context cache. No single-file line has it: the hub's API states no layer count, for a conversion
or for its base (`DECISIONS.md` K-52), so Fire plans such a candidate from what the line states (`R-K13-5`,
`R-K13-9`). A folder candidate's layer facts are its own configuration's (spec K17).

`bytes` and `sha256` are the hub's own figures for the file at that commit — its size and the SHA-256 of its
large-file record. No file is downloaded to make a line, and none is hashed here. A download URL is never stored:
it is `https://huggingface.co/{repo}/resolve/{revision}/{file}`, the form `candidates/sources.yaml` states once and
`policy/hosts.yaml` accepts as immutable, and `kb validate` builds it for every build and holds it to the
host policy (`C06_CANDIDATE_URL`).

*Why no download count:* it changes every day for every repository, so a weekly refresh would rewrite every line
and no person could review it. `popularity` moves when a repository's downloads cross a power of ten.

**D-K13-3 — Shards, order and bytes.** A candidate is written to `candidates/hub/<xx>.jsonl`, where `<xx>` is the
first byte, in hexadecimal, of the SHA-256 of its `repo` in lower case. Lines are sorted by `repo` in byte order;
two lines never name the same repository, whatever the letter case. A line is canonical JSON: keys sorted, no
space, one line feed. A shard with no line is not written. So the same hub answers give the same files byte for
byte, a refresh changes only the lines of the repositories that changed, and no file comes near the tools' 16 MiB
limit (at 49,759 candidates a shard holds about two hundred lines, 248 kB).

**D-K13-4 — Text first.** The single-file tier is slot `text`. Seven in ten repositories that hold GGUF files
carry no task at all, so a listing is asked without a task and says which of its repositories are text models
(D-K13-17, D-K13-18). Embedding, speech and image models wait for a selection of their own; the schema's
`slot` takes a word for each then.

**D-K13-17 — A listing may be asked without a task, and choose by task.** `tasks` on a listing names the hub
tasks whose repositories are taken as its slot. The text slot takes `text-generation` and
`image-text-to-text`: the builds of an image-and-text model are the language model's files and its projector
is no build (D-K13-5), so Fire can offer it for text, and for images only once a candidate can name a
projector. A repository under any other task is left out and counted per task (`tasks_left_out`).

**D-K13-18 — A repository with no task is taken by what its file says it is.** With `untagged: true` on its
listing, a repository the hub lists under no task is a candidate only when the architecture name its record
states — the one the hub reads from the GGUF metadata — is on `architectures.slots.<slot>` of
`candidates/sources.yaml`. The list is the model architectures the pinned build of llama.cpp loads (the
`LLM_ARCH_NAMES` of its source), less those that build cannot serve as a model that answers in text; each
name left off stands in `not_taken` with its reason. A record that states no architecture leaves its
repository out (`no-architecture`); a name that is not on the list leaves it out and is counted
(`architectures_left_out`), so the names to read next are the ones that hide the most models.

*Why not under a task too:* the hub reports the metadata of one file of a repository, and for an
image-and-text model that file is often the projector; under a task the uploader's word is taken, as
everywhere in this tier. *What the list does not prove:* that the build loads the file. A name on the list is
necessary for that and not sufficient. *When the pin moves:* the list is read again; `kb validate` warns while
`architectures.build` is not the engine's pin (`C05_CANDIDATE_ARCHITECTURES`).

**D-K13-5 — A build is one GGUF file with a label of the ladder.** Of a repository's files, a build is a file
that:

1. ends in `.gguf` and is not one part of a split file (`-00001-of-00003`) nor a projector (`mmproj`);
2. has a large-file record, so that the hub publishes its SHA-256;
3. has a name whose last word, before `.gguf`, is a label of `quant_ladder` in `policy/intents.yaml`, compared
   without regard to case, the longest label that fits (`UD-Q4_K_M` before `Q4_K_M`);
4. has a repository and a path that fit the hub's immutable form in `policy/hosts.yaml`;
5. is not a draft head (D-K13-27);
6. is not a fragment (D-K13-28).

One build per label: of two files with one label, the one with the shorter path, then the first in byte order.
The label is what the file's name says — the uploader's claim, like everything in this tier.

*Why only the ladder:* Fire compares a build with an intent's floor by its place on the ladder, and a label that
is not there can be compared with nothing. *Why only GGUF, and only single files:* a build of this spec is one
file with one digest, as a pin is (DECISIONS.md K-19). A folder of files — MLX, safetensors — is a build of
another shape, which spec K17 defines (`R-K12-7`), and a split GGUF is no build. *Known-unsafe formats:* the
schema's `format` is a closed list of formats that hold tensors and no code. A file in a serialisation that can
run code when it is opened (`.bin`, `.pt`, `.pth`, `.ckpt`, `.pkl`) is never a build, whatever repository holds
it.

**D-K13-27 — A draft head is no build.** Some files only make a larger model answer faster: they guess its next
tokens, and the model checks them. They lie beside the model or alone in a repository, end in a label of the
ladder, and cannot answer on their own. `mtp` in a name does not tell them: a whole model that carries its head
inside has it too. So the file's name, what its repository states and its size are read together. A file is a
draft head when one of these holds:

1. Its name says so outright: it begins with `mtp`, the file or its repository says `mtp-only`, or a word of the
   file's name begins with `dflash`, `dspark` or `eagle3`. A file with at least half of its label's bits for each
   parameter of the model is the model all the same.
2. `mtp` stands elsewhere in its name, or the record states an architecture that is a head's own (`dflash`,
   `eagle3`, `gemma4-assistant` and sixteen more), and the file has less than one bit for each parameter.
3. The record states a head's own architecture and was read from this very file, or from one with its name in
   another type. Then its size says nothing more.

The parameters are those the file's name states (`27B`, `E4B`), else its repository's name; of several counts the
smallest, and never the active part of a mixture of experts (`A3B`). The record's own count stands in where no
name states one, and in the second rule the smaller of the two is taken. It is not used when it is a head's or a
projector's, nor for a name that says `mtp` outright: alone in its repository such a head states its model's
architecture and its own count. With no count at all, the first rule says head and the second says model.

A record says which file it is of, because `gguf.totalFileSize` is that file's size (D-K13-28 reads it the same way).
Each tool that writes heads has its own names for them, and the list is of the names met in 63,256 records read
2026-12-13. One of them, `deepseek41-sidecar`, holds the heads of a model and its image encoder in one file, and is
kept as a draft head.

*Why bits for each parameter, and not size:* the heads of the largest models weigh up to 14 GB, more than most
models here. In the set of 2026-11-20 no head whose model's count is in a name has more than 2.9 bits for each
parameter (the head of a model of 0.8B, labelled with eight), and half of them have less than 0.43; a whole model
has about what its label says. The exception is a model of about two bits whose name ends in its head's label
(`PQ2_0-MTP-Q8_0`). The smallest of those has 1.9, so the second rule asks for less than one.

*What it can miss:* a whole model whose name begins with `mtp` and states no count would be taken for a head. A
head that nothing names stays a build, and so does one whose architecture is not on the list yet. *Why
`gemma4-assistant` stays on the list of D-K13-18:* the record is of one file, and the repository may hold the model
beside it; the files are told apart here, one by one.

A head is told after the rules of D-K13-5, so `files_left_out.draft-head` counts files that would have been
builds. A repository that holds nothing else has no build, and the next conversion of its model takes the place
(D-K13-22). The heads themselves are kept in `candidates/parts.jsonl`, each under the repository it lies in and the
model that repository names (D-K13-30).

**D-K13-28 — A fragment is no build.** Some files end in a label of the ladder and hold less than a model: an
adapter that was never merged into one, a vocabulary with no weights, an upload that stopped half way, one encoder
of a model that is cut up by part, a model without its table of embeddings. No engine answers with them. Names do not
tell them. A whole model that an adapter was merged into has `lora` in its name, and a count in a name can be a piece
of a longer number (`internlm2_5-1_8b`) or belong to the model the data came from (`oh-dcft-v3.1-llama-3.1-405b` has
8 billion). So the name, the size and the record are read together. The record also says which file it is of, because
`gguf.totalFileSize` is that file's size. Two files of one repository with the same size have the same layout, and
the record is taken to be of both. A file is a fragment when one of these holds:

1. The record is of this very file and counts no parameter.
2. The file's path or its repository's name says `lora` or `adapter`, and either the record is of this very file and
   states no context, or the file has less than a quarter of a bit for each parameter. llama.cpp loads no model
   without a context in its metadata, and few adapters state one.
3. The file has less than one bit for each parameter.
4. Its name is `audio` or `vision` and a type, and nothing else, in a repository whose own name lacks that word.
5. It is one of the two files a model was cut into. Some models have a table of embeddings for each layer, which can
   be more than half of the model, and some engines read it from a file beside the rest. The table's name, or the name
   of its folder, begins with `ple` or `ngram`, or the name has that word while the record is of it, or of the table in
   another type, and states no context. The rest is a file with a word that begins with `trunk`, where the record is of
   such a table.

The count in a name is read as D-K13-27 reads it. The record's count is used only where the record is of a model: it
states a context, it is not of a draft head, a projector or an encoder, and its file has no more than a hundred bits
for each parameter, which a vocabulary has. Rule 2 takes the larger of the two counts, because a merged model is
still far above it. Rule 3 takes the smaller, and needs a name that states one. Where the record is of a file with
this one's name in another type (`unsloth.BF16.gguf` beside `unsloth.Q8_0.gguf`), its count alone decides.

*Evidence.* The headers of 887 files of the set were read, files whose size, name or record was odd. The rule takes
68 of them, and each header says why: 35 hold a vocabulary with no weights or 64 of them, 16 have zeros where the
header should be, 15 are adapters, one is an audio encoder, and one has 5 million parameters under the name of a 3B
model. 492 other files have less than a bit for each parameter of their name. Those are whole, by their header or by
the count of their own record, and all of them stay. The smallest whole model under a count that holds has 1.9 bits
(D-K13-27).

*What it can miss:* 41 of the files read hold less than a model and stay. 37 have no header and two more are cut
short, but they keep more than one bit for each parameter, or nothing states a count. The last two are an adapter and
a vision encoder whose names do not say it as the rule asks. Only a file's own header tells these, and the generator
reads none. A count written `1B6` is not read. The other way round, a model with an adapter merged into it would be
taken for one if the count in its name were some ten times its own or more; the set has none.

The fifth rule came with the set of 2026-12-13, where it takes 14 files. The table of
`nokeepai/Qwen4-35B-A3B-Unbound-Strata` is a single tensor with no vocabulary, and the trunk of
`Jimesarrice/Qwen4-35B-A3B-Uncensored-AD-Strata-IQ4_XS-HF` has the model's 40 layers and no table. A table's own header
can look like a model's: the one in `ngram/` of `RemySkye/voltron-1.2-mini-GGUF` states 24 layers and a context, and
holds six tables. The words alone do not tell them either: `DPWriter-Qwen3-4B-K32-ngram-lambda06-v2` is a whole model.
The rule misses a trunk that only its folder names (`split-ple/`), and a table whose record states the model's context.

Fragments are told last, after draft heads, so `files_left_out.fragment` counts files that would have been builds.

**D-K13-29 — A line says of its model only what the record says of a build.** The hub reads `architecture`, `params`
and `context` from one file of a repository. That file may be the projector, a draft head, an adapter, a vocabulary
or another model, and a 27B model then stands on its line with 460 million parameters. So `params` and `context` are
written only when the record holds for at least one of the line's builds:

1. it was read from that very file; or
2. the build has at least half the bits its label names for each parameter the record counts, and at most four more
   than it names, with 16 MB over for a vocabulary; or
3. the record is of a file with the build's name in another type, and the build has at least one bit for each
   parameter and is no larger than that file, or than the second rule allows.

A record of a projector, a draft head or an encoder holds for no build, and its `architecture` is not written either.
The record of a table (D-K13-28, rule 5) holds for none either; its architecture can be the model's, and stays.
The architecture of an adapter or of another model stays: the licence is told by it (D-K13-24), and a line without
it could show the kinder terms of its tag.

*Why nothing, and not the count in the name:* that count is often another's, as D-K13-28 shows, and Fire reads the
size class and the time to a first token from `params` (`R-K13-5`). A line with neither `params` nor `like` is one
Fire does not plan, and it says that the parameter count is missing. A wrong count gives a plan that is wrong in
silence. *What it costs:* a model whose builds have unusual sizes loses a count that was right. In the set of
2026-11-20 that is 4 of the 106 lines that state neither figure now.

**D-K13-30 — What is no model is kept, with a label, in a file of its own.** A draft head and a fragment answer
nothing alone, so neither is a build (D-K13-27, D-K13-28). They are still worth knowing: a head makes its model
answer faster once an engine is given both, an adapter changes one, and a broken upload is a file to warn of. So
`build` writes them to `candidates/parts.jsonl`, one line per hub repository, sorted by `repo`: the commit, the
licence block, `gated`, `popularity`, `base` and `architecture` as a candidate's line has them (§4), and under
`files` each part with its `quant`, path, size and digest, and its `kind`:

| `kind` | What it is | Told by |
|---|---|---|
| `draft-head` | guesses the next tokens of a larger model | D-K13-27 |
| `adapter` | made to be merged into a model | D-K13-28, rule 2 |
| `encoder` | one encoder of a model cut up by part | D-K13-28, rule 4 |
| `no-weights` | the hub counts no parameter in it: a vocabulary | D-K13-28, rule 1 |
| `piece` | the table of embeddings of a model cut in two, or the model without it | D-K13-28, rule 5 |
| `too-small` | less than one bit for each parameter of its name: an upload that stopped, or a vocabulary | D-K13-28, rule 3 |

Every part of a repository is listed, two with one label included, because a part takes no label's place. The licence
table holds here as for a candidate, and so does the naming rule. A repository whose task is not stated is taken by
its architecture (D-K13-18), and by a head's own, which is on no list of models.

*A line stays.* `build` reads only the repositories the listings lead it to, and with one line for each model it
passes over most conversions of a model it already holds. A part that was found once is not forgotten for that: the
line of a repository this run did not read is written again as it stands, under the licence table of the day. A
repository that was read gives its new line, or none if its parts are gone. So the same cache and checkout still give
the same bytes, and only a licence that is no longer taken, or the naming rule, removes a line unread.

*What it does not say:* that a head fits a model, or that an engine takes the pair. `base` is the uploader's claim.
Heads in repositories that `build` passed over are not in it.

*Why not in the candidates' lines:* every reader of the tier takes each entry of `builds` for a model that can be
offered, and a head alone in its repository would need a line that has no build. *Why it is in no release:* nothing
reads it yet, and the archive is read whole when a person looks for an untested model. Without it the bundle, the
archive and the manifest are byte for byte what they were. `R-K13-10` says how it can be shipped.

**D-K13-20 — Split files and folder formats are counted, and are no builds of this spec.** llama.cpp, whisper.cpp
and stable-diffusion.cpp are each handed one file. llama.cpp loads a GGUF that is split into parts from its
first part when the parts lie in one folder, but a build here is one pinned file, so D-K13-5 stands and a split
GGUF stays out: a build that is a list of parts, each with the size and digest the hub publishes for it, is not
defined. What that leaves out is counted with every set: the parts of split files (`files_left_out.split`), and
in `DECISIONS.md` K-42 the names whose repositories hold no build. A folder format — the engines that take a
folder are MLX, vLLM, OpenVINO Model Server, TEI and the faster-whisper server — is a listing of its own, whose
build is the folder's files: spec K17.

## 5. What is left out

**D-K13-6 — A licence the table knows, or nothing.** `candidates/licences.yaml` maps a hub licence tag to
`{ spdx, class, commercial, restricted }`, where `class` is a class of `policy/licences.yaml`. A repository with no
licence tag, or with a tag the table does not hold, is left out and counted, per tag, so the next tags to read are
the ones that hide the most models. Licences whose terms are standard and public are rows as they stand:
permissive ones, and the non-commercial Creative Commons family (class `non-commercial`, which Fire offers only
where the user has said the machine is not used commercially). Publishers' own model licences — each with its own
acceptable-use and naming terms — are added one at a time, each read at its source, by two reviewers.

**D-K13-19 — Share-alike, copyleft and publishers' licences are rows, each under the class that says what it
restricts.** Each is read at its source twice, independently; the table's own comments and sources say which
sections. A share-alike or copyleft licence is not `permissive`, and a publisher's licence is `territorial` only
where it shuts out places: a class has to say what the licence restricts (D-K13-23).

| Tags | Class | What it restricts |
|---|---|---|
| `cc-by-sa-4.0`, `gpl-3.0`, `lgpl-3.0`, `agpl-3.0`, `mpl-2.0` | `copyleft` | Nothing for a person who installs and runs the model; duties for whoever passes it on or changes it. A notice, never "permissive" |
| `openmdw-1.1` | `permissive` | Nothing: every dealing "without restriction", notices kept on a distribution |
| `gemma` | `use-policy` | Use for what the publisher's prohibited-use policy names; the limits pass on with the model |
| `llama2`, `llama3`, `llama3.1` | `use-policy`, commercial `limited` | Use for what the acceptable-use policy names; above 700 million monthly users a licence has to be asked for |
| `llama3.2`, `llama3.3`, `llama4` | `territorial`, **held** | The use policy of each gives no rights in its multimodal models to people or companies of the European Union. No candidate is written: the rows are held until a licence review settles them |

Still out, and counted per tag: `unknown`, `cc` and no tag; the responsible-use families, each with its own list
of uses to pass on; `cc-by-nd-4.0` (a conversion may itself be an adaptation the licence does not let be
shared); research-only licences of single publishers; earlier versions of the Creative Commons licences and
software licences with a few repositories each.

**D-K13-23 — A class is named for what it restricts, a row says it in words, and a row may be held.**
`policy/licences.yaml` has `copyleft` (a notice), `use-policy` and `business-restricted` (acceptance) and
`research-only` (off by default); `territorial` means only a licence that shuts out places. `restricted` on
a row is the class's own name, and `none` only on a permissive one: no licence with a duty or a limit is shown
as having none. Every row but a permissive one carries `says`: what the licence restricts, in this project's
own words, short enough to show in a plan. A candidate's `licence` block carries it, so Fire shows the
restriction and not only its class (`R-K13-8`). A row with `hold` is read, mapped and counted, and writes no
candidate (`licence-held`): the table then says what it waits for.

*Order across the two repositories.* `policy/licences.yaml` is in the bundle, and Fire reads the licence classes
as a closed list: a class word a Fire does not know makes the whole policy unreadable to it. Its plan then says
`POLICY_UNREADABLE` among its problems, and a curated model with any restriction is kept out or dropped from the
plan, while a release with no restricted curated model plans as if nothing were wrong. So a word added to a list
Fire reads closed waits for the Fire that reads it, the cross-repository check reads what the plan says and puts
a curated model under each class, and a release states the oldest Fire it asks for: `DECISIONS.md` K-52.

**D-K13-24 — The stricter licence holds.** A tag is its uploader's claim, and it is wrong in the unsafe
direction on a quarter of the conversions whose own file declares a Gemma architecture (`DECISIONS.md` K-42). So
`candidates/licences.yaml` names **families**: models whose licence is known whatever tag a conversion carries.
A candidate points to a family by the model it stands for — the repository it says it was made from, or its
own when it names none — beginning as one of the family's `bases` does, or by the architecture its file
declares being one of the family's `architectures`. Then:

1. the candidate is offered under the **stricter** of the two licences, the claimed one and the family's: the
   class later in `strictness`, and within a class commercial use `no` before `limited` before `yes`;
2. where the terms differ and neither is the stricter — two publishers' licences of one class — or the family
   has several licences and the name does not tell which, or base and architecture point to different
   families, the candidate is **left out** (`licence-unclear`, counted per family). Two licences that both ask
   nothing stand together;
3. where either licence is held, the candidate is left out (`licence-held`).

The line keeps the uploader's `tag`; its terms are the stricter licence's; `by` says what told so (`base` or
`architecture`) when the terms are not the tag's own; `model_licence` names the family's licence wherever one
is known. `kb validate` recomputes the block of every line from the line's own `tag`, `architecture` and
`base` and refuses one that differs (`C11_CANDIDATE_LICENCE`), so a line cannot keep a kinder licence than
the model it points to. The families are: the Gemma generations
under the Gemma terms (by the models those terms list, and by architecture), the newest generation under its
own licence, the Llama versions by the publisher's own repository names, and the LFM models. A direct base
only: a fine-tune of a fine-tune is not followed.

**D-K13-25 — What Fire says of every licence in the tier.** `candidates/licences.yaml` carries one sentence,
`claim`: the licence is the claim of whoever uploaded the conversion, it was not checked, and the model's own
may be stricter. `kb compile` puts it in the manifest's `candidates` block, signed with the rest, so that the
words are the knowledge base's and not each reader's.

**D-K13-21 — Behind the tag `other`, the licence a card names.** One in eight of the most downloaded GGUF
repositories is tagged `other`, which is no licence: the hub has no tag for the licence the uploader means, and
the repository's card names it (`license_name`). Of the 1,000 most downloaded such repositories, 840 name one
(read 2026-11-20), in 155 different words. So:

- a listing may ask the hub for each repository's card (`card: true`). A page is then nearly three times the
  size, so `candidates/sources.yaml` asks it only of a listing filtered to the tag, placed before the others
  (a repository two listings name is taken from the first);
- a row of `candidates/licences.yaml` may carry `name` beside the tag `other`: it is then that licence's row,
  and a repository is taken when its card's name, trimmed and in lower case, is the row's. A candidate's
  `licence` block carries the name; `summary.json` counts such a candidate under `other+<name>`, and the names
  the table lacks under `unmapped_names`;
- a name is the uploader's word, as a tag is, and it is free text: two spellings of one licence are two rows,
  and a word that could mean several licences is not mapped at all.

The tag is the **uploader's**: on a conversion it is what the converter wrote, which may differ from the licence
of the model it converted. The tier records it as tagged and Fire says so (`R-K13-3`).

**D-K13-7 — Gated repositories are listed and flagged.** The hub publishes a gated repository's file list, sizes
and digests; only the bytes need the user's own account. So a gated repository is a candidate with `gated: auto`
or `manual`, and Fire offers it only to a user who gave Fire their hub token and accepted the terms there
(`R-K13-4`). One whose file list cannot be read without an account is left out.

**D-K13-8 — Every repository left out is counted, by its first reason.** `candidates/summary.json` carries
`left_out`, in this order of tests:

| Reason | When |
|---|---|
| `private`, `disabled` | the hub says so |
| `task`, `no-task` | the listing chooses by task (D-K13-17) and the repository is under one it does not take (the summary counts each), or under none where the listing takes none |
| `no-licence`, `licence-unmapped` | D-K13-6 (the summary also counts each unmapped tag, and each licence name behind `other`) |
| `licence-held`, `licence-unclear` | the claimed licence, or the licence of the model the repository stands for, is held back (D-K13-23; counted per row); or which licence holds cannot be told (D-K13-24; counted per family). By the repository's base these are decided before its record is asked for, by its architecture after |
| `name` | the repository's name does not fit the host policy's form, or the naming rule (CONTRIBUTING.md) refuses its line — its own name, the name of a file, or its base |
| `base-held` | `limits.per_base` is set, and as many more downloaded repositories that stand for the same model already hold a build (D-K13-22). Its record is never asked for |
| `unreadable` | the hub did not give the file list (gone, renamed, or closed without an account) |
| `no-architecture`, `architecture` | under no task, and the record states no architecture, or one the list lacks (D-K13-18; the summary counts each name) |
| `no-build` | no file is a build by D-K13-5 (the summary counts the files by why: `split`, `projector`, `off-ladder`, `no-digest`, `path`, `draft-head`, `fragment`) |
| `curated` | every build is already a curated pin (below) |
| `over-limit` | beyond `limits.candidates` (D-K13-9) |

A build made while the cache still lacks records (`kb candidates build --partial`) counts those repositories
as `not-read`. It is for looking at: `kb validate` refuses a summary that says so (`C05_CANDIDATES_STALE`).

A build whose SHA-256 is a pin's in `artifacts/` is dropped: that file is curated and stands in the first tier. A
candidate whose builds are all dropped is left out as `curated`. `kb validate` refuses a candidate build that
repeats a pin (`C05_CANDIDATE_CURATED`), so the two tiers never hold one file twice.

**D-K13-22 — One line for each base.** Nearly half of the repositories the tier wants are a second or later
conversion of a model another one converts. `limits.per_base` in
`candidates/sources.yaml` is the most candidates that stand for one model: a repository stands for the model
it says it was made from (`base`), or for itself when it names none — so a model's own repository and its
conversions are one model. The listings' order decides: the most downloaded repository of a model that
*holds a build* is the candidate, and the rest are left out as `base-held`. One whose record shows no build,
or an architecture the list lacks, does not hold its model, and the next conversion is read.

*What it changes for the fetch.* A record is asked for only when no more downloaded repository of the same
model holds a build yet, so the answer to one request decides whether another is made. `fetch` and `build`
therefore walk the listings with the same chooser (one code path), and `fetch` lets an entry wait until every
earlier entry of its model has its answer; entries of different models still share a connection. A model is
held from the moment a conversion of it holds a build, within `limits.candidates` or past it, so which records
are asked for does not hang on where that limit falls.

*What it costs.* A user who names a conversion that is not the one held is answered from the model it was made
from (`R-K13-6` looks a name up as a candidate's `repo` or `base`), not from that repository's own files.
`kb validate` refuses more lines for one model than the number (`C05_CANDIDATE_LIMIT`).

## 6. Never a default

**D-K13-11 — Three walls.**

1. **Not in the indices.** No candidate is in `index/models.json`, `index/artifacts.json` or
   `index/articles.json`. A candidate has no id, so no recipe, model entry, brain, benchmark profile or gate can
   name one (`C05_UNRESOLVED_REF`). A Fire that knows nothing of the tier sees none of it.
2. **Not in the bundle.** `kb compile` packs the shards into an archive of their own beside the bundle,
   `kb-1-<channel>-<release>-candidates.tar.zst`, and the signed manifest names it in a top-level block:

   ```json
   "candidates": {
     "schema": "ever-fire/candidates@1",
     "read": "2026-11-19",
     "count": 2811, "builds": 11873,
     "url": "https://huggingface.co/{repo}/resolve/{revision}/{file}",
     "archives": [ { "name": "kb-1-edge-412-candidates.tar.zst", "sha256": "<hex>", "bytes": 0,
                     "unpacked_bytes": 0, "from": "00", "to": "ff" } ]
   }
   ```

   The archive is the bundle's own format (a ustar archive in a zstd frame, same path rules), holding
   `candidates/hub/<xx>.jsonl` as in the repository. Its hash is in the signed manifest, so a fetched archive is
   checked before it is opened, exactly as a pin is. A release with no candidate has no block and no archive.
   `archives` is a list so that the tier can be cut by shard range (`from`, `to`) without another shape.
   `kb verify` checks an archive it finds beside the manifest and does not ask for one that is absent.
3. **Not ranked unless asked for.** What a Fire that reads the tier may do with it is `R-K13-2`.

*Order across the two repositories.* Fire's manifest type keeps top-level fields it does not know and ignores
them (Fire's F03, Q-F03-8), and the bundle's own files are the same with the tier as without it. So a Fire that
does not read the tier reads such a release as it reads any other: it verifies and unpacks it, lists the curated
models and nothing of the tier, and plans from the curated entries alone, with no `RECIPE_INVALID` (checked with
one, on a release signed with a throw-away key).

## 7. From candidate to curated entry

**D-K13-12 — Promotion is a recorded run and a reviewed pull request.** A candidate becomes a curated entry when:

1. one of its builds ran on a known machine — installed, served, answered the engine's `verify` recipe, and
   benchmarked — and that run is in `results/runs/` or its rows in `results/rows/` (`source: ours`); and
2. a pull request adds the model entry (and its family article if the family is new) and a pin in `artifacts/`
   with the candidate's own `repo`, `revision`, `file`, `bytes` and `sha256`, citing that run.

The entry is then written and reviewed like any other: sources, the layer list, the licence block read at its
source, scores with who measured them. Nothing is copied from the candidate but the pin. At the next
`kb candidates build` the build leaves the tier by itself, because its digest is now a pin's (D-K13-8).

A row a person shared for a candidate build (`R-K13-7`) is evidence that it runs somewhere and a reason to
promote; it is not the run of step 1, which is the project's own.

## 8. The generator and the checks

**D-K13-13 — `kb candidates`, in two steps, the network in one of them.**

- `kb candidates fetch --cache <dir>` reads the hub's public model API: the listings `candidates/sources.yaml`
  names, page by page, then one record per listed repository at the commit the listing gave
  (`/api/models/<repo>/revision/<commit>` with file digests). It writes every answer into `<dir>` and nothing
  else anywhere. It is **resumable**: an interrupted listing goes on from its last page, as does one whose
  `take` was raised, and a record already in the cache is never asked for again — a record is keyed by
  repository and commit, and a commit does not change.
  It is **paced**: it reads the hub's `RateLimit` header and waits for the window to reopen before it would run
  out, and after a 429. It needs **no token**. It **never asks for a file**: sizes and digests are in the record.
  `<dir>` must lie outside the knowledge base's tree.
- `kb candidates build --cache <dir>` reads only the cache and the checkout, and writes `candidates/hub/`,
  `candidates/parts.jsonl` and `candidates/summary.json`. No network. The same cache and checkout give the same bytes. It stops when a
  record it needs is not in the cache, so a half-read hub is never written as if it were the whole.
- `kb candidates coverage --list <file>` counts how many repository names of a list, one per line, the two tiers
  hold: as a curated entry's repository, a candidate's `repo`, or a candidate's `base`. It prints counts, never a
  name. The list is whatever its caller has; none is kept here.

**D-K13-26 — The coverage report says why a name is not held.** With `--cache <dir>` the verb walks the
listings as `build` does and counts the names in neither tier two ways. *Named and left out:* a listed
repository is the name, or says it was made from it, and is no candidate — counted by the reason of the
repository that came nearest to being one (past the limit, no build, an architecture off the list, a licence
held, unclear, unmapped or absent, another task). Those are the names the next licence row, the next
architecture name or a higher limit can reach. *Not named:* no listed repository is the name or says it was
made from it. No single-file GGUF conversion of such a model is among what the listings name, so no widening
of this tier reaches it: it waits for candidates that are folders of files (spec K17, `R-K12-7`) or for the third
tier (`R-K13-6`). That count is the gap single-file builds leave, and it is recorded with every set.

**D-K13-14 — The tools have no HTTP or TLS library.** `tools/deny.toml` refuses them so that validation,
compilation, signing and verification cannot reach a network by any path, and that stays. `fetch` starts the
system's `curl` — the program the pipeline downloads its own pinned tools with — with the same fixed
argument list for every request: `https` only, TLS 1.2 or later, no redirect followed, a time limit, and a URL
that begins with the API address of `candidates/sources.yaml`, whose host `policy/hosts.yaml` must list. A
page's link to the next page is held to the same prefix. The client names itself with a generic word and sends
nothing else.

One start of `curl` asks one listing page, or up to twenty records one after another on one connection.
Opening a connection costs five times what a record does (0.75 s against 0.15 s, as measured), so one
start per record read 35 records a minute where the hub allows 100. A batch is never larger than what the hub
says is left of its window, and a request refused inside a batch is asked again after the wait.

**D-K13-9 — The selection is data.** `candidates/sources.yaml` holds the API address, the URL form, the
listings (`filter`, the task or tasks, whether a repository with no task is taken, sort order, how many to
take), the architecture names that tell a repository with no task, and the limits (`limits.candidates`,
`limits.per_base`). Widening the tier
is a change to that file, reviewed, and a refresh — not a change to code.

**D-K13-10 — `like` is exact or absent.** A candidate is `like` a curated model only when its `base`, or its own
`repo`, is that model's `hub.repo`: a conversion or a fine-tune of a model whose layer list was read and checked.
Fire then plans it with that entry's architecture, parameter split and family, so the cache and the
mixture-of-experts factors apply. No guess is made from an architecture name: three curated families declare the
same one, and a wrong layer list is worse than none. A candidate without `like` is planned from what it states
(`R-K13-5`).

**Checks.** `kb validate` reads the tier with the rest (check numbers as in CONTRIBUTING.md):

| Code | Fails when |
|---|---|
| `C01_CANDIDATE_SCHEMA` | a line of a shard or of `parts.jsonl`, `sources.yaml`, `licences.yaml` or `summary.json` does not match its schema; a listing takes repositories with no task and no architecture is named for its slot |
| `C05_CANDIDATE_ARCHITECTURES` (warning) | the architecture names were read at another build than the engine's pin |
| `C05_CANDIDATE_FORM` | a line is not written as the generator writes it (canonical JSON, no blank line) |
| `C05_CANDIDATE_ORDER` | a shard's lines, those of `parts.jsonl` or its files are not sorted, or a repository or a file appears twice |
| `C05_CANDIDATE_PART` | a file of `parts.jsonl` is also a build of its repository's candidate |
| `C05_CANDIDATE_SHARD` | a line is in another shard than its repository's |
| `C05_CANDIDATE_QUANT` | a build's label is not on the ladder, labels repeat, or builds are not in the ladder's order |
| `C05_CANDIDATE_LIKE` | `like` names no curated model, or one whose repository is neither `base` nor `repo` |
| `C05_CANDIDATE_CURATED` | a build's digest is a pin's |
| `C05_CANDIDATES_STALE` | `summary.json` does not count what the shards and `parts.jsonl` hold, is missing, or is a partial build's |
| `C05_CANDIDATE_LIMIT` | more candidates than `limits.candidates`, or more for one model than `limits.per_base` |
| `C06_CANDIDATE_URL` | the URL of a build or of a part, or the API address, is not one the host policy accepts |
| `C11_CANDIDATE_LICENCE` | a line's licence block is not what the table gives for its tag (and its name behind `other`), its architecture and its base — the stricter licence of D-K13-24; the table names a class the policy lacks, leaves a restricted SPDX identifier unflagged, gives a name to another tag than `other`, has a row that restricts and does not say what (or a permissive row that says something), a class with no place in `strictness`, or a family whose row is no row |

The naming rule (check 9) reads the shards like every other text, and `build` drops a repository it would refuse.

## 9. The weekly refresh

**D-K13-15 — A job that opens a pull request, inert without its token.** `.github/workflows/kb-candidates.yml`,
on a weekly schedule and by hand: `fetch` (with the cache kept between runs), `build`, `kb validate`; if
`candidates/` changed, a branch `candidates/<day>` and a pull request into `develop` labelled
`candidates-refresh`, with the summary's counts as its text. It uses a token that may push a branch and open a
pull request on this repository only (`KB_CANDIDATES_PR_TOKEN`). Without the token it builds, validates, prints
the counts and stops; the token is not provisioned, so the refresh is run by hand. A person reviews and merges:
unlike the daily rows (K09), a refresh changes what Fire may offer, and the summary's `left_out` and licence
counts are what a reviewer reads. By hand, the same three commands (CONTRIBUTING.md).

A run asks the hub at most 25,000 requests (`FETCH_BUDGET`), four hours of the hub's limit. One that spends
them all ends well and builds nothing, so that the cache it filled is kept, and the next run goes on from it;
a job stopped by its time limit would keep nothing and never get further. So the set as it is (63,506 requests
from an empty cache: 250 listing pages and 63,256 records) takes three runs from an empty cache, and a weekly run
asks the listings and the records of what moved: of 1,875 repositories of one set, 35 moved in a day.

## 10. Size

**D-K13-16 — Measured, with a ceiling.** The figures are of the set in the repository, one line for each model
(the hub's listings read 2026-12-13: 49,759 candidates, 245,625 builds).

| | Measured | At the limit | Limit |
|---|---|---|---|
| One candidate line | 1,273 bytes on average (4.9 builds) | — | — |
| Candidates | 49,759 | 70,000 | `limits.candidates`: 70,000, which keeps the archive near 27 MB |
| `candidates/hub/` in a checkout | 63.4 MB in 256 shards (248 kB a shard) | about 89 MB (350 kB a shard) | each shard under 16 MiB (the tools' limit) |
| The archive | 19.3 MB, 30 % of the shards, 388 bytes a candidate | about 27 MB | 64 MiB, or the tier is cut by shard range |
| `candidates/parts.jsonl` in a checkout | 419 kB: 637 repositories, 1,077 files, 658 bytes a line | no limit of its own | under 16 MiB, as every file |
| The bundle and every default sync | the same bytes as without the tier | unchanged | — |
| The manifest's block | 469 bytes, the sentence of D-K13-25 among them | the same | — |

The limit is not reached and cuts nothing: every repository the listings name that passes the rules and holds
a build is in the set, or another line holds its model. It is room for the listings to grow.

The archive compresses to a third and little further: a line carries five SHA-256 digests and a commit id on
average, and those do not compress. Past the
limit the listings' order decides: the most downloaded first, the rest `over-limit` and counted.

## 11. Coverage

The measure is every model a public model list names. That list is read on the web into a folder outside
every repository, and `kb candidates coverage` counts its names against the two tiers. The counts — how many
names, how many held, how many not and in which `left_out` reason where one is known — are recorded in
`DECISIONS.md` K-42 with the set they are of. The list, its entries and its name never enter this repository.

Most names on such a list are the publisher's own repository, which holds no GGUF file; the tier holds a
conversion of it, linked by `base`. So a name is covered when a candidate's `base` is that name, and a selection
by downloads covers the popular end of the list first.

| Set | Names | Held | As a curated entry | As a candidate | As a candidate's base | In neither |
|---|---|---|---|---|---|---|
| The whole listing (read 2026-11-20), 152,000 deep, one line a model, 38,132 candidates | 19,187 | **5,053 (26.3 %)** | 12 | 119 | 4,922 | 14,134 |

This count is of the set of that day, before its draft heads and its fragments left it (D-K13-27, D-K13-28). The
names were not counted again for the set of 2026-12-13, because the list was not at hand. The 156 lines that held
nothing but heads or fragments stood for 156 models, and 20 of those have a line again (`DECISIONS.md` K-73).

**The gap.** Of the 14,134 names in neither tier, 1,913 are named by a listed repository that is left out (no
licence tag 585, a tag the table lacks 561, no build 277, another task 176, another line holding the model 156,
held for the licence review 78, an architecture off the list 73, a licence that cannot be told 7), and
**12,221 are named by no listed repository**: no single-file GGUF conversion among the 152,095 of that day says it is
one of them or was made from one. Those wait for candidates that are folders (spec K17, `R-K12-7`) and the live tier
(`R-K13-6`); no depth, limit or licence row of this tier reaches them.

**What single-file GGUF can reach at all.** With every task and every licence taken, tag or none, the whole
listing names 6,965 of the 19,187 names (36 %), and its last 52,000 repositories add 519 (`DECISIONS.md` K-42
has the counts by what is left out). The rest of the list has no conversion among the listed repositories that
says it was made from it: it needs the names' own repositories, which are folders of files (spec K17), or the
third tier (`R-K13-6`). So covering the list is not a matter of depth, of the limit or of licence rows.

## 12. Requests to Fire

| Id | Request |
|---|---|
| `R-K13-1` | **Read the tier.** From a verified manifest's `candidates` block: fetch the archive it names from the release the bundle came from, only when a user asks for a model outside the curated set or for the untested ones; check `bytes` and `sha256` against the signed manifest before opening it with the bundle's reader; keep it by its hash. A default plan, a sync and an update never fetch it |
| `R-K13-2` | **Never a default.** A candidate enters a ranking only when the user named it or asked to see untested models. No default plan, no proposal of a brain and no automatic update holds one; a curated entry stands before every candidate |
| `R-K13-3` | **Say "not yet tested".** On every plan line, list and API field that shows a candidate: that nobody here has run it; what is known (file, size, digest from the hub at a commit; licence "as its uploader tagged it"); what is not (that the engine loads it, its chat template, tool calling, quality) |
| `R-K13-4` | **Download a candidate build like a pin.** The URL from the block's `url` form, on a host of the manifest; size and SHA-256 checked as for a pin; a consent of its own (`untested_model`) beside the licence class's; a `gated` one only with the user's own hub token |
| `R-K13-5` | **Plan one.** With `like`: that entry's layer list, parameter split and family. Without: the weights exactly, from `bytes`; the context cache not known — plan at the intent's minimum context and say so, or use `arch` once the tier carries it; speed as a dense model of `params` |
| `R-K13-6` | **`fire plan --model <hub repository>`.** Looked up as a curated entry's repository, then a candidate's `repo` or `base`, without regard to case. A model in neither tier, read live from the hub with consent, is not decided and is not asked for here |
| `R-K13-7` | **Name what ran.** A run log and a shared row of a candidate build carry `repo`, `revision`, `file` and `sha256`; the ingest accepts a row whose model digest is a candidate build's of the release the row names |
| `R-K13-8` | **Say what a candidate's licence is, and what it restricts, before asking anything.** For every candidate: the manifest block's `claim`, word for word; the uploader's `licence.tag` (and `name`); `model_licence` where the line names the model's own, and `by` where the terms shown are that licence's and not the tag's. For every class but `permissive` — `copyleft`, `use-policy`, `business-restricted`, `revenue-capped`, `territorial`, `non-commercial`, `research-only` — the line's `says`, word for word, with the step the class asks in `policy/licences.yaml` (a notice, an acceptance, or off by default) and the repository's own page on the hub, where the text is linked. The tier carries no licence text |
| `R-K13-9` | **A parameter named only where it is not taken is not used.** The `serve` recipe of `engine.llama-cpp` reads `plan.layers_on_device`, and the two service definitions that name it (the text server's and the embeddings server's) do so in one argument, under `if: split`. A candidate with no `like` has no layer count, so its plan cannot state that fact and can only place the model whole; it is refused all the same (`PARAM_UNRESOLVED`), because a parameter counts as used wherever a definition names it (Fire's finding KR-FCAND-1). Count it as used only where the conditional argument that names it is taken. The tier cannot carry the count instead: the hub's API states none, for a conversion or for its base (`DECISIONS.md` K-52). **Taken by Fire** (Fire's D-F04-184) |
| `R-K13-10` | **Say when a draft head can be used.** `candidates/parts.jsonl` names heads by the model they were made from (`base`), with size and digest (D-K13-30). When Fire can start an engine with a model and a head beside it, it asks for the file here, and a release then carries it as an archive of its own, named in the manifest beside the candidates' and fetched only for that. Until then no release holds it. A part is never listed, ranked or offered as a model |

Fire's answer to each request (taken, changed or declined, and the decision of Fire's that carries it) is in
Fire's `specs/README.md`, under "The knowledge base's requests (K11 … K14)".

## 13. Tests that prove it

1. `kb validate .`: no error, with the deny-list.
2. `tools/tests/candidates.rs`, over recorded hub answers under `tools/tests/fixtures/hub/` (small, written for
   this): each `left_out` reason; a listing asked without a task — two tasks taken, a third counted, a
   repository with no task taken by its architecture, left out for another one and for none; the architecture
   list without which such a listing is refused, and the warning when the engine's pin has moved; a licence
   named behind `other` taken by its name whatever its case, another name and no name left out and counted, the
   same repository in a second listing asked for once; a name on another tag refused; the stricter licence:
   a permissive tag on a file of a family's architecture and on a conversion of a family's model moved to the
   family's licence, a stricter claim left standing, the same licence claimed and known, a publisher with
   several licences, a held licence as the tag and as the model's, two publishers' licences of one class —
   and none of the last four asked for; a line that keeps its tag's kinder terms refused; a table whose row
   restricts without saying what, whose class has no place in the order, whose family has no row; the build rules of D-K13-5 (split, projector, off-ladder, two files with one
   label, no digest, a path outside the form); a draft head beside its model and one alone in its repository,
   which take neither the model's label nor its place (D-K13-27; the rule itself is tested in
   `tools/src/candidates.rs` on heads and on whole models as the hub stated them); an adapter and a vocabulary
   with the label of the model beside them, and what a line says when the record is of either, of the projector or
   of the model itself (D-K13-28, D-K13-29; both rules are tested beside the first on files as the hub stated
   them); a head beside its model, a head alone and an adapter written to `parts.jsonl` with what each is, and none
   of them a build; a line of parts that stays while its repository is not read, goes when the repository is read and
   its parts are gone, and goes with its licence's row; a line of parts out of order, twice, with a file that is a
   build, an unknown kind, another licence block or a stale count, each its code (D-K13-30); `like` by `base` and by
   `repo`; a curated digest dropped; the output byte for byte the same twice and whatever the order of the
   cache's files; a line in the wrong shard, out of order, twice, with a licence block that is not the table's,
   with a stale summary — each its code.
3. The fetch, with a transport and a clock that are recorded fakes (no test opens a connection or waits): pages
   followed by their link; a next link outside the API address refused; a record in the cache not asked for
   again; an interrupted listing resumed from its page, and one whose `take` was raised (a build of the
   shallower cache is refused until then); the window honoured from the `RateLimit` header and after a 429;
   records asked in batches no larger than the window has room for, one refused inside a batch asked again, and
   the same build as one request at a time gives; with one line for each base, the second conversion of a
   model and the model's own repository never asked for, a conversion asked for only once the one before it
   answered that it holds no build, and the build reading exactly what the fetch asked; a cache folder inside
   the checkout refused.
4. `kb compile`, `kb sign` with a throw-away key, `kb verify`: the manifest names the archive, the archive
   unpacks to the shards, a changed archive fails verification, and a tree with no candidate compiles to a
   manifest with no `candidates` block, byte for byte what it is without the tier. Parts change no byte of a release.
5. `kb candidates coverage` over a small list: the three ways a name is held, and no name in its output; with
   the cache, a name left out for its licence, for an unmapped tag, for holding no build, for a record the hub
   would not give, a private one, and two that no listing names.

## 14. Not proved

- **That any candidate runs.** By definition.
- **A candidate from plan to answer.** Fire reads the tier on demand (Fire's D-F03-50) and lists it with
  `fire models --untested`; no recorded run has installed, served and asked a candidate.
- **That a draft head speeds its model up.** No head here has been given to an engine with its model.
- **The weekly job on a schedule.** Its three commands are run by hand against the hub. As a job it needs a
  schedule entry in the pipeline, its token to open a pull request (`KB_CANDIDATES_PR_TOKEN` is not provisioned),
  and the runner's cache to carry the hub's answers from one run to the next — without that cache each run reads
  every record again.
- **The licence of a conversion.** A tag is its uploader's claim; nothing here checks it against the model's own
  beyond the families of D-K13-24.
- **`curl` on a runner.** The fetch has run on Windows; on the pipeline's Linux runner it is the same program
  and has not been run by this job.
- **Most of the list.** 26.3 % of its names are held, and §11 says how far single-file GGUF can go.
