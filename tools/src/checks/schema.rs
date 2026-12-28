//! Check 1 (frontmatter and data schemas) and the structural part of check 2 (recipe schema,
//! closed step vocabulary). Schema errors get a specific code where one exists (no source, brief
//! too long, no licence, unknown step kind, incomplete pin), otherwise the generic one.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::findings::Findings;
use crate::index::Index;
use crate::repo::{Doc, Kb};
use crate::schemas::{self, Keyword, SchemaError};
use crate::yaml::escape_segment;

pub const STEP_KINDS: &[&str] = &[
    "fetch",
    "unpack",
    "link",
    "py_env",
    "container",
    "run",
    "write_file",
    "os_setting",
    "pkg",
    "installer",
    "service",
    "probe",
    "http_check",
    "benchmark",
    "ask",
    "wait",
    "reboot",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum DocKind {
    Article,
    Recipe,
    Pins,
    Data,
}

/// Warn when the repository's schema files differ from the ones compiled into this `kb`.
pub fn drift(kb: &Kb, findings: &mut Findings) {
    let dir = kb.root.join("schema").join("1");
    if !dir.is_dir() {
        return;
    }
    for (name, text) in schemas::FILES {
        let rel = format!("schema/1/{name}");
        match std::fs::read_to_string(dir.join(name)) {
            Ok(t) if crate::util::normalise_text(&t) == crate::util::normalise_text(text) => {}
            Ok(_) => findings.warning(
                "C00_SCHEMA_DRIFT",
                &rel,
                None,
                "differs from the schema compiled into this kb binary; rebuild kb (validation used the compiled copy)",
            ),
            Err(_) => findings.warning("C00_SCHEMA_DRIFT", &rel, None, "missing from the repository"),
        }
    }
}

pub fn check(kb: &Kb, ix: &Index, findings: &mut Findings) {
    let s = schemas::get();
    // Articles: the schema of the type the location implies.
    let mut seen_ids: BTreeMap<String, String> = BTreeMap::new();
    for a in &kb.articles {
        let ty = a.ty();
        if ty != a.expected_type {
            findings.error(
                "C01_FRONTMATTER_SCHEMA",
                &a.rel,
                a.meta.line("/type"),
                format!(
                    "`type: {ty}` does not match the file's place in the layout (expected `{}`)",
                    a.expected_type
                ),
            );
        }
        let target = format!("article-{}.schema.json", a.expected_type);
        report(
            findings,
            &a.meta,
            DocKind::Article,
            &s.validate(&target, &a.meta.value),
            &BTreeSet::new(),
        );
        measured_buffers(a, findings);
        py_env_interface(a, findings);
        let id = a.id();
        if let Some(expected) = &a.expected_id
            && !id.is_empty()
            && id != expected
        {
            findings.error(
                "C05_ID_PATH_MISMATCH",
                &a.rel,
                a.meta.line("/id"),
                format!("id `{id}` does not match the file's place in the layout (expected `{expected}`)"),
            );
        }
        if !id.is_empty()
            && let Some(prev) = seen_ids.insert(id.to_string(), a.rel.clone())
        {
            findings.error(
                "C05_DUPLICATE_ID",
                &a.rel,
                a.meta.line("/id"),
                format!("id `{id}` is also used by {prev}"),
            );
        }
    }
    // Recipes: the closed step vocabulary first, then the schema minus what that already reported.
    let mut recipe_ids: BTreeMap<String, String> = BTreeMap::new();
    for r in &kb.recipes {
        let mut unknown = BTreeSet::new();
        for (vi, v) in r
            .doc
            .value
            .get("variants")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            for list in ["steps", "verify", "rollback"] {
                for (si, st) in v
                    .get(list)
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .enumerate()
                {
                    let ptr = format!("/variants/{vi}/{list}/{si}");
                    match st.get("kind").and_then(Value::as_str) {
                        Some(k) if STEP_KINDS.contains(&k) => {}
                        Some(k) => {
                            findings.error(
                                "C02_UNKNOWN_STEP_KIND",
                                &r.doc.rel,
                                r.doc.line(&format!("{ptr}/kind")),
                                format!(
                                    "step kind `{k}` is not in the closed vocabulary ({})",
                                    STEP_KINDS.join(", ")
                                ),
                            );
                            unknown.insert(ptr);
                        }
                        None => {}
                    }
                }
            }
        }
        report(
            findings,
            &r.doc,
            DocKind::Recipe,
            &s.validate("recipe.schema.json", &r.doc.value),
            &unknown,
        );
        let id = r.id();
        if !id.is_empty()
            && let Some(prev) = recipe_ids.insert(id.to_string(), r.doc.rel.clone())
        {
            findings.error(
                "C05_DUPLICATE_ID",
                &r.doc.rel,
                r.doc.line("/id"),
                format!("recipe id `{id}` is also used by {prev}"),
            );
        }
    }
    // Data files.
    let none = BTreeSet::new();
    let data = |doc: &Doc, target: &str, kind: DocKind, findings: &mut Findings| {
        report(findings, doc, kind, &s.validate(target, &doc.value), &none);
    };
    for (_, d) in &kb.services {
        data(d, "service.schema.json", DocKind::Data, findings);
    }
    for (_, d) in &kb.adapters {
        data(d, "adapter.schema.json", DocKind::Data, findings);
    }
    for d in &kb.artifacts {
        data(d, "artifacts.schema.json", DocKind::Pins, findings);
    }
    for d in &kb.scans {
        data(d, "scan.schema.json", DocKind::Data, findings);
        file_id(d, "scan/", "scan.", findings);
    }
    for d in &kb.bench {
        data(d, "bench-profile.schema.json", DocKind::Data, findings);
        file_id(d, "bench/profiles/", "bench.", findings);
    }
    for (name, d) in &kb.policy {
        data(
            d,
            &format!("policy-{name}.schema.json"),
            DocKind::Data,
            findings,
        );
        if name == "thresholds" {
            fill_labels(d, findings);
        }
    }
    if let Some(d) = &kb.citable {
        data(
            d,
            "policy-citable-sources.schema.json",
            DocKind::Data,
            findings,
        );
        citable_files(kb, d, findings);
        credits(kb, d, findings);
    }
    if let Some(d) = &kb.class_rules {
        data(d, "class-rules.schema.json", DocKind::Data, findings);
    }
    if let Some(d) = &kb.class_cards {
        data(d, "class-cards.schema.json", DocKind::Data, findings);
    }
    if let Some(d) = &kb.brains {
        data(d, "brains-catalogue.schema.json", DocKind::Data, findings);
    }
    if let Some(d) = &kb.live_brain {
        data(d, "live-brain.schema.json", DocKind::Data, findings);
    }
    if let Some(d) = &kb.providers {
        data(
            d,
            "provider-capabilities.schema.json",
            DocKind::Data,
            findings,
        );
    }
    if let Some(d) = &kb.questions {
        data(d, "agent-questions.schema.json", DocKind::Data, findings);
    }
    if let Some(d) = &kb.reasons {
        data(d, "agent-reasons.schema.json", DocKind::Data, findings);
    }
    for p in &kb.prompts {
        data(&p.meta, "agent-prompt.schema.json", DocKind::Data, findings);
    }
    for d in &kb.runs {
        data(d, "run-log.schema.json", DocKind::Data, findings);
    }
    if let Some(d) = &kb.priors {
        data(d, "result-priors.schema.json", DocKind::Data, findings);
        prior_ranges(d, findings);
        measured_by_hand(d, findings);
        refs_by_hand(d, findings);
        overhead_rows(d, findings);
    }
    if let Some(d) = &kb.measured {
        data(d, "result-measured.schema.json", DocKind::Data, findings);
    }
    measured(kb, findings);
    for row in &kb.rows {
        for e in s.validate("result-row.schema.json", &row.value) {
            findings.error(
                "C01_DATA_SCHEMA",
                &row.rel,
                Some(row.line),
                format!("{}: {}", show(&e.pointer), e.message),
            );
        }
        let c = row.value.get("conditions");
        let on_ac = c.and_then(|c| c.get("on_ac")).and_then(Value::as_bool);
        let throttled = c
            .and_then(|c| c.get("thermal_throttle"))
            .and_then(Value::as_bool);
        if on_ac == Some(false) || throttled == Some(true) {
            findings.error(
                "C01_ROW_REJECTED",
                &row.rel,
                Some(row.line),
                "a row measured on battery or while throttled is not accepted (design §6.1)",
            );
        }
        // A row taken while the profile's own conditions did not hold is evidence of the load,
        // not of the hardware: it stays on the machine that measured it.
        if c.and_then(|c| c.get("require_held"))
            .and_then(Value::as_bool)
            == Some(false)
        {
            findings.error(
                "C01_ROW_REJECTED",
                &row.rel,
                Some(row.line),
                "a row taken while its profile's `require` did not hold is kept where it was measured and is not shared",
            );
        }
        // A tier candidate's row names its file twice: by the hub's digest and by the measured
        // file's. They are one file, or the row says two things (KR-FCAND-3).
        if let Some(model) = row.value.get("model")
            && let Some(hub) = model
                .get("hub")
                .and_then(|h| h.get("sha256"))
                .and_then(Value::as_str)
            && let Some(measured) = model.get("sha256").and_then(Value::as_str)
            && hub != measured
        {
            findings.error(
                "C01_ROW_HUB_DIGEST",
                &row.rel,
                Some(row.line),
                "`model.hub.sha256` is not the row's `model.sha256`: a row names one measured file, and the hub's digest is that file's (KR-FCAND-3)",
            );
        }
    }
    super::published::check(kb, findings);
    // Unique ids across files.
    dup_ids(
        kb.artifacts.iter().flat_map(|d| list_items(d, None)),
        "artifact",
        findings,
    );
    dup_ids(
        kb.services.iter().flat_map(|(_, d)| {
            d.value
                .get("service")
                .map(|s| (d, "/service".to_string(), s))
        }),
        "service",
        findings,
    );
    dup_ids(
        kb.scans.iter().map(|d| (d, String::new(), &d.value)),
        "scan",
        findings,
    );
    dup_ids(
        kb.bench.iter().map(|d| (d, String::new(), &d.value)),
        "benchmark profile",
        findings,
    );
    dup_ids(
        kb.prompts
            .iter()
            .map(|p| (&p.meta, String::new(), &p.meta.value)),
        "prompt",
        findings,
    );
    for (doc, key) in [
        (&kb.brains, "brains"),
        (&kb.live_brain, "brains"),
        (&kb.providers, "providers"),
        (&kb.questions, "questions"),
        (&kb.reasons, "reasons"),
    ] {
        if let Some(d) = doc {
            dup_ids(list_items(d, Some(key)), key, findings);
        }
    }
    if let Some(d) = &kb.priors {
        dup_ids(list_items(d, Some("priors")), "prior", findings);
    }
    if let Some(d) = &kb.citable {
        dup_ids(list_items(d, Some("sources")), "citable source", findings);
    }
    let mut row_ids = BTreeMap::new();
    for row in &kb.rows {
        if let Some(id) = row.value.get("row_id").and_then(Value::as_str)
            && let Some(prev) = row_ids.insert(id.to_string(), format!("{}:{}", row.rel, row.line))
        {
            findings.error(
                "C05_DUPLICATE_ID",
                &row.rel,
                Some(row.line),
                format!("row id `{id}` is also used at {prev}"),
            );
        }
    }
    for d in &kb.runs {
        let stem = d
            .rel
            .rsplit('/')
            .next()
            .unwrap_or("")
            .trim_end_matches(".json");
        if let Some(id) = d.value.get("run_id").and_then(Value::as_str)
            && id != stem
        {
            findings.error(
                "C05_ID_PATH_MISMATCH",
                &d.rel,
                Some(1),
                format!("run_id `{id}` does not match the file name"),
            );
        }
    }
    let _ = ix;
}

