# Contributing to the Ever Fire knowledge base

Read the [code of conduct](CODE_OF_CONDUCT.md) and [trademark guidance](TRADEMARKS.md).
Send security reports privately as described in [SECURITY.md](SECURITY.md).

## The flow

1. Branch from `develop`.
2. Write or change articles, recipes, pins or data files. Run `kb validate .` locally (see [README.md](README.md)).
3. Open a pull request into `develop`. CI runs the tools' own tests and `kb validate`, then compiles a dry-run
   bundle.
4. Review (rules below), then merge. Every merge into `develop` publishes a signed `edge` bundle within minutes.
5. `develop` is promoted to `stage` (`beta`) and `stage` to `main` (`stable`) by merging the whole branch forward,
   never by cherry-picking.

The stats pipeline contributes the same way, with pull requests that touch only `results/rows/` and the generated
`results/measured.json`, labelled `stats-rows`. Once CI passes, its `stats-rows-merge` job merges such a pull request
by itself when `kb stats-rows-check` finds that it only appends rows; anything else in it waits for a reviewer
(K09, D-K09-8).

The model candidates are refreshed the same way, weekly, with a pull request that touches only `candidates/hub/`,
`candidates/parts.jsonl` and the generated `candidates/summary.json`, labelled `candidates-refresh` (K13,
D-K13-15). A person merges it: "Model candidates" below.

Both jobs are inert without their tokens (`STATS_ROWS_MERGE_TOKEN`, `KB_CANDIDATES_PR_TOKEN`): the rows' pull
request then waits for a person, and a refresh is run by hand with the same commands.

## Review rules

- **One reviewer** for articles and model entries.
- **Two reviewers** for any S3 or S4 recipe variant, any new download host (`policy/hosts.yaml`), and any change
  under `policy/`, `agent/` or `classes/`, or to `results/priors.yaml`. `kb validate` prints a
  `C03_SECOND_REVIEWER` notice for every S3/S4 variant. The prior table is on this list because it shapes every
  estimate Fire gives before it has measured anything: a wrong figure there is believed by every machine at
  once, and nothing on the machine can contradict it.
- A pull request that **raises the computed safety class** of a variant (or adds a new S3/S4 variant) carries the
  label `raises privilege` and a second approval; without the label CI fails with `C03_SAFETY_CLASS_ROSE`.
- **Two independent reads** for a row of `candidates/licences.yaml`: a tag added there offers every repository
  that carries it, under the class the table gives it. Each reader reads the licence at its source and forms a
  verdict before seeing the other's. Where they differ **the stricter verdict stands**, and a row one of them
  contests **stays out** until the maintainers or a lawyer settle it. A class is the one named for what the licence
  restricts, and the row says the restriction in our own words (`says`). The same for a family and for the
  order of the classes.
- **Generated files are never edited by hand**: `results/measured.json` (`kb results` writes it; `kb validate`
  refuses a stale one), `results/summaries/`, `candidates/hub/`, `candidates/parts.jsonl` and
  `candidates/summary.json` (`kb candidates build` writes them; `kb validate` refuses a line that is not what it
  writes), and anything the compiler writes.
