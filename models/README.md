# models/

One folder per model family: `models/<family>/`.

| File | Schema (`schema/1/`) |
|---|---|
| `family.md` — `family.<family>`, sections `Overview`, `Sizes`, `Strengths`, `Limits`, `Notes` | `article-family.schema.json` |
| `<model>.md` — `model.<model>`, sections `Strengths`, `Limits`, `Notes` | `article-model.schema.json` |

Every model names its artifacts by id (the pins live in `artifacts/`), its hub revision as a full commit id, and
its licence; a restricted licence is flagged on the model and on its artifact pins.

The `quant` of every artifact is a label on `quant_ladder` in `policy/intents.yaml`. A build with a new label
needs the label added there first, in its place in the order, or validation fails
(`C05_QUANT_NOT_ON_LADDER`).