/// A buffer term that rests on this project's own recorded loads is read only by a Fire that
/// knows the word.
///
/// `measured` joined the list of what a term may rest on after Fire had shipped a reader with a
/// closed list of two. Such a Fire cannot read the engine's article at all once one term says
/// `measured`, and so cannot plan anything on that engine. The schema allows the word; this
/// warning is there so that the first article to use it is not merged without the release that
/// carries it saying which Fire it needs (`kb compile --min-fire-version`).
///
/// `snapshots_per_sequence`, the third shape of a term, is in the same place: that reader treats
/// a property it does not know as a term it cannot size (`C01_BUFFER_SNAPSHOTS`). So is
/// `tokens_per_sliding_cache`, the fourth (`C01_BUFFER_SLIDING`).
/// A runtime's `py_env` interface builds an environment from a lock into a folder: its argument
/// array names both (K04, D-K04-6).
fn py_env_interface(a: &crate::repo::Article, findings: &mut Findings) {
    let Some(args) = a
        .meta
        .value
        .pointer("/py_env/args")
        .and_then(Value::as_array)
    else {
        return;
    };
    for needed in ["{dest}", "{lock}"] {
        if !args.iter().any(|x| x.as_str() == Some(needed)) {
            findings.error(
                "C01_PY_ENV_INTERFACE",
                &a.rel,
                a.meta.line("/py_env/args"),
                format!("`py_env.args` never uses `{needed}`: the tool builds an environment from the lock (`{{lock}}`) into the folder (`{{dest}}`)"),
            );
        }
    }
}

