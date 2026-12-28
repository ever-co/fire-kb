# K04 — The recipe rules Fire's elevated steps need (M4)

Fire's M4 carries out the steps that need an administrator (`pkg`, `installer`, `os_setting`,
`reboot`) and three more kinds (`link`, `py_env`, `container`). Fire's F04 §11 asks the knowledge
base for thirteen rules, `KR-40` to `KR-52`, so that what a recipe may say is what Fire can carry
out and undo. This spec states them in the schema and the validator. Every one is an optional
property or a validator rule: a recipe that uses none of these steps is valid with them as without,
and its class is the same.

A spec of its own beside K02 (the probe's facts) and K03 (devices, a check, the CUDA build): its
subject, what a recipe may say, is neither's. Decisions are `D-K04-n`, one per request, in the order
of the requests; requests back to Fire are `R-K04-n`. Fire's wording is its F04 §11 (D-F04-80 to
D-F04-92, D-F04-101, D-F04-102, the request list).

## 1. Scope

In: `schema/1/recipe.schema.json`, `article-runtime.schema.json`, `article-engine.schema.json`
(the shared `hardening`), `index-recipes.schema.json`, descriptions in `artifacts.schema.json` and
`agent-reasons.schema.json`; the validator (`tools/src/checks/`), the class table
(`tools/src/safety.rs`) and the compiler's recipe index (`tools/src/compile.rs`); their tests;
`CONTRIBUTING.md`.

Out: Fire's types (they follow §4: R-K04-1); the recipes that use these shapes (the Visual C++
runtime and the Vulkan loader variants D-F04-102 names are spec K06's, D-K06-4 and D-K06-5).

## 2. The decisions

**D-K04-1 — `os_setting`: the key and the value per setting (`KR-40`).** Shape: the rules are written
in the schema's descriptions (`step_os_setting`'s `setting`, `key`, `value`) and enforced by the
validator, never by a pattern per setting, so the schema's shape and Fire's type stay one object.
Codes: `C02_OS_SETTING_KEY`, `C02_OS_SETTING_VALUE`.

