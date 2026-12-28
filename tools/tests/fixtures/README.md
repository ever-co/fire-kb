# Test fixtures of the KB tools

**Synthetic data, not KB content.** Every id here (`engine.example`, `model.example-model-1b`, the host
`example.org`, …) is invented for the tests; nothing describes a real engine, model, driver or download.

- `valid/base/` is a small, complete KB tree that validates without errors and compiles into a bundle. It
  touches every file type of the layout: an engine with service, adapter and recipes, a driver, a class, the
  class rules and a table of rated bandwidth per card, a model family and a model, a guide, a tuning guide, a fix, policy files (the intents policy with
  floors and the ladder that orders them among them, and an empty list of citable sources), a scan spec, a benchmark profile and prompt, agent
  questions, reasons and a prompt, a cloud brain, a provider, artifact pins, a result row, a recorded run and a
  prior table with one row of every shape.
- `invalid/<case>/` holds **overlays** on `valid/base/`: the test copies the base to a temporary directory, writes
  the case's files over it, deletes what `expect.yaml` lists under `remove`, validates, and asserts that every
  code under `codes` is reported as an error. `expect.yaml` may also say `base: true` (validate with `--base`
  pointing at the untouched base, for check 3) and `denylist: <file>` (a throw-away naming list in the case
  folder, for check 9). `expect.yaml` and the deny-list are never copied into the tree.
