//! Check 2, the rules beyond the schema (design §5.2): ids, typed parameters, no URL, argv
//! without concatenation, paths under Fire's roots, verification, failure alternatives, and no two
//! variants that can match one profile at the same priority.

use std::collections::BTreeSet;

use serde_json::{Map, Value};

use super::predicates::{
    FactType, is_integer, is_load_fact, load_outside_bench, resolve, version_cmp,
};
use crate::findings::Findings;
use crate::index::{Index, param_ref, placeholders};
use crate::repo::{Article, Doc, Kb, Recipe};
use crate::safety::{Class, installer_has_no_inverse, recipe_safety, step_class};

/// Fire's roots a recipe path may start with (architecture §12).
pub const FIRE_ROOTS: &[&str] = &["engines", "envs", "models"];

/// The built-in references, without their braces (recipe.schema.json, `builtin_ref`): the two
/// fields of the subject article's `pin` a path may name. Every other reference is a declared
/// parameter, and no parameter has a dot in its name.
pub const BUILTIN_REFS: &[&str] = &["pin.build", "pin.version"];

/// The card selectors that do not name one value, which is what a parameter reads.
const NOT_ONE_VALUE: &[&str] = &["gpus[any]", "gpus[all]", "gpus[candidate]"];

pub fn check(kb: &Kb, ix: &Index, findings: &mut Findings) {
    for r in &kb.recipes {
        check_recipe(r, ix, findings);
    }
    for (_, doc) in &kb.adapters {
        for (ptr, s) in strings(&doc.value, "") {
            if looks_like_url(s) {
                findings.error(
                    "C02_URL_IN_RECIPE",
                    &doc.rel,
                    doc.line(&ptr),
                    "an adapter cannot carry a URL",
                );
            }
        }
    }
}

/// Why Fire's matcher refuses a pattern that is searched for, as far as that can be told without
/// its parser: it is not anchored, and a `\` escapes only a character that is no letter and no
/// digit (a letter or a digit after one is a class of another dialect, `\s`, `\d`, `\w`).
fn searched_pattern_refused(pattern: &str) -> Option<String> {
    if pattern.starts_with('^') {
        return Some(
            "a pattern that is searched for is not anchored, so it does not start with `^`".into(),
        );
    }
    let mut escaped = false;
    for character in pattern.chars() {
        if escaped {
            if character.is_ascii_alphanumeric() {
                return Some(format!(
                    "`\\{character}` is a class of another dialect, and the matcher that searches has none: a `\\` escapes only a character that is no letter and no digit; write the characters, or a class of them"
                ));
            }
            escaped = false;
        } else {
            escaped = character == '\\';
        }
    }
    None
}