| Setting | `key` | `value` |
|---|---|---|
| `user_env`, `launchd_env` | the variable: `[A-Za-z_][A-Za-z0-9_]*` | required: text or a whole number |
| `registry_value` | `<subkey>:<value name>`: one `:`; the subkey below the hive, its parts joined by `\`, no leading, trailing or empty part; a value name | required: a whole number from 0 to 4294967295, a boolean, or text |
| `sysctl` | the dotted name: two or more parts of `[A-Za-z0-9_-]` joined by `.` | required: text or a whole number |
| `systemd_dropin` | `<unit>/<Section>/<Option>`: a unit name of `[A-Za-z0-9:_.@-]` ending in a unit type (`.service`, `.socket`, `.target`, `.mount`, `.automount`, `.swap`, `.timer`, `.path`, `.slice`, `.scope`, `.device`); section and option `[A-Za-z][A-Za-z0-9]*` | required: text, a whole number or a boolean |
| `kernel_module_option` | `<module>.<param>`: `[A-Za-z0-9_-]+` `.` `[A-Za-z0-9_]+` | required: text, a whole number or a boolean |
| `boot_param` | the parameter's name: `[A-Za-z0-9_.-]+` | required: `true` for a flag, or text or a whole number; `false` is refused |
| `group_member` | the group: `[A-Za-z0-9_][A-Za-z0-9_ .-]*`, at most 64 | none: a value is refused |
| `power_plan` | `performance`, `balanced` or `power_saver` | none: a value is refused |
| `linger` | the account, a user name: `[a-z_][a-z0-9_-]*`, at most 32 (D-K04-12) | none: a value is refused |

A value is a literal of the recipe: a string with a brace in it is a reference and is refused
(`C02_OS_SETTING_VALUE`), as is text with any character but letters, digits, space and
`. _ - / : ~ , + @`, and a number that is not whole. The key's own pattern in the schema holds no
brace. *Test:* fixture `c02-os-setting-key` (a `power_plan` key off the list), unit tests
over every row; the value rule by fixture `c02-os-setting-value` (D-K04-12).

**D-K04-2 — The class table agrees with Fire's (`KR-41`).** Shape: `safety::step_class`. `power_plan`
is S3, not S2 (it is the machine's plan, for every user); the `fetch` of a pin of kind
`container-image` (a literal id, or any value of the `enum` parameter it names) is S2, not S1 (the
image lives in the runtime's store, outside Fire's root); a `container` with `run.remove: false` is
S2, not S1 (the container is kept). No code: the class is computed, and check 3's
`C03_SAFETY_CLASS_ROSE` reports a rise against the base. *Test:*
`the_class_table_agrees_with_fires` (`tools/tests/recipe_rules.rs`) and the unit test `class_table`.

**D-K04-3 — `pkg.repo` is withdrawn (`KR-42`).** Shape: a validator rule, `C02_PKG_REPO`: a `pkg` step
may not state `repo`. Of the two ways Fire offered, withdrawing is chosen:

- no recipe, pin or fixture of the knowledge base uses `repo` or a `repo-key` pin;
- the first real needs (D-F04-81, D-F04-82: the Vulkan loader on Linux, the Visual C++ runtime on
  Windows) come from the distribution's own repositories and from `winget`'s, which need no key;
- a repository's index is not something a pin can hold by size and hash: its content changes under
  the same address, so a `source` would let a package come from a place whose content the release
  does not fix.

The property stays in schema major 1, as `pacman` stays in the manager enumeration (D-K04-11): taking
a property out of a published major is a breaking change (`schema/README.md`), and major 2 drops both.
Nothing can use a `repo-key` pin, and an unused pin fails (`C05_UNUSED_ARTIFACT`). When a recipe
first needs a third-party repository, `source` is an addition beside `repo`, with the reason it can
be pinned. *Test:* fixture `c02-pkg-repo`.

**D-K04-4 — A `boot_param` is followed by a `reboot` (`KR-43`).** Shape: a validator rule,
`C02_BOOT_PARAM_NO_REBOOT`: an `os_setting` of setting `boot_param` in a step list (`steps` or
`rollback`) needs a `reboot` step after it in the same list. A `kernel_module_option` needs none (a
later step may load the module, D-F04-83). *Test:* fixture `c02-boot-param-no-reboot`.

**D-K04-5 — A `link` names a model and a folder of Fire's (`KR-44`).** Shape: a validator rule,
`C02_LINK_REF`: `source` names a declared `ref: model` parameter and `into` a declared
`ref: fire_path` one (whose default is held under Fire's roots). *Test:* fixture
`c02-link-ref`.

**D-K04-6 — A runtime article states how its tool builds an environment (`KR-45`).** Shape: an
optional `py_env` object in `article-runtime.schema.json` with one required property, `args`: the
argument array the tool is started with to build an environment from a lock. Each element is a
literal with no brace in it, or exactly one of the four placeholders `{python}`, `{dest}`, `{lock}`,
`{cache}` (the schema); there is no shell and no joining, as in a recipe's argument array. The
validator requires `{dest}` and `{lock}` each at least once (`C01_PY_ENV_INTERFACE`): an environment
built from no lock or into no folder is not the step D-F04-86 describes. Which article a `py_env`
step's `tool` pin belongs to stays Fire's to resolve (D-F04-86); no runtime article declares one.
*Test:* fixture `c01-py-env-interface`; a valid article in `the_m4_recipe_vocabulary_validates`.

**D-K04-7 — A restart can wait for a sign-in (`KR-46`).** Shape: schema only: `step_reboot` has an
optional `until`, `boot` or `sign_in`; absent means `boot`. *Test:* a `reboot` with `until: sign_in`
in `the_m4_recipe_vocabulary_validates`; another value is a schema error (fixture
`c02-reboot-until`, `C02_RECIPE_SCHEMA`).

**D-K04-8 — The index says which installer cannot be undone, and counts restarts (`KR-47`).** Shape:
the compiler, plus one optional property of the index schema and one validator rule.

- *Irreversible.* An `installer` step of a variant's `steps` has no inverse Fire can apply when the
  variant's `rollback` is `auto` (it declares no steps), the subject has no `uninstall` recipe, and a
  pin it may name (the literal, or any value of its `enum` parameter) is of a format other than
  `deb` or `rpm` (those are undone as packages, D-F04-80). In `index/recipes.json` the compiler then
  writes `irreversible: true` on that step of the recipe as written. The source is not changed, and
  a source that says `irreversible: false` there is refused (`C02_INSTALLER_IRREVERSIBLE`), so the
  index never contradicts its source.
- *Restarts.* Each variant of the index has `reboots`: how many steps of its `steps` can make a
  run wait for a restart or a sign-in, counted as Fire counts them (D-F04-78): each `reboot` step,
  each `installer` with a non-empty `exit_codes.reboot_required`, and each `os_setting` of setting
  `kernel_module_option`, `boot_param` or `group_member`. Optional in the schema, written by the
  compiler on every variant; absent (an index compiled before the property) means not counted.

*Test:* `installer_marks_and_restart_counts_reach_the_index` (`recipe_rules.rs`) over four cases
(no rollback and no uninstall: marked; a `deb` pin; declared rollback steps; an `uninstall` recipe:
not marked), and fixture `c02-installer-irreversible`.

**D-K04-9 — An installer is a file an installer service runs (`KR-48`).** Shape: a validator rule,
`C06_INSTALLER_FORMAT`: every pin an `installer` step may name states a `format` of `exe`, `msi`,
`pkg`, `deb` or `rpm`. `dmg` (a disk image is not an installer), a script or no format at all is
refused. The format enumeration of `artifacts.schema.json` keeps every member (its description says
which an installer may name). *Test:* fixture `c06-installer-format`.

**D-K04-10 — A service says what network its processes use (`KR-49`).** Shape: schema: the shared
`hardening` (`article-engine.schema.json#/$defs/hardening`, which a service definition references)
has an optional `network`: `none` (its processes open no connection; they may still listen on
their port), `loopback` (they connect to each other on the loopback address, so Fire cannot confine
them on Linux, D-F04-92) or `any` (they connect beyond the machine). Absent: not stated, which the
validator refuses on a `managed` definition (spec K06, D-K06-6). It is read on a service definition
only: an engine article's `hardening` that states it is refused by the article schema
(`C01_FRONTMATTER_SCHEMA`), so that the one statement cannot disagree with a second.
*Test:* fixture `c01-article-network`; `network: loopback` on the service in
`the_m4_recipe_vocabulary_validates`; another value refused (fixture `c01-service-network`,
`C01_DATA_SCHEMA`).