fn measured_buffers(a: &crate::repo::Article, findings: &mut Findings) {
    for (i, term) in a
        .meta
        .value
        .get("buffers")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        if term.get("basis").and_then(Value::as_str) == Some("measured") {
            findings.warning(
                "C01_BUFFER_MEASURED",
                &a.rel,
                a.meta.line(&format!("/buffers/{i}/basis")),
                "a `measured` buffer term is read only by a Fire that knows the word: an older one cannot plan on this engine at all, so the release that first carries it must name the Fire it needs (`--min-fire-version`)",
            );
        }
        // The third shape came after the same reader: a property it does not know is a term it
        // cannot size, so to it the whole engine is one it cannot plan on.
        if term.get("snapshots_per_sequence").is_some() {
            findings.warning(
                "C01_BUFFER_SNAPSHOTS",
                &a.rel,
                a.meta.line(&format!("/buffers/{i}/snapshots_per_sequence")),
                "a buffer term in copies of a sequence's state is read only by a Fire that knows the shape: an older one cannot plan on this engine at all, so a release that carries it must name the Fire it needs (`--min-fire-version`)",
            );
        }
        // So did the fourth: the cells each sliding cache keeps beyond its windows (K06,
        // R-K06-2), which a Fire from before ever-co/fire's D-F06-62 cannot size.
        if term.get("tokens_per_sliding_cache").is_some() {
            findings.warning(
                "C01_BUFFER_SLIDING",
                &a.rel,
                a.meta.line(&format!("/buffers/{i}/tokens_per_sliding_cache")),
                "a buffer term in cells beyond a sliding cache's windows is read only by a Fire that knows the shape: an older one cannot plan on this engine at all, so a release that carries it must name the Fire it needs (`--min-fire-version`)",
            );
        }
    }
}

