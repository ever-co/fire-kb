//! `kb validate`: CI checks 1–11 of design §8, run over a loaded KB.

mod candidates;
mod cards;
mod eval;
mod gates;
mod licences;
mod overlay;
mod pins;
mod predicates;
mod provenance;
mod published;
mod recipes;
mod refs;
mod schema;
mod services;
mod slots;
mod sources;
mod writing;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::citable::Citable;
use crate::findings::Findings;
use crate::index::Index;
use crate::naming::{self, DenyList};
use crate::repo::{self, Kb};
use crate::safety::{self, Class, RecipeSafety};

pub use predicates::version_cmp;
pub use refs::used_files;

/// Options of one validation run.
#[derive(Debug, Default)]
pub struct Options {
    /// The naming deny-list; `None` skips check 9 with a notice.
    pub denylist: Option<DenyList>,
    /// A checkout of the base branch, for the "class rose" report of check 3.
    pub base: Option<PathBuf>,
    /// The pull request carries the "raises privilege" label: a class rise is reported, not failed.
    pub allow_class_rise: bool,
    /// Today as days since the epoch (tests pin it).
    pub today: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct CheckRow {
    pub number: u8,
    pub name: &'static str,
    pub status: &'static str,
    pub note: String,
}

#[derive(Debug)]
pub struct Report {
    pub findings: Findings,
    pub checks: Vec<CheckRow>,
    pub safety: Vec<RecipeSafety>,
    pub counts: Value,
}

impl Report {
    pub fn errors(&self) -> usize {
        self.findings.errors()
    }