fn check_recipe(r: &Recipe, ix: &Index, findings: &mut Findings) {
    let rel = &r.doc.rel;
    let v = &r.doc.value;
    let empty = Map::new();
    let params = v.get("params").and_then(Value::as_object).unwrap_or(&empty);
    let subject = ix.subject_of(r);

    // Ids: <subject id>/<verb>, the verb is the file name, the subject is the folder's article.
    let id = r.id();
    let verb = v.get("verb").and_then(Value::as_str).unwrap_or("");
    let subj = v.get("subject").and_then(Value::as_str).unwrap_or("");
    if verb != r.stem {
        findings.error(
            "C02_ID_MISMATCH",
            rel,
            r.doc.line("/verb"),
            format!("verb `{verb}` but the file is `{}.yaml`", r.stem),
        );
    }
    match subject {
        Some(a) => {
            if subj != a.id() {
                findings.error(
                    "C02_ID_MISMATCH",
                    rel,
                    r.doc.line("/subject"),
                    format!("subject `{subj}` but the recipe sits beside `{}`", a.id()),
                );
            }
            let want = format!("{}/{}", a.id(), r.stem);
            if id != want {
                findings.error(
                    "C02_ID_MISMATCH",
                    rel,
                    r.doc.line("/id"),
                    format!("id `{id}` should be `{want}`"),
                );
            }
        }
        None => findings.error(
            "C05_UNRESOLVED_REF",
            rel,
            Some(1),
            format!("no article.md in {} for this recipe's subject", r.folder),
        ),
    }

    // No URL anywhere but in provenance sources.
    for (ptr, s) in strings(v, "") {
        if is_provenance(&ptr) {
            continue;
        }
        if looks_like_url(s) {
            findings.error(
                "C02_URL_IN_RECIPE",
                rel,
                r.doc.line(&ptr),
                "a recipe cannot carry a URL; downloads are artifact ids pinned under artifacts/ (design §5.2)",
            );
        }
    }

    // Parameters: defaults fit their type; fire_path defaults stay under the roots.
    let no_captures = BTreeSet::new();
    let scope = Scope {
        params,
        subject,
        captures: &no_captures,
    };
    for (name, p) in params {
        let ptr = format!("/params/{name}");
        let ty = p.get("type").and_then(Value::as_str).unwrap_or("");
        if let Some(why) = reserved_name_problem(name, p) {
            findings.error("C02_RESERVED_NAME", rel, r.doc.line(&ptr), why);
        }
        if let Some(d) = p.get("default") {
            let ok = match ty {
                "enum" => p
                    .get("values")
                    .and_then(Value::as_array)
                    .is_some_and(|vals| vals.contains(d)),
                "int" => d.as_i64().is_some_and(|x| {
                    let min = p
                        .pointer("/range/min")
                        .and_then(Value::as_i64)
                        .unwrap_or(i64::MIN);
                    let max = p
                        .pointer("/range/max")
                        .and_then(Value::as_i64)
                        .unwrap_or(i64::MAX);
                    (min..=max).contains(&x)
                }),
                "bool" => d.is_boolean(),
                _ => d.is_string(),
            };
            if !ok {
                findings.error(
                    "C02_UNTYPED_PARAM",
                    rel,
                    r.doc.line(&format!("{ptr}/default")),
                    format!("default of `{name}` does not fit its type"),
                );
            }
        }
        if let (Some(min), Some(max)) = (
            p.pointer("/range/min").and_then(Value::as_i64),
            p.pointer("/range/max").and_then(Value::as_i64),
        ) && min > max
        {
            findings.error(
                "C02_UNTYPED_PARAM",
                rel,
                r.doc.line(&format!("{ptr}/range")),
                format!("range of `{name}` is empty"),
            );
        }
        if p.get("ref").and_then(Value::as_str) == Some("fire_path")
            && let Some(d) = p.get("default").and_then(Value::as_str)
        {
            if let Err(why) = check_path(d, params, 0) {
                findings.error(
                    "C02_PATH_OUTSIDE_ROOTS",
                    rel,
                    r.doc.line(&format!("{ptr}/default")),
                    why,
                );
            }
            check_placeholders(d, &format!("{ptr}/default"), true, &scope, &r.doc, findings);
        }
        if let Some(fact) = p.get("fact").and_then(Value::as_str) {
            for (code, why) in param_fact_problems(name, p, fact) {
                findings.error(code, rel, r.doc.line(&format!("{ptr}/fact")), why);
            }
        }
    }

    let variants: Vec<&Value> = v
        .get("variants")
        .and_then(Value::as_array)
        .map(|a| a.iter().collect())
        .unwrap_or_default();
    let variant_ids: Vec<&str> = variants
        .iter()
        .filter_map(|x| x.get("id").and_then(Value::as_str))
        .collect();
    let mut seen = BTreeSet::new();
    for (vi, var) in variants.iter().enumerate() {
        let vptr = format!("/variants/{vi}");
        let vid = var.get("id").and_then(Value::as_str).unwrap_or("");
        if !seen.insert(vid) {
            findings.error(
                "C02_RECIPE_SCHEMA",
                rel,
                r.doc.line(&format!("{vptr}/id")),
                format!("variant id `{vid}` is used twice"),
            );
        }
        // Verification where required.
        let verify = var.get("verify").and_then(Value::as_array);
        if matches!(verb, "install" | "serve" | "update") && verify.is_none_or(|a| a.is_empty()) {
            findings.error(
                "C02_VERIFY_MISSING",
                rel,
                r.doc.line(&vptr),
                format!(
                    "variant `{vid}`: every {verb} variant needs a non-empty `verify` (design §5.2)"
                ),
            );
        }
        if verb == "serve"
            && let Some(steps) = verify
            && !steps.is_empty()
            && !steps.iter().any(|s| {
                let k = s.get("kind").and_then(Value::as_str);
                k == Some("benchmark")
                    || (k == Some("http_check")
                        && s.pointer("/request/method").and_then(Value::as_str) == Some("POST"))
            })
        {
            findings.error(
                "C02_SERVE_VERIFY_NO_REQUEST",
                rel,
                r.doc.line(&format!("{vptr}/verify")),
                format!("variant `{vid}`: a serve verify needs a real request through the service (a POST http_check or a benchmark), not only a health check"),
            );
        }
        // Steps. What any step of the variant captures is known before the first is checked, so
        // that a reference to a captured value is refused wherever it stands.
        let captures: BTreeSet<String> = ["steps", "verify", "rollback"]
            .iter()
            .flat_map(|list| {
                var.get(*list)
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
            })
            .flat_map(capture_names)
            .collect();
        let scope = Scope {
            params,
            subject,
            captures: &captures,
        };
        let mut step_ids = BTreeSet::new();
        for list in ["steps", "verify", "rollback"] {
            let steps: &[Value] = var
                .get(list)
                .and_then(Value::as_array)
                .map_or(&[], Vec::as_slice);
            for (si, st) in steps.iter().enumerate() {
                let sptr = format!("{vptr}/{list}/{si}");
                let sid = st.get("id").and_then(Value::as_str).unwrap_or("");
                if !sid.is_empty() && !step_ids.insert(sid.to_string()) {
                    findings.error(
                        "C02_DUPLICATE_STEP_ID",
                        rel,
                        r.doc.line(&format!("{sptr}/id")),
                        format!("step id `{sid}` is used twice in variant `{vid}`"),
                    );
                }
                check_step(st, &sptr, &scope, r, ix.kb, findings);
                // A changed kernel line is used only after a restart, so the restart is a step of
                // the same list (K04, D-K04-4).
                if is_setting(st, "boot_param")
                    && !steps[si + 1..]
                        .iter()
                        .any(|later| later.get("kind").and_then(Value::as_str) == Some("reboot"))
                {
                    findings.error(
                        "C02_BOOT_PARAM_NO_REBOOT",
                        rel,
                        r.doc.line(&sptr),
                        format!("step `{sid}` sets a boot parameter, and no `reboot` step follows it in the `{list}` of variant `{vid}`: the kernel reads its line only when the machine starts"),
                    );
                }
                // Why a step needs an administrator is said only of one that does (D-K04-13).
                if st.get("why_elevated").is_some() {
                    let class = step_class(st, v.get("params"), ix);
                    if class < Class(3) {
                        findings.error(
                            "C02_WHY_ELEVATED",
                            rel,
                            r.doc.line(&format!("{sptr}/why_elevated")),
                            format!("step `{sid}` is {} and states `why_elevated`: only a step of class S3 or S4 needs an administrator", class.as_str()),
                        );
                    }
                }
                // The index marks an installer nothing can undo; the recipe may not say otherwise
                // (D-K04-8).
                if list == "steps"
                    && st.get("irreversible").and_then(Value::as_bool) == Some(false)
                    && installer_has_no_inverse(r, var, st, ix)
                {
                    findings.error(
                        "C02_INSTALLER_IRREVERSIBLE",
                        rel,
                        r.doc.line(&format!("{sptr}/irreversible")),
                        format!("step `{sid}` says `irreversible: false`, and nothing can undo it: variant `{vid}` declares no `rollback` steps, the subject has no `uninstall` recipe, and its installer is no `deb` or `rpm` package"),
                    );
                }
            }
        }
        // Failure alternatives.
        if let Some(of) = var.get("on_failure").and_then(Value::as_object) {
            for (step, alts) in of {
                let optr = format!("{vptr}/on_failure/{step}");
                if !step_ids.contains(step) {
                    findings.error(
                        "C02_BAD_ALTERNATIVE",
                        rel,
                        r.doc.line(&optr),
                        format!(
                            "on_failure names step `{step}`, which variant `{vid}` does not have"
                        ),
                    );
                }
                for (ai, alt) in alts.as_array().into_iter().flatten().enumerate() {
                    let aptr = format!("{optr}/{ai}");
                    let doing = alt.get("do").and_then(Value::as_str).unwrap_or("");
                    if doing == "switch_variant"
                        && let Some(to) = alt.get("to").and_then(Value::as_str)
                    {
                        let ok = if to.contains('/') {
                            to != id && ix.recipes.contains_key(to)
                        } else {
                            to != vid && variant_ids.contains(&to)
                        };
                        if !ok {
                            let why = if to == id || to == vid {
                                "it names this one itself"
                            } else {
                                "no such other variant or recipe"
                            };
                            findings.error(
                                "C02_BAD_ALTERNATIVE",
                                rel,
                                r.doc.line(&format!("{aptr}/to")),
                                format!("switch_variant to `{to}`: {why}"),
                            );
                        }
                        // A switch is carried out without a new approval where the classes
                        // allow it, and a driver change is never reached that way (spec K15,
                        // D-K15-5): no failed step's alternative names a driver's recipe, the
                        // driver's own failed check included. Another variant of the same
                        // recipe is named without a `/` and is not this rule's business.
                        if ok && to.contains('/') && to.starts_with("driver.") {
                            findings.error(
                                "C02_BAD_ALTERNATIVE",
                                rel,
                                r.doc.line(&format!("{aptr}/to")),
                                format!(
                                    "switch_variant to `{to}`: a driver's recipe is offered to a person and is never the alternative of a failed step, a step of the same driver's recipes included"
                                ),
                            );
                        }
                    }
                    if let Some(with) = alt.get("with").and_then(Value::as_object) {
                        for (pname, tr) in with {
                            if let Err(why) = check_transform(pname, tr, params) {
                                findings.error(
                                    "C02_BAD_ALTERNATIVE",
                                    rel,
                                    r.doc.line(&format!("{aptr}/with")),
                                    why,
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    // Two variants that can match one profile at the same priority. One that needs an
    // administrator beside one that needs none is the recipe's statement that the two give the
    // same, and Fire selects the one that needs none (spec F04, D-F04-102; K04, D-K04-13).
    let classes: Vec<Class> = recipe_safety(r, ix)
        .variants
        .iter()
        .map(|s| s.class)
        .collect();
    let elevated = |i: usize| classes.get(i).is_some_and(|c| *c >= Class(3));
    for i in 0..variants.len() {
        for j in (i + 1)..variants.len() {
            let (a, b) = (variants[i], variants[j]);
            if a.get("priority") != b.get("priority") || a.get("priority").is_none() {
                continue;
            }
            if elevated(i) != elevated(j) {
                continue;
            }
            let (Some(wa), Some(wb)) = (a.get("when"), b.get("when")) else {
                continue;
            };
            if !disjoint(wa, wb) {
                findings.error(
                    "C02_VARIANT_OVERLAP",
                    rel,
                    r.doc.line(&format!("/variants/{j}/priority")),
                    format!(
                        "variants `{}` and `{}` have the same priority and their `when` predicates are not provably exclusive; give them different priorities or exclusive conditions",
                        a.get("id").and_then(Value::as_str).unwrap_or(""),
                        b.get("id").and_then(Value::as_str).unwrap_or("")
                    ),
                );
            }
        }
    }
}

/// What a reference in a recipe is read against: the recipe's parameters, its subject article,
/// and the names the variant's steps capture under.
struct Scope<'a> {
    params: &'a Map<String, Value>,
    subject: Option<&'a Article>,
    captures: &'a BTreeSet<String>,
}

fn check_step(st: &Value, sptr: &str, scope: &Scope, r: &Recipe, kb: &Kb, findings: &mut Findings) {
    let rel = &r.doc.rel;
    let (params, subject) = (scope.params, scope.subject);
    let kind = st.get("kind").and_then(Value::as_str).unwrap_or("");
    if st.get("irreversible").and_then(Value::as_bool) == Some(true) && st.get("note").is_none() {
        findings.error(
            "C02_IRREVERSIBLE_NOTE",
            rel,
            r.doc.line(&format!("{sptr}/irreversible")),
            "a step marked irreversible needs a `note` the plan review shows (design §5.2)",
        );
    }
    // The paths of the step: the only places a reference may stand inside a longer string.
    let mut paths: Vec<(String, &str)> = Vec::new();
    for key in ["dest", "bin", "also_into", "keep_as"] {
        if let Some(s) = st.get(key).and_then(Value::as_str) {
            paths.push((format!("{sptr}/{key}"), s));
        }
    }
    // A folder a `run` step keeps is a model's folder: it lies under `models/` (KR-FREQ-7).
    if let Some(keep) = st.get("keep_as").and_then(Value::as_str)
        && check_path(keep, params, 0).is_ok()
        && path_root(keep, params, 0) != Some("models")
    {
        findings.error(
            "C02_KEEP_AS",
            rel,
            r.doc.line(&format!("{sptr}/keep_as")),
            format!("`keep_as: {keep}` is not under `models/`: the folder a step keeps is one a model is loaded from"),
        );
    }
    // An archive laid over the others is none of them (KR-FREQ-1).
    if let Some(over) = st.get("over").and_then(Value::as_array) {
        let earlier: Vec<&str> = st
            .get("artifact")
            .and_then(Value::as_str)
            .into_iter()
            .chain(
                st.get("also")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str),
            )
            .collect();
        for (i, a) in over.iter().enumerate() {
            if let Some(a) = a.as_str()
                && earlier.contains(&a)
            {
                findings.error(
                    "C02_UNPACK_OVER",
                    rel,
                    r.doc.line(&format!("{sptr}/over/{i}")),
                    format!("`{a}` is laid over itself: an archive of `over` is neither `artifact` nor one of `also`"),
                );
            }
        }
    }
    for (i, vol) in st
        .pointer("/run/volumes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        if let Some(s) = vol.get("source").and_then(Value::as_str) {
            paths.push((format!("{sptr}/run/volumes/{i}/source"), s));
        }
    }
    // Every reference names a declared parameter, or is a built-in standing in a path. A pattern
    // is not a value: its braces are the pattern's own, and nothing is substituted into it.
    for (ptr, s) in strings(st, sptr) {
        if s.contains('{') && !ptr.ends_with("/matches") {
            let in_path = paths.iter().any(|(p, _)| *p == ptr);
            check_placeholders(s, &ptr, in_path, scope, &r.doc, findings);
        }
    }
    // A capture's pattern is searched for by Fire's own small matcher (its F03, D-F03-27; F04,
    // D-F04-33), which has literals, `.`, classes, groups, alternation and the repeats, and no
    // class written with a letter. A pattern it refuses makes the whole recipe invalid on every
    // machine, so the two rules that can be told without its parser are held here.
    if let Some(capture) = st.pointer("/expect/capture").and_then(Value::as_object) {
        for (name, cap) in capture {
            let Some(pattern) = cap.get("matches").and_then(Value::as_str) else {
                continue;
            };
            if let Some(why) = searched_pattern_refused(pattern) {
                findings.error(
                    "C02_CAPTURE",
                    rel,
                    r.doc.line(&format!("{sptr}/expect/capture/{name}/matches")),
                    format!("capture `{name}` searches for `{pattern}`: {why}"),
                );
            }
        }
    }
    // A captured value is compared in the step that captured it, under a name of its own.
    if let Some(capture) = st.pointer("/expect/capture").and_then(Value::as_object) {
        for name in capture.keys().filter(|name| params.contains_key(*name)) {
            findings.error(
                "C02_CAPTURE",
                rel,
                r.doc.line(&format!("{sptr}/expect/capture/{name}")),
                format!("capture `{name}` has the name of a parameter: a captured value is never substituted, so the two must not share a name"),
            );
        }
    }
    if let Some(captured) = st
        .pointer("/expect/assert/captured")
        .and_then(Value::as_str)
        && !capture_names(st).any(|name| name == captured)
    {
        findings.error(
            "C02_CAPTURE",
            rel,
            r.doc.line(&format!("{sptr}/expect/assert")),
            format!("`assert` compares `{captured}`, which this step does not capture: a captured value is compared in its own step"),
        );
    }
    // A template's placeholders are the step's own values or the recipe's parameters.
    if kind == "write_file"
        && let Some(template) = st.get("template").and_then(Value::as_str)
        && let Ok(text) = std::fs::read_to_string(kb.disk(&format!("{}/{template}", r.folder)))
    {
        let own = st.get("params").and_then(Value::as_object);
        for problem in template_problems(&text, |name| {
            own.is_some_and(|own| own.contains_key(name)) || params.contains_key(name)
        }) {
            findings.error(
                "C02_TEMPLATE_PLACEHOLDER",
                rel,
                r.doc.line(&format!("{sptr}/template")),
                format!("template `{template}`: {problem}"),
            );
        }
    }
    // Arguments and environment values: each is a literal or exactly one whole parameter.
    for key in ["args", "run/args"] {
        let Some(args) = st.pointer(&format!("/{key}")).and_then(Value::as_array) else {
            continue;
        };
        check_argv(
            args,
            &format!("{sptr}/{key}"),
            Some(params),
            &r.doc,
            findings,
        );
    }
    for key in ["env", "run/env"] {
        if let Some(env) = st.pointer(&format!("/{key}")).and_then(Value::as_object) {
            check_env(
                env,
                &format!("{sptr}/{key}"),
                Some(params),
                &r.doc,
                findings,
            );
        }
    }
    // Paths under Fire's roots.
    for (ptr, s) in paths {
        if let Err(why) = check_path(s, params, 0) {
            findings.error("C02_PATH_OUTSIDE_ROOTS", rel, r.doc.line(&ptr), why);
        }
    }
    // A setting's key and value follow the setting (K04, D-K04-1).
    if kind == "os_setting" {
        for (code, field, why) in os_setting_problems(st) {
            findings.error(code, rel, r.doc.line(&format!("{sptr}/{field}")), why);
        }
    }
    // A package step installs pinned versions from the system's own repositories (D-K04-3,
    // D-K04-11).
    if kind == "pkg" {
        if st.get("manager").and_then(Value::as_str) == Some("pacman") {
            findings.error(
                "C02_PKG_MANAGER",
                rel,
                r.doc.line(&format!("{sptr}/manager")),
                "`pacman` installs only the repository's current version, so a pinned version cannot hold",
            );
        }
        if st.get("repo").is_some() {
            findings.error(
                "C02_PKG_REPO",
                rel,
                r.doc.line(&format!("{sptr}/repo")),
                "`repo` is withdrawn: it named a repository's key with no repository, and a repository's index cannot be pinned by size and hash",
            );
        }
    }
    // A link names a model file Fire stored and a folder of Fire's (D-K04-5).
    if kind == "link" {
        for (field, want) in [("source", "model"), ("into", "fire_path")] {
            let Some(raw) = st.get(field).and_then(Value::as_str) else {
                continue;
            };
            let is = param_ref(raw)
                .and_then(|name| params.get(name))
                .and_then(|p| p.get("ref"))
                .and_then(Value::as_str)
                == Some(want);
            if !is {
                findings.error(
                    "C02_LINK_REF",
                    rel,
                    r.doc.line(&format!("{sptr}/{field}")),
                    format!("a link's `{field}` names a declared `ref: {want}` parameter, and `{raw}` is not one"),
                );
            }
        }
    }
    // A config destination is one the subject article declares.
    if kind == "write_file"
        && let Some(cfg) = st.pointer("/dest/config").and_then(Value::as_str)
    {
        let declared = subject
            .and_then(|a| a.meta.value.get("config_paths"))
            .and_then(Value::as_array)
            .is_some_and(|l| {
                l.iter()
                    .any(|c| c.get("id").and_then(Value::as_str) == Some(cfg))
            });
        if !declared {
            findings.error(
                "C05_UNRESOLVED_REF",
                rel,
                r.doc.line(&format!("{sptr}/dest")),
                format!(
                    "config path `{cfg}` is not declared in the subject article's `config_paths`"
                ),
            );
        }
    }
}

/// Every reference of one string: a declared parameter, or one of the built-in references.
///
/// `in_path` says whether the string is a path, which is the only place a built-in may stand.
fn check_placeholders(
    s: &str,
    ptr: &str,
    in_path: bool,
    scope: &Scope,
    doc: &Doc,
    findings: &mut Findings,
) {
    for name in placeholders(s) {
        if name.contains('.') {
            if let Some(why) = builtin_problem(&name, in_path, scope.subject) {
                findings.error("C02_BUILTIN_REF", &doc.rel, doc.line(ptr), why);
            }
        } else if scope.params.contains_key(&name) {
            // A declared parameter.
        } else if scope.captures.contains(&name) {
            findings.error(
                "C02_CAPTURE",
                &doc.rel,
                doc.line(ptr),
                format!("`{{{name}}}` names a captured value: what a program printed is compared in the step that captured it and never substituted into a later one"),
            );
        } else {
            findings.error(
                "C02_UNTYPED_PARAM",
                &doc.rel,
                doc.line(ptr),
                format!("`{{{name}}}` is not a declared parameter (every value a step uses is a literal or a typed parameter)"),
            );
        }
    }
}

/// The names one step captures under (`expect.capture`).
fn capture_names(step: &Value) -> impl Iterator<Item = String> + '_ {
    step.pointer("/expect/capture")
        .and_then(Value::as_object)
        .into_iter()
        .flat_map(|capture| capture.keys().cloned())
}

/// The names a service definition fills in for itself (service.schema.json, `service_ref`),
/// without their braces. Fire gives each its value when it starts the process.
pub const SERVICE_REFS: &[&str] = &["port", "upstream_key", "upstream_key_file", "state_dir"];

/// Why a recipe parameter may not have this name, if it may not.
///
/// A definition's own references are found by name, so a recipe parameter of the same name would
/// be two things under one name: the secret is never a parameter at all, and the port is a
/// parameter only as the port.
fn reserved_name_problem(name: &str, p: &Value) -> Option<String> {
    match name {
        "upstream_key" | "upstream_key_file" | "state_dir" => Some(format!(
            "`{name}` is the name of a reference Fire fills in for a service definition; a recipe parameter cannot have it"
        )),
        "port" if p.get("ref").and_then(Value::as_str) != Some("port") => Some(
            "`port` in a service definition is the port Fire chooses; a recipe parameter of that name must be `ref: port`".to_string(),
        ),
        _ => None,
    }
}

/// What is wrong with a template's placeholders, one message per problem.
///
/// The syntax is the one recipe.schema.json states for `write_file`: `{name}` is a placeholder,
/// `{{` is one `{` and `}}` is one `}`, and any other brace is an error. `declared` says whether
/// a name is one of the step's own values or a parameter of the recipe.
pub fn template_problems(text: &str, declared: impl Fn(&str) -> bool) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    let mut seen = BTreeSet::new();
    while let Some(i) = rest.find(['{', '}']) {
        let brace = &rest[i..=i];
        let after = &rest[i + 1..];
        // A doubled brace is one literal brace.
        if after.starts_with(brace) {
            rest = &after[1..];
            continue;
        }
        if brace == "}" {
            out.push("a `}` that closes nothing; write `}}` for a literal brace".to_string());
            rest = after;
            continue;
        }
        let Some(j) = after
            .find(['{', '}'])
            .filter(|j| after[*j..].starts_with('}'))
        else {
            out.push("a `{` that opens no placeholder; write `{{` for a literal brace".to_string());
            rest = after;
            continue;
        };
        let name = &after[..j];
        let well_formed = name.starts_with(|c: char| c.is_ascii_lowercase())
            && name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
        if !well_formed {
            out.push(format!(
                "`{{{name}}}` is not a placeholder: a placeholder is `{{name}}`, and a literal brace is doubled"
            ));
        } else if !declared(name) && seen.insert(name.to_string()) {
            out.push(format!(
                "`{{{name}}}` is neither one of the step's `params` nor a parameter of the recipe"
            ));
        }
        rest = &after[j + 1..];
    }
    out
}

/// Why a reference with a dot in it cannot be used here, if it cannot.
///
/// The built-ins are a closed list, each is a field of the subject's own pin, and a recipe may
/// use only the one its subject states: a recipe that named the other would have nothing to fill
/// it with on any machine.
pub(super) fn builtin_problem(
    name: &str,
    in_path: bool,
    subject: Option<&Article>,
) -> Option<String> {
    let listed = BUILTIN_REFS
        .iter()
        .map(|b| format!("`{{{b}}}`"))
        .collect::<Vec<_>>()
        .join(" and ");
    if !BUILTIN_REFS.contains(&name) {
        return Some(format!(
            "`{{{name}}}` is not a reference: the built-in references are {listed}, and every other reference is a declared parameter"
        ));
    }
    if !in_path {
        return Some(format!(
            "`{{{name}}}` stands outside a path: a built-in reference is part of a path under Fire's roots, never an argument or another value"
        ));
    }
    let stated = subject
        .and_then(|a| {
            a.meta
                .value
                .pointer(&format!("/{}", name.replace('.', "/")))
        })
        .is_some();
    if stated {
        None
    } else {
        Some(format!(
            "`{{{name}}}` names a field the subject article's `pin` does not state"
        ))
    }
}

/// An argument array: each element is a literal with no brace in it or exactly one whole
/// parameter; a conditional element names a declared `bool` and adds a literal.
///
/// `params` is `None` where the array's parameters are not this document's own (a service
/// definition, whose references are checked against the recipes that register it).
pub(super) fn check_argv(
    args: &[Value],
    base: &str,
    params: Option<&Map<String, Value>>,
    doc: &Doc,
    findings: &mut Findings,
) {
    for (i, a) in args.iter().enumerate() {
        let aptr = format!("{base}/{i}");
        if let Some(s) = a.as_str() {
            if is_mixed(s) {
                findings.error(
                    "C02_ARGV_CONCAT",
                    &doc.rel,
                    doc.line(&aptr),
                    format!("argv element `{s}` mixes text and a parameter; an element is a literal or exactly one `{{param}}`"),
                );
            }
            continue;
        }
        // A literal followed by one reference, as one argument (KR-FREQ-3).
        if a.get("prefix").is_some() {
            if let Some(why) = prefixed_problem(a, params) {
                findings.error("C02_PREFIXED", &doc.rel, doc.line(&aptr), why);
            }
            continue;
        }
        // A conditional element adds a literal, or exactly one whole reference (Fire's R-K01-3),
        // never the two mixed.
        if let Some(then) = a.get("then").and_then(Value::as_str)
            && is_mixed(then)
        {
            findings.error(
                "C02_ARGV_CONCAT",
                &doc.rel,
                doc.line(&aptr),
                format!("the conditional element adds `{then}`, which mixes text and a parameter: it adds a literal or exactly one `{{param}}`"),
            );
        }
        if let (Some(params), Some(p)) = (params, a.get("if").and_then(Value::as_str)) {
            let is_bool = params
                .get(p)
                .and_then(|x| x.get("type"))
                .and_then(Value::as_str)
                == Some("bool");
            if !is_bool {
                findings.error(
                    "C02_UNTYPED_PARAM",
                    &doc.rel,
                    doc.line(&aptr),
                    format!("`if: {p}` needs a declared bool parameter"),
                );
            }
        }
    }
}

/// Why a prefixed value cannot be written, if it cannot (KR-FREQ-3).
///
/// Its reference is a parameter with a value to write after the prefix — never a `bool`, which is
/// only ever a condition, and never the service instance — or one of a definition's own
/// references, but not the secret: that is one whole environment value and nothing else, so that
/// it is in no argument and beside no text. `params` is `None` where the references are not this
/// document's own (a service definition).
pub(super) fn prefixed_problem(v: &Value, params: Option<&Map<String, Value>>) -> Option<String> {
    let name = v.get("ref").and_then(Value::as_str).and_then(param_ref)?;
    if name == "upstream_key" {
        return Some(
            "`{upstream_key}` stands after a prefix: the secret is one whole environment value, or a file through `{upstream_key_file}`".to_string(),
        );
    }
    let p = params?.get(name)?;
    match (
        p.get("type").and_then(Value::as_str),
        p.get("ref").and_then(Value::as_str),
    ) {
        (Some("bool"), _) => Some(format!(
            "`{{{name}}}` is a `bool`: a prefix is followed by a value, and a `bool` is only the condition of a conditional element"
        )),
        (_, Some("service")) => Some(format!(
            "`{{{name}}}` is the service registered for the slot, which is not a value a program can be handed"
        )),
        _ => None,
    }
}

/// Environment values follow the rule of an argument: a literal, exactly one whole parameter, or
/// a literal followed by one (KR-FREQ-3).
pub(super) fn check_env(
    env: &Map<String, Value>,
    base: &str,
    params: Option<&Map<String, Value>>,
    doc: &Doc,
    findings: &mut Findings,
) {
    for (name, v) in env {
        if v.get("prefix").is_some() {
            if let Some(why) = prefixed_problem(v, params) {
                findings.error(
                    "C02_PREFIXED",
                    &doc.rel,
                    doc.line(&format!("{base}/{}", crate::yaml::escape_segment(name))),
                    why,
                );
            }
            continue;
        }
        if let Some(s) = v.as_str()
            && is_mixed(s)
        {
            findings.error(
                "C02_ARGV_CONCAT",
                &doc.rel,
                doc.line(&format!("{base}/{}", crate::yaml::escape_segment(name))),
                format!("environment value `{s}` of `{name}` mixes text and a parameter; a value is a literal or exactly one `{{param}}`"),
            );
        }
    }
}

/// Whether a value has a brace in it and is not exactly one whole parameter.
fn is_mixed(s: &str) -> bool {
    s.contains(['{', '}']) && param_ref(s).is_none()
}

/// Whether a step is an `os_setting` of this setting.
fn is_setting(st: &Value, setting: &str) -> bool {
    st.get("kind").and_then(Value::as_str) == Some("os_setting")
        && st.get("setting").and_then(Value::as_str) == Some(setting)
}

/// The unit types a `systemd_dropin`'s unit name ends in.
const UNIT_TYPES: &[&str] = &[
    ".service",
    ".socket",
    ".target",
    ".mount",
    ".automount",
    ".swap",
    ".timer",
    ".path",
    ".slice",
    ".scope",
    ".device",
];

/// The power plans Fire sets (spec F04, D-F04-83).
const POWER_PLANS: &[&str] = &["performance", "balanced", "power_saver"];

/// What kinds of value a setting takes (spec F04, D-F04-83).
#[derive(Clone, Copy)]
struct Takes {
    text: bool,
    number: bool,
    boolean: bool,
}

/// What is wrong with an `os_setting`'s key and value, as (code, field, message) (K04, D-K04-1).
///
/// The rules are F04's table of D-F04-83, setting by setting. A value is a literal of the recipe:
/// a reference is refused, and text holds only characters that can neither end a line nor open a
/// section in the file it is written to.
pub fn os_setting_problems(st: &Value) -> Vec<(&'static str, &'static str, String)> {
    let mut out = Vec::new();
    let setting = st.get("setting").and_then(Value::as_str).unwrap_or("");
    let key = st.get("key").and_then(Value::as_str).unwrap_or("");
    let ident = |s: &str| {
        s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    };
    let part = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    };
    let (key_ok, want): (bool, &str) = match setting {
        "user_env" | "launchd_env" => (ident(key), "the variable's name, `[A-Za-z_][A-Za-z0-9_]*`"),
        "registry_value" => {
            let ok = match key.split_once(':') {
                Some((subkey, name)) => {
                    !name.is_empty()
                        && !name.contains(':')
                        && !subkey.is_empty()
                        && subkey.split('\\').all(|p| !p.trim().is_empty())
                        && !subkey.contains('/')
                }
                None => false,
            };
            (
                ok,
                "`<subkey>:<value name>`, the subkey below the hive with its parts joined by a backslash and no leading one",
            )
        }
        "sysctl" => (
            key.split('.').count() >= 2 && key.split('.').all(part),
            "the dotted name, two or more parts of `[A-Za-z0-9_-]` joined by `.`",
        ),
        "systemd_dropin" => {
            let parts: Vec<&str> = key.split('/').collect();
            let ok = match parts.as_slice() {
                [unit, section, option] => {
                    UNIT_TYPES
                        .iter()
                        .any(|t| unit.len() > t.len() && unit.ends_with(t))
                        && unit.bytes().all(|b| {
                            b.is_ascii_alphanumeric()
                                || matches!(b, b':' | b'_' | b'.' | b'@' | b'-')
                        })
                        && [section, option].iter().all(|s| {
                            s.starts_with(|c: char| c.is_ascii_alphabetic())
                                && s.bytes().all(|b| b.is_ascii_alphanumeric())
                        })
                }
                _ => false,
            };
            (
                ok,
                "`<unit>/<Section>/<Option>`, the unit's name with its type (`.service`, `.socket`, …)",
            )
        }
        "kernel_module_option" => (
            key.split_once('.').is_some_and(|(module, param)| {
                part(module)
                    && !param.is_empty()
                    && param
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_')
            }),
            "`<module>.<param>`",
        ),
        "boot_param" => (
            !key.is_empty()
                && key
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-')),
            "the parameter's name, `[A-Za-z0-9_.-]+`",
        ),
        "group_member" => (
            key.len() <= 64
                && key.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
                && key
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b' ' | b'.' | b'-')),
            "the group's name",
        ),
        "power_plan" => (
            POWER_PLANS.contains(&key),
            "one of `performance`, `balanced`, `power_saver`",
        ),
        "linger" => (
            key.len() <= 32
                && key.starts_with(|c: char| c.is_ascii_lowercase() || c == '_')
                && key.bytes().all(|b| {
                    b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-'
                }),
            "the account, a user name: `[a-z_][a-z0-9_-]*`, at most 32",
        ),
        // An unknown setting is the schema's to refuse.
        _ => return out,
    };
    if !key_ok {
        out.push((
            "C02_OS_SETTING_KEY",
            "key",
            format!("`{key}` is not a key of setting `{setting}`: it is {want}"),
        ));
    }
    let takes = match setting {
        "user_env" | "launchd_env" | "sysctl" => Some(Takes {
            text: true,
            number: true,
            boolean: false,
        }),
        "registry_value" | "systemd_dropin" | "kernel_module_option" | "boot_param" => {
            Some(Takes {
                text: true,
                number: true,
                boolean: true,
            })
        }
        _ => None,
    };
    let value = st.get("value");
    let refuse = |why: String| ("C02_OS_SETTING_VALUE", "value", why);
    match (takes, value) {
        (None, Some(_)) => out.push(refuse(format!(
            "setting `{setting}` takes no value: the key says everything"
        ))),
        (None, None) => {}
        (Some(_), None) => out.push((
            "C02_OS_SETTING_VALUE",
            "key",
            format!("setting `{setting}` needs a `value`"),
        )),
        (Some(takes), Some(v)) => {
            let problem = match v {
                Value::String(s) if s.contains(['{', '}']) => Some(format!(
                    "`{s}` holds a reference or a brace: a setting's value is a literal of the recipe"
                )),
                Value::String(s) if !takes.text => {
                    Some(format!("`{s}` is text, and `{setting}` takes none"))
                }
                Value::String(s) => s
                    .chars()
                    .find(|c| {
                        !(c.is_ascii_alphanumeric()
                            || matches!(c, ' ' | '.' | '_' | '-' | '/' | ':' | '~' | ',' | '+' | '@'))
                    })
                    .map(|c| {
                        format!("`{s}` holds `{c}`: text holds only letters, digits, space and `. _ - / : ~ , + @`")
                    }),
                Value::Number(n) if !takes.number => {
                    Some(format!("{n} is a number, and `{setting}` takes none"))
                }
                Value::Number(n) => match (setting, n.as_i64(), n.as_u64()) {
                    (_, None, None) => Some(format!("{n} is not a whole number")),
                    ("registry_value", _, u) if u.is_none_or(|u| u > u64::from(u32::MAX)) => {
                        Some(format!("{n} is outside 0 to 4294967295, a registry value's 32 bits"))
                    }
                    _ => None,
                },
                Value::Bool(b) if !takes.boolean => {
                    Some(format!("`{b}` is a boolean, and `{setting}` takes none"))
                }
                Value::Bool(false) if setting == "boot_param" => Some(
                    "`false`: a flag is set with `true`; a boot parameter is not taken away"
                        .to_string(),
                ),
                _ => None,
            };
            if let Some(why) = problem {
                out.push(refuse(why));
            }
        }
    }
    out
}