/// The labels of how full a plan is (K14, D-K14-22) are read in order: a plan takes the first
/// entry its share is below. So every entry but the last states `below`, each higher than the one
/// before, and the last states none and takes the rest. A list that breaks this has an entry no
/// plan can ever take, or a share no entry takes.
fn fill_labels(d: &Doc, findings: &mut Findings) {
    let Some(labels) = d.value.get("fill_labels").and_then(Value::as_array) else {
        return;
    };
    let mut seen = BTreeSet::new();
    let mut highest: Option<f64> = None;
    for (i, label) in labels.iter().enumerate() {
        let id = label.get("id").and_then(Value::as_str).unwrap_or("");
        let last = i + 1 == labels.len();
        let mut bad = |ptr: &str, message: String| {
            findings.error(
                "C01_FILL_LABELS",
                &d.rel,
                d.line(&format!("/fill_labels/{i}{ptr}"))
                    .or_else(|| d.line("/fill_labels")),
                message,
            );
        };
        if !id.is_empty() && !seen.insert(id.to_string()) {
            bad("/id", format!("`fill_labels`: the id `{id}` is used twice"));
        }
        match (label.get("below").and_then(Value::as_f64), last) {
            (None, false) => bad(
                "",
                format!(
                    "`fill_labels`: `{id}` states no `below` and is not the last entry, so no entry after it is ever taken"
                ),
            ),
            (Some(_), true) => bad(
                "/below",
                format!(
                    "`fill_labels`: the last entry `{id}` states `below`, so a plan that fills more has no label; the last entry states none and takes the rest"
                ),
            ),
            (Some(below), false) => {
                if let Some(h) = highest
                    && below <= h
                {
                    bad(
                        "/below",
                        format!(
                            "`fill_labels`: `{id}` is below {below}, which is not above the {h} of the entry before it, so no plan ever takes it"
                        ),
                    );
                }
                highest = Some(highest.map_or(below, |h| h.max(below)));
            }
            (None, true) => {}
        }
    }
}