**D-K04-11 — No `pacman`, and a switch names something that is there (`KR-50`).** Shape: validator
rules. `C02_PKG_MANAGER`: a `pkg` step with `manager: pacman` is refused (it installs only the
repository's current version, so a pinned version cannot hold, F04 §11.1); the member stays in the
schema's enumeration in major 1 (D-K04-3). `C02_BAD_ALTERNATIVE` refuses a `switch_variant` whose
`to` names neither another variant of the recipe nor a recipe of the knowledge base, and one whose
`to` names the recipe itself. *Test:* fixtures
`c02-pkg-manager`, `c02-switch-variant` (an unknown variant and the recipe itself, both reported).

**D-K04-12 — `linger` (`KR-51`).** Shape: schema: `linger` is a member of `step_os_setting`'s
`setting` enumeration. Linux; class S3 (the class table's default for a setting); `key` the account,
a user name; no value (D-K04-1). A recipe has no parameter that names the person's account, and a
key holds no reference, so the step is the one Fire writes itself when it registers a per-user
service (D-F04-101); the member makes the vocabulary of the two agree. *Test:* fixture
`c02-os-setting-value` (a `linger` with a value); a valid `linger` in
`the_m4_recipe_vocabulary_validates`.

**D-K04-13 — Elevation as the exception (`KR-52`).** Shape: schema, a validator rule, a review
warning, and one rule relaxed.

- *`why_elevated`*: an optional property of every step shape, beside `irreversible` and `note`: a
  reason id (`reason.<slug>`) of `agent/reasons.yaml`, the knowledge base's fixed set of sentences,
  saying why no way without an administrator fits. It is refused on a step whose class is below S3
  (`C02_WHY_ELEVATED`); an id the reasons file does not hold is `C05_UNRESOLVED_REF`.
- *The review rule*: a warning, `C03_ELEVATED_PREFERRED`, when a variant of class S3 or S4 has a
  higher priority than a variant of class S0 to S2 of the same recipe whose `when` is not provably
  exclusive with it, unless every S3 or S4 step of the elevated variant states `why_elevated`. A
  warning and not an error: whether the two variants give the same result is a reviewer's judgement
  the validator cannot make (a build for the processor is a lesser result, not the same one another
  way, D-F04-102), and every S3 or S4 variant needs a second reviewer, who reads it.
- *The same priority is allowed*: `C02_VARIANT_OVERLAP` is not raised for two variants at one
  priority whose `when` can both hold when one is of class S3 or S4 and the other of S0 to S2. Fire
  M4 reads that as "the two give the same" and selects the one below S3 (D-F04-102); two variants
  both below S3, or both at S3 or above, at one priority are refused. A Fire before M4 selects
  neither on a machine both match (`VARIANT_AMBIGUOUS`).

The first examples D-F04-102 names (the Visual C++ runtime and the Vulkan loader, where an engine's
build does not carry them) are spec K06's variants. *Test:* fixture `c02-why-elevated`;
`the_unelevated_way_is_offered_first` (`recipe_rules.rs`) for the warning, its silence with
`why_elevated`, and the relaxed overlap.

## 3. Codes

`C01_PY_ENV_INTERFACE`, `C02_OS_SETTING_KEY`, `C02_OS_SETTING_VALUE`, `C02_PKG_REPO`,
`C02_PKG_MANAGER`, `C02_BOOT_PARAM_NO_REBOOT`, `C02_LINK_REF`, `C02_INSTALLER_IRREVERSIBLE`,
`C02_WHY_ELEVATED`, `C06_INSTALLER_FORMAT` (errors); `C03_ELEVATED_PREFERRED` (warning).
`C02_BAD_ALTERNATIVE` and `C02_VARIANT_OVERLAP` are as D-K04-11 and D-K04-13 say.

## 4. The schema shapes Fire's types follow (`R-K04-1`)

Additions only; nothing is removed or renamed in major 1.

| File | JSON pointer | Shape |
|---|---|---|
| `recipe.schema.json` | `/$defs/step_os_setting/properties/setting/enum` | member `linger` |
| `recipe.schema.json` | `/$defs/step_reboot/properties/until` | optional property, `enum: [boot, sign_in]` |
| `recipe.schema.json` | `/$defs/why_elevated` | definition: `common.schema.json#/$defs/reason_id` |
| `recipe.schema.json` | `/$defs/step_<kind>/properties/why_elevated`, every one of the 17 step shapes | optional property, `$ref: #/$defs/why_elevated` |
| `article-engine.schema.json` | `/$defs/hardening/properties/network` | optional property, `enum: [none, loopback, any]` |
| `article-engine.schema.json` | `/properties/hardening` | `not: { required: [network] }` beside the `$ref` (an article states no `network`) |
| `article-runtime.schema.json` | `/properties/py_env` | optional object `{ args }`, `args` required, closed |
| `index-recipes.schema.json` | `/properties/items/items/properties/variants/items/properties/reboots` | optional property, integer ≥ 0 |

Descriptions only (no contract point): `step_os_setting` (`setting`, `key`, `value`), `step_pkg`
(`manager`, `repo`), `step_installer`, `step_link`, `step_reboot`, the pin's `format`
(`artifacts.schema.json`), `agent-reasons.schema.json`.

## 5. Requests

| Id | To | What |
|---|---|---|
| R-K04-1 | Fire (the recipe types, F04) | Fire's types follow §4: `OsSetting` has `linger`; `RebootStep` has `until`; every step has `why_elevated` (the `step!` macro's common fields); `Hardening` has `network`; a runtime article's `py_env` and the index variant's `reboots` where Fire reads them. The drift test's copy of `schema/1` is one that holds them. |
| R-K04-2 | Fire (the recipe engine, F04) | Fire reads `irreversible: true` on an installer of the index as D-F04-80 decides it; the index says it before Fire works it out. |

## 6. Not proved on hardware

Nothing here runs a step: the validator and the compiler are proved over fixtures. Whether each
setting's key syntax is what the system accepts (a `systemd` unit name, a registry path, a group
name on macOS and Windows) is proved when Fire carries the steps out on Linux, Windows and macOS;
each waits for a test machine of that family.