/// What is wrong with the fact a parameter reads, as (code, message).
///
/// A parameter's name carries no meaning, so its `fact` is the whole of what it reads: it has to
/// be a fact the table knows, one value and not one per card, of the kind the parameter is, and
/// on the side its `from` says. Each of these would otherwise be found on a user's machine, as a
/// parameter with no value or with one of the wrong kind.
pub fn param_fact_problems(name: &str, p: &Value, fact: &str) -> Vec<(&'static str, String)> {
    const CODE: &str = "C02_PARAM_FACT";
    let mut out = Vec::new();
    // A parameter is given its value before anything runs; the load exists only while a
    // measurement does.
    if is_load_fact(fact) {
        out.push(("C04_LOAD_OUTSIDE_BENCH", load_outside_bench(fact)));
        return out;
    }
    if let Some(sel) = NOT_ONE_VALUE.iter().find(|s| fact.starts_with(**s)) {
        out.push((
            CODE,
            format!("parameter `{name}` reads `{fact}`, and `{sel}` does not name one value; a parameter reads a fact with no selector, or one of `gpus[best]`"),
        ));
        return out;
    }
    let ty = match resolve(fact) {
        Ok(ty) => ty,
        Err(e) => {
            out.push(("C04_UNKNOWN_FACT", e));
            return out;
        }
    };
    let of_plan = fact == "plan" || fact.starts_with("plan.");
    match p.get("from").and_then(Value::as_str) {
        Some("plan") if !of_plan => out.push((
            CODE,
            format!("parameter `{name}` is `from: plan` and reads `{fact}`, which is not a fact of the plan"),
        )),
        Some("profile") if of_plan => out.push((
            CODE,
            format!("parameter `{name}` is `from: profile` and reads `{fact}`, which is a fact of the plan"),
        )),
        _ => {}
    }
    let kind = p.get("type").and_then(Value::as_str).unwrap_or("");
    let wants = match (kind, &ty) {
        ("int", FactType::Number) if is_integer(fact) => None,
        ("int", _) => Some("a whole number"),
        ("bool", FactType::Bool) => None,
        ("bool", _) => Some("a boolean"),
        ("enum" | "ref", FactType::Str { .. }) => None,
        ("enum" | "ref", _) => Some("a string"),
        _ => None,
    };
    if let Some(wants) = wants {
        out.push((
            CODE,
            format!("parameter `{name}` is `{kind}` and reads `{fact}`, which is not {wants}"),
        ));
    }
    // A value the fact can never take is a value the parameter can never have.
    if let (
        "enum",
        FactType::Str {
            enumeration: Some(can),
            ..
        },
    ) = (kind, &ty)
    {
        for v in p
            .get("values")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|v| !can.contains(v))
        {
            out.push((
                "C04_ENUM_VALUE",
                format!("value {v} of parameter `{name}` is not a value of `{fact}`"),
            ));
        }
    }
    out
}

