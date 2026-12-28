# bench/

Benchmark profiles and their fixed inputs.

| Path | Schema (`schema/1/`) |
|---|---|
| `profiles/<id>.yaml` — `bench.<id>`: slot, inputs, tests, repetitions, warm-up, required conditions | `bench-profile.schema.json` |
| `prompts/` — fixed text inputs, referenced by a profile's `inputs.prompts` | shipped as-is when referenced |
| `clips/` — fixed audio, image or video inputs, pinned as `bench-input` artifacts (`kb_file`), each made by this project | `artifacts.schema.json` |

A profile's `require` says what a run needs of the machine for its rows to count. Fire gives it the `load`
facts and `power.ac_online`, nothing else of the profile; a machine that reports no power supply has no
`power.ac_online`, and every profile counts it as on mains (spec K16, D-K16-13). It may read the profile's facts
and, alone among conditions, the `load` facts: how busy the machine was while the measurement ran
(`load.cpu_other_percent`, `load.memory_available_bytes`). Whether a figure is too busy is a threshold, so it is
stated here and not in Fire.