/// A row of the fixed cost per token is read only by a Fire that knows the word (K14, D-K14-16).
///
/// Fire reads a prior's `coefficient` as a closed list, so one row with a word it does not know
/// makes the whole table unreadable to it, and with the table every estimate. The schema allows
/// the word; this warning is there so that the first row to use it is not merged before the Fire
/// that reads it (`R-K14-4`).
fn overhead_rows(d: &Doc, findings: &mut Findings) {
    for (i, p) in d
        .value
        .get("priors")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        if p.get("coefficient").and_then(Value::as_str) == Some("token_overhead_ms") {
            let id = p.get("id").and_then(Value::as_str).unwrap_or("");
            findings.warning(
                "C01_PRIOR_OVERHEAD",
                &d.rel,
                d.line(&format!("/priors/{i}/coefficient")),
                format!("prior `{id}`: a `token_overhead_ms` row is read only by a Fire that knows the word: an older one cannot read the prior table at all, so the row merges after Fire reads it"),
            );
        }
    }
}

/// `source_refs` is what `kb compile` writes in place of a cited source's address, never in the
/// reviewed table by hand (K14, D-K14-9): typed in, it would be a citation with nothing behind it.
fn refs_by_hand(d: &Doc, findings: &mut Findings) {
    for (i, p) in d
        .value
        .get("priors")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        if p.get("source_refs").is_some() {
            let id = p.get("id").and_then(Value::as_str).unwrap_or("");
            findings.error(
                "C01_PRIOR_REFS_BY_HAND",
                &d.rel,
                d.line(&format!("/priors/{i}/source_refs")),
                format!("prior `{id}`: `source_refs` is what `kb compile` writes for a source that policy/citable-sources.yaml lists; the table states the source itself, in `sources`"),
            );
        }
    }
}

/// `basis: measured` is written by `kb compile` from `results/measured.json`, never in the
/// reviewed table by hand (K09, D-K09-5): a value typed in as measured would carry the word without
/// the rows.
fn measured_by_hand(d: &Doc, findings: &mut Findings) {
    for (i, p) in d
        .value
        .get("priors")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        if p.get("basis").and_then(Value::as_str) == Some("measured") {
            let id = p.get("id").and_then(Value::as_str).unwrap_or("");
            findings.error(
                "C01_PRIOR_MEASURED_BY_HAND",
                &d.rel,
                d.line(&format!("/priors/{i}/basis")),
                format!("prior `{id}`: `measured` is what `kb results` and `kb compile` write from the rows; the table states `derived` or `proposal`"),
            );
        }
    }
}