/// A path is relative, has no `..`, and starts under one of Fire's roots, directly or through a
/// `fire_path` parameter whose default does.
pub fn check_path(s: &str, params: &Map<String, Value>, depth: u8) -> Result<(), String> {
    if s.contains('\\') {
        return Err(format!(
            "path `{s}` uses a backslash; write forward slashes"
        ));
    }
    if s.starts_with('/') || s.starts_with('~') || s.contains(':') {
        return Err(format!(
            "path `{s}` is absolute; paths resolve under Fire's roots ({})",
            FIRE_ROOTS.join(", ")
        ));
    }
    if s.split('/').any(|seg| seg == ".." || seg == ".") {
        return Err(format!("path `{s}` contains `..` or `.`"));
    }
    let first = s.split('/').next().unwrap_or("");
    if let Some(name) = param_ref(first) {
        let Some(p) = params.get(name) else {
            return Err(format!(
                "path `{s}` starts with `{{{name}}}`, which is not a declared parameter"
            ));
        };
        if p.get("ref").and_then(Value::as_str) != Some("fire_path") {
            return Err(format!(
                "path `{s}` starts with `{{{name}}}`, which is not a `fire_path` parameter"
            ));
        }
        return match p.get("default").and_then(Value::as_str) {
            Some(d) if depth < 4 => check_path(d, params, depth + 1),
            Some(_) => Err(format!("path `{s}`: parameter defaults nest too deeply")),
            None => Ok(()),
        };
    }
    if first.contains('{') {
        return Err(format!(
            "path `{s}` must start with a root or exactly one `fire_path` parameter"
        ));
    }
    if FIRE_ROOTS.contains(&first) {
        Ok(())
    } else {
        Err(format!(
            "path `{s}` leaves Fire's roots ({})",
            FIRE_ROOTS.join(", ")
        ))
    }
}

