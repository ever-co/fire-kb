# agent/

What the setup agent says and asks.

| Path | Schema (`schema/1/`) |
|---|---|
| `prompts/<state>.md` — a per-state prompt template; the frontmatter declares its `{{placeholders}}` | `agent-prompt.schema.json` |
| `questions.yaml` — the fixed question set (`question.<slug>`, at most five options each) | `agent-questions.schema.json` |
| `reasons.yaml` — the fixed reason set (`reason.<slug>`) for declined plans and reboots | `agent-reasons.schema.json` |

Changes here need two reviewers.