/// `results/measured.json` is what `kb results` writes from these rows and this policy, and names
/// only priors of the table (K09, D-K09-6). An absent file means nothing was pooled.
fn measured(kb: &Kb, findings: &mut Findings) {
    let rel = crate::results::MEASURED_REL;
    let generated = crate::results::generate(kb);
    let ids: Vec<&str> = kb
        .priors
        .as_ref()
        .and_then(|d| d.value.get("priors"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|p| p.get("id").and_then(Value::as_str))
        .collect();
    let Some(d) = &kb.measured else {
        if !crate::results::is_empty(&generated) {
            findings.error(
                "C05_RESULTS_STALE",
                rel,
                None,
                "the rows give measured or pending priors and results/measured.json is missing: run `kb results`",
            );
        }
        return;
    };
    for key in ["measured", "pending"] {
        for (i, entry) in d
            .value
            .get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let id = entry.get("id").and_then(Value::as_str).unwrap_or("");
            if !ids.contains(&id) {
                findings.error(
                    "C05_MEASURED_UNKNOWN_PRIOR",
                    &d.rel,
                    d.line(&format!("/{key}/{i}/id")),
                    format!("`{id}` is not a prior of results/priors.yaml"),
                );
            }
        }
    }
    if d.value != generated {
        findings.error(
            "C05_RESULTS_STALE",
            &d.rel,
            Some(1),
            "not what `kb results` writes from these rows and this policy (generated files are never edited by hand): run `kb results`",
        );
    }
}

/// A prior's `low`, `value` and `high` stand in that order.
///
/// The schema types each of the three and cannot compare one with another. A range that does not
/// hold its own value is a slip in transcription, and the estimator would show it to a user as
/// the range of an estimate, so it is refused here rather than read there.
fn prior_ranges(d: &Doc, findings: &mut Findings) {
    for (i, p) in d
        .value
        .get("priors")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        let num = |k: &str| p.get(k).and_then(Value::as_f64);
        let Some(value) = num("value") else {
            continue;
        };
        let id = p.get("id").and_then(Value::as_str).unwrap_or("");
        if let Some(low) = num("low")
            && low > value
        {
            findings.error(
                "C01_PRIOR_RANGE",
                &d.rel,
                d.line(&format!("/priors/{i}/low")),
                format!("prior `{id}`: `low` {low} is above its `value` {value}"),
            );
        }
        if let Some(high) = num("high")
            && high < value
        {
            findings.error(
                "C01_PRIOR_RANGE",
                &d.rel,
                d.line(&format!("/priors/{i}/high")),
                format!("prior `{id}`: `high` {high} is below its `value` {value}"),
            );
        }
    }
}

/// A citable source names the files whose derived rows may cite it (K14, D-K14-2). A path that is
/// no file of this repository excepts nothing and is most likely a slip of the pen.
fn citable_files(kb: &Kb, d: &Doc, findings: &mut Findings) {
    for (i, s) in d
        .value
        .get("sources")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        for (j, p) in s
            .get("cited_in")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let Some(path) = p.as_str() else { continue };
            if !kb.texts.iter().any(|(rel, _)| rel == path) {
                findings.error(
                    "C05_UNRESOLVED_REF",
                    &d.rel,
                    d.line(&format!("/sources/{i}/cited_in/{j}")),
                    format!("`cited_in` names `{path}`, which is no text file of this repository"),
                );
            }
        }
    }
}

/// What a section of `CREDITS.md` states, each as the start of a line of it.
pub(super) const CREDIT_LINES: &[&str] = &["- Licence: ", "- Taken: ", "- Read: "];

