# brains/

The setup brains Fire can use.

| Path | Schema (`schema/1/`) |
|---|---|
| `catalogue.yaml` — each brain: kind, how it is reached (`reach`: `local`, `ever`, `byok`; K08), artifacts, licence and its limits, minimum machine, sampling, thinking budget, evaluation | `brains-catalogue.schema.json` |
| `live.json` — optional launch arguments and device query for Fire Live, compiled as `files/brains/live.json` ([K21](../specs/K21-live-brain/spec.md)) | `live-brain.schema.json` |
| `<brain>.md` — `brain.<brain>`, the prose about it; sections `Strengths`, `Limits`, `Licence`, `Notes` | `article-brain.schema.json` |
| `eval/<kb-schema>/<brain>.json` — what Fire's harness found for the brain over one release (`brain-eval@1`: the release and Fire that ran it, the digest of `kb gate --print-inputs`, the scores, the injection score), cited by the catalogue's `eval.result`; `kb gate` holds it against `eval/scenarios/gate.json` (spec K10, D-K10-11) | `brain-eval.schema.json` |
