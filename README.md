# Ever Fire Knowledge Base

[uri_fire]: https://fire.ever.co
[uri_docs]: https://fire-docs.ever.co
[uri_license]: https://www.apache.org/licenses/LICENSE-2.0
[uri_license_image]: https://img.shields.io/badge/License-Apache%202.0-blue.svg

[![License: Apache 2.0][uri_license_image]][uri_license]
[![Ask DeepWiki](https://deepwiki.com/badge.svg)](https://deepwiki.com/ever-co/fire-kb)

## 🌟 What is it

The knowledge base of [Ever® Fire™][uri_fire] - **Local AI, tuned to your machine** - the knowledge that
[Ever Fire](https://github.com/ever-co/fire) reads to decide what to install on a machine and how to tune it:
Markdown articles and YAML recipes about inference engines, runtimes, drivers, hardware classes, models, tuning and
troubleshooting, plus the speed estimator's prior table and the recorded runs that verify a recipe.

Ever Fire has no hard-coded install logic. Everything it knows about engines and hardware is here, so the knowledge
can grow every day without a new release of Fire, and anyone can add an engine by writing an article and a recipe.

Fire never reads this repository directly. The pipeline **validates** the sources, **compiles** them into a bundle
per channel, and **signs** the bundle's manifest. Fire downloads a bundle, checks the signature against keys compiled
into Fire, refuses an older release than the last one it accepted and an expired one, checks every file's hash, and
only then uses it. It filters articles by the machine's hardware class, reads the matching ones, and chooses and
parameterises **recipes** — the only way it is allowed to act on a machine.

Ever® Fire™ is a part of [Ever® Platform™](https://ever.co) - The everything platform for businesses™.

## ✨ Features

- **Articles a small model can read** — one subject per article, decision-relevant facts in frontmatter, a fixed set
  of short sections per type, every fact and number with a source and the day it was read
- **Recipes as data** — a closed vocabulary of typed steps with typed parameters; a recipe never carries a URL or a
  command string, and there is no shell
- **Pinned downloads** — every download is a pin with its size and SHA-256 on a host the policy allows; a recipe can
  fetch nothing else
- **Hardware classes as rules** — which device is best, which family a machine belongs to and which tier it has are
  signed rules (`classes/rules.yaml`), never code in Fire
- **"Derived" against "verified"** — every recipe variant says whether it was written from published material or ran
  on real hardware, with the evidence; the release gates report what is still unverified
- **Computed safety classes** — the validator computes each variant's safety class and consent flags from its steps;
  a change that raises one needs a second reviewer
- **Signed, expiring bundles per channel** — `edge`, `beta` and `stable`, each compiled deterministically, signed and
  refused by Fire once expired or older than the last one it accepted
- **An unverified tier** — tens of thousands of model builds pinned from the model hub with size and digest, shown as
  "not yet tested" and never chosen by default
- **One tool, no network** — `kb` validates, compiles, signs and verifies offline; one verb reads the model hub's
  public metadata

## 🔗 Links

- **<https://fire.ever.co>** — the Ever Fire website.
- **<https://fire-docs.ever.co>** — the Ever Fire documentation.
- **<https://github.com/ever-co/fire>** — Ever Fire itself, which reads this knowledge base.
- **<https://ever.co>** — get more information about our company products.

## 💻 Demo, Testing and Production

There is nothing hosted to sign in to: the knowledge base is read by Ever Fire on your own machine, as a signed
bundle. It is in development. The schemas, the tools and the content of schema major 1 are in place, and every merge
into `develop` publishes a signed `edge` bundle. A merge into `stage` publishes a `beta` bundle, and a merge into
`main` a `stable` one once the release gates are met (see [Channels](#channels)).

### Channels

| Branch | Channel | Published | Bundle expires after | Signatures |
|---|---|---|---|---|
| `develop` | `edge` | on every merge | 14 days | one development key, or maintainer + CI |
| `stage` | `beta` | when `develop` is merged forward | 30 days | maintainer + CI |
| `main` | `stable` | when `stage` is merged forward | 90 days | maintainer + CI |

Promotion merges the whole branch forward, never a cherry-pick. A release is the GitHub release
`kb-1-<channel>-<release>`. Its assets are the bundle `kb-1-<channel>-<release>.tar.zst`, `manifest.json`,
`manifest.json.minisig` and `latest.json`; the report of the release gates and the coverage table (`gate.md`,
`gate.json`, `coverage.md`, `coverage.json`); and the candidates archive
`kb-1-<channel>-<release>-candidates.tar.zst`. The rolling release `kb-1-<channel>` holds the `latest.json` that
names the newest one. The release number is the base in [`.github/release-base`](.github/release-base) plus the branch's commit count. A merge into `stage` or `main` is a release: the
publish job signs the bundle with both keys and publishes it, with no further step. A `stable` release also has to meet
the release gates (`kb gate --require`, below), and is not published until it does. See the
[release review](CONTRIBUTING.md#release-review) for the other checks.

## 🧱 Technology Stack and Requirements

- Markdown with YAML frontmatter, YAML and JSON — the content
- [JSON Schema](https://json-schema.org) (draft 2020-12) — one schema per file type, under `schema/1/`
- [Rust](https://www.rust-lang.org) (1.99, pinned in `tools/rust-toolchain.toml`) — `kb`, the validator, compiler
  and signer; no HTTP or TLS library is linked
- [minisign](https://jedisct1.github.io/minisign/) signatures and [Zstandard](https://facebook.github.io/zstd/)
  archives — the format of a release

## 🧰 Apps & Packages

| Folder | What | Schema |
|---|---|---|
| `engines/<engine>/` | engine article, service definition, adapter, recipes | `article-engine`, `service`, `adapter`, `recipe` |
| `runtimes/<runtime>/` | shared prerequisites and their recipes | `article-runtime`, `recipe` |
| `drivers/<vendor>/<os>/` | GPU drivers, backend gates, recipes | `article-driver`, `recipe` |
| `classes/` | `rules.yaml`, `cards.yaml` (the rated memory bandwidth per graphics card) and one article per class family | `class-rules`, `class-cards`, `article-class` |
| `models/<family>/` | family article and model entries | `article-family`, `article-model` |
| `guides/`, `tuning/`, `fixes/` | decision guides, tuning guides, troubleshooting | `article-guide`, `article-tuning`, `article-fix` |
| `results/` | raw benchmark rows, figures other projects published, recorded runs, the estimator's prior table, generated summaries | `result-row`, `published-figures`, `run-log`, `result-priors`, `article-result` |
| `policy/` | intents, residency, licences, thresholds, download hosts | `policy-*` |
| `scan/`, `bench/` | where other tools keep models; benchmark profiles and inputs | `scan`, `bench-profile` |
| `brains/`, `providers/`, `agent/` | setup brains, local launch options, cloud providers, prompts, questions, reasons | `brains-catalogue`, `live-brain`, `provider-capabilities`, `agent-*` |
| `artifacts/` | the pins: every download with its size and SHA-256 | `artifacts` |
| `candidates/` | the **unverified tier** (spec K13): models generated from the model hub with each file's size and SHA-256, never run here, shown as "not yet tested", never chosen by default. Data, not articles; shipped in an archive beside the bundle, not in it. `parts.jsonl` keeps the files that are only a part of a model, each with what it is (not shipped) | `candidate`, `candidate-parts`, `candidates-sources`, `candidates-licences`, `candidates-summary` |
| `eval/` | fixtures for Fire's evaluation harness (not shipped) | `eval-gate`, `eval-injection`, `eval-derivation` |
| `test/` | the **test catalogue** (spec K16): small models and the few files that stand in place of the catalogue's in a test build, for runs with real engines. Laid over the catalogue only by `kb compile --test`; no public release carries it | the content folders' own; `test-overlay` for `test/overlay.yaml` |
| `gates/` | `release.yaml`: the test matrix's cells, the families, model types and brains the release gates ask evidence for (spec K10; not shipped) | `release-gate` |
| `specs/K<nn>-<topic>/` | the specification of a part of this repository, `spec.md` (not shipped) | — |
| `schema/1/` | JSON Schemas of schema major 1 | [schema/README.md](schema/README.md) |
| `keys/` | public keys per channel; the signature policy | [keys/README.md](keys/README.md) |
| `tools/` | `kb`: the validator, compiler and signer | [tools/DECISIONS.md](tools/DECISIONS.md) |

Every folder but `gates/` and `specs/` has a short README saying what goes there.

## 📄 Documentation

- [CONTRIBUTING.md](CONTRIBUTING.md) — the flow, the review rules, the writing rules, sources and dates, "derived"
  against "verified", recipes, service definitions, pins, and the checks with their codes.
- [DECISIONS.md](DECISIONS.md) — the register of decisions about content, entries `K-01`, `K-02`, …; each states a
  rule and its reason. [tools/DECISIONS.md](tools/DECISIONS.md) holds the decisions of the tools.
- `specs/` — one folder per specification, `K01` … `K21`. In a spec, `D-Knn-k` is a decision, `R-Knn-k` a request to
  Fire, `A-Knn-k` an assumption and `Q-Knn-k` an open question. Ids such as `D-F02-78`, `R-F-M6-7` or `KR-62` are
  Fire's and are defined in [its repository](https://github.com/ever-co/fire). Ids are never renumbered: the two
  repositories cite each other by them.
- [The knowledge base](https://fire-docs.ever.co/knowledge-base) in Fire's documentation — how Fire reads a release.
- [AGENTS.md](AGENTS.md) — the rules for anyone, human or AI agent, working here.
- [CREDITS.md](CREDITS.md) — the open projects whose recipes, figures and fixes are used here.

## 🚀 Quick Start

The tools are a Rust workspace under `tools/` (toolchain pinned in `tools/rust-toolchain.toml`; `rustup` picks it by
itself). Validation, compilation, signing and verification never touch the network. One verb does: `kb candidates
fetch` reads the model hub's public API, metadata only, by starting the system's `curl`; no HTTP library is linked.

```text
cd tools
cargo build --bin kb
cd ..
tools/target/debug/kb validate .                       # CI checks 1-11; exit 1 on any error
tools/target/debug/kb validate . --format json         # the same, machine-readable
tools/target/debug/kb validate . --base ../fire-kb-develop   # plus the "safety class rose" report
tools/target/debug/kb compile --channel edge --out /tmp/kb-out          # release = base + commit count
tools/target/debug/kb compile --channel edge --out /tmp/kb-out --release 0   # on a shallow clone
tools/target/debug/kb keygen --out-dir ~/kb-keys --name dev-local       # a throw-away key, outside the repo
tools/target/debug/kb sign --manifest /tmp/kb-out/manifest.json --role dev --key-file ~/kb-keys/dev-local.key
tools/target/debug/kb verify --manifest /tmp/kb-out/manifest.json --key dev=$HOME/kb-keys/dev-local.pub --channel edge
tools/target/debug/kb verify ... --min-release 41 --extract /tmp/kb-unpacked   # anti-rollback floor, then unpack
tools/target/debug/kb compile --test --channel edge --out /tmp/kb-test         # a test build (K16): never published
tools/target/debug/kb verify ... --allow-test                                   # only a test build's reader passes this
tools/target/debug/kb gate .                           # the release gates (K10): a report, exit 0
tools/target/debug/kb gate . --out /tmp/kb-gate        # plus gate.json, gate.md, coverage.json, coverage.md
tools/target/debug/kb gate . --require                 # exit 1 unless both gates are met (a v1 release)
tools/target/debug/kb gate . --print-inputs            # the digest a brain's evaluation record is made over
tools/target/debug/kb candidates fetch --cache ~/kb-hub-cache    # the unverified tier (K13): read the hub; resumable
tools/target/debug/kb candidates build --cache ~/kb-hub-cache    # write candidates/hub/, parts.jsonl and summary.json; no network
tools/target/debug/kb candidates coverage --list names.txt       # how many hub repositories of a list the tiers hold
tools/target/debug/kb candidates coverage --list names.txt --cache ~/kb-hub-cache   # and why the others are not held
tools/target/debug/kb naming-check . --denylist /path/outside/the/repo/list.txt
git log -1 --format=%B | tools/target/debug/kb naming-check - --denylist /path/to/list.txt
git diff origin/develop... | tools/target/debug/kb naming-check - --denylist /path/to/list.txt --citable policy/citable-sources.yaml
```

`kb validate` reads the naming deny-list from `--denylist` or the file named by `FIRE_KB_DENYLIST`; the list is kept
outside this repository, and without it check 9 is skipped with a notice. The naming rule has one exception, the
address of a citation, for the sources `policy/citable-sources.yaml` lists, and the names of the credited ones in
`CREDITS.md` and `NOTICE`: `kb validate` reads that file by itself, and `kb naming-check` takes it with `--citable`
(for a diff; never for a commit message). `kb sign` takes the secret key from `--key-file` or the environment variable
`FIRE_KB_SIGNING_KEY`. Checks 12–14 (default-plan simulation, brain evaluation, injection fixtures) need Fire's
evaluation harness and are not in this version;
`kb validate` lists them as such.

`kb gate` holds a release against the two release gates of spec K10 and blocks nothing unless `--require` is
passed. **The verification gate**: every family's default text path, every other model type's default path on
NVIDIA, Apple silicon and the processor alone (video on NVIDIA only), and every S3 or S4 variant on a default path
must be verified on a cell of the test matrix in `gates/release.yaml`; a cell's predicates are evaluated with
"unknown" for a fact the cell does not state. **The brain evaluation gate**: each brain `gates/release.yaml` names
has a record under `brains/eval/1/` (`brain-eval@1`) made over this release's inputs and meeting the thresholds of
`eval/scenarios/gate.json`. Every release carries the report and the coverage table (cell × slot × subject × verb →
verified, failing, derived) as assets beside the bundle.

## 💌 Contact Us

- [Ever.co Website Contact Us page](https://ever.co/contacts)
- For business inquiries: <mailto:ever@ever.co>
- Please report security vulnerabilities to <mailto:security@ever.co>

## 🔐 Security

Ever® Fire™ follows good security practices, but 100% security cannot be guaranteed in any software!
Ever® Fire™ and its knowledge base are provided AS IS without any warranty. Use at your own risk!
See more details in the [LICENSE](LICENSE).

A recipe here is what Fire is allowed to do on a machine, and a pin is what it is allowed to download: both are
reviewed, and Fire uses a release only after it verified the signature and every file's hash.

If you discover any issue regarding security, please disclose the information responsibly as described in
[SECURITY.md](SECURITY.md), and not by creating a GitHub issue.

## 🛡️ License

We support the open-source community. If you're building awesome non-profit/open-source projects, we're happy to
help — feel free to contact us at <mailto:ever@ever.co> to make a request.

This knowledge base and its tools are available under the
[Apache License, Version 2.0](https://www.apache.org/licenses/LICENSE-2.0) (Apache-2.0). The engines, drivers and
models it describes are under their own licences, which each article and pin states. A benchmark row a person
shares is given under CC BY 4.0 (spec K09, D-K09-2); the repository holds no such row yet. A line of
`results/published/` whose `licence` is `CC-BY-4.0` stays under that licence. The third-party
material the repository holds is listed in [NOTICE](NOTICE), and the projects whose content it uses in
[CREDITS.md](CREDITS.md).

#### Please see [LICENSE](LICENSE) and [NOTICE](NOTICE) for more information on licenses

## ™️ Trademarks

**Ever**® is a registered trademark of [Ever Co. LTD](https://ever.co).
**Ever® Fire™**, **Ever® One™** and **Ever® Gauzy™** are all trademarks of
[Ever Co. LTD](https://ever.co).

The trademarks may only be used with the written permission of Ever Co. LTD. and may not be used to promote or
otherwise market competitive products or services.

All other brand and product names are trademarks, registered trademarks, or service marks of their respective holders.

## 🍺 Contribute

- Please give us a :star: on Github, it **helps**!
- You are more than welcome to submit feature requests and bug reports in the
  [issues](https://github.com/ever-co/fire-kb/issues).
- Pull requests are always welcome! Please base pull requests against the _develop_ branch and read
  [CONTRIBUTING.md](CONTRIBUTING.md). Agents read [AGENTS.md](AGENTS.md) first.

## 💪 Thanks to our Contributors

You can view the full list of our [contributors tracked by GitHub](https://github.com/ever-co/fire-kb/graphs/contributors).

<img src="https://contributors-img.web.app/image?repo=ever-co/fire-kb" />

## ⭐ Star History

[![Star History Chart](https://stats-github.ever.co/svg?repos=ever-co/fire-kb&type=Date)](https://stats-github.ever.co/#ever-co/fire-kb&Date)

## ©️ Copyright

#### Copyright © 2026-present, Ever Co. LTD. All rights reserved

## 🔥 P.S

- If you are interested in an Open Business Management Platform (ERP/CRM/HRM), check out our open-source
  [Ever Gauzy](https://github.com/ever-co/gauzy) platform.
- Explore the rest of the [Ever Platform](https://ever.co) family of products.