/// Every credited source has its section in `CREDITS.md`, under a heading that names
/// `<owner>/<repository>`, with the licence, what was taken and when it was read (K19, D-K19-4). A
/// finding speaks of the source by its `id`: the name may be on the deny-list.
fn credits(kb: &Kb, d: &Doc, findings: &mut Findings) {
    let text = kb
        .texts
        .iter()
        .find(|(rel, _)| rel == crate::citable::CREDITS)
        .map(|(_, text)| text.as_str())
        .unwrap_or_default();
    for credit in crate::citable::Citable::credits(&d.value) {
        let mut pointer = format!("/sources/{}/url_prefix", credit.entry);
        let mut shown = format!("credited source `{}`", credit.id);
        if let Some(i) = credit.repository {
            pointer = format!("/sources/{}/repositories/{i}", credit.entry);
            shown.push_str(&format!(" (its `repositories` entry {})", i + 1));
        }
        let mut refuse = |why: String| {
            findings.error(
                "C11_CREDIT_MISSING",
                &d.rel,
                d.line(&pointer),
                format!("{shown}: {why}"),
            );
        };
        let sections = credit_sections(text, &credit.heading);
        if sections.len() > 1 {
            refuse(format!(
                "{} has {} sections headed with it, and one says what is taken",
                crate::citable::CREDITS,
                sections.len()
            ));
        }
        let Some(section) = sections.first() else {
            refuse(format!(
                "{} has no section headed with its owner and repository",
                crate::citable::CREDITS
            ));
            continue;
        };
        for wanted in CREDIT_LINES {
            let states_it = |l: &&str| l.strip_prefix(wanted).is_some_and(|v| !v.trim().is_empty());
            if !section.iter().any(states_it) {
                refuse(format!(
                    "its section of {} has no line `{}`",
                    crate::citable::CREDITS,
                    wanted.trim_end()
                ));
            }
        }
        let states_another = section
            .iter()
            .filter_map(|l| l.strip_prefix(CREDIT_LINES[0]))
            .any(|stated| !is_licence(stated, &credit.licence));
        if states_another {
            refuse(format!(
                "its section of {} states another licence than the list",
                crate::citable::CREDITS
            ));
        }
    }
}

/// Whether what a section states after `Licence:` is `licence` and no other: the identifier alone,
/// or with the holder after a comma or in brackets. `MIT OR …` and `MIT-0` are other licences.
pub(super) fn is_licence(stated: &str, licence: &str) -> bool {
    stated.trim().strip_prefix(licence).is_some_and(|rest| {
        rest.is_empty() || rest.starts_with(',') || rest.trim_start().starts_with('(')
    })
}

/// The lines under each heading of `CREDITS.md` that names `repository`, alone or among others
/// separated by commas.
pub(super) fn credit_sections<'a>(text: &'a str, repository: &str) -> Vec<Vec<&'a str>> {
    let mut sections: Vec<Vec<&str>> = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        if let Some(names) = line.strip_prefix("## ") {
            inside = names.split(',').any(|name| name.trim() == repository);
            if inside {
                sections.push(Vec::new());
            }
        } else if inside && let Some(section) = sections.last_mut() {
            section.push(line);
        }
    }
    sections
}

fn list_items<'a>(d: &'a Doc, key: Option<&str>) -> Vec<(&'a Doc, String, &'a Value)> {
    let (base, list) = match key {
        Some(k) => (format!("/{k}"), d.value.get(k).and_then(Value::as_array)),
        None => (String::new(), d.value.as_array()),
    };
    list.into_iter()
        .flatten()
        .enumerate()
        .map(|(i, v)| (d, format!("{base}/{i}"), v))
        .collect()
}

fn dup_ids<'a>(
    items: impl IntoIterator<Item = (&'a Doc, String, &'a Value)>,
    what: &str,
    findings: &mut Findings,
) {
    let mut seen: BTreeMap<String, String> = BTreeMap::new();
    for (doc, ptr, v) in items {
        let Some(id) = v.get("id").and_then(Value::as_str) else {
            continue;
        };
        let here = match doc.line(&ptr) {
            Some(l) => format!("{}:{l}", doc.rel),
            None => doc.rel.clone(),
        };
        if let Some(prev) = seen.insert(id.to_string(), here) {
            findings.error(
                "C05_DUPLICATE_ID",
                &doc.rel,
                doc.line(&format!("{ptr}/id")),
                format!("{what} id `{id}` is also used at {prev}"),
            );
        }
    }
}

