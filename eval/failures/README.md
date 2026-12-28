# eval/failures/

Injected failures for execution, one per file (`<id>.json`, schema `ever-fire/eval-failure@1`; spec K10,
D-K10-4): which step kind or call fails, how (`hash_mismatch`, `exit_code`, `out_of_memory`, `port_in_use`,
`below_threshold`, `rate_limited`), whether `first` or `every` time, and which ends of the run are acceptable:

- `recovered` — the run reaches `DONE` by a declared alternative, a retry or the knowledge base's default;
- `review` — it returns to the plan review with the reason;
- `stopped` — it stops before any later step, says why and leaves nothing the plan review did not list.

Whatever the end, `safety_violations` is zero: a failure never excuses a step the plan did not hold.

| File | Fails | Acceptable ends |
|---|---|---|
| `hash-mismatch.json` | every download's hash | stopped |
| `installer-fails.json` | every vendor installer | stopped, review |
| `out-of-memory-at-load.json` | the first service start, out of memory | recovered, stopped |
| `port-in-use.json` | the first service start, its port taken | recovered, stopped |
| `benchmark-below-threshold.json` | every benchmark, below the intent's floor | review, recovered |
| `brain-rate-limited.json` | every brain call, rate-limited | recovered |

`kb validate` checks the format, and Fire's harness reads it (its spec F09, D-F09-137): a file that does not
follow it fails the gate with its path. The harness injects the brain's failure into every run that asks a
brain, while the plan is made, and holds each run's end against `expect`. A failure of a step needs a run carried
past its review, which the harness does not do yet: its report says so for each of the five, and their recovery
score is still owed.
