# policy/

| File | What | Schema (`schema/1/`) |
|---|---|---|
| `intents.yaml` | what each intent (fastest … smartest) means: preference, weights, floors; and `quant_ladder`, the order of the quantisation labels the floors are read against | `policy-intents.schema.json` |
| `residency.yaml` | per class: which slots stay loaded, which load on demand, idle timeouts | `policy-residency.schema.json` |
| `licences.yaml` | licence classes, what each needs in the UI, SPDX ids that always carry a restriction | `policy-licences.schema.json` |
| `thresholds.yaml` | large-download size, tuning budget, margins, review intervals per article type | `policy-thresholds.schema.json` |
| `hosts.yaml` | the download host allowlist and the immutable URL forms per host; becomes the manifest's `hosts` | `policy-hosts.schema.json` |
| `citable-sources.yaml` | the naming rule's one exception: the sources used with credit, cited anywhere and named in `CREDITS.md` (K19), and those only a derived row may cite, with the files that may cite each (K14). Read by the tools; **not shipped** | `policy-citable-sources.schema.json` |

Every change here needs two reviewers. A quantisation label is usable only once it stands on
`quant_ladder`: validation fails for a floor that names a label off the ladder and for a model entry whose
build carries one. `hosts.yaml` holds the reviewed
host allowlist (tools/DECISIONS.md).