/// `scan/<x>.yaml` holds `scan.<x>`; `bench/profiles/<x>.yaml` holds `bench.<x>`.
fn file_id(d: &Doc, dir: &str, prefix: &str, findings: &mut Findings) {
    let stem = d
        .rel
        .strip_prefix(dir)
        .and_then(|s| s.strip_suffix(".yaml"))
        .unwrap_or("");
    if let Some(id) = d.value.get("id").and_then(Value::as_str)
        && id != format!("{prefix}{stem}")
    {
        findings.error(
            "C05_ID_PATH_MISMATCH",
            &d.rel,
            d.line("/id"),
            format!("id `{id}` does not match the file name (expected `{prefix}{stem}`)"),
        );
    }
}

fn show(pointer: &str) -> String {
    if pointer.is_empty() {
        "(top level)".to_string()
    } else {
        pointer.to_string()
    }
}

/// Turn schema errors into findings with the most specific code available.
fn report(
    findings: &mut Findings,
    doc: &Doc,
    kind: DocKind,
    errors: &[SchemaError],
    skip_under: &BTreeSet<String>,
) {
    for e in errors {
        if skip_under
            .iter()
            .any(|p| e.pointer == *p || e.pointer.starts_with(&format!("{p}/")))
        {
            continue;
        }
        // Predicates have their own, more precise lint (check 4); the schema still reports shape.
        let (code, line) = classify(doc, kind, e);
        findings.error(
            code,
            &doc.rel,
            line,
            format!("{}: {}", show(&e.pointer), e.message),
        );
    }
}

fn classify(doc: &Doc, kind: DocKind, e: &SchemaError) -> (&'static str, Option<usize>) {
    let line = match &e.keyword {
        Keyword::AdditionalProperty(keys) if !keys.is_empty() => {
            doc.line(&format!("{}/{}", e.pointer, escape_segment(&keys[0])))
        }
        _ => doc.line(&e.pointer),
    };
    let p = e.pointer.as_str();
    let code = match (kind, &e.keyword) {
        (DocKind::Article, Keyword::Required(f)) if p.is_empty() && f == "sources" => {
            "C07_NO_SOURCE"
        }
        (DocKind::Article, Keyword::MinItems) if p == "/sources" => "C07_NO_SOURCE",
        (_, Keyword::Required(f))
            if f == "read" && (p.contains("/sources/") || p.contains("/derived_from/")) =>
        {
            "C07_NO_READ_DATE"
        }
        (DocKind::Article, Keyword::MaxLength) if p == "/brief" => "C08_BRIEF_TOO_LONG",
        (DocKind::Article, Keyword::Required(f)) if p.is_empty() && f == "licence" => {
            "C11_NO_LICENCE"
        }
        (DocKind::Article, _) => "C01_FRONTMATTER_SCHEMA",
        // A parameter that reads the plan or the profile and does not say which fact: its name
        // would be the only thing left to go by, and a name carries no meaning.
        (DocKind::Recipe, Keyword::Required(f)) if f == "fact" && p.starts_with("/params/") => {
            "C02_PARAM_NO_FACT"
        }
        (DocKind::Recipe, _) => "C02_RECIPE_SCHEMA",
        // A pin that lacks what a download or an unpack is checked against.
        (DocKind::Pins, Keyword::Required(f)) if f == "bytes" || f == "sha256" || f == "format" => {
            "C06_PIN_INCOMPLETE"
        }
        (DocKind::Pins, _) | (DocKind::Data, _) => "C01_DATA_SCHEMA",
    };
    (code, line)
}
