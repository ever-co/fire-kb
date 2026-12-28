# AGENTS.md — rules for anyone (human or AI agent) working in `ever-co/fire-kb`

Read [README.md](README.md) and [CONTRIBUTING.md](CONTRIBUTING.md). This repository is **content**, not code:
Markdown articles and recipes that Ever Fire's setup agent reads. The only code is `tools/` (the `kb` validator,
compiler and signer).

1. Write in your own words and cite a source (URL + date read) for every fact and number. Mark anything not
   verified as such.
2. Recipes are data validated against the schemas in `schema/1/`; a recipe that does not validate must not merge.
   Run `kb validate .` before you push (build it with `cargo build --bin kb` in `tools/`); CI runs the same checks.
3. State for each recipe variant whether it was verified on real hardware (`verified_on` with class, OS, date and
   evidence `row:<id>` or `run:<id>`) or derived from published numbers (`derived_from`).
4. Engines and models are named plainly. Do not name competing setup tools or the projects we studied. CI checks
   this against a deny-list kept outside the repository; never write the list, or its terms, into the repository.
   One exception, each case decided by the maintainers: a source listed in `policy/citable-sources.yaml`. One that
   is used with credit (`credit: true`; MIT, Apache-2.0 or CC BY 4.0) is named in [CREDITS.md](CREDITS.md), in `NOTICE` and in
   the address of a citation; any other only in the address of a source on a derived row. Prose stays neutral
   (CONTRIBUTING.md, "Sources and dates").
5. A small model reads these files: keep articles short, structured and unambiguous; put decision-relevant facts in
   frontmatter; one article = one subject; only the section names of the type (CONTRIBUTING.md).
6. No secrets, no personal data. `keys/` holds public keys only: never commit a secret key, not even a test key.
7. Branches `develop` → `stage` → `main`; promote by merging the whole branch forward, never cherry-pick.
8. Licence: Apache-2.0. Third-party material the repository holds is named in [NOTICE](NOTICE) with its terms.
   Content of a project under MIT or Apache-2.0, and figures under CC BY 4.0 in `results/published/` only, may be used
   when that project is credited where it is used and in [CREDITS.md](CREDITS.md). From any other project take single
   facts, each with its address, never code or text.
9. Security problems are reported privately, never in a public issue: see [SECURITY.md](SECURITY.md).
10. Ids are never renumbered: `K-nn` in [DECISIONS.md](DECISIONS.md), and `D-Knn-k`, `R-Knn-k`, `A-Knn-k`,
    `Q-Knn-k` in `specs/`. The Fire repository cites them, as this one cites Fire's.
