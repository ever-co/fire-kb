# candidates/

The **unverified tier**: models this project's generator pins from the model hub and nobody here has run. A plan
shows one as "not yet tested", and none is ever chosen by default. Spec: `specs/K13-model-candidates/`.

| File | What | Schema (`schema/1/`) | Written by |
|---|---|---|---|
| `sources.yaml` | what the generator asks the hub: the API address, the URL form of a build, the listings and the tasks taken from each, the architecture names that tell a repository with no task, the tier's limit | `candidates-sources.schema.json` | hand |
| `licences.yaml` | hub licence tag → the licence's class and what it restricts, in words; behind the tag `other`, the licence a repository's card names; the models whose own licence holds whatever tag a conversion carries; the one sentence Fire says of every licence here. A repository with no tag, or one this table does not hold, is left out | `candidates-licences.schema.json` | hand; two reviewers |
| `hub/<xx>.jsonl` | the candidates, one hub repository per line, in 256 shards | `candidate.schema.json` | `kb candidates build` |
| `parts.jsonl` | files that are a part of a model and none themselves, each with what it is: draft heads, adapters, encoders, vocabularies, pieces of a model cut in two, uploads that stopped. One hub repository per line. Never offered as a model, and in no release yet (spec D-K13-30) | `candidate-parts.schema.json` | `kb candidates build` |
| `summary.json` | counts: what was written, what was left out and why (per licence tag, task and architecture name) | `candidates-summary.schema.json` | `kb candidates build` |

A candidate is **data, not an article**. It has no id, it is in none of the bundle's indices, and nothing in the
knowledge base can refer to one. `kb compile` packs the shards into an archive beside the bundle, which the
signed manifest names with its hash; Fire fetches it only when a user asks for a model outside the curated set.

A line states what the hub publishes and nothing more: the repository and the commit its files were read at; per
build the file, its size and its SHA-256; the licence **as its uploader tagged it** — and, where the line itself
points to a model whose licence is known and stricter, that licence's terms instead; the model it says it was
made from. No file was downloaded to write it. That an engine loads the file, its chat template and its quality
are not known, which is what the tier means.

## Refreshing

```text
kb candidates fetch --cache <a folder outside this checkout>     # reads the hub; resumable
kb candidates build --cache <the same folder>                    # writes hub/, parts.jsonl and summary.json; no network
kb validate .
```

`fetch` reads metadata only, paces itself by the hub's own limit and needs no token. `build` gives the same bytes
for the same cache and checkout, so a refresh is a diff of the repositories that changed. A line of `parts.jsonl`
whose repository was not read this time stays. The files under `hub/`, `parts.jsonl` and `summary.json` are never
edited by hand: `kb validate` refuses a line out of order, in the wrong shard, with a licence block that is not the
table's, or a summary that does not count what the files hold.

## Out of the tier, into `models/`

A candidate becomes a curated entry by a recorded run and a reviewed pull request that adds the model entry and
a pin with the candidate's own repository, commit, file, size and digest (spec D-K13-12). The build then leaves
this folder at the next `kb candidates build`, because a file that is a pin is never also a candidate.