/// The root of Fire's a path starts under, directly or through a `fire_path` parameter whose
/// default does. `None` where [`check_path`] would refuse the path, or the parameter has no
/// default to follow.
pub fn path_root<'a>(s: &'a str, params: &'a Map<String, Value>, depth: u8) -> Option<&'a str> {
    let first = s.split('/').next().unwrap_or("");
    match param_ref(first) {
        Some(name) if depth < 4 => {
            let default = params.get(name)?.get("default")?.as_str()?;
            path_root(default, params, depth + 1)
        }
        Some(_) => None,
        None => FIRE_ROOTS.contains(&first).then_some(first),
    }
}

/// A retry changes one parameter through a named transform or to another enum or bool value.
fn check_transform(name: &str, tr: &Value, params: &Map<String, Value>) -> Result<(), String> {
    let Some(p) = params.get(name) else {
        return Err(format!(
            "retry changes `{name}`, which is not a declared parameter"
        ));
    };
    match p.get("type").and_then(Value::as_str).unwrap_or("") {
        "int" => match tr.as_str() {
            Some("half") => Ok(()),
            Some(t)
                if t.strip_prefix("minus_")
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) =>
            {
                Ok(())
            }
            _ => Err(format!(
                "retry of int `{name}` must use `half` or `minus_<n>`"
            )),
        },
        "enum" => {
            let vals = p.get("values").and_then(Value::as_array);
            if vals.is_some_and(|v| v.contains(tr)) {
                Ok(())
            } else {
                Err(format!(
                    "retry of enum `{name}` must pick another of its values"
                ))
            }
        }
        "bool" => {
            if tr.is_boolean() {
                Ok(())
            } else {
                Err(format!("retry of bool `{name}` must be true or false"))
            }
        }
        _ => Err(format!(
            "retry cannot change `{name}` (only int, enum and bool parameters)"
        )),
    }
}