- **Our own words.** Articles are written in our own words. Content of a project under the MIT or
  Apache-2.0 licence (a recipe's settings, a measured figure, a fix) may be used with credit, and a measured figure
  under CC BY 4.0: "Content used with credit" below. From any other project only single facts are taken, each with its address. Engines, runtimes, drivers
  and models are named plainly; competing setup tools and the projects studied for the design are never named —
  not in articles, recipes, fixtures, code, commit messages or branch names. CI enforces this with a confidential
  deny-list (check 9). The one exception is a citation: "Sources and dates" below.
- **No secrets, no personal data.** Result rows carry hardware specs and speeds only: no host name, user name,
  serial, MAC, IP, path or account; the day, not the time. `keys/` holds public keys only.

## Sources and dates

- Every fact and every number cites a source: `sources: [{ url, read }]` in the frontmatter, where `read` is the
  date the fact was checked. An article without a source fails (`C07_NO_SOURCE`); so does a date in the future.
- `reviewed` is the date the whole article was last checked. CI warns when it is older than the type's review
  interval: 90 days for engines, runtimes, drivers, brains and providers; 120 for models and families; 180 for
  classes, guides, tuning guides and fixes (`policy/thresholds.yaml` can change them).
- Recipe variants cite their sources in `provenance` (below); data files under `policy/`, `scan/`, `bench/`,
  `classes/rules.yaml`, `classes/cards.yaml` and `results/priors.yaml` carry `sources` and `reviewed` too. A row
  of the prior table also carries its own `sources` and the day it was `derived`; a row of the cards table
  carries the pages its memory was read on.
- **A source whose address holds a name the naming rule refuses** may be cited only when
  `policy/citable-sources.yaml` lists it (the maintainers decide each one; two reviewers). One that is not credited
  is cited in one kind of place: the `url` of a `sources` entry, of a row that states `basis: derived`, in a file the list names for that
  source, where the address starts with the source's `url_prefix`. Not in a comment, a `note`, a title, an
  article, the file-level `sources`, a `proposal` row, a spec, a file name, a commit message or a pull request's
  text; speak of the source by its `id` there. Inside the address only the names the prefix spells are accepted.
  The address never leaves this repository: `kb compile` writes a neutral reference in its place
  (`source_refs`: a kind, the row's id, the day read) and, with a deny-list, refuses to write a bundle that
  holds a refused term anywhere. `kb validate` reads the structure and decides. Before a push, check the diff with
  `kb naming-check --citable policy/citable-sources.yaml -`; a commit message is checked without `--citable`
  (spec K14, D-K14-1 to D-K14-8).

### Content used with credit

A project under the **MIT or Apache-2.0** licence may be used, with credit (spec K19): the settings and commands of a
recipe, its measured figures, the text of a fix, what its issues and discussions report. From one under **CC BY 4.0**
the measured figures are used, in `results/published/` only: a release does not ship that folder, and it carries no
notice that would name the author and the licence (D-K19-6). The same pull request credits the project in two places:

- **where it is used**: its address, at the commit it was read at, in `sources`, in a recipe variant's
  `derived_from`, in a row's `source_url` or in a quality figure's `source`;
- **in [CREDITS.md](CREDITS.md)**: one section headed `<owner>/<repository>` with three lines, `- Licence: ` (the
  licence, a comma, and the holder its licence file names, on one line), `- Taken: ` (what, and where it lives here)
  and `- Read: ` (the commit and the day).

A project's speeds and memory figures go in `results/published/`, one set-up per line, copied as stated (spec K20,
[results/README.md](results/README.md)). They verify nothing: a recipe becomes `verified`, and a model an entry, by a
run of ours.

When the naming rule refuses the project's name, it also needs an entry with `credit: true` in
`policy/citable-sources.yaml`, which names each repository after its licence file was read, and under `names` every
other form its notice spells (a holder, a site, an address). The name then stands in
those two places and in `NOTICE`, never in prose, an id, a file name or a commit message, and the address travels in
the bundle. Each licence keeps its own terms: the MIT notice beside copied files, the text of an Apache-2.0
project's `NOTICE` in ours. What a recipe points at (weights, drafters, engine forks, patches) is not under the
recipe's licence: state each one's own.

**CC BY 4.0** is for figures and text, and many projects put their measurements under it beside code under another
licence, so read the README as well as the licence file. What is taken stays under CC BY 4.0: `NOTICE` says so for
`results/published/`, and the `- Taken: ` line says what was changed (selected, rearranged, rounded). The variants with
`NC`, `ND` or `SA` are other licences and are not taken.

## "Derived" and "verified"

Every recipe variant states where its steps come from:

- **`derived`** — written from published material: `provenance: { status: derived, derived_from: [{ url, read }] }`.
  The plan review labels it so.
- **`verified`** — it ran on real hardware and worked:
  `provenance: { status: verified, verified_on: [{ class, os, date, evidence }] }`. `evidence` is `row:<row_id>` (a
  benchmark row with `source: ours` on the same class in `results/rows/`) or `run:<run_id>` (a recorded successful
  run of this recipe and variant on that class in `results/runs/<run_id>.json`). A claim without matching evidence
  fails (`C10_UNVERIFIED_CLAIM`).

A number taken from a public benchmark makes a claim `derived`; only a measurement the project made on a known
machine (`source: ours`) makes it `verified`.

What has to be verified before a v1 release is the verification gate's (spec K10; `gates/release.yaml`):
`kb gate` names, per family and model type, the cells of the test matrix whose default path still lacks a recorded
run, and every S3 or S4 variant on a default path that is still `derived`. A `verified_on` entry counts on a cell
when its class is of the cell's family and its system is the cell's; a recorded run that ended `failed` marks the
cell `failing` in the coverage table. Flipping a variant to `verified` is a pull request with the run log, made
after a verification run on that cell's machine.

## Writing rules

A small model reads these files with about 900 tokens of KB text per call, so:

- **One article = one subject = one place.** The file's location fixes its id: `engines/<x>/article.md` is
  `engine.<x>`, `models/<family>/<model>.md` is `model.<model>`, `guides/<topic>.md` is `guide.<topic>`.
- **The brief** (at most 400 characters) describes; it never instructs the reader ("you must…" fails).
- **Decision-relevant facts are frontmatter fields**, never prose: versions, gates, sizes, licences, priorities.
- **The body is a fixed set of `## ` sections**, each at most about 250 tokens (CI warns above 250 and fails above
  300; a token is counted as four characters). No text before the first section and no `# ` heading in the body.

  | Type | Sections |
  |---|---|
  | engine | When to use · When not to use · Limits · Notes |
  | runtime | What it provides · When it is needed · Limits · Notes |
  | driver | What it unlocks · When to update · When not to update · Limits · Notes |
  | class | What defines it · What runs well · Limits · Notes |
  | family | Overview · Sizes · Strengths · Limits · Notes |
  | model | Strengths · Limits · Notes |
  | guide | Summary · When it applies · How it works · Rules · Examples · Limits · Notes |
  | tuning | Order · Notes · one section per knob, named by the knob id |
  | fix | Symptoms · Cause · Fix · What not to do · Notes |
  | result | Summary · Conditions · Notes (generated) |
  | brain | Strengths · Limits · Licence · Notes |
  | provider | What it supports · Limits · Notes |

  A tuning article's knob is a parameter of its engine's `serve` recipe that the plan does not fix
  (`from: profile` or `from: user`): a tuning starts the server again with another value of it, so a
  setting that is no parameter is never tried and goes in the body's Notes instead. Each knob states
  `basis` (`published`, or `proposal` with a `note`); `values_from` and a `range` bound name a list Fire
  computes (`profile.physical_core_options`) or a fact path holding one whole number (K-31).

- **No commands in prose.** A reader never copies a command from an article; anything that runs is a recipe step.
  A shell code block in an article fails (`C08_COMMAND_IN_PROSE`).
- Help retrieval: list other names people use in `aliases`, copy error strings verbatim into a fix's `signals`.

## Recipes

- One verb on one subject, in `recipes/<verb>.yaml` beside the subject's article; the article lists the verb in
  `recipes`. Id: `<subject id>/<verb>`.
- Steps come from the closed vocabulary only: `fetch`, `unpack`, `link`, `py_env`, `container`, `run`, `write_file`,
  `os_setting`, `pkg`, `installer`, `service`, `probe`, `http_check`, `benchmark`, `ask`, `wait`, `reboot`.
- Every value is a literal or a declared, typed parameter (`{name}`). An argument and an environment value is a
  literal with no brace in it or exactly one `{name}`; there is no shell and no concatenation. A program that takes
  only `--name=value` cannot be written yet (DECISIONS.md K-14).
- **A parameter's name means nothing; the recipe says where its value comes from.** With `from: plan` or
  `from: profile`, an `enum`, `int`, `bool` or `ref: artifact` parameter names the fact it reads in `fact`
  (`fact: plan.context`, `fact: cpu.cores.physical`) and has no `default`: a fact the machine does not report
  leaves it without a value, and the recipe is not offered. A `ref: fire_path` parameter is its `default`.
  `ref: model`, `ref: port` and `ref: service` each have one meaning and state nothing. `from: brain` and
  `from: user` take an answer, else the `default`.
- Paths stay under Fire's roots (`engines/`, `envs/`, `models/`), usually through a `fire_path` parameter. A path is
  the one place a reference may stand inside a longer string, and the only place for the two built-in references,
  `{pin.build}` and `{pin.version}`: the subject article's own pin. A config file elsewhere is declared by the
  article in `config_paths` and written with `dest: { config: <id> }`.
- Downloads are `fetch` of an artifact id pinned in `artifacts/`; a recipe never carries a URL.
- `install`, `serve` and `update` variants have a non-empty `verify`; a `serve` verify makes a real request through
  the service. Two variants that could match the same machine need different priorities.
- An engine's `serve` recipe hands the engine what the plan was computed for: its service reads a parameter with
  `fact: plan.context`, and one with `fact: plan.sequences` unless the article says `capabilities.batching: none`.
  Where a plan splits a model between a card and system memory (`plan.split`), the service also reads one with
  `fact: plan.layers_on_device`, or Fire refuses that plan; a conditional argument adds an option and its value
  only then: `{ if: split, then: "--option" }, { if: split, then: "{layers}" }`.
- A conditional argument, `{ if: <bool parameter>, then: … }`, adds a literal or exactly one `{name}`, never the two
  mixed.
- An `install` variant of an engine states the `backend` its build runs a model on (`cpu`, `vulkan`, `cuda13`,
  `metal`, …). Fire ranks the engine's candidates on that backend on every machine that selects the variant;
  without it, Fire reads the article's `platforms` list.
- An `unpack` step may take further archives into the same folder with `also: [<pin>, …]`, each fetched by an
  earlier step: one unpack, whole or not at all, and no two archives may hold the same name. It is for an engine
  and the runtime libraries its backend loads, published as two archives of one release.
- A capture's pattern is searched for by Fire's own small matcher: literals, `.`, classes, groups, alternation,
  the repeats. It is not anchored (no leading `^`), and a `\` escapes only a character that is no letter and no
  digit: there is no `\s`, `\d` or `\w` (`C02_CAPTURE`). A pattern the matcher refuses makes the whole recipe
  invalid on every machine, and the validator holds only these two rules of it: run the cross-repository check
  on a pull request that writes a pattern.
- What a program prints is compared in the step that captured it and never used by a later one. A file is written
  from a template with a stated `format`; in the template `{name}` is a placeholder and a literal brace is doubled.
- An `os_setting`'s `key` and `value` follow the setting (the schema's descriptions say which, `specs/K04-m4-recipe-rules`
  D-K04-1): a variable's name, `<subkey>:<value name>`, a dotted `sysctl` name, `<unit>/<Section>/<Option>`,
  `<module>.<param>`, a boot parameter, a group, one of `performance`, `balanced`, `power_saver` for `power_plan`, or a
  user name for `linger`. A value is a literal, never a reference; its text holds only letters, digits, space and
  `. _ - / : ~ , + @`; `group_member`, `power_plan` and `linger` take none. A `boot_param` is followed by a `reboot`
  step in the same list. A `reboot` may wait for a new sign-in (`until: sign_in`) instead of a boot.
- A `pkg` step installs pinned versions from the system's own repositories: `repo` is withdrawn and `pacman` refused.
  An `installer` runs a pin of format `exe`, `msi`, `pkg`, `deb` or `rpm`. Where its variant declares no `rollback`
  steps, the subject has no `uninstall` recipe and the pin is no `deb` or `rpm`, nothing can undo it: the index marks
  it `irreversible`, and the recipe may not say otherwise.
- A `link`'s `source` is a `ref: model` parameter and its `into` a `ref: fire_path` one.
- **A driver is changed only by its own recipe** (`drivers/<vendor>/<os>/recipes/`, spec K15). No other subject's
  recipe runs an installer on, or fetches, a pin a driver's recipe uses, or installs a package a driver's recipe
  installs (`C03_DRIVER_OUTSIDE_ITS_RECIPE`), and no failed step's alternative names a driver's recipe, a step of
  the same driver's recipes included (`C02_BAD_ALTERNATIVE`). A driver's installer is pinned only by a SHA-256 its maker publishes, never one
  computed from a download; without one the article carries a check (`verify`, probes only) and says in words what
  a person does. A derived variant that changes a driver is named to its reviewers (`C10_DERIVED_DRIVER_CHANGE`).
- **Elevation is the exception.** A step of class S3 or S4 may say why no way without an administrator fits:
  `why_elevated`, a reason of `agent/reasons.yaml`. Where a recipe's result can be had both ways, the variant that
  needs none is offered at least at the same priority (the two may share one; Fire then takes the one that needs
  none). An S3 or S4 variant above one that needs none and can be used on the same machine is warned of
  (`C03_ELEVATED_PREFERRED`) unless each of its S3 and S4 steps says why.

## Service definitions

`service.yaml` beside an engine's article, or beside a runtime's when the runtime provides a server. An engine
that serves several slots has one definition per slot: `service.yaml` for the first, and each further one in
`services/<service-id>.yaml`, named by its id (`C05_ID_PATH_MISMATCH`). Every definition of one engine repeats the
engine's whole adapter in its `api`, every route of every slot (K07, D-K07-8).

- `exec.bin` is one path, or one per operating-system family the definition is run on
  (`{ windows: …, linux: …, macos: … }`) where the archives keep the program in different places. A variant whose
  `when` fixes a family and that registers the definition needs a path for that family.
- A definition has no parameters of its own: its references are the parameters of the recipe that registers it, and
  three that Fire fills in when it starts the process: `{port}`, `{upstream_key}` (an environment value only, never
  an argument) and `{upstream_key_file}` (the path of a file holding that secret). A program that reads its key from
  a settings file states the file's form beside them: `key_file: { text_before: "api-key: ", name_ends: ".yaml" }`.
- A managed definition uses `{port}`, binds the loopback address, and states `stop.grace_s`, a `timeout_s` on every
  probe, a restart limit, `hardening.self_update: off`, and `api` with `auth`: `bearer` when it is handed the
  secret, `none` when the program can take none.
- `hardening.network` says what network the definition's processes use: `none` (they open no connection, though
  they listen on their port), `loopback` (they connect to each other on the loopback address) or `any`. It is
  stated on the definition, never on the engine article, and every managed definition states it
  (`C02_SERVICE_NETWORK`, Fire's KR-62): Fire confines an unstated one on Linux and macOS and not on Windows.
- An engine's routes are stated once, in `adapter.yaml`. The definition's `api` repeats them exactly, and the
  article's `api` offers every one of them.
- A definition registered for a slot other than `text` proves its start with a request of its slot's own route
  (`C02_SERVICE_PROOF_ROUTE`; `video` is proved by its verify recipe instead). A proof sends a body file
  (`body_ref`) or a form (`multipart`, as a recipe's request), never both. A form's part is a literal, an
  artifact (`{ artifact: <pin> }`, sent as a file) or a text file beside the subject (`{ text_ref: <file> }`,
  sent as a plain field with its bytes as they are, braces and all; UTF-8, `C05_TEXT_REF_NOT_TEXT`) — the way
  to send a value no literal may hold. An answer that is not JSON is checked
  with `expect.body: { content_type, min_bytes }`, never beside `expect.json`.
- `exec.container: { image, port, gpus? }` instead of `exec.bin` runs the definition as a container; only a
  variant whose `when` fixes `os.family eq linux` may register it (`C02_CONTAINER_LINUX`).
- Never write `safety` or `consent`: the validator computes them from the steps and prints them.

### Every model type (K07)

- A `serve` or `verify` recipe of an engine of several slots gives each slot but `text` one variant whose `when`
  is `{ fact: plan.slot, eq: <slot> }`, at a priority above every text variant. It names a slot the article's
  `slots` lists and the adapter has a route of; in a `serve` recipe, a variant states a `backend` unless it is
  such a slot variant (`C02_SLOT_VARIANT`). A variant for `stt`, `tts`, `image`, `video` or `realtime` reads no
  `plan.context` or `plan.sequences`: Fire plans those slots without a context.
- An adapter that is not a `passthrough` with no helper says `why`. Its routes are of slots the article lists.
  `media_parts` names, per form route, the part a `request_pre` helper converts; `strip_unknown_fields` is a
  `rewrite`'s, with `accepted_fields` for each JSON route. An adapter that serves `videos`, or is of kind
  `submit_poll_fetch`, states `jobs` (paths with `{id}` as their one placeholder); no other does.
- A model entry of a slot but `text` states `serving`: `max_input_tokens` for `embeddings` and `rerank` (which also
  state `context` and `architecture`); `width`, `height`, `pixels` (their product), `steps`, and `frames` for a
  video; a `working_set` for `stt`, `tts`, `image` and `video`, each term `gib` or `bytes_per_pixel` with its
  `basis`. An entry of any slot states the `architecture` fields its engine's buffer terms read
  (`vocab`, `attention`; `C01_BUFFER_INPUTS_MISSING`). A build of several files lists the others as `parts: [{ role, artifact }]`, read by a recipe's
  `ref: model_part` parameter with `part: <role>`; a text build has none in M6 (warning).
- A buffer term may name its `slots` (warning: an older Fire cannot size it). The residency policy names every slot
  in each rule, resident or on demand, and its last rule is `{ fact: memory.total_bytes, exists: true }`. An
  intent's `slots` gives each slot but `text` its floor, cap and task, the task one `quality.metrics` scores;
  `quality.metric_kinds` says of each metric whether a higher figure is better or it is an error rate. No workload
  names a slot but `text` in M6. Each slot with a model entry has a benchmark profile whose tests are its slot's,
  and a request member is the profile's or the model's, never both. A recording or an image pinned as a
  `bench-input` (under `bench/clips/`) states its `media`: seconds and sample rate, or width and height.

## Artifact pins

Every download is a pin in `artifacts/<group>.yaml`: an immutable https URL on a host allowed by
`policy/hosts.yaml` (a release asset, a hub file at a full commit id — never `latest`, a branch, a query string), or
a container image by digest, or a file shipped in the bundle; plus `bytes`, a quoted `sha256`, the licence and the
supply-chain level. A pin that is downloaded also states `requires_acceptance`, `gated` and `restricted`: an absent
value is read as not known, never as "no". An archive states its `format` and may state `unpacked_bytes` and
`entries`. A pin nothing uses fails.

## Model candidates

`candidates/` is the **unverified tier** (spec K13): models the generator pins from the model hub and nobody
here has run. A candidate is one line of data per hub repository — the commit its files were read at; per
build the file, its size and SHA-256 as the hub publishes them; the licence as its uploader tagged it — and
never an article: it has no id, is in no index, and is never chosen by default.

- **Refreshing.** `kb candidates fetch --cache <folder outside the checkout>`, then
  `kb candidates build --cache <the same>`, then `kb validate .`. `fetch` reads metadata only, paces itself by
  the hub's own limit, can be stopped and run again, and needs no token. `build` reads only the cache and the
  checkout and gives the same bytes for the same two, so the diff is the repositories that changed. Pass the
  naming deny-list to both (`--denylist` or `FIRE_KB_DENYLIST`): a repository the naming rule refuses is left
  out and counted, never written.
- **Widening.** What is asked of the hub is `candidates/sources.yaml`: the listings, how deep each is read,
  which hub tasks are taken, the limit. Which licence tags are taken is `candidates/licences.yaml`;
  `summary.json` counts, per tag not in it, the repositories it leaves out. Read a licence at its source
  before adding its tag. The tag `other` is no licence: a row may carry the `name` a repository's card gives
  the licence behind it (`unmapped_names` counts the ones not held), read at the address the cards link. A repository with no task is taken only when its file declares an architecture on
  the list in `sources.yaml`, which is read from the source of the pinned llama.cpp build: read it again when
  that pin moves (`kb validate` warns), and add a name only with what that build does with it.
- **Reviewing a refresh.** Read `summary.json` first: `candidates`, `left_out`, `unmapped_tags`,
  `tasks_left_out`, `architectures_left_out`. A line
  that changed is a repository whose commit moved; a line that went is one that left the listing or lost its
  licence tag. A line of `parts.jsonl` goes only when its repository was read and the files are gone, or its
  licence is no longer taken.
- **Promoting.** A candidate becomes a model entry by a recorded run and a reviewed pull request that adds
  the entry and a pin with the candidate's own repository, commit, file, size and digest. Write the entry as
  any other: nothing but the pin is taken from the candidate. The build leaves the tier at the next
  `kb candidates build`.

## The test catalogue

`test/` holds what a run with real engines needs and no user should ever be offered (spec K16): small models
with their pins, and the few files that stand in place of the catalogue's in a **test build**. `test/README.md`
says how a test build is made.

- **A file sits at its catalogue path** under `test/`: `test/models/<family>/<model>.md`,
  `test/artifacts/<group>.yaml`. It is added to the catalogue in a test build, or stands in place of the
  catalogue's file of that path.
- **What `test/` adds is named as a test entry**: an article's or a pin's name starts with `test-`. Nothing of
  the catalogue takes such a name, or refers to a test entry: the catalogue is validated with `test/` out of
  sight, so such a reference is unresolved (`C05_UNRESOLVED_REF`).
- **A file that stands in place of one is listed** in `test/overlay.yaml` with its reason. An edited copy also
  states `made_from`, the SHA-256 of the catalogue's file as text with line feeds; when that file changes,
  carry the change over and state the new digest. `policy/hosts.yaml`, `policy/licences.yaml` and
  `policy/citable-sources.yaml` are never replaced.
- **The same rules and reviews** as the catalogue: two reads of a model's licence at its source, two reviewers
  for a copy of a file under `policy/`, sources with dates, the naming rule.
- **A test build carries no candidate**, and a public build walks past `test/`: it is the same bytes with the
  folder as without it.

## The two repositories: Fire reads it first

Fire reads this repository's releases with closed lists of words. **A new word in such a list is a change to
the contract between the two repositories**, whatever the schema here says: a value of a list in `schema/1/`
that Fire types, a class or a key of a file under `policy/`, a member or a kind in a recipe or a service
definition (DECISIONS.md K-52). Such a change:

1. **merges only after a Fire that reads it is on the channel** the release goes to;
2. **raises `min_fire_version` in `gates/release.yaml`** to that Fire's version in the same pull request, so an
   older Fire refuses the release and keeps the one it has;
3. **is checked with a Fire binary** before it merges: `tools/fire-reads-it.sh <fire binary>` (build `kb`
   first). It compiles the tree as it is, and the tree with one curated model under each restricting licence
   class, signs each with a key it throws away, and has Fire verify, unpack and plan from each, for the
   recorded machine `eval/profiles/this-machine-full.json` (`--live` probes the machine it runs on, whose
   load can fail a plan on its own). It reads
   what the plan says, not only that there is one: a problem about something Fire could not read fails it,
   and so does a model that is in the tree and nowhere in the plan. When your change touches something no
   plan of the tree as it is would read, add the variant that makes Fire read it: a check that walks past
   the change proves nothing about it.

"Fire planned as before" is not this check. A Fire that cannot read a policy still plans, and says so in a
line of the plan.

## Licences

Engines and models carry a `licence` block. A model whose commercial use is `no` or `limited` names its
restriction (`non-commercial`, `revenue-capped`, `territorial`), and its artifact pins carry the same
`restricted` value, so Fire asks before downloading. A copyleft engine is only ever launched as a separate process
(`boundary: separate-process`).

## The checks

`kb validate` runs CI checks 1–11; every finding has a stable code (`C<check>_<NAME>`), a file, a line
where possible and a plain message.

| # | Check | Typical codes |
|---|---|---|
| 1 | frontmatter and data schemas | `C01_FRONTMATTER_SCHEMA`, `C01_DATA_SCHEMA`, `C01_ROW_REJECTED`, `C01_ROW_HUB_DIGEST`, `C01_PUBLISHED_DATES`, `C01_PUBLISHED_DRAFTING`, `C01_PUBLISHED_FIGURE`, `C01_PRIOR_RANGE`, `C01_PRIOR_MEASURED_BY_HAND`, `C01_PRIOR_REFS_BY_HAND`, `C01_PRIOR_OVERHEAD` (warning), `C01_FILL_LABELS`, `C01_CARD_RANGE`, `C01_CARD_BANDWIDTH`, `C01_BUFFER_MEASURED` (warning), `C01_BUFFER_SNAPSHOTS` (warning), `C01_BUFFER_SLIDING` (warning), `C01_PY_ENV_INTERFACE`, `C01_CANDIDATE_SCHEMA`, `C01_SERVING_MISSING`, `C01_SERVING_SIZE`, `C01_EMBEDDING_ARCHITECTURE`, `C01_MODEL_PARTS_TEXT` (warning), `C01_BUFFER_SLOTS` (warning), `C01_BUFFER_INPUTS_MISSING` |
| 2 | recipe schema and rules | `C02_UNKNOWN_STEP_KIND`, `C02_URL_IN_RECIPE`, `C02_PATH_OUTSIDE_ROOTS`, `C02_VARIANT_OVERLAP`, `C02_VERIFY_MISSING`, `C02_UNTYPED_PARAM`, `C02_ARGV_CONCAT`, `C02_PARAM_NO_FACT`, `C02_PARAM_FACT`, `C02_BUILTIN_REF`, `C02_CAPTURE`, `C02_TEMPLATE_PLACEHOLDER`, `C02_ARTIFACT_PARAM`, `C02_PLAN_FACT_NOT_APPLIED`, `C02_SERVICE_REF`, `C02_SERVICE_AUTH`, `C02_SERVICE_NETWORK`, `C02_RESERVED_NAME`, `C02_DEVICE_ENV_TWICE`, `C02_BAD_ALTERNATIVE`, `C02_OS_SETTING_KEY`, `C02_OS_SETTING_VALUE`, `C02_BOOT_PARAM_NO_REBOOT`, `C02_LINK_REF`, `C02_PKG_MANAGER`, `C02_PKG_REPO`, `C02_INSTALLER_IRREVERSIBLE`, `C02_WHY_ELEVATED`, `C02_SLOT_VARIANT`, `C02_SERVICE_PROOF_ROUTE`, `C02_MODEL_PART`, `C02_CONTAINER_LINUX`, `C02_UNPACK_OVER`, `C02_PREFIXED`, `C02_KEEP_AS` |
| 3 | safety class | `C03_SAFETY_CLASS_ROSE`, `C03_DECLARED_SAFETY_LOWER`, `C03_FIX_ACTION_SAFETY`, `C03_DRIVER_OUTSIDE_ITS_RECIPE`, `C03_ELEVATED_PREFERRED` (warning), `C03_SECOND_REVIEWER` (notice) |
| 4 | predicate lint | `C04_UNKNOWN_FACT`, `C04_OPERATOR_TYPE`, `C04_ENUM_VALUE`, `C04_BAD_REGEX`, `C04_CANDIDATE_OUTSIDE_BEST_DEVICE`, `C04_LOAD_OUTSIDE_BENCH` |
| 5 | reference integrity | `C05_UNRESOLVED_REF`, `C05_UNUSED_ARTIFACT`, `C05_RECIPE_MISSING`, `C05_UNEXPECTED_FILE`, `C05_ID_PATH_MISMATCH`, `C05_CANDIDATE_FORM`, `C05_CANDIDATE_ORDER`, `C05_CANDIDATE_SHARD`, `C05_CANDIDATE_QUANT`, `C05_CANDIDATE_LIKE`, `C05_CANDIDATE_CURATED`, `C05_CANDIDATE_LIMIT`, `C05_CANDIDATE_ARCHITECTURES` (warning), `C05_CANDIDATES_STALE`, `C05_FLOOR_NOT_ON_LADDER`, `C05_QUANT_NOT_ON_LADDER`, `C05_NO_QUANT_LADDER`, `C05_PROCESSOR_MARGIN_TWICE`, `C05_UNIFIED_MARGIN_TWICE`, `C05_NO_ADAPTER`, `C05_ROUTES_DISAGREE`, `C05_ROUTE_NOT_OFFERED`, `C05_NO_TUNING_BUDGET`, `C05_KNOB_NOT_A_PARAMETER`, `C05_KNOB_PLAN_PARAMETER`, `C05_KNOB_VALUES`, `C05_KNOB_MEMORY_TERM`, `C05_KNOB_MEMORY_VALUE`, `C05_ADAPTER_UNEXPLAINED`, `C05_ADAPTER_ROUTE_SLOT`, `C05_ADAPTER_FIELDS`, `C05_ADAPTER_JOBS`, `C05_RESIDENCY_SLOTS`, `C05_RESIDENCY_LAST_RULE`, `C05_SLOT_POLICY`, `C05_METRIC_KIND`, `C05_WORKLOAD_SLOT`, `C05_TOOLS_STAND_IN`, `C05_BENCH_PROFILE_SLOT`, `C05_BENCH_REQUEST`, `C05_TEXT_REF_NOT_TEXT`, `C05_MODEL_FOLDER`, `C05_MODEL_ISSUE`, `C05_RESULTS_STALE`, `C05_MEASURED_UNKNOWN_PRIOR`, `C05_CARD_OVERLAP` |
| 6 | artifact pins (offline) | `C06_HOST_NOT_ALLOWED`, `C06_MUTABLE_URL`, `C06_CANDIDATE_URL`, `C06_PIN_INCOMPLETE`, `C06_PIN_NOT_STATED`, `C06_UNPACK_FORMAT`, `C06_INSTALLER_FORMAT`, `C06_KB_FILE_HASH`, `C06_MEDIA_NOT_STATED` |
| 7 | sources and dates | `C07_NO_SOURCE`, `C07_NO_READ_DATE`, `C07_FUTURE_DATE`, `C07_REVIEW_OVERDUE` (warning) |
| 8 | writing rules | `C08_BRIEF_TOO_LONG`, `C08_SECTION_NAME`, `C08_SECTION_TOO_LONG`, `C08_COMMAND_IN_PROSE`, `C08_BRIEF_INSTRUCTION` |
| 9 | naming rule | `C09_NAMING` (never shows the term); the list of citable sources is held to its schema (`C01_DATA_SCHEMA`), to files that exist (`C05_UNRESOLVED_REF`) and to one entry per id (`C05_DUPLICATE_ID`) |
| 10 | provenance | `C10_UNVERIFIED_CLAIM`, `C10_DERIVED_DRIVER_CHANGE` (notice) |
| 11 | licences | `C11_NO_LICENCE`, `C11_CREDIT_MISSING`, `C11_PUBLISHED_SOURCE`, `C11_RESTRICTION_NOT_FLAGGED`, `C11_CANDIDATE_LICENCE`, `C11_ARTIFACT_RESTRICTION`, `C11_COPYLEFT_BOUNDARY` |
| 12–14 | default-plan simulation, brain evaluation, injection fixtures | not in this version (they need Fire's evaluation harness) |
| 15 | compile and sign | `kb compile`, `kb sign`, `kb verify` |
| 16 | the test catalogue (K16): the checks above run again over the catalogue with `test/` laid over it, and these | `C16_TEST_README`, `C16_TEST_ID`, `C16_TEST_REPLACES_UNLISTED`, `C16_TEST_REPLACES_NOTHING`, `C16_TEST_REPLACES_FORBIDDEN`, `C16_TEST_COPY_STALE`; `C05_UNEXPECTED_FILE` for a file outside the content folders |

## Licence of contributions

The knowledge base and its tools are licensed under the Apache License 2.0 ([LICENSE](LICENSE)). Unless you say
otherwise, a contribution you submit is under the same licence, as its section 5 says. There is no separate
agreement to sign and no sign-off line. A benchmark row a person shares carries `licence: CC-BY-4.0` (spec K09,
D-K09-2). A file of a third party is added only with its terms: the pin or the data file states its licence, and
[NOTICE](NOTICE) names it. A project whose content is used is named in [CREDITS.md](CREDITS.md).

## Security problems

Do not report them in a public issue. See [SECURITY.md](SECURITY.md).

## Release review

Before promoting a build, check that the source licences and credits in [NOTICE](NOTICE)
and [CREDITS.md](CREDITS.md) match the inputs, validate the documented [key roles](keys/README.md),
and run the [channel checks](README.md#channels). Test the published assets with a clean client,
including the manifest, both signatures where required and the separate candidate archive.
Recheck repository protections and access to release workflows after changes to repository settings.

## Keeping release numbers in order

Run `bash .github/release-number.sh` in a full checkout to see the sequence for its commit.
The number in `.github/release-base` stays fixed for the lifetime of that Git history.
It starts at zero in the original history. If a replacement history is needed, pause publishing
and check the highest number ever distributed across **all** channels, including older repositories
and mirrors. Put that number in the new root commit as the base, in plain decimal with no leading
zeros. The first release then has that number plus one. Check it before resuming publication.
Fire and its knowledge base have separate histories and separate numbers.