    pub fn to_json(&self) -> Value {
        json!({
            "findings": self.findings.sorted().iter().map(|f| f.to_json()).collect::<Vec<_>>(),
            "checks": self.checks.iter().map(|c| json!({
                "check": c.number, "name": c.name, "status": c.status, "note": c.note,
            })).collect::<Vec<_>>(),
            "recipes": self.safety.iter().map(|r| json!({
                "id": r.id,
                "safety": r.class.as_str(),
                "consent": r.consent.iter().collect::<Vec<_>>(),
                "variants": r.variants.iter().map(|v| json!({
                    "id": v.id,
                    "safety": v.class.as_str(),
                    "consent": v.consent.iter().collect::<Vec<_>>(),
                    "download_bytes": v.download_bytes,
                    "second_reviewer": v.class >= Class(3),
                })).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "counts": self.counts,
            "summary": { "errors": self.findings.errors(), "warnings": self.findings.warnings() },
        })
    }

    pub fn to_text(&self) -> String {
        let mut out = String::new();
        for f in self.findings.sorted() {
            out.push_str(&format!(
                "{:<7} {:<32} {}  {}\n",
                f.severity.as_str(),
                f.code,
                f.location(),
                f.message
            ));
        }
        if !self.safety.is_empty() {
            out.push_str("\nrecipes (computed safety class and consent per variant):\n");
            for r in &self.safety {
                for v in &r.variants {
                    let consent: Vec<&str> = v.consent.iter().copied().collect();
                    out.push_str(&format!(
                        "  {}#{}  {}  consent=[{}]{}\n",
                        r.id,
                        v.id,
                        v.class.as_str(),
                        consent.join(","),
                        if v.class >= Class(3) {
                            "  (second reviewer)"
                        } else {
                            ""
                        }
                    ));
                }
            }
        }
        out.push_str("\nchecks:\n");
        for c in &self.checks {
            out.push_str(&format!(
                "  {:>2}. {:<28} {}{}\n",
                c.number,
                c.name,
                c.status,
                if c.note.is_empty() {
                    String::new()
                } else {
                    format!(" — {}", c.note)
                }
            ));
        }
        out.push_str(&format!(
            "\n{} error(s), {} warning(s); {}\n",
            self.findings.errors(),
            self.findings.warnings(),
            self.counts
        ));
        out
    }
}

/// Validate the KB at `root`: the catalogue, and then — when the checkout has a `test/` folder —
/// the catalogue with that folder laid over it, under the same rules (spec K16, D-K16-3). The
/// catalogue is checked with `test/` out of sight, so nothing of it can refer to a test entry.
/// A finding the two trees share is reported once; one in a file of `test/` names that file.
pub fn validate(root: &Path, opts: &Options) -> Result<Report, String> {
    let (mut report, ids) = validate_tree(root, opts, repo::Tree::Catalogue, None)?;
    let laid = root.join(repo::TEST_DIR).is_dir();
    if laid {
        let (test, _) = validate_tree(root, opts, repo::Tree::Test, Some(&ids))?;
        report.findings.extend(test.findings.iter().cloned());
        report.counts["test"] = test.counts["test"].clone();
    }
    report.checks.push(CheckRow {
        number: 16,
        name: "test catalogue",
        status: if laid { "run" } else { "no test/" },
        note: "checks 1-11 again over the catalogue with test/ laid over it (spec K16)".into(),
    });
    Ok(report)
}

/// Validate the catalogue alone: what a public release is compiled from (spec K16, D-K16-2). A
/// finding in `test/` does not stop a public build; `kb validate` reports it all the same.
pub fn validate_catalogue(root: &Path, opts: &Options) -> Result<Report, String> {
    let (mut report, _) = validate_tree(root, opts, repo::Tree::Catalogue, None)?;
    report.checks.push(CheckRow {
        number: 16,
        name: "test catalogue",
        status: "not run",
        note: "a public build reads the catalogue alone (spec K16)".into(),
    });
    Ok(report)
}

/// One tree. `known` is the catalogue's article and pin ids, given for the test tree: an id
/// the catalogue does not have is a test entry's, wherever in `test/` it is written. Returns
/// the tree's own ids beside its report.
fn validate_tree(
    root: &Path,
    opts: &Options,
    tree: repo::Tree,
    known: Option<&BTreeSet<String>>,
) -> Result<(Report, BTreeSet<String>), String> {
    let mut findings = Findings::default();
    let kb = repo::load_tree(root, tree, &mut findings)
        .map_err(|e| format!("cannot read {}: {e}", root.display()))?;
    let today = opts.today.unwrap_or_else(crate::util::today_days);
    let ix = Index::build(&kb);

    schema::drift(&kb, &mut findings);
    schema::check(&kb, &ix, &mut findings);
    recipes::check(&kb, &ix, &mut findings);
    services::check(&kb, &ix, &mut findings);
    slots::check(&kb, &ix, &mut findings);
    let safety: Vec<RecipeSafety> = kb
        .recipes
        .iter()
        .map(|r| safety::recipe_safety(r, &ix))
        .collect();
    let class_note = check_safety(&kb, &ix, &safety, opts, &mut findings)?;
    predicates::check(&kb, &mut findings);
    refs::check(&kb, &ix, &mut findings);
    cards::check(&kb, &mut findings);
    pins::check(&kb, &ix, &mut findings);
    sources::check(&kb, today, &mut findings);
    writing::check(&kb, &mut findings);
    let naming_note = match &opts.denylist {
        Some(list) => {
            naming_check(&kb, list, &mut findings);
            format!("{} entries", list.len())
        }
        None => {
            findings.notice(
                "C09_SKIPPED",
                "",
                None,
                "no naming deny-list given (FIRE_KB_DENYLIST or --denylist): check 9 skipped",
            );
            String::new()
        }
    };
    provenance::check(&kb, &ix, &mut findings);
    licences::check(&kb, &ix, &mut findings);
    eval::check(&kb, &mut findings);
    gates::check(&kb, &ix, &mut findings);
    // The unverified tier is the public release's, and is checked with it: a test pin may be
    // the same file as a candidate's build, and the catalogue's own may not (D-K16-3).
    if tree == repo::Tree::Catalogue {
        candidates::check(&kb, &mut findings);
    }
    overlay::check(&kb, known, &mut findings);
    // A catalogue file that a stand-in no longer names (the catalogue's text proof, in a test
    // build) is the catalogue's to judge, and the catalogue's own run uses it: the test tree
    // reports an unused file only of its own.
    if tree == repo::Tree::Test {
        findings.retain(|f| f.code != "C05_UNUSED_FILE" || kb.overlay.contains_key(&f.file));
    }
    // A finding in a file `test/` holds names the file where it is.
    findings.rewrite(|f| {
        if kb.overlay.contains_key(&f.file) {
            f.file = kb.disk_rel(&f.file);
        }
    });

    let ran = |n: u8, name: &'static str, note: String| CheckRow {
        number: n,
        name,
        status: "run",
        note,
    };
    let mut checks = vec![
        ran(1, "frontmatter schema", String::new()),
        ran(2, "recipe schema", String::new()),
        ran(3, "safety class", class_note),
        ran(
            4,
            "predicate lint",
            "against the provisional machine-profile schema".into(),
        ),
        ran(5, "reference integrity", String::new()),
        ran(
            6,
            "artifact pins",
            "offline only; the nightly remote size and hash re-check is not in this version".into(),
        ),
        ran(7, "sources and dates", String::new()),
        ran(8, "writing rules", String::new()),
        if opts.denylist.is_some() {
            ran(9, "naming rule", naming_note)
        } else {
            CheckRow {
                number: 9,
                name: "naming rule",
                status: "skipped",
                note: "no deny-list".into(),
            }
        },
        ran(10, "provenance", String::new()),
        ran(11, "licences", String::new()),
    ];
    for (n, name) in [
        (12, "default-plan simulation"),
        (13, "brain evaluation"),
        (14, "injection fixtures"),
    ] {
        checks.push(CheckRow {
            number: n,
            name,
            status: "not in this version",
            note: "needs Fire's evaluation harness".into(),
        });
    }
    checks.push(CheckRow {
        number: 15,
        name: "compile and sign",
        status: "kb compile",
        note: "run by `kb compile` and `kb sign` / `kb verify`".into(),
    });

    // Nothing a deny-listed term touches reaches the output: not a path, not a quoted value.
    let mut safety = safety;
    if let Some(list) = &opts.denylist {
        findings.rewrite(|f| {
            if !f.file.is_empty() {
                f.file = list.redact_path(root, &f.file);
            }
            f.message = list.redact_text(&f.message);
        });
        for r in &mut safety {
            r.id = list.redact_text(&r.id);
            for v in &mut r.variants {
                v.id = list.redact_text(&v.id);
            }
        }
        for c in &mut checks {
            c.note = list.redact_text(&c.note);
        }
    }

    let mut counts = json!({
        "articles": kb.articles.len(),
        "recipes": kb.recipes.len(),
        "artifacts": ix.pins.len(),
        "services": kb.services.len(),
        "rows": kb.rows.len(),
        "published": kb.published.len(),
        "candidates": kb.candidates.len(),
        "eval_fixtures": kb.eval_gate.iter().count()
            + kb.eval_injections.len()
            + kb.eval_derivations.len()
            + kb.eval_failures.len(),
    });
    if tree == repo::Tree::Test {
        let replaced = kb.overlay.values().filter(|replaces| **replaces).count();
        counts["test"] = json!({ "added": kb.overlay.len() - replaced, "replaced": replaced });
    }
    let ids = overlay::ids(&kb);
    Ok((
        Report {
            findings,
            checks,
            safety,
            counts,
        },
        ids,
    ))
}

/// Check 3: per-variant safety and consent are computed (reported); declared classes may not be
/// lower; with `--base`, a class that rose fails unless the pull request carries the label.
fn check_safety(
    kb: &Kb,
    ix: &Index,
    safety: &[RecipeSafety],
    opts: &Options,
    findings: &mut Findings,
) -> Result<String, String> {
    for (r, s) in kb.recipes.iter().zip(safety) {
        for v in &s.variants {
            if v.class >= Class(3) {
                findings.notice(
                    "C03_SECOND_REVIEWER",
                    &r.doc.rel,
                    variant_line(r, &v.id),
                    format!(
                        "variant `{}` is {}: it needs a second reviewer (design §8)",
                        v.id,
                        v.class.as_str()
                    ),
                );
            }
        }
    }
    // A runtime or driver article declares its class; it may not be lower than its recipes'.
    for a in &kb.articles {
        let Some(declared) = a
            .meta
            .value
            .get("safety")
            .and_then(Value::as_str)
            .and_then(Class::parse)
        else {
            continue;
        };
        let computed = kb
            .recipes
            .iter()
            .zip(safety)
            .filter(|(r, _)| r.folder == a.folder)
            .map(|(_, s)| s.class)
            .max();
        if let Some(c) = computed
            && declared < c
        {
            findings.error(
                "C03_DECLARED_SAFETY_LOWER",
                &a.rel,
                a.meta.line("/safety"),
                format!(
                    "declares {} but its recipes compute to {}; an author cannot lower the class",
                    declared.as_str(),
                    c.as_str()
                ),
            );
        }
    }
    // A fix action states the class of the recipe it runs; it must match the computed one.
    for a in kb.articles.iter().filter(|a| a.ty() == "fix") {
        for (i, act) in a
            .meta
            .value
            .get("actions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let recipe = act.get("recipe").and_then(Value::as_str).unwrap_or("");
            let declared = act
                .get("safety")
                .and_then(Value::as_str)
                .and_then(Class::parse);
            let computed = if recipe == "os/reboot" {
                Some(Class(4))
            } else {
                kb.recipes
                    .iter()
                    .zip(safety)
                    .find(|(r, _)| r.id() == recipe)
                    .map(|(_, s)| s.class)
            };
            if let (Some(d), Some(c)) = (declared, computed)
                && d != c
            {
                findings.error(
                    "C03_FIX_ACTION_SAFETY",
                    &a.rel,
                    a.meta.line(&format!("/actions/{i}/safety")),
                    format!(
                        "action `{recipe}` is {} (computed), not {}",
                        c.as_str(),
                        d.as_str()
                    ),
                );
            }
        }
    }
    elevation_offered_first(kb, ix, safety, findings);
    driver_changes(kb, safety, findings);
    let Some(base_root) = &opts.base else {
        return Ok("class-rise comparison skipped (no --base)".into());
    };
    let mut base_findings = Findings::default();
    // The same tree of the base: a test recipe is compared with the base's test recipe.
    let base = repo::load_tree(base_root, kb.tree, &mut base_findings)
        .map_err(|e| format!("cannot read base {}: {e}", base_root.display()))?;
    let base_ix = Index::build(&base);
    let mut base_classes = std::collections::BTreeMap::new();
    for r in &base.recipes {
        for v in safety::recipe_safety(r, &base_ix).variants {
            base_classes.insert((r.id().to_string(), v.id.clone()), v.class);
        }
    }
    let mut rose = 0;
    for (r, s) in kb.recipes.iter().zip(safety) {
        for v in &s.variants {
            let before = base_classes
                .get(&(r.id().to_string(), v.id.clone()))
                .copied();
            let message = match before {
                Some(b) if v.class > b => format!(
                    "variant `{}` rose from {} to {}: needs the \"raises privilege\" label and a second approval",
                    v.id,
                    b.as_str(),
                    v.class.as_str()
                ),
                None if v.class >= Class(3) => format!(
                    "new variant `{}` is {}: needs the \"raises privilege\" label and a second approval",
                    v.id,
                    v.class.as_str()
                ),
                _ => continue,
            };
            rose += 1;
            if opts.allow_class_rise {
                findings.notice(
                    "C03_SAFETY_CLASS_ROSE",
                    &r.doc.rel,
                    variant_line(r, &v.id),
                    message,
                );
            } else {
                findings.error(
                    "C03_SAFETY_CLASS_ROSE",
                    &r.doc.rel,
                    variant_line(r, &v.id),
                    message,
                );
            }
        }
    }
    Ok(format!(
        "compared with {} ({rose} rise(s))",
        base_root.display()
    ))
}

/// The review rule of elevation as the exception (spec F04, D-F04-102; K04, D-K04-13): where a
/// recipe's result can be had both ways, the way without an administrator is offered at least at
/// the same priority. The validator cannot tell whether two variants give the same result, so it
/// warns where a variant of class S3 or S4 stands above one below S3 that can be used on the same
/// machine, unless the elevated variant says on each of its S3 and S4 steps why no other way fits.
fn elevation_offered_first(kb: &Kb, ix: &Index, safety: &[RecipeSafety], findings: &mut Findings) {
    for (r, s) in kb.recipes.iter().zip(safety) {
        let variants: Vec<&Value> = r
            .doc
            .value
            .get("variants")
            .and_then(Value::as_array)
            .map(|a| a.iter().collect())
            .unwrap_or_default();
        let params = r.doc.value.get("params");
        let priority = |v: &Value| v.get("priority").and_then(Value::as_i64);
        for (a, sa) in variants.iter().zip(&s.variants) {
            if sa.class < Class(3) {
                continue;
            }
            let explained = crate::index::variant_step_lists(a)
                .iter()
                .flat_map(|(_, steps)| steps.iter())
                .filter(|st| safety::step_class(st, params, ix) >= Class(3))
                .all(|st| st.get("why_elevated").is_some());
            if explained {
                continue;
            }
            for (b, sb) in variants.iter().zip(&s.variants) {
                let (Some(pa), Some(pb)) = (priority(a), priority(b)) else {
                    continue;
                };
                if sb.class >= Class(3) || pa <= pb {
                    continue;
                }
                let (Some(wa), Some(wb)) = (a.get("when"), b.get("when")) else {
                    continue;
                };
                if recipes::disjoint(wa, wb) {
                    continue;
                }
                findings.warning(
                    "C03_ELEVATED_PREFERRED",
                    &r.doc.rel,
                    variant_line(r, &sa.id),
                    format!(
                        "variant `{}` needs an administrator ({}) and is offered above `{}` ({}), which needs none and can be used on the same machine: if the two give the same result, give `{}` at least the same priority; if `{}` gives more, say why on each of its S3 and S4 steps (`why_elevated`)",
                        sa.id,
                        sa.class.as_str(),
                        sb.id,
                        sb.class.as_str(),
                        sb.id,
                        sa.id
                    ),
                );
            }
        }
    }
}

/// Whether a recipe's subject is a driver article (`drivers/<vendor>/<os>/`).
pub(crate) fn of_a_driver(r: &repo::Recipe) -> bool {
    r.doc
        .value
        .get("subject")
        .and_then(Value::as_str)
        .is_some_and(|s| s.starts_with("driver."))
}

/// What a step puts on the machine by name: the pins an `installer` or `fetch` step names (a
/// parameter expanded to its values) and the packages of a `pkg` step, as `<manager>:<name>`.
fn step_installs(step: &Value, params: Option<&Value>) -> Vec<String> {
    let s = |k: &str| step.get(k).and_then(Value::as_str).unwrap_or("");
    match s("kind") {
        "installer" | "fetch" => safety::expand_artifact(s("artifact"), params)
            .into_iter()
            .map(|a| format!("pin `{a}`"))
            .collect(),
        "pkg" => step
            .get("packages")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|p| p.get("name").and_then(Value::as_str))
            .map(|name| format!("package `{}:{name}`", s("manager")))
            .collect(),
        _ => Vec::new(),
    }
}

/// A driver is changed only by its own recipe (spec K15, D-K15-1, D-K15-5).
///
/// `C03_DRIVER_OUTSIDE_ITS_RECIPE`: a recipe whose subject is not a driver runs an installer on,
/// or fetches, a pin that a driver's recipe uses, or installs a package that a driver's recipe
/// installs. A driver change would then ride on an engine's path, where the verification gate
/// counts it as the engine's and a policy approves it with the engine's steps.
///
/// `C10_DERIVED_DRIVER_CHANGE` (a notice, beside `C03_SECOND_REVIEWER`): a variant of a driver's
/// recipe that needs an administrator and is `derived`. It is what a reviewer reads: such a
/// variant is offered with "not yet tested on hardware like yours" and is never a default.
fn driver_changes(kb: &Kb, safety: &[RecipeSafety], findings: &mut Findings) {
    let variants = |r: &repo::Recipe| -> Vec<Value> {
        r.doc
            .value
            .get("variants")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let mut owned: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    for r in kb.recipes.iter().filter(|r| of_a_driver(r)) {
        let params = r.doc.value.get("params");
        for v in variants(r) {
            for (_, steps) in crate::index::variant_step_lists(&v) {
                for what in steps.iter().flat_map(|st| step_installs(st, params)) {
                    owned.entry(what).or_insert_with(|| r.id().to_string());
                }
            }
        }
    }
    for r in kb.recipes.iter().filter(|r| !of_a_driver(r)) {
        let params = r.doc.value.get("params");
        for (vi, v) in variants(r).iter().enumerate() {
            for (list, steps) in crate::index::variant_step_lists(v) {
                for (si, st) in steps.iter().enumerate() {
                    for what in step_installs(st, params) {
                        let Some(driver) = owned.get(&what) else {
                            continue;
                        };
                        findings.error(
                            "C03_DRIVER_OUTSIDE_ITS_RECIPE",
                            &r.doc.rel,
                            r.doc.line(&format!("/variants/{vi}/{list}/{si}")),
                            format!(
                                "step `{}` uses {what}, which the driver recipe `{driver}` installs: a driver is changed only by its own recipe, which is offered and never part of another subject's path (spec K15, D-K15-1)",
                                st.get("id").and_then(Value::as_str).unwrap_or(""),
                            ),
                        );
                    }
                }
            }
        }
    }
    for (r, s) in kb.recipes.iter().zip(safety) {
        if !of_a_driver(r) {
            continue;
        }
        for (v, sv) in variants(r).iter().zip(&s.variants) {
            let derived =
                v.pointer("/provenance/status").and_then(Value::as_str) == Some("derived");
            if sv.class >= Class(3) && derived {
                findings.notice(
                    "C10_DERIVED_DRIVER_CHANGE",
                    &r.doc.rel,
                    variant_line(r, &sv.id),
                    format!(
                        "variant `{}` changes a driver as an administrator ({}) and is derived: it is offered with \"not yet tested on hardware like yours\", never as a default and never under a policy that approves without a person (spec K15, D-K15-5)",
                        sv.id,
                        sv.class.as_str()
                    ),
                );
            }
        }
    }
}

pub(crate) fn variant_line(r: &repo::Recipe, id: &str) -> Option<usize> {
    let vs = r.doc.value.get("variants")?.as_array()?;
    let i = vs
        .iter()
        .position(|v| v.get("id").and_then(Value::as_str) == Some(id))?;
    r.doc.line(&format!("/variants/{i}"))
}

/// Check 9 over every text file read (each line) and every file and folder name.
///
/// One exception (K14, D-K14-1): the address of a source of a derived row, in a file that a
/// source of `policy/citable-sources.yaml` names, and that list's own prefixes. A credited source
/// (K19, D-K19-2) is accepted wherever a citation stands, and by its names in `CREDITS.md` and
/// `NOTICE`. The structure of those files is read, so a name is accepted nowhere else in them; a
/// file name never is.
fn naming_check(kb: &Kb, list: &DenyList, findings: &mut Findings) {
    let message = "a deny-listed term appears here (naming rule; the list is confidential)";
    let citable = kb
        .citable
        .as_ref()
        .map(|d| Citable::from_value(&d.value))
        .unwrap_or_default();
    for (rel, text) in &kb.texts {
        for line in citable.scan_file(list, rel, text, true) {
            findings.error(naming::CODE, rel, Some(line), message);
        }
    }
    for p in &kb.paths {
        let name = p.rsplit('/').next().unwrap_or(p);
        if list.hits(name) {
            findings.error(
                naming::CODE,
                p,
                None,
                "a deny-listed term appears in this file or folder name",
            );
        }
    }
}