fn is_provenance(ptr: &str) -> bool {
    let mut parts = ptr.split('/');
    parts.next();
    matches!(
        (parts.next(), parts.next(), parts.next()),
        (Some("variants"), Some(_), Some("provenance"))
    )
}

/// Every string in `v` with its pointer.
pub fn strings<'a>(v: &'a Value, base: &str) -> Vec<(String, &'a str)> {
    let mut out = Vec::new();
    fn go<'a>(v: &'a Value, ptr: String, out: &mut Vec<(String, &'a str)>) {
        match v {
            Value::String(s) => out.push((ptr, s)),
            Value::Array(a) => {
                for (i, x) in a.iter().enumerate() {
                    go(x, format!("{ptr}/{i}"), out);
                }
            }
            Value::Object(m) => {
                for (k, x) in m {
                    go(x, format!("{ptr}/{}", crate::yaml::escape_segment(k)), out);
                }
                for k in m.keys() {
                    if looks_like_url(k) {
                        out.push((
                            format!("{ptr}/{}", crate::yaml::escape_segment(k)),
                            k.as_str(),
                        ));
                    }
                }
            }
            _ => {}
        }
    }
    go(v, base.to_string(), &mut out);
    out
}

pub fn looks_like_url(s: &str) -> bool {
    let l = s.to_ascii_lowercase();
    l.contains("://")
        || l.contains("www.")
        || [
            "http:", "https:", "ftp:", "file:", "data:", "git@", "ssh:", "git:",
        ]
        .iter()
        .any(|p| l.starts_with(p) || l.contains(&format!(" {p}")))
}

/// The conjunction terms of a predicate (`all` flattened; anything else is one opaque term).
fn conj(p: &Value) -> Vec<&Value> {
    match p.get("all").and_then(Value::as_array) {
        Some(items) => items.iter().flat_map(conj).collect(),
        None => vec![p],
    }
}

/// Can no profile satisfy both predicates? Conservative: `false` unless provable.
pub fn disjoint(a: &Value, b: &Value) -> bool {
    let ta = conj(a);
    let tb = conj(b);
    ta.iter().any(|x| tb.iter().any(|y| exclusive(x, y)))
}

fn exclusive(x: &Value, y: &Value) -> bool {
    if x.get("not") == Some(y) || y.get("not") == Some(x) {
        return true;
    }
    let (Some(fx), Some(fy)) = (x.get("fact"), y.get("fact")) else {
        return false;
    };
    if fx != fy {
        return false;
    }
    let op = |t: &Value| -> Option<(String, Value)> {
        t.as_object()?
            .iter()
            .find(|(k, _)| k.as_str() != "fact")
            .map(|(k, v)| (k.clone(), v.clone()))
    };
    let (Some((ox, vx)), Some((oy, vy))) = (op(x), op(y)) else {
        return false;
    };
    let set = |o: &str, v: &Value| -> Option<Vec<Value>> {
        match o {
            "eq" => Some(vec![v.clone()]),
            "in" => v.as_array().cloned(),
            _ => None,
        }
    };
    if let (Some(sx), Some(sy)) = (set(&ox, &vx), set(&oy, &vy)) {
        return !sx.iter().any(|a| sy.contains(a));
    }
    match (ox.as_str(), oy.as_str()) {
        ("eq", "ne") | ("ne", "eq") => return vx == vy,
        ("exists", "exists") => return vx != vy,
        _ => {}
    }
    // Numeric bounds: x < a (or <=) against x > b (or >=).
    let num = |v: &Value| v.as_f64();
    let upper = |o: &str, v: &Value| -> Option<(f64, bool)> {
        match o {
            "lt" => num(v).map(|n| (n, false)),
            "lte" => num(v).map(|n| (n, true)),
            _ => None,
        }
    };
    let lower = |o: &str, v: &Value| -> Option<(f64, bool)> {
        match o {
            "gt" => num(v).map(|n| (n, false)),
            "gte" => num(v).map(|n| (n, true)),
            _ => None,
        }
    };
    let apart = |(u, ui): (f64, bool), (l, li): (f64, bool)| if ui && li { l > u } else { l >= u };
    if let (Some(u), Some(l)) = (upper(&ox, &vx), lower(&oy, &vy)) {
        return apart(u, l);
    }
    if let (Some(u), Some(l)) = (upper(&oy, &vy), lower(&ox, &vx)) {
        return apart(u, l);
    }
    // Versions: x >= v against x < w with w <= v.
    match (ox.as_str(), oy.as_str()) {
        ("ver_gte", "ver_lt") => vx
            .as_str()
            .zip(vy.as_str())
            .is_some_and(|(v, w)| version_cmp(w, v).is_le()),
        ("ver_lt", "ver_gte") => vx
            .as_str()
            .zip(vy.as_str())
            .is_some_and(|(w, v)| version_cmp(w, v).is_le()),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn exclusive_predicates() {
        let win = json!({"fact": "os.family", "eq": "windows"});
        let lin = json!({"fact": "os.family", "eq": "linux"});
        assert!(disjoint(
            &json!({"all": [win.clone(), {"fact": "os.arch", "eq": "x86_64"}]}),
            &lin
        ));
        assert!(!disjoint(&win, &json!({"fact": "os.arch", "eq": "x86_64"})));
        assert!(disjoint(&win, &json!({"not": win.clone()})));
        assert!(disjoint(
            &json!({"fact": "plan.context", "lt": 8192}),
            &json!({"fact": "plan.context", "gte": 8192})
        ));
        assert!(!disjoint(
            &json!({"fact": "plan.context", "lte": 8192}),
            &json!({"fact": "plan.context", "gte": 8192})
        ));
        assert!(disjoint(
            &json!({"fact": "gpus[best].compute.cuda_cc", "ver_gte": "12.0"}),
            &json!({"fact": "gpus[best].compute.cuda_cc", "ver_lt": "7.5"})
        ));
        assert!(disjoint(
            &json!({"fact": "os.family", "in": ["windows", "macos"]}),
            &lin
        ));
    }

    #[test]
    fn paths() {
        let params = json!({
            "engine_dir": {"type": "ref", "ref": "fire_path", "default": "engines/x/{pin.build}", "from": "plan"},
            "bad_dir": {"type": "ref", "ref": "fire_path", "default": "/usr/local", "from": "plan"},
            "port": {"type": "ref", "ref": "port", "from": "plan"}
        });
        let p = params.as_object().unwrap();
        assert!(check_path("{engine_dir}/llama-server", p, 0).is_ok());
        assert!(check_path("models/blobs", p, 0).is_ok());
        assert!(check_path("{bad_dir}/x", p, 0).is_err());
        assert!(check_path("{port}/x", p, 0).is_err());
        assert!(check_path("engines/../etc", p, 0).is_err());
        assert!(check_path("/etc/passwd", p, 0).is_err());
        assert!(check_path("C:/Windows", p, 0).is_err());
        assert!(check_path("tmp/x", p, 0).is_err());
    }

    #[test]
    fn a_parameter_reads_one_fact_of_its_own_kind() {
        let codes = |p: Value, fact: &str| -> Vec<&'static str> {
            param_fact_problems("p", &p, fact)
                .into_iter()
                .map(|(code, _)| code)
                .collect()
        };
        let int = |from: &str| json!({"type": "int", "range": {"min": 1, "max": 9}, "from": from});
        // What fits: a whole number for an int, on the side `from` names.
        assert!(codes(int("plan"), "plan.context").is_empty());
        assert!(codes(int("profile"), "cpu.cores.physical").is_empty());
        assert!(codes(int("profile"), "gpus[best].vram_total_bytes").is_empty());
        assert!(
            codes(
                json!({"type": "bool", "from": "profile"}),
                "power.ac_online"
            )
            .is_empty()
        );
        assert!(
            codes(
                json!({"type": "ref", "ref": "artifact", "from": "plan"}),
                "plan.artifact"
            )
            .is_empty()
        );
        // The wrong side.
        assert_eq!(codes(int("profile"), "plan.context"), ["C02_PARAM_FACT"]);
        assert_eq!(codes(int("plan"), "cpu.cores.physical"), ["C02_PARAM_FACT"]);
        // The wrong kind: a name, a fraction, a list.
        assert_eq!(codes(int("plan"), "plan.model"), ["C02_PARAM_FACT"]);
        assert_eq!(
            codes(int("profile"), "memory.measured_bandwidth_gbps"),
            ["C02_PARAM_FACT"]
        );
        assert_eq!(codes(int("profile"), "cpu.isa"), ["C02_PARAM_FACT"]);
        assert_eq!(
            codes(json!({"type": "bool", "from": "plan"}), "plan.context"),
            ["C02_PARAM_FACT"]
        );
        // One value per card is not one value.
        for fact in [
            "gpus[any].vram_total_bytes",
            "gpus[all].id",
            "gpus[candidate].id",
        ] {
            assert_eq!(codes(int("profile"), fact), ["C02_PARAM_FACT"], "{fact}");
        }
        // A fact nothing reports.
        assert_eq!(codes(int("plan"), "plan.window"), ["C04_UNKNOWN_FACT"]);
        // An enum whose value the fact can never take.
        let intents = |values: Value| json!({"type": "enum", "values": values, "from": "plan"});
        assert!(codes(intents(json!(["balanced", "fastest"])), "plan.intent").is_empty());
        assert_eq!(
            codes(intents(json!(["balanced", "quickest"])), "plan.intent"),
            ["C04_ENUM_VALUE"]
        );
    }

    #[test]
    fn the_built_in_references_are_a_closed_list() {
        assert_eq!(BUILTIN_REFS, ["pin.build", "pin.version"]);
        // With no subject article there is no pin to state the field.
        assert!(builtin_problem("pin.build", true, None).is_some_and(|w| w.contains("state")));
        assert!(
            builtin_problem("pin.build", false, None).is_some_and(|w| w.contains("outside a path"))
        );
        for other in ["pin.pinned", "plan.context", "a.b", "pin.build.x"] {
            assert!(
                builtin_problem(other, true, None).is_some_and(|w| w.contains("not a reference")),
                "{other}"
            );
        }
    }

    #[test]
    fn a_template_holds_placeholders_and_doubled_braces_only() {
        let declared = |name: &str| matches!(name, "threads" | "engine_dir");
        let problems = |text: &str| template_problems(text, declared);
        // A JSON object: its own braces doubled, two placeholders.
        assert!(problems("{{ \"threads\": {threads}, \"home\": \"{engine_dir}\" }}\n").is_empty());
        assert!(problems("no braces at all\n").is_empty());
        // A literal brace beside a placeholder.
        assert!(problems("{{{threads}}}").is_empty());
        // An undeclared name is reported once, however often it is used.
        let undeclared = problems("{mode} and {mode} again");
        assert_eq!(undeclared.len(), 1, "{undeclared:?}");
        assert!(undeclared[0].contains("`{mode}`"));
        // A brace that is neither.
        assert_eq!(problems("{ \"threads\": {threads} }").len(), 2);
        assert_eq!(problems("{pin.build}").len(), 1);
        assert_eq!(problems("{}").len(), 1);
        assert_eq!(problems("{Threads}").len(), 1);
        assert_eq!(problems("left { open").len(), 1);
        assert_eq!(problems("closed } alone").len(), 1);
    }

    #[test]
    fn a_definitions_own_names_are_not_recipe_parameters() {
        let flag = json!({"type": "bool", "from": "user"});
        assert!(reserved_name_problem("upstream_key", &flag).is_some());
        assert!(reserved_name_problem("upstream_key_file", &flag).is_some());
        assert!(reserved_name_problem("port", &flag).is_some());
        let port = json!({"type": "ref", "ref": "port", "from": "plan"});
        assert!(reserved_name_problem("port", &port).is_none());
        assert!(reserved_name_problem("listen_port", &port).is_none());
        assert!(reserved_name_problem("threads", &flag).is_none());
    }

    #[test]
    fn a_value_is_a_literal_or_one_whole_parameter() {
        for whole in [
            "--port",
            "",
            "127.0.0.1",
            "{port}",
            "Answer with one word: ready",
        ] {
            assert!(!is_mixed(whole), "{whole}");
        }
        for mixed in [
            "--port={port}",
            "{a}{b}",
            "{dir}/bin",
            "{pin.build}",
            "{",
            "x}",
        ] {
            assert!(is_mixed(mixed), "{mixed}");
        }
    }

    /// Every setting of F04's D-F04-83 (and `linger`), a key and a value it takes, and one of each
    /// it refuses (K04, D-K04-1).
    #[test]
    fn a_setting_takes_its_own_key_and_value() {
        let codes = |setting: &str, key: &str, value: Option<Value>| -> Vec<&'static str> {
            let mut st = json!({ "kind": "os_setting", "setting": setting, "key": key });
            if let Some(v) = value {
                st["value"] = v;
            }
            os_setting_problems(&st)
                .into_iter()
                .map(|(code, _, _)| code)
                .collect()
        };
        const KEY: &str = "C02_OS_SETTING_KEY";
        const VALUE: &str = "C02_OS_SETTING_VALUE";
        let ok: &[(&str, &str, Option<Value>)] = &[
            ("user_env", "OLLAMA_HOST", Some(json!("127.0.0.1:11434"))),
            ("user_env", "_THREADS", Some(json!(8))),
            ("launchd_env", "GGML_METAL_PATH", Some(json!("~/x/y"))),
            (
                "registry_value",
                "Software\\Ever\\Fire:Threads",
                Some(json!(4294967295_u64)),
            ),
            (
                "registry_value",
                "Software\\Ever:Name",
                Some(json!("a b, c+d@e")),
            ),
            ("registry_value", "Software:Flag", Some(json!(true))),
            ("sysctl", "vm.max_map_count", Some(json!(262144))),
            ("sysctl", "kernel.perf_event_paranoid", Some(json!(-1))),
            (
                "systemd_dropin",
                "ollama.service/Service/Environment",
                Some(json!("OLLAMA_KEEP_ALIVE")),
            ),
            (
                "systemd_dropin",
                "getty@tty1.service/Unit/Description",
                Some(json!(false)),
            ),
            (
                "kernel_module_option",
                "nvidia_drm.modeset",
                Some(json!(true)),
            ),
            ("kernel_module_option", "amdgpu.gttsize", Some(json!(65536))),
            ("boot_param", "iommu", Some(json!(true))),
            ("boot_param", "amdgpu.gttsize", Some(json!(65536))),
            ("boot_param", "mitigations", Some(json!("off"))),
            ("group_member", "render", None),
            ("group_member", "Performance Log Users", None),
            ("power_plan", "performance", None),
            ("power_plan", "balanced", None),
            ("power_plan", "power_saver", None),
            ("linger", "fire_user", None),
        ];
        for (setting, key, value) in ok {
            assert!(
                codes(setting, key, value.clone()).is_empty(),
                "{setting} {key} {value:?}"
            );
        }
        let refused: &[(&str, &str, Option<Value>, &str)] = &[
            ("user_env", "1ST", Some(json!("x")), KEY),
            ("user_env", "A.B", Some(json!("x")), KEY),
            ("user_env", "HOME", None, VALUE),
            ("user_env", "HOME", Some(json!(true)), VALUE),
            ("user_env", "HOME", Some(json!("{threads}")), VALUE),
            ("user_env", "HOME", Some(json!("a;b")), VALUE),
            ("user_env", "HOME", Some(json!("a\"b")), VALUE),
            ("user_env", "HOME", Some(json!(1.5)), VALUE),
            ("launchd_env", "A-B", Some(json!("x")), KEY),
            ("registry_value", "\\Software:Name", Some(json!(1)), KEY),
            ("registry_value", "Software", Some(json!(1)), KEY),
            ("registry_value", "Software:", Some(json!(1)), KEY),
            (
                "registry_value",
                "Software\\\\Ever:Name",
                Some(json!(1)),
                KEY,
            ),
            ("registry_value", "Software:a:b", Some(json!(1)), KEY),
            ("registry_value", "Software:Name", Some(json!(-1)), VALUE),
            (
                "registry_value",
                "Software:Name",
                Some(json!(4294967296_u64)),
                VALUE,
            ),
            ("sysctl", "swappiness", Some(json!(10)), KEY),
            ("sysctl", "vm..x", Some(json!(10)), KEY),
            ("sysctl", "vm.swappiness", Some(json!(false)), VALUE),
            (
                "systemd_dropin",
                "ollama/Service/Environment",
                Some(json!("x")),
                KEY,
            ),
            (
                "systemd_dropin",
                "ollama.service/Service",
                Some(json!("x")),
                KEY,
            ),
            (
                "systemd_dropin",
                "a.service/Ser vice/X",
                Some(json!("x")),
                KEY,
            ),
            ("kernel_module_option", "nvidia_drm", Some(json!(1)), KEY),
            ("kernel_module_option", "nvidia_drm.", Some(json!(1)), KEY),
            ("kernel_module_option", "nvidia_drm.modeset", None, VALUE),
            ("boot_param", "a/b", Some(json!(true)), KEY),
            ("boot_param", "iommu", Some(json!(false)), VALUE),
            ("group_member", "render", Some(json!("yes")), VALUE),
            ("group_member", " render", None, KEY),
            ("power_plan", "turbo", None, KEY),
            ("power_plan", "balanced", Some(json!("on")), VALUE),
            ("linger", "Fire", None, KEY),
            ("linger", "fire_user", Some(json!(true)), VALUE),
        ];
        for (setting, key, value, code) in refused {
            assert_eq!(
                codes(setting, key, value.clone()),
                [*code],
                "{setting} {key} {value:?}"
            );
        }
    }

    #[test]
    fn urls() {
        assert!(looks_like_url("https://example.org/x"));
        assert!(looks_like_url("see www.example.org"));
        assert!(!looks_like_url("engines/x/bin"));
        assert!(!looks_like_url("--port"));
    }
}
