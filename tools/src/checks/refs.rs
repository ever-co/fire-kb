//! Check 5: reference integrity. Every artifact, article, recipe, service, scan, benchmark,
//! question, reason and KB file id resolves; every artifact pin is used; every listed recipe exists.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::findings::Findings;
use crate::index::{Index, param_ref};
use crate::repo::{Doc, Kb};
use crate::safety::{expand_artifact, step_artifact_refs};

/// The formats an `unpack` step reads (artifacts.schema.json, `archive_format`).
pub const ARCHIVE_FORMATS: &[&str] = &["zip", "tar.gz", "tar.zst", "tar.xz", "7z"];

/// The formats an `installer` step runs (spec F04, D-F04-82; K04, D-K04-9): a program, the
/// installer services' packages of Windows and macOS, and Linux's two package files.
pub const INSTALLER_FORMATS: &[&str] = &["exe", "msi", "pkg", "deb", "rpm"];

struct Refs<'a, 'b> {
    ix: &'b Index<'a>,
    findings: &'b mut Findings,
    used_pins: BTreeSet<String>,
    used_files: BTreeSet<String>,
}

impl Refs<'_, '_> {
    fn missing(&mut self, doc: &Doc, ptr: &str, what: &str, id: &str) {
        self.findings.error(
            "C05_UNRESOLVED_REF",
            &doc.rel,
            doc.line(ptr),
            format!("{what} `{id}` does not resolve"),
        );
    }

    fn article(&mut self, doc: &Doc, ptr: &str, id: &str, ty: Option<&str>) {
        match self.ix.articles.get(id) {
            Some(a) if ty.is_none_or(|t| a.ty() == t) => {}
            _ => self.missing(doc, ptr, ty.unwrap_or("article"), id),
        }
    }

    fn articles(&mut self, doc: &Doc, base: &str, list: Option<&Value>, ty: Option<&str>) {
        for (i, id) in list
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            if let Some(id) = id.as_str() {
                self.article(doc, &format!("{base}/{i}"), id, ty);
            }
        }
    }

    fn pin(&mut self, doc: &Doc, ptr: &str, id: &str) {
        self.used_pins.insert(id.to_string());
        if !self.ix.pins.contains_key(id) {
            self.missing(doc, ptr, "artifact", id);
        }
    }

    /// K21. The image builder and the offline runtime both require explicit permission
    /// for unattended use. A pin that an interactive recipe can fetch may need consent.
    fn live_pin(&mut self, doc: &Doc, ptr: &str, id: &str) {
        self.pin(doc, ptr, id);
        let Some(pin) = self.ix.pins.get(id) else {
            return;
        };
        if pin.value["gated"].as_bool() != Some(false)
            || pin.value["requires_acceptance"].as_bool() != Some(false)
            || pin.str("restricted") != Some("none")
            || pin.value["urls"].as_array().is_none_or(Vec::is_empty)
        {
            self.findings.error(
                "C05_LIVE_PIN_POLICY",
                &doc.rel,
                doc.line(ptr),
                format!(
                    "live artifact `{id}` needs a download URL, gated=false, requires_acceptance=false and restricted=none"
                ),
            );
        }
    }

    /// A KB file, relative to `base` (a subject folder, or "" for the repository root).
    fn file(&mut self, doc: &Doc, ptr: &str, base: &str, rel: &str) {
        let full = if base.is_empty() {
            rel.to_string()
        } else {
            format!("{base}/{rel}")
        };
        if rel.split('/').any(|s| s == ".." || s == ".") || rel.starts_with('/') {
            self.findings.error(
                "C05_UNRESOLVED_REF",
                &doc.rel,
                doc.line(ptr),
                format!("file reference `{rel}` must stay inside the KB"),
            );
            return;
        }
        if self.ix.kb.kb_files.contains(&full) {
            self.used_files.insert(full);
        } else {
            self.missing(doc, ptr, "KB file", &full);
        }
    }

    /// A KB file a form sends as a plain field (`text_ref`, K07 D-K07-41): it resolves as any
    /// KB file, and it is UTF-8 text with no NUL, because a form's field is text.
    fn text_file(&mut self, doc: &Doc, ptr: &str, base: &str, rel: &str) {
        self.file(doc, ptr, base, rel);
        let full = if base.is_empty() {
            rel.to_string()
        } else {
            format!("{base}/{rel}")
        };
        // A NUL anywhere, not only where the loader looks for one, makes it no field's text.
        let nul = self
            .ix
            .kb
            .texts
            .iter()
            .any(|(rel, text)| *rel == full && text.contains('\0'));
        if nul || self.ix.kb.binary_files.contains(&full) {
            self.findings.error(
                "C05_TEXT_REF_NOT_TEXT",
                &doc.rel,
                doc.line(ptr),
                format!("`{full}` is sent as a form's field, and it is not UTF-8 text with no NUL"),
            );
        }
    }

    /// Every `text_ref` of the form at `form` (a `multipart` object), at `ptr`.
    fn form_texts(&mut self, doc: &Doc, ptr: &str, base: &str, form: Option<&Value>) {
        for (part, v) in form.and_then(Value::as_object).into_iter().flatten() {
            if let Some(t) = v.get("text_ref").and_then(Value::as_str) {
                let at = format!("{ptr}/{}/text_ref", crate::yaml::escape_segment(part));
                self.text_file(doc, &at, base, t);
            }
        }
    }
}

pub fn check(kb: &Kb, ix: &Index, findings: &mut Findings) {
    let mut r = Refs {
        ix,
        findings,
        used_pins: BTreeSet::new(),
        used_files: BTreeSet::new(),
    };
    articles(kb, &mut r);
    recipes(kb, &mut r);
    data(kb, &mut r);
    ladder(kb, r.findings);
    workloads(kb, r.findings);
    tuning_budget(kb, r.findings);
    tuning_knobs(kb, r.findings);
    processor_margin(kb, r.findings);
    unified_margin(kb, r.findings);
    // Every pin is used.
    for (id, pin) in &ix.pins {
        if !r.used_pins.contains(id) {
            r.findings.error(
                "C05_UNUSED_ARTIFACT",
                &pin.doc.rel,
                pin.doc.line(&format!("{}/id", pin.pointer)),
                format!(
                    "artifact `{id}` is not used by any recipe, model, brain or benchmark profile"
                ),
            );
        }
    }
    // Every KB file under a subject folder or bench/ is used (warning: it is not shipped).
    for f in &kb.kb_files {
        if !r.used_files.contains(f) {
            r.findings.warning("C05_UNUSED_FILE", f, None, "no recipe, service, adapter, artifact or profile refers to this file; it is not shipped");
        }
    }
}

/// The files a compiled bundle ships under `files/`: every KB file a reference resolved to.
pub fn used_files(kb: &Kb, ix: &Index) -> BTreeSet<String> {
    let mut f = Findings::default();
    let mut r = Refs {
        ix,
        findings: &mut f,
        used_pins: BTreeSet::new(),
        used_files: BTreeSet::new(),
    };
    articles(kb, &mut r);
    recipes(kb, &mut r);
    data(kb, &mut r);
    r.used_files
}

fn articles(kb: &Kb, r: &mut Refs) {
    for a in &kb.articles {
        let m = &a.meta.value;
        let d = &a.meta;
        if let Some(s) = m.get("superseded_by").and_then(Value::as_str) {
            r.article(d, "/superseded_by", s, None);
        }
        match a.ty() {
            "engine" => {
                r.articles(d, "/known_bad", m.get("known_bad"), Some("fix"));
                for (i, s) in m
                    .pointer("/adopt/scan")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .enumerate()
                {
                    if let Some(s) = s.as_str()
                        && !r.ix.scans.contains(s)
                    {
                        r.missing(d, &format!("/adopt/scan/{i}"), "scan spec", s);
                    }
                }
                listed_recipes(kb, a, r);
            }
            "runtime" => {
                r.articles(d, "/required_by", m.get("required_by"), Some("engine"));
                listed_recipes(kb, a, r);
            }
            "driver" => listed_recipes(kb, a, r),
            "class" => {
                r.articles(d, "/stack", m.get("stack"), Some("engine"));
                if let (Some(fam), Some(rules)) =
                    (m.get("family").and_then(Value::as_str), &kb.class_rules)
                {
                    let known = rules
                        .value
                        .get("families")
                        .and_then(Value::as_array)
                        .is_some_and(|l| {
                            l.iter()
                                .any(|f| f.get("id").and_then(Value::as_str) == Some(fam))
                        });
                    if !known {
                        r.missing(d, "/family", "class family (classes/rules.yaml)", fam);
                    }
                }
            }
            "family" => {
                r.articles(d, "/sizes", m.get("sizes"), Some("model"));
                for (i, e) in m
                    .get("engine_support")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .enumerate()
                {
                    if let Some(id) = e.get("engine").and_then(Value::as_str) {
                        r.article(
                            d,
                            &format!("/engine_support/{i}/engine"),
                            id,
                            Some("engine"),
                        );
                    }
                }
            }
            "model" => {
                if let Some(f) = m.get("family").and_then(Value::as_str) {
                    r.article(d, "/family", f, Some("family"));
                    if let Some(fam) = r.ix.articles.get(f) {
                        let listed = fam
                            .meta
                            .value
                            .get("sizes")
                            .and_then(Value::as_array)
                            .is_some_and(|l| l.iter().any(|x| x.as_str() == Some(a.id())));
                        if !listed {
                            r.findings.error(
                                "C05_UNRESOLVED_REF",
                                &a.rel,
                                d.line("/family"),
                                format!("family `{f}` does not list `{}` in its sizes", a.id()),
                            );
                        }
                    }
                }
                r.articles(d, "/known_issues", m.get("known_issues"), Some("fix"));
                for (i, art) in m
                    .get("artifacts")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .enumerate()
                {
                    if let Some(id) = art.get("artifact").and_then(Value::as_str) {
                        r.pin(d, &format!("/artifacts/{i}/artifact"), id);
                    }
                    // The build's other files, each a pin of its own (K07, D-K07-14).
                    for (j, part) in art
                        .get("parts")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .enumerate()
                    {
                        if let Some(id) = part.get("artifact").and_then(Value::as_str) {
                            r.pin(d, &format!("/artifacts/{i}/parts/{j}/artifact"), id);
                        }
                    }
                    // A build that is a folder: every file of it a pin (KR-FREQ-8).
                    for (j, file) in art
                        .get("folder")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .enumerate()
                    {
                        if let Some(id) = file.get("artifact").and_then(Value::as_str) {
                            r.pin(d, &format!("/artifacts/{i}/folder/{j}/artifact"), id);
                        }
                    }
                    let kind_of = |id: &str| {
                        r.ix.pins
                            .get(id)
                            .and_then(|p| p.str("kind"))
                            .map(str::to_string)
                    };
                    for (at, why) in model_folder_problems(art, kind_of) {
                        r.findings.error(
                            "C05_MODEL_FOLDER",
                            &a.rel,
                            d.line(&format!("/artifacts/{i}/folder{at}")),
                            why,
                        );
                    }
                    // A build's known problem with one engine names that engine and a fix
                    // article (KR-FREQ-14).
                    for (j, issue) in art
                        .get("issues")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .enumerate()
                    {
                        if let Some(fix) = issue.get("fix").and_then(Value::as_str) {
                            r.article(
                                d,
                                &format!("/artifacts/{i}/issues/{j}/fix"),
                                fix,
                                Some("fix"),
                            );
                        }
                        if let Some(engine) = issue.get("engine").and_then(Value::as_str) {
                            let loads = art
                                .get("engines")
                                .and_then(Value::as_array)
                                .is_some_and(|l| l.iter().any(|e| e.as_str() == Some(engine)));
                            if !loads {
                                r.findings.error(
                                    "C05_MODEL_ISSUE",
                                    &a.rel,
                                    d.line(&format!("/artifacts/{i}/issues/{j}/engine")),
                                    format!("an issue names `{engine}`, which is not one of the build's `engines`: an issue is about the build with an engine that loads it"),
                                );
                            }
                        }
                    }
                    r.articles(
                        d,
                        &format!("/artifacts/{i}/engines"),
                        art.get("engines"),
                        Some("engine"),
                    );
                }
            }
            "guide" => {
                for (i, rule) in m
                    .get("rules")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .enumerate()
                {
                    for key in ["prefer", "avoid"] {
                        for (j, c) in rule
                            .get(key)
                            .and_then(Value::as_array)
                            .into_iter()
                            .flatten()
                            .enumerate()
                        {
                            if let Some(c) = c.as_str()
                                && looks_like_article_id(c)
                            {
                                r.article(d, &format!("/rules/{i}/{key}/{j}"), c, None);
                            }
                        }
                    }
                }
            }
            "tuning" => {
                if let Some(e) = m.get("engine").and_then(Value::as_str) {
                    r.article(d, "/engine", e, Some("engine"));
                }
                let knobs: BTreeSet<&str> = m
                    .get("knobs")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(|k| k.get("id").and_then(Value::as_str))
                    .collect();
                for (i, o) in m
                    .get("order")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .enumerate()
                {
                    if let Some(o) = o.as_str()
                        && !knobs.contains(o)
                    {
                        r.missing(d, &format!("/order/{i}"), "knob", o);
                    }
                }
                knob_check_files(a, r);
            }
            "fix" => {
                for (i, act) in m
                    .get("actions")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .enumerate()
                {
                    if let Some(rid) = act.get("recipe").and_then(Value::as_str)
                        && rid != "os/reboot"
                        && !r.ix.recipes.contains_key(rid)
                    {
                        r.missing(d, &format!("/actions/{i}/recipe"), "recipe", rid);
                    }
                }
            }
            "result" => {
                if let Some(e) = m.get("engine").and_then(Value::as_str) {
                    r.article(d, "/engine", e, Some("engine"));
                }
                if let Some(p) = m.get("model_artifact").and_then(Value::as_str) {
                    if r.ix.pins.contains_key(p) {
                        r.used_pins.insert(p.to_string());
                    } else {
                        r.missing(d, "/model_artifact", "artifact", p);
                    }
                }
            }
            "brain" if !r.ix.brains.contains(a.id()) => {
                r.missing(d, "/id", "brain (brains/catalogue.yaml)", a.id());
            }
            "provider" if !r.ix.providers.contains(a.id()) => {
                r.missing(d, "/id", "provider (providers/capabilities.yaml)", a.id());
            }
            _ => {}
        }
    }
}

/// The files a tuning article's knob checks send: each `body_ref`, and each `text_ref` of a
/// form, is read from the engine's folder as a service proof's is, and ships (K-59). An engine
/// that does not resolve is reported where `engine` is.
fn knob_check_files(a: &crate::repo::Article, r: &mut Refs) {
    let d = &a.meta;
    let Some(folder) = d
        .value
        .get("engine")
        .and_then(Value::as_str)
        .and_then(|engine| r.ix.articles.get(engine))
        .map(|engine| engine.folder.clone())
    else {
        return;
    };
    for (i, knob) in d
        .value
        .get("knobs")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        for (j, p) in knob
            .get("check")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            if let Some(b) = p.pointer("/http/body_ref").and_then(Value::as_str) {
                r.file(
                    d,
                    &format!("/knobs/{i}/check/{j}/http/body_ref"),
                    &folder,
                    b,
                );
            }
            r.form_texts(
                d,
                &format!("/knobs/{i}/check/{j}/http/multipart"),
                &folder,
                p.pointer("/http/multipart"),
            );
        }
    }
}

fn looks_like_article_id(s: &str) -> bool {
    [
        "engine.",
        "runtime.",
        "driver.",
        "class.",
        "family.",
        "model.",
        "guide.",
        "tuning.",
        "fix.",
        "result.",
        "brain.",
        "provider.",
    ]
    .iter()
    .any(|p| s.starts_with(p))
}

/// The verbs an article lists and the recipe files beside it must agree.
fn listed_recipes(kb: &Kb, a: &crate::repo::Article, r: &mut Refs) {
    let listed: BTreeSet<&str> = a
        .meta
        .value
        .get("recipes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let present: BTreeSet<&str> = kb
        .recipes
        .iter()
        .filter(|x| x.folder == a.folder)
        .map(|x| x.stem.as_str())
        .collect();
    for v in listed.difference(&present) {
        r.findings.error(
            "C05_RECIPE_MISSING",
            &a.rel,
            a.meta.line("/recipes"),
            format!(
                "lists recipe `{v}` but {}/recipes/{v}.yaml does not exist",
                a.folder
            ),
        );
    }
    for v in present.difference(&listed) {
        r.findings.error(
            "C05_RECIPE_NOT_LISTED",
            &format!("{}/recipes/{v}.yaml", a.folder),
            Some(1),
            format!("recipe `{v}` is not listed in the `recipes` of {}", a.rel),
        );
    }
}

fn recipes(kb: &Kb, r: &mut Refs) {
    for rc in &kb.recipes {
        let d = &rc.doc;
        let params = d.value.get("params");
        for (vi, v) in d
            .value
            .get("variants")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            // The known-bad combinations a variant guards against are fix articles (KR-FREQ-12).
            r.articles(
                d,
                &format!("/variants/{vi}/guards"),
                v.get("guards"),
                Some("fix"),
            );
            for list in ["steps", "verify", "rollback"] {
                for (si, st) in v
                    .get(list)
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .enumerate()
                {
                    let sp = format!("/variants/{vi}/{list}/{si}");
                    // An environment's interpreter is an archive Fire unpacks (KR-FREQ-5).
                    if let Some(id) = st.get("interpreter").and_then(Value::as_str)
                        && let Some(pin) = r.ix.pins.get(id)
                        && !pin
                            .str("format")
                            .is_some_and(|f| ARCHIVE_FORMATS.contains(&f))
                    {
                        r.findings.error(
                            "C06_UNPACK_FORMAT",
                            &d.rel,
                            d.line(&format!("{sp}/interpreter")),
                            format!(
                                "`{id}` is unpacked as an environment's interpreter and its pin states {}: an unpacked pin states one of {}",
                                pin.str("format").map_or("no format".to_string(), |f| format!("the format `{f}`")),
                                ARCHIVE_FORMATS.join(", ")
                            ),
                        );
                    }
                    let unpacks = st.get("kind").and_then(Value::as_str) == Some("unpack");
                    let installs = st.get("kind").and_then(Value::as_str) == Some("installer");
                    if let Some(q) = st.get("why_elevated").and_then(Value::as_str)
                        && !r.ix.reasons.contains(q)
                    {
                        r.missing(
                            d,
                            &format!("{sp}/why_elevated"),
                            "reason (agent/reasons.yaml)",
                            q,
                        );
                    }
                    for raw in step_artifact_refs(st) {
                        // Every pin the step may name: the literal, or each value of an enum.
                        let named: Vec<(String, String)> = match param_ref(&raw) {
                            Some(name) => {
                                let p = params.and_then(|p| p.get(name));
                                match p.and_then(|p| p.get("type")).and_then(Value::as_str) {
                                    Some("enum") => expand_artifact(&raw, params)
                                        .into_iter()
                                        .map(|a| (format!("/params/{name}/values"), a))
                                        .collect(),
                                    // A `ref: artifact` parameter names its pin only on the
                                    // machine. The compiler could then count nothing for it, and
                                    // the index would say the variant downloads nothing.
                                    Some("ref")
                                        if p.and_then(|p| p.get("ref")).and_then(Value::as_str)
                                            == Some("artifact") =>
                                    {
                                        r.findings.error(
                                            "C02_ARTIFACT_PARAM",
                                            &d.rel,
                                            d.line(&sp),
                                            format!("`{raw}` is a `ref: artifact` parameter: which pin it names is known only on the machine, so what the step downloads cannot be counted. Name the pin, or use an `enum` of pin ids"),
                                        );
                                        Vec::new()
                                    }
                                    _ => {
                                        r.findings.error(
                                            "C02_UNTYPED_PARAM",
                                            &d.rel,
                                            d.line(&sp),
                                            format!("`{raw}` must be a pin id or an `enum` parameter of pin ids"),
                                        );
                                        Vec::new()
                                    }
                                }
                            }
                            None => vec![(sp.clone(), raw.clone())],
                        };
                        for (ptr, id) in named {
                            r.pin(d, &ptr, &id);
                            // What is unpacked says what it is: the format is never guessed.
                            if unpacks
                                && let Some(pin) = r.ix.pins.get(&id)
                                && !pin
                                    .str("format")
                                    .is_some_and(|f| ARCHIVE_FORMATS.contains(&f))
                            {
                                r.findings.error(
                                    "C06_UNPACK_FORMAT",
                                    &d.rel,
                                    d.line(&ptr),
                                    format!(
                                        "`{id}` is unpacked and its pin states {}: an unpacked pin states one of {}",
                                        pin.str("format").map_or("no format".to_string(), |f| format!("the format `{f}`")),
                                        ARCHIVE_FORMATS.join(", ")
                                    ),
                                );
                            }
                            // What an installer step runs is a file an installer service takes:
                            // never a disk image or a script (D-K04-9).
                            if installs
                                && let Some(pin) = r.ix.pins.get(&id)
                                && !pin
                                    .str("format")
                                    .is_some_and(|f| INSTALLER_FORMATS.contains(&f))
                            {
                                r.findings.error(
                                    "C06_INSTALLER_FORMAT",
                                    &d.rel,
                                    d.line(&ptr),
                                    format!(
                                        "`{id}` is run by an installer step and its pin states {}: an installer's pin states one of {}",
                                        pin.str("format").map_or("no format".to_string(), |f| format!("the format `{f}`")),
                                        INSTALLER_FORMATS.join(", ")
                                    ),
                                );
                            }
                        }
                    }
                    let s = |k: &str| st.get(k).and_then(Value::as_str);
                    match st.get("kind").and_then(Value::as_str).unwrap_or("") {
                        "service" | "http_check" | "benchmark" => {
                            if let Some(svc) = s("service") {
                                match r.ix.services.get(svc) {
                                    None => r.missing(d, &format!("{sp}/service"), "service", svc),
                                    // A recipe acts on its own subject's service.
                                    Some(def) if def.folder != rc.folder => r.findings.error(
                                        "C05_UNRESOLVED_REF",
                                        &d.rel,
                                        d.line(&format!("{sp}/service")),
                                        format!("service `{svc}` is defined in {}, not beside this recipe's subject", def.folder),
                                    ),
                                    Some(_) => {}
                                }
                            }
                            if let Some(p) = s("profile")
                                && !r.ix.bench.contains(p)
                            {
                                r.missing(d, &format!("{sp}/profile"), "benchmark profile", p);
                            }
                            if let Some(b) = st.pointer("/request/body_ref").and_then(Value::as_str)
                            {
                                r.file(d, &format!("{sp}/request/body_ref"), &rc.folder, b);
                            }
                            r.form_texts(
                                d,
                                &format!("{sp}/request/multipart"),
                                &rc.folder,
                                st.pointer("/request/multipart"),
                            );
                        }
                        "write_file" => {
                            if let Some(t) = s("template") {
                                r.file(d, &format!("{sp}/template"), &rc.folder, t);
                            }
                        }
                        "ask" => {
                            if let Some(q) = s("question")
                                && !r.ix.questions.contains(q)
                            {
                                r.missing(
                                    d,
                                    &format!("{sp}/question"),
                                    "question (agent/questions.yaml)",
                                    q,
                                );
                            }
                        }
                        "reboot" => {
                            if let Some(q) = s("reason")
                                && !r.ix.reasons.contains(q)
                            {
                                r.missing(
                                    d,
                                    &format!("{sp}/reason"),
                                    "reason (agent/reasons.yaml)",
                                    q,
                                );
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}

/// The time box of a tuning is stated for every engine that is tuned.
///
/// An engine's tuning article may state its own (`budget.seconds`) and otherwise leaves it to the
/// thresholds policy (`tuning.budget_seconds`). Fire holds no such number: where neither states
/// one, a run tunes nothing and says so. An article that says "the policy decides" beside a
/// policy that decides nothing is that case written down by accident, so it fails here.
fn tuning_budget(kb: &Kb, findings: &mut Findings) {
    let stated = |v: Option<&Value>| v.and_then(Value::as_u64).is_some();
    let in_policy = stated(
        kb.policy
            .get("thresholds")
            .and_then(|d| d.value.pointer("/tuning/budget_seconds")),
    );
    if in_policy {
        return;
    }
    for a in kb.articles.iter().filter(|a| a.ty() == "tuning") {
        if !stated(a.meta.value.pointer("/budget/seconds")) {
            findings.error(
                "C05_NO_TUNING_BUDGET",
                &a.rel,
                a.meta.line("/budget").or(Some(1)),
                format!(
                    "`{}` states no time box of its own (`budget.seconds`) and policy/thresholds.yaml states no `tuning.budget_seconds`: a run would tune nothing",
                    a.id()
                ),
            );
        }
    }
}

/// What a tuning can vary (K07, D-K07-37; Fire's D-F06-41): a knob is a parameter of the engine's
/// `serve` recipe, the one whose step registers the slot's instance, and a configuration is values
/// of those parameters. A knob that is no parameter is never tried (Fire leaves it out with
/// `NOT_A_PARAMETER`), and an article whose knobs are all such ends every tuning with nothing to
/// try — which is how the first one passed unnoticed. A parameter the plan fixes (`from: plan`) is
/// not a knob: a tuning would start the engine outside the plan its memory was counted for. A
/// literal value the parameter cannot take is dropped by Fire in silence, so it is refused here.
fn tuning_knobs(kb: &Kb, findings: &mut Findings) {
    for a in kb.articles.iter().filter(|a| a.ty() == "tuning") {
        let Some(engine) = a.meta.value.get("engine").and_then(Value::as_str) else {
            continue;
        };
        let serve = format!("{engine}/serve");
        let params = kb
            .recipes
            .iter()
            .find(|r| r.id() == serve)
            .and_then(|r| r.doc.value.get("params"))
            .and_then(Value::as_object);
        let knobs = a.meta.value.get("knobs").and_then(Value::as_array);
        for (i, knob) in knobs.into_iter().flatten().enumerate() {
            let Some(id) = knob.get("id").and_then(Value::as_str) else {
                continue;
            };
            let line = a.meta.line(&format!("/knobs/{i}"));
            let Some(param) = params.and_then(|p| p.get(id)) else {
                findings.error(
                    "C05_KNOB_NOT_A_PARAMETER",
                    &a.rel,
                    line,
                    format!(
                        "knob `{id}` is no parameter of `{serve}`: a tuning varies the parameters of the recipe that registers the instance, so it is never tried (say it in the body instead, or make it a parameter)"
                    ),
                );
                continue;
            };
            if param.get("from").and_then(Value::as_str) == Some("plan") {
                findings.error(
                    "C05_KNOB_PLAN_PARAMETER",
                    &a.rel,
                    line,
                    format!(
                        "knob `{id}` is a parameter the plan fixes (`from: plan`): another value is another plan, and the memory it was counted for would not hold"
                    ),
                );
                continue;
            }
            for (j, value) in knob
                .get("values")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .enumerate()
            {
                if !param_takes(param, value) {
                    findings.error(
                        "C05_KNOB_VALUES",
                        &a.rel,
                        a.meta.line(&format!("/knobs/{i}/values/{j}")),
                        format!(
                            "knob `{id}` lists {value}, which parameter `{id}` of `{serve}` cannot take (its type, values or range): Fire would drop it without a word"
                        ),
                    );
                }
            }
            knob_memory(kb, a, engine, i, id, knob, param, findings);
        }
    }
}

/// What a knob says its values do to memory (Fire's F06 D-F06-105, D-F06-108; R-F06-2), held to
/// what Fire can weigh: a `buffers.<id>` term the engine's article states, and a factor for the
/// knob's base (the parameter's default) and for every value it lists, each keyed by the value's
/// one canonical text (`4`, never `4.0`). A knob whose values Fire computes on the machine
/// (`values_from`) can name no value, so it states `none`. Fire leaves a knob it cannot weigh out
/// of the tuning (`MEMORY_NOT_PLANNED`); here it fails instead, where it can be fixed.
#[allow(clippy::too_many_arguments)]
fn knob_memory(
    kb: &Kb,
    a: &crate::repo::Article,
    engine: &str,
    i: usize,
    id: &str,
    knob: &Value,
    param: &Value,
    findings: &mut Findings,
) {
    let Some(terms) = knob.get("memory").and_then(Value::as_array) else {
        return;
    };
    let line = a.meta.line(&format!("/knobs/{i}/memory"));
    if knob.get("values_from").is_some() {
        findings.error(
            "C05_KNOB_MEMORY_VALUE",
            &a.rel,
            line,
            format!(
                "knob `{id}` takes its values on the machine (`values_from`), so no factor can name them: it states `memory: none`"
            ),
        );
        return;
    }
    let buffers: Vec<&str> = kb
        .articles
        .iter()
        .find(|e| e.ty() == "engine" && e.id() == engine)
        .and_then(|e| e.meta.value.get("buffers"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|b| b.get("id").and_then(Value::as_str))
        .collect();
    let mut wanted: Vec<String> = Vec::new();
    if let Some(base) = param.get("default").and_then(canonical) {
        wanted.push(base);
    }
    for value in knob
        .get("values")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if let Some(text) = canonical(value)
            && !wanted.contains(&text)
        {
            wanted.push(text);
        }
    }
    for (j, term) in terms.iter().enumerate() {
        let name = term.get("term").and_then(Value::as_str).unwrap_or("");
        let at = a.meta.line(&format!("/knobs/{i}/memory/{j}"));
        if let Some(buffer) = name.strip_prefix("buffers.")
            && !buffers.contains(&buffer)
        {
            findings.error(
                "C05_KNOB_MEMORY_TERM",
                &a.rel,
                at,
                format!(
                    "knob `{id}` scales `{name}`, but `{engine}` states no buffer term `{buffer}`: Fire would find no such term in the plan and leave the knob out"
                ),
            );
        }
        let keys: Vec<&str> = term
            .get("by_value")
            .and_then(Value::as_object)
            .map(|m| m.keys().map(String::as_str).collect())
            .unwrap_or_default();
        for key in &keys {
            let takes = match param.get("type").and_then(Value::as_str) {
                Some("int") => {
                    key.parse::<i64>().is_ok_and(|n| n.to_string() == *key)
                        && param_takes(param, &Value::from(key.parse::<i64>().unwrap_or(0)))
                }
                _ => param_takes(param, &Value::from(*key)),
            };
            if !takes {
                findings.error(
                    "C05_KNOB_MEMORY_VALUE",
                    &a.rel,
                    at,
                    format!(
                        "knob `{id}`: `{key}` in `{name}` is not a value of parameter `{id}` in its one canonical text (a number as its shortest decimal, `4` and never `4.0`)"
                    ),
                );
            }
        }
        for value in &wanted {
            if !keys.contains(&value.as_str()) {
                findings.error(
                    "C05_KNOB_MEMORY_VALUE",
                    &a.rel,
                    at,
                    format!(
                        "knob `{id}`: `{name}` has no factor for `{value}`, the parameter's default or a value the knob lists: Fire cannot weigh that configuration"
                    ),
                );
            }
        }
    }
}

/// A value as a knob's memory keys it: a number by its shortest decimal, a word as it is.
fn canonical(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// Whether a recipe parameter can take `value`: of its type, one of its values, inside its range.
fn param_takes(param: &Value, value: &Value) -> bool {
    match param.get("type").and_then(Value::as_str) {
        Some("int") => {
            let Some(n) = value.as_i64() else {
                return false;
            };
            let range = param.get("range");
            let min = range.and_then(|r| r.get("min")).and_then(Value::as_i64);
            let max = range.and_then(|r| r.get("max")).and_then(Value::as_i64);
            min.is_none_or(|m| n >= m) && max.is_none_or(|m| n <= m)
        }
        Some("bool") => value.is_boolean(),
        Some("enum") => value.as_str().is_some_and(|v| {
            param
                .get("values")
                .and_then(Value::as_array)
                .is_some_and(|vs| vs.iter().any(|x| x.as_str() == Some(v)))
        }),
        _ => false,
    }
}

/// The processor's margin: kept once, not twice.
///
/// On a machine with no usable card the class rules keep the desktop's share out of available
/// memory before the tier is derived: the usable-memory rule for the fallback device carries a
/// margin. The planner then keeps the thresholds policy's `headroom` on every device it places a
/// model on. Unless the policy says what that headroom is on the processor path
/// (`headroom.processor_gib`), a planner falls back to `headroom.ram_gib` — the margin for system
/// memory beside a card — and the same share is kept twice: the class then describes one machine
/// and the plan another. That passed silently until it was measured on a real machine; now it
/// fails here.
///
/// Only that combination fails. A rule set whose processor rule keeps nothing, a policy with no
/// `headroom` or with nothing to keep beside a card, and a policy that states `processor_gib` at
/// any value are all an author's stated choice.
fn processor_margin(kb: &Kb, findings: &mut Findings) {
    let Some((rules, thresholds, beside)) = falls_back_to_ram(kb, "processor_gib") else {
        return;
    };
    let Some(fallback) = fallback_device(rules) else {
        return;
    };
    let keeping = usable_memory_rules(rules)
        .find(|rule| names_device(rule.get("when"), fallback) && keeps_a_margin(rule));
    if let Some(rule) = keeping {
        let id = rule.get("id").and_then(Value::as_str).unwrap_or("");
        findings.error(
            "C05_PROCESSOR_MARGIN_TWICE",
            &thresholds.rel,
            thresholds.line("/headroom"),
            format!(
                "the usable-memory rule `{id}` in {} already keeps a margin when the model runs on `{fallback}`, and `headroom` carries no `processor_gib`, so a planner keeps `ram_gib` ({beside} GiB) on top of it",
                rules.rel
            ),
        );
    }
}

/// The margin in memory a card shares with the system: kept once, not twice.
///
/// The same defect as the processor's, one place over. A usable-memory rule for a card that reads
/// anything but the card's own memory budgets a share of system memory, and the planner treats
/// that budget as the pool the prior table calls `unified`. Where such a rule keeps a margin and
/// the policy does not say what the headroom is in that place (`headroom.unified_gib`), a planner
/// falls back to `headroom.ram_gib` and keeps the system's share a second time.
///
/// Which rules are meant is decided the way the planner decides it, so that this refuses exactly
/// the trees a planner would count twice: a rule that is not for the fallback device, and whose
/// `value.from` is not one of the card's own memory figures. One finding per such rule, because
/// each is a class of machine that is described twice.
///
/// Only the omission fails. A stated `unified_gib` of any value, a rule that keeps nothing, and a
/// policy with nothing to keep beside a card are an author's stated choice.
fn unified_margin(kb: &Kb, findings: &mut Findings) {
    let Some((rules, thresholds, beside)) = falls_back_to_ram(kb, "unified_gib") else {
        return;
    };
    let fallback = fallback_device(rules);
    for rule in usable_memory_rules(rules) {
        let for_the_processor =
            fallback.is_some_and(|device| names_device(rule.get("when"), device));
        if for_the_processor || reads_card_memory(rule) || !keeps_a_margin(rule) {
            continue;
        }
        let id = rule.get("id").and_then(Value::as_str).unwrap_or("");
        findings.error(
            "C05_UNIFIED_MARGIN_TWICE",
            &thresholds.rel,
            thresholds.line("/headroom"),
            format!(
                "the usable-memory rule `{id}` in {} already keeps a margin out of memory a card shares with the system, and `headroom` carries no `unified_gib`, so a planner keeps `ram_gib` ({beside} GiB) on top of it",
                rules.rel
            ),
        );
    }
}

/// The class rules, the thresholds policy and its `ram_gib`, when a planner would fall back to
/// `ram_gib` in the place `key` is for: the policy has a `headroom`, it does not state `key`, and
/// its `ram_gib` is above nothing. `None` when there is nothing a planner could count twice.
fn falls_back_to_ram<'k>(kb: &'k Kb, key: &str) -> Option<(&'k Doc, &'k Doc, f64)> {
    let rules = kb.class_rules.as_ref()?;
    let thresholds = kb.policy.get("thresholds")?;
    let headroom = thresholds.value.get("headroom")?.as_object()?;
    if headroom.contains_key(key) {
        return None;
    }
    let beside = headroom.get("ram_gib").and_then(Value::as_f64)?;
    (beside > 0.0).then_some((rules, thresholds, beside))
}

/// The device a model runs on when no card qualifies.
fn fallback_device(rules: &Doc) -> Option<&str> {
    rules
        .value
        .pointer("/best_device/fallback")
        .and_then(Value::as_str)
}

/// Every usable-memory rule, in the order of the file.
fn usable_memory_rules(rules: &Doc) -> impl Iterator<Item = &Value> {
    rules
        .value
        .get("usable_model_memory")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

/// Whether a usable-memory rule subtracts anything: `minus_gib`, or either part of `minus_max`.
fn keeps_a_margin(rule: &Value) -> bool {
    let positive = |value: Option<&Value>| value.and_then(Value::as_f64).is_some_and(|n| n > 0.0);
    let value = rule.get("value");
    let margin = |name: &str| value.and_then(|v| v.get(name));
    positive(margin("minus_gib"))
        || positive(margin("minus_max").and_then(|m| m.get("gib")))
        || positive(margin("minus_max").and_then(|m| m.get("percent")))
}

/// The machine profile's names for the memory a card has of its own.
const CARD_MEMORY: [&str; 2] = ["vram_total_bytes", "vram_free_bytes"];

/// Whether a usable-memory rule reads a card's own memory: the last name of its `value.from`.
fn reads_card_memory(rule: &Value) -> bool {
    rule.pointer("/value/from")
        .and_then(Value::as_str)
        .and_then(|path| path.rsplit('.').next())
        .is_some_and(|field| CARD_MEMORY.contains(&field))
}

/// Whether a rule's condition asks for the best device to be `device`: the term
/// `summary.best_device_id eq <device>`, alone or as one of the terms of an `all`.
fn names_device(when: Option<&Value>, device: &str) -> bool {
    let Some(when) = when.and_then(Value::as_object) else {
        return false;
    };
    if when.get("fact").and_then(Value::as_str) == Some("summary.best_device_id")
        && when.get("eq").and_then(Value::as_str) == Some(device)
    {
        return true;
    }
    when.get("all")
        .and_then(Value::as_array)
        .is_some_and(|terms| terms.iter().any(|term| names_device(Some(term), device)))
}

/// The quantisation ladder: every label a floor or a build is named by stands on it.
///
/// The intents policy names its floors by label and a model entry names each build by label. The
/// ladder, `quant_ladder` in the same policy file, is the one thing that orders those labels, so a
/// label that is not on it cannot be compared with anything: a floor naming it would admit or
/// refuse builds by accident, and a build carrying it could never be shown to clear a floor. Both
/// passed silently before the ladder was data; now both fail here.
fn ladder(kb: &Kb, findings: &mut Findings) {
    let Some(policy) = kb.policy.get("intents") else {
        return;
    };
    let intents: Vec<&Value> = policy
        .value
        .get("intents")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .collect();
    let floors = |intent: &Value| -> Vec<(String, String)> {
        intent
            .get("quant_floors")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
            .filter_map(|(class, label)| Some((class.clone(), label.as_str()?.to_string())))
            .collect()
    };
    let Some(list) = policy.value.get("quant_ladder").and_then(Value::as_array) else {
        // Floors with nothing to read them against decide nothing, whatever they say.
        if let Some(i) = intents.iter().position(|intent| !floors(intent).is_empty()) {
            findings.error(
                "C05_NO_QUANT_LADDER",
                &policy.rel,
                policy.line(&format!("/intents/{i}/quant_floors")),
                "the policy names quantisation floors but carries no `quant_ladder` to order their labels by",
            );
        }
        return;
    };
    let on_ladder: BTreeSet<&str> = list.iter().filter_map(Value::as_str).collect();
    for (i, intent) in intents.iter().enumerate() {
        let id = intent.get("id").and_then(Value::as_str).unwrap_or("");
        for (class, label) in floors(intent) {
            if !on_ladder.contains(label.as_str()) {
                findings.error(
                    "C05_FLOOR_NOT_ON_LADDER",
                    &policy.rel,
                    policy.line(&format!(
                        "/intents/{i}/quant_floors/{}",
                        crate::yaml::escape_segment(&class)
                    )),
                    format!(
                        "the `{class}` floor of `{id}` is `{label}`, which is not on `quant_ladder`"
                    ),
                );
            }
        }
    }
    for a in kb.articles.iter().filter(|a| a.ty() == "model") {
        for (i, art) in a
            .meta
            .value
            .get("artifacts")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            if let Some(quant) = art.get("quant").and_then(Value::as_str)
                && !on_ladder.contains(quant)
            {
                findings.error(
                    "C05_QUANT_NOT_ON_LADDER",
                    &a.rel,
                    a.meta.line(&format!("/artifacts/{i}/quant")),
                    format!(
                        "build `{quant}` of `{}` is not on `quant_ladder` in {}, so no floor can be read against it",
                        a.id(),
                        policy.rel
                    ),
                );
            }
        }
    }
}

/// Whether a predicate reads `fact`, in any of its terms.
fn reads_fact(predicate: &Value, fact: &str) -> bool {
    match predicate {
        Value::Object(map) => {
            map.get("fact").and_then(Value::as_str) == Some(fact)
                || map.values().any(|v| reads_fact(v, fact))
        }
        Value::Array(items) => items.iter().any(|v| reads_fact(v, fact)),
        _ => false,
    }
}

/// A recipe variant whose condition reads `plan.sequences`: its name for a finding, and the terms
/// on the count that stand directly in its condition or in the condition's `all`. `None` for the
/// terms: the count is read somewhere deeper (under `any` or `not`), where what it selects cannot
/// be told from the terms alone.
struct SequenceReader {
    name: String,
    file: String,
    line: Option<usize>,
    terms: Option<Vec<Value>>,
}

fn sequence_readers(kb: &Kb) -> Vec<SequenceReader> {
    let on_count = |t: &Value| t.get("fact").and_then(Value::as_str) == Some("plan.sequences");
    let mut out = Vec::new();
    for r in &kb.recipes {
        for (vi, v) in r
            .doc
            .value
            .get("variants")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let Some(when) = v.get("when").filter(|w| reads_fact(w, "plan.sequences")) else {
                continue;
            };
            let direct: Vec<Value> = if on_count(when) {
                vec![when.clone()]
            } else {
                when.get("all")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter(|t| on_count(t))
                    .cloned()
                    .collect()
            };
            // Every reading of the count is one of the direct terms, or the terms do not say
            // what the condition selects.
            let elsewhere = when
                .get("all")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .any(|t| !on_count(t) && reads_fact(t, "plan.sequences"))
                || (!on_count(when) && when.get("all").is_none());
            out.push(SequenceReader {
                name: format!(
                    "variant `{}` of `{}`",
                    v.get("id").and_then(Value::as_str).unwrap_or(""),
                    r.id()
                ),
                file: r.doc.rel.clone(),
                line: r.doc.line(&format!("/variants/{vi}/when")),
                terms: (!elsewhere && !direct.is_empty()).then_some(direct),
            });
        }
    }
    out
}

/// Whether one term on a count holds for `n`: the comparisons a predicate makes of a number.
fn count_term_holds(term: &Value, n: u64) -> bool {
    let n = n as f64;
    let num = |k: &str| term.get(k).and_then(Value::as_f64);
    if let Some(list) = term.get("in").and_then(Value::as_array) {
        return list.iter().filter_map(Value::as_f64).any(|v| v == n);
    }
    let checks = [
        num("eq").map(|v| n == v),
        num("ne").map(|v| n != v),
        num("gt").map(|v| n > v),
        num("gte").map(|v| n >= v),
        num("lt").map(|v| n < v),
        num("lte").map(|v| n <= v),
    ];
    let stated: Vec<bool> = checks.into_iter().flatten().collect();
    !stated.is_empty() && stated.into_iter().all(|ok| ok)
}

/// The workloads of the intents policy (K05, D-K05-6, D-K05-9, D-K05-10): each id once, each with
/// a title and a summary, each title once, exactly one `default`, and a task and a metric that
/// some model is scored on.
///
/// Fire ranks a request that names no workload for the one marked `default`, so none or two would
/// leave it to choose; and a workload or a metric whose task no model states a score for would
/// rank every model as unscored, which is allowed (a new task starts somewhere) and said.
fn workloads(kb: &Kb, findings: &mut Findings) {
    let Some(policy) = kb.policy.get("intents") else {
        return;
    };
    let scored: BTreeSet<(String, Option<String>)> = kb
        .articles
        .iter()
        .filter(|a| a.ty() == "model")
        .flat_map(|a| {
            a.meta
                .value
                .get("quality")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter(|row| row.get("score").is_some_and(Value::is_number))
                .filter_map(|row| {
                    Some((
                        row.get("task")?.as_str()?.to_string(),
                        row.get("metric")
                            .and_then(Value::as_str)
                            .map(str::to_string),
                    ))
                })
                .collect::<Vec<_>>()
        })
        .collect();
    let tasks: BTreeSet<&str> = scored.iter().map(|(task, _)| task.as_str()).collect();
    if let Some(list) = policy.value.get("workloads").and_then(Value::as_array) {
        let mut seen = BTreeSet::new();
        let mut titles = BTreeSet::new();
        let mut defaults = 0;
        for (i, workload) in list.iter().enumerate() {
            let id = workload.get("id").and_then(Value::as_str).unwrap_or("");
            if !seen.insert(id) {
                findings.error(
                    "C05_WORKLOAD_DUPLICATE",
                    &policy.rel,
                    policy.line(&format!("/workloads/{i}/id")),
                    format!("the workload `{id}` is defined more than once"),
                );
            }
            // A person chooses a workload by its words (D-K05-9): each states both. The schema
            // cannot require them, because Fire compares its `required` list with its own, which
            // reads a release from before them too.
            for field in ["title", "summary"] {
                let stated = workload
                    .get(field)
                    .and_then(Value::as_str)
                    .is_some_and(|text| !text.trim().is_empty());
                if !stated {
                    findings.error(
                        "C05_WORKLOAD_WORDS",
                        &policy.rel,
                        policy.line(&format!("/workloads/{i}")),
                        format!(
                            "the workload `{id}` states no `{field}`: a person chooses a workload \
                             by its title and its summary, in plain words"
                        ),
                    );
                }
            }
            // Two titles alike cannot be told apart (D-K05-10). Compared without case and with
            // runs of spaces as one, as a person reads them.
            if let Some(title) = workload.get("title").and_then(Value::as_str) {
                let read: String = title
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .to_lowercase();
                if !titles.insert(read) {
                    findings.error(
                        "C05_WORKLOAD_TITLE_DUPLICATE",
                        &policy.rel,
                        policy.line(&format!("/workloads/{i}/title")),
                        format!(
                            "the workload `{id}` has the title of another, `{title}`: a person \
                             chooses a workload by its title, so each is told apart by it"
                        ),
                    );
                }
            }
            if workload.get("default").and_then(Value::as_bool) == Some(true) {
                defaults += 1;
            }
            if let Some(task) = workload.get("task").and_then(Value::as_str)
                && !tasks.contains(task)
            {
                findings.warning(
                    "C05_WORKLOAD_TASK_UNSCORED",
                    &policy.rel,
                    policy.line(&format!("/workloads/{i}/task")),
                    format!(
                        "no model states a score for `{task}`, the task of the workload `{id}`, so \
                         every model would rank as unscored for it"
                    ),
                );
            }
        }
        if defaults != 1 {
            findings.error(
                "C05_WORKLOAD_DEFAULT",
                &policy.rel,
                policy.line("/workloads"),
                format!(
                    "exactly one workload is the `default`, the one a request that names none is \
                     ranked for; {defaults} are"
                ),
            );
        }
        // A plan states no workload, so a recipe variant that is for the workloads that require
        // tools reads the plan's count of sequences instead (spec K15, D-K15-13). That stands
        // only while the workloads with two or more sequences are exactly those that require
        // tools: held here for as long as a variant's condition reads the count.
        for reader in sequence_readers(kb) {
            let Some(terms) = &reader.terms else {
                findings.error(
                    "C05_TOOLS_STAND_IN",
                    &reader.file,
                    reader.line,
                    format!(
                        "{} reads `plan.sequences` under `any` or `not`: the count stands for a \
                         workload that requires tools only as a term of the condition itself or \
                         of its `all`, where what it selects can be held against the workloads",
                        reader.name
                    ),
                );
                continue;
            };
            for (i, workload) in list.iter().enumerate() {
                let id = workload.get("id").and_then(Value::as_str).unwrap_or("");
                let tools = workload.get("requires_tools").and_then(Value::as_bool) == Some(true);
                // A workload that states no count serves one sequence.
                let count = workload
                    .get("sequences")
                    .and_then(Value::as_u64)
                    .unwrap_or(1);
                let selected = terms.iter().all(|t| count_term_holds(t, count));
                if tools != selected {
                    findings.error(
                        "C05_TOOLS_STAND_IN",
                        &policy.rel,
                        policy.line(&format!("/workloads/{i}")),
                        format!(
                            "the workload `{id}` {}: {} reads `plan.sequences` in its condition \
                             to stand for a workload that requires tools, which holds only while \
                             the condition selects exactly the workloads that require them",
                            if tools {
                                format!(
                                    "requires tools and serves {count} sequence(s), which the \
                                     condition does not select"
                                )
                            } else {
                                format!(
                                    "serves {count} sequence(s), which the condition selects, \
                                     and does not require tools"
                                )
                            },
                            reader.name
                        ),
                    );
                }
            }
        }
    }
    if let Some(metrics) = policy
        .value
        .pointer("/quality/metrics")
        .and_then(Value::as_object)
    {
        for (task, metric) in metrics {
            let metric = metric.as_str().map(str::to_string);
            if !scored.contains(&(task.clone(), metric.clone())) {
                findings.warning(
                    "C05_QUALITY_METRIC_UNSCORED",
                    &policy.rel,
                    policy.line(&format!(
                        "/quality/metrics/{}",
                        crate::yaml::escape_segment(task)
                    )),
                    format!(
                        "no model states a `{task}` score on `{}`, the metric this policy compares \
                         `{task}` on",
                        metric.unwrap_or_default()
                    ),
                );
            }
        }
    }
}

/// K21. Bind the transient server to the same runtime, archives and binaries as the
/// reviewed install recipe. A real pin for some other service is not enough.
fn live_brain(kb: &Kb, r: &mut Refs, d: &Doc) {
    let rows = |key: &str| d.value[key].as_array().into_iter().flatten().enumerate();
    let mut runtimes = BTreeMap::new();
    for (i, row) in rows("brains") {
        let Some(id) = row["id"].as_str() else {
            continue;
        };
        let Some(model) = row["model"].as_str() else {
            continue;
        };
        let ptr = format!("/brains/{i}/model");
        r.live_pin(d, &ptr, model);
        let catalogue = kb
            .brains
            .as_ref()
            .and_then(|cat| cat.value["brains"].as_array());
        let local = catalogue.into_iter().flatten().find(|brain| {
            brain["id"] == id
                && brain["kind"] == "local"
                && brain["artifacts"]
                    .as_array()
                    .is_some_and(|pins| pins.iter().any(|a| a == model))
        });
        if let Some(engine) = local.and_then(|b| b["engine"].as_str()) {
            if runtimes.insert(model, engine).is_some() {
                r.findings.error(
                    "C05_DUPLICATE_ID",
                    &d.rel,
                    d.line(&ptr),
                    format!("duplicate live model {model}"),
                );
            }
        } else {
            r.missing(d, &ptr, "local catalogue brain with this model", id);
        }
        if !r
            .ix
            .pins
            .get(model)
            .is_some_and(|p| p.str("kind") == Some("model-file") && p.str("format") == Some("gguf"))
        {
            r.missing(d, &ptr, "GGUF model pin", model);
        }
    }
    let mut seen = BTreeSet::new();
    let mut fallback = BTreeSet::new();
    for (i, row) in rows("variants") {
        let Some(artifact) = row["artifact"].as_str() else {
            continue;
        };
        let ptr = format!("/variants/{i}/artifact");
        let identity = ["os", "arch", "backend", "artifact"].map(|k| row[k].as_str());
        if !seen.insert(identity) {
            r.findings.error(
                "C05_DUPLICATE_ID",
                &d.rel,
                d.line(&ptr),
                format!("duplicate live server variant for {artifact}"),
            );
        }
        r.live_pin(d, &ptr, artifact);
        if !r.ix.pins.get(artifact).is_some_and(|p| {
            matches!(p.str("kind"), Some("runtime-archive" | "engine-archive"))
                && p.str("format") == Some("tar.gz")
        }) {
            r.missing(d, &ptr, "server archive", artifact);
        }
        let models = if let Some(list) = row["models"].as_array() {
            list.iter().filter_map(Value::as_str).collect::<Vec<_>>()
        } else {
            runtimes.keys().copied().collect()
        };
        for model in models {
            let Some(runtime) = runtimes.get(model) else {
                r.missing(
                    d,
                    &format!("/variants/{i}/models"),
                    "declared live model",
                    model,
                );
                continue;
            };
            if row["backend"] == "cpu" {
                fallback.insert(model);
            }
            let recipe = r.ix.recipes.get(&format!("{runtime}/install"));
            let build =
                r.ix.articles
                    .get(*runtime)
                    .and_then(|a| a.meta.value.pointer("/pin/build"))
                    .and_then(Value::as_str);
            let matches = recipe
                .and_then(|rec| rec.doc.value["variants"].as_array())
                .into_iter()
                .flatten()
                .any(|variant| build.is_some_and(|build| live_variant(variant, row, build)));
            if !matches {
                r.missing(
                    d,
                    &ptr,
                    &format!("matching {runtime}/install variant for"),
                    artifact,
                );
            }
        }
    }
    if d.value["variants"].is_array() {
        for &model in runtimes.keys() {
            if !fallback.contains(model) {
                r.missing(d, "/variants", "processor fallback for live model", model);
            }
        }
    }
}

fn live_variant(variant: &Value, row: &Value, build: &str) -> bool {
    let Some(steps) = variant["steps"].as_array() else {
        return false;
    };
    // The setup process reads this definition before ordinary install planning.
    // Keep platform and driver requirements aligned with the reviewed recipe.
    let Some(facts) = variant.pointer("/when/all").and_then(Value::as_array) else {
        return false;
    };
    let requires = |fact: &str, op: &str, key: &str| {
        facts.iter().any(|f| f["fact"] == fact && f[op] == row[key])
    };
    if variant["backend"] != row["backend"]
        || !requires("os.family", "eq", "os")
        || !requires("os.arch", "eq", "arch")
        || (row["backend"] == "vulkan"
            && !requires("gpus[best].driver.vulkan_api", "ver_gte", "min_vulkan"))
        || !steps
            .iter()
            .any(|s| s["kind"] == "fetch" && s["artifact"] == row["artifact"])
    {
        return false;
    }
    let Some(binary) = row["binary"].as_str() else {
        return false;
    };
    steps.iter().any(|step| {
        if step["kind"] != "unpack" || step["artifact"] != row["artifact"] {
            return false;
        }
        let Some(dest) = step["dest"].as_str() else {
            return false;
        };
        let expected = format!("{dest}/{binary}");
        variant["verify"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|step| {
                step["kind"] == "run"
                    && (row["backend"] != "vulkan" || step["args"] == row["probe_args"])
                    && step["bin"]
                        .as_str()
                        .is_some_and(|bin| bin.replace("{pin.build}", build) == expected)
            })
    })
}

fn data(kb: &Kb, r: &mut Refs) {
    if let Some(live) = &kb.live_brain {
        live_brain(kb, r, live);
    }
    for (folder, d) in &kb.services {
        for key in ["ready", "proof"] {
            for (i, p) in d
                .value
                .pointer(&format!("/service/{key}"))
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .enumerate()
            {
                if let Some(b) = p.pointer("/http/body_ref").and_then(Value::as_str) {
                    r.file(d, &format!("/service/{key}/{i}/http/body_ref"), folder, b);
                }
                r.form_texts(
                    d,
                    &format!("/service/{key}/{i}/http/multipart"),
                    folder,
                    p.pointer("/http/multipart"),
                );
                // A proof that sends a form names its files by pin (K07, D-K07-13).
                for (part, v) in p
                    .pointer("/http/multipart")
                    .and_then(Value::as_object)
                    .into_iter()
                    .flatten()
                {
                    if let Some(id) = v.get("artifact").and_then(Value::as_str) {
                        let ptr = format!(
                            "/service/{key}/{i}/http/multipart/{}/artifact",
                            crate::yaml::escape_segment(part)
                        );
                        r.pin(d, &ptr, id);
                    }
                }
            }
        }
        // A service run as a container names its image by pin (K07, D-K07-31).
        if let Some(id) = d
            .value
            .pointer("/service/exec/container/image")
            .and_then(Value::as_str)
        {
            r.pin(d, "/service/exec/container/image", id);
        }
    }
    for (folder, d) in &kb.adapters {
        if let Some(w) = d.value.pointer("/adapter/workflow").and_then(Value::as_str) {
            r.file(d, "/adapter/workflow", folder, w);
        }
    }
    for d in &kb.artifacts {
        for (i, p) in d.value.as_array().into_iter().flatten().enumerate() {
            if let Some(f) = p.get("kb_file").and_then(Value::as_str) {
                r.file(d, &format!("/{i}/kb_file"), "", f);
            }
        }
    }
    for d in &kb.bench {
        for (i, f) in d
            .value
            .pointer("/inputs/prompts")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            if let Some(f) = f.as_str() {
                r.file(d, &format!("/inputs/prompts/{i}"), "", f);
            }
        }
        for (i, c) in d
            .value
            .pointer("/inputs/clips")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            if let Some(c) = c.as_str() {
                r.pin(d, &format!("/inputs/clips/{i}"), c);
            }
        }
    }
    if let Some(d) = &kb.brains {
        for (i, b) in d
            .value
            .get("brains")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            for (j, a) in b
                .get("artifacts")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .enumerate()
            {
                if let Some(a) = a.as_str() {
                    r.pin(d, &format!("/brains/{i}/artifacts/{j}"), a);
                }
            }
            if let Some(e) = b.get("engine").and_then(Value::as_str) {
                r.article(d, &format!("/brains/{i}/engine"), e, None);
            }
            if let Some(f) = b.pointer("/eval/result").and_then(Value::as_str)
                && !kb.brain_evals.iter().any(|x| x.rel == f)
            {
                r.missing(
                    d,
                    &format!("/brains/{i}/eval/result"),
                    "evaluation result",
                    f,
                );
            }
        }
    }
    // Prompt placeholders are the declared ones.
    for p in &kb.prompts {
        let declared: BTreeSet<&str> = p
            .meta
            .value
            .get("placeholders")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        let mut used = BTreeSet::new();
        let mut rest = p.text.as_str();
        while let Some(i) = rest.find("{{") {
            let after = &rest[i + 2..];
            let Some(j) = after.find("}}") else { break };
            used.insert(after[..j].trim().to_string());
            rest = &after[j + 2..];
        }
        for u in &used {
            if !declared.contains(u.as_str()) {
                r.findings.error(
                    "C05_UNRESOLVED_REF",
                    &p.meta.rel,
                    None,
                    format!("placeholder `{{{{{u}}}}}` is not declared"),
                );
            }
        }
        for d in &declared {
            if !used.contains(*d) {
                r.findings.warning(
                    "C05_UNUSED_PLACEHOLDER",
                    &p.meta.rel,
                    p.meta.line("/placeholders"),
                    format!("placeholder `{d}` is declared but not used"),
                );
            }
        }
    }
}

/// The deepest a file of a model's folder may lie, in path components (KR-FREQ-8).
const FOLDER_DEPTH: usize = 8;

/// What is wrong with a build's `folder`, each with where under `folder` it is (`""` for the list
/// itself): the build's own `artifact` stands in it exactly once, every file is a pin of kind
/// `model-file`, no two paths are one path but for letter case, none is a folder of another, and
/// none lies deeper than [`FOLDER_DEPTH`] (KR-FREQ-8; Fire's F05 D-F05-34).
///
/// `kind_of` gives the kind of a pin that resolves; one that does not is the reference check's.
pub fn model_folder_problems(
    art: &Value,
    kind_of: impl Fn(&str) -> Option<String>,
) -> Vec<(String, String)> {
    let Some(files) = art.get("folder").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let own = art.get("artifact").and_then(Value::as_str).unwrap_or("");
    let holds_own = files
        .iter()
        .filter(|file| file.get("artifact").and_then(Value::as_str) == Some(own))
        .count();
    if holds_own != 1 {
        out.push((
            String::new(),
            format!(
                "the build's own artifact `{own}` stands in its folder {holds_own} times: it is one of the folder's files, once"
            ),
        ));
    }
    let paths: Vec<(usize, String)> = files
        .iter()
        .enumerate()
        .filter_map(|(i, file)| {
            file.get("path")
                .and_then(Value::as_str)
                .map(|path| (i, path.to_ascii_lowercase()))
        })
        .collect();
    for (i, file) in files.iter().enumerate() {
        if let Some(id) = file.get("artifact").and_then(Value::as_str)
            && let Some(kind) = kind_of(id)
            && kind != "model-file"
        {
            out.push((
                format!("/{i}/artifact"),
                format!("`{id}` is a pin of kind `{kind}`: a file of a model's folder is a pin of kind `model-file`"),
            ));
        }
        let Some(path) = file.get("path").and_then(Value::as_str) else {
            continue;
        };
        if path.split('/').count() > FOLDER_DEPTH {
            out.push((
                format!("/{i}/path"),
                format!("`{path}` lies deeper than {FOLDER_DEPTH} components"),
            ));
        }
        let lower = path.to_ascii_lowercase();
        for (j, other) in paths.iter().filter(|(j, _)| *j < i) {
            if *other == lower {
                out.push((
                    format!("/{i}/path"),
                    format!("`{path}` is the path of entry {j} but for letter case: a folder is laid out on file systems that do not tell the two apart"),
                ));
            } else if lower.starts_with(&format!("{other}/"))
                || other.starts_with(&format!("{lower}/"))
            {
                out.push((
                    format!("/{i}/path"),
                    format!("`{path}` and the path of entry {j} cannot both be: one is a file where the other needs a folder"),
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    use serde_json::json;

    #[test]
    fn unpack_formats_match_the_schema_and_include_seven_zip() {
        let schema: Value =
            serde_json::from_str(include_str!("../../../schema/1/artifacts.schema.json")).unwrap();
        assert_eq!(
            json!(ARCHIVE_FORMATS),
            schema["$defs"]["archive_format"]["enum"]
        );
        assert!(ARCHIVE_FORMATS.contains(&"7z"));
        assert!(!INSTALLER_FORMATS.contains(&"7z"));
    }

    #[test]
    fn live_server_needs_a_processor_fallback_and_closed_argument_vectors() {
        let live: Value = serde_json::from_str(include_str!("../../../brains/live.json")).unwrap();
        let valid = |v: &Value| crate::schemas::get().is_valid("live-brain.schema.json", v);
        assert!(valid(&live));
        let mut multiple = live.clone();
        let mut cpu = live["variants"][1].clone();
        cpu["artifact"] = json!("alternate.cpu");
        cpu["models"] = json!([live["brains"][0]["model"]]);
        multiple["variants"].as_array_mut().unwrap().push(cpu);
        assert!(valid(&multiple));
        multiple["variants"][2]["models"] = json!([]);
        assert!(!valid(&multiple));
        multiple["variants"][2]["models"] = json!(["model.a", "model.a"]);
        assert!(!valid(&multiple));
        for (ptr, bad) in [
            ("/variants/0/args/3", json!("0.0.0.0")),
            ("/variants/0/args/16", json!("Vulkan0")),
            ("/variants/0/binary", json!("../llama-server")),
            ("/variants/0/binary", json!("/bin/llama-server")),
            ("/variants/0/probe_args", json!(["--model", "other"])),
            ("/variants/1/backend", json!("vulkan")),
            ("/brains/0/max_layers", json!(0)),
            ("/brains/0/memory_reserve_bytes", json!(-1)),
        ] {
            let mut changed = live.clone();
            *changed.pointer_mut(ptr).unwrap() = bad;
            assert!(!valid(&changed), "{ptr}");
        }
        let mut no_cpu = live.clone();
        no_cpu["variants"].as_array_mut().unwrap().pop();
        assert!(!valid(&no_cpu));
        let mut extra = live;
        extra["variants"][1]["args"]
            .as_array_mut()
            .unwrap()
            .push(json!("--extra"));
        assert!(!valid(&extra));
    }

    #[test]
    fn live_recipe_checks_the_exact_server_it_downloads_and_unpacks() {
        let server = json!({"backend":"cpu", "os":"linux", "arch":"x86_64", "artifact":"cpu-archive", "binary":"llama-b1/llama-server"});
        let recipe = json!({
            "backend": "cpu",
            "when":{"all":[{"fact":"os.family","eq":"linux"},{"fact":"os.arch","eq":"x86_64"}]},
            "steps": [
                {"kind":"fetch", "artifact":"cpu-archive"},
                {"kind":"unpack", "artifact":"cpu-archive", "dest":"{sidecar_dir}"}
            ],
            "verify":[{"kind":"run", "bin":"{sidecar_dir}/llama-{pin.build}/llama-server"}]
        });
        assert!(live_variant(&recipe, &server, "b1"));
        assert!(!live_variant(&recipe, &server, "b2"));
        for ptr in [
            "/backend",
            "/when/all/0/eq",
            "/when/all/1/eq",
            "/steps/0/artifact",
            "/steps/1/artifact",
            "/steps/1/dest",
            "/verify/0/bin",
        ] {
            let mut other = recipe.clone();
            *other.pointer_mut(ptr).unwrap() = json!("other");
            assert!(!live_variant(&other, &server, "b1"), "{ptr}");
        }
    }

    #[test]
    fn live_pins_require_explicit_permission_for_automatic_downloads() {
        let doc = |value| Doc {
            rel: "test".into(),
            value,
            lines: Default::default(),
        };
        for (kind, format, live) in [
            (
                "model-file",
                "gguf",
                json!({"brains":[{"id":"brain.local","model":"pin"}]}),
            ),
            (
                "runtime-archive",
                "tar.gz",
                json!({"variants":[{"backend":"cpu","artifact":"pin"}]}),
            ),
            (
                "engine-archive",
                "tar.gz",
                json!({"variants":[{"backend":"vulkan","artifact":"pin"}]}),
            ),
        ] {
            let check = |pin: &Value| {
                let kb = Kb {
                    brains: Some(doc(json!({"brains":[
                        {"id":"brain.local","kind":"local","engine":"runtime.setup","artifacts":["pin"]}
                    ]}))),
                    artifacts: vec![doc(json!([pin]))],
                    ..Default::default()
                };
                let ix = Index::build(&kb);
                let mut findings = Findings::default();
                let mut refs = Refs {
                    ix: &ix,
                    findings: &mut findings,
                    used_pins: BTreeSet::new(),
                    used_files: BTreeSet::new(),
                };
                live_brain(&kb, &mut refs, &doc(live.clone()));
                findings
            };
            let allowed = json!({
                "id":"pin", "kind":kind, "format":format, "urls":["https://example.org/pin"],
                "gated":false, "requires_acceptance":false, "restricted":"none"
            });
            assert_eq!(check(&allowed).errors(), 0, "{kind}");
            for (field, blocked) in [
                ("gated", json!(true)),
                ("requires_acceptance", json!(true)),
                ("restricted", json!("use-policy")),
                ("urls", json!([])),
            ] {
                let mut pin = allowed.clone();
                pin[field] = blocked;
                assert!(
                    check(&pin).has_code("C05_LIVE_PIN_POLICY"),
                    "{kind} {field}"
                );
                pin.as_object_mut().unwrap().remove(field);
                assert!(
                    check(&pin).has_code("C05_LIVE_PIN_POLICY"),
                    "{kind} missing {field}"
                );
            }
        }
    }

    #[test]
    fn live_brain_must_name_its_own_local_gguf() {
        let doc = |value| Doc {
            rel: "test".into(),
            value,
            lines: Default::default(),
        };
        let kb = Kb {
            brains: Some(doc(json!({"brains": [
                {"id":"brain.local","kind":"local","engine":"runtime.setup","artifacts":["own"]},
                {"id":"brain.hosted","kind":"cloud","engine":"runtime.setup","artifacts":["own"]}
            ]}))),
            artifacts: vec![doc(json!([
                {"id":"own","kind":"model-file","format":"gguf","urls":["https://example.org/own"],
                 "gated":false,"requires_acceptance":false,"restricted":"none"},
                {"id":"other","kind":"model-file","format":"gguf","urls":["https://example.org/other"],
                 "gated":false,"requires_acceptance":false,"restricted":"none"}
            ]))],
            ..Default::default()
        };
        let ix = Index::build(&kb);
        for (id, model, expected) in [
            ("brain.local", "own", true),
            ("brain.local", "other", false),
            ("brain.local", "missing", false),
            ("brain.hosted", "own", false),
        ] {
            let mut findings = Findings::default();
            let mut refs = Refs {
                ix: &ix,
                findings: &mut findings,
                used_pins: BTreeSet::new(),
                used_files: BTreeSet::new(),
            };
            let live = doc(json!({"brains":[{"id":id,"model":model}]}));
            live_brain(&kb, &mut refs, &live);
            assert_eq!(findings.errors() == 0, expected, "{id} {model}");
        }
        let mut findings = Findings::default();
        let mut refs = Refs {
            ix: &ix,
            findings: &mut findings,
            used_pins: BTreeSet::new(),
            used_files: BTreeSet::new(),
        };
        let variant = json!({"backend":"cpu", "os":"linux", "arch":"x86_64", "artifact":"setup", "models":["other"]});
        let live = doc(
            json!({"brains":[{"id":"brain.local","model":"own"}], "variants":[variant,variant]}),
        );
        live_brain(&kb, &mut refs, &live);
        assert!(findings.has_code("C05_DUPLICATE_ID"));
        for missing in ["processor fallback for live model", "declared live model"] {
            assert!(findings.iter().any(|f| f.message.contains(missing)));
        }
    }

    fn problems(art: &Value) -> Vec<String> {
        model_folder_problems(art, |id| {
            Some(
                if id == "an-archive" {
                    "engine-archive"
                } else {
                    "model-file"
                }
                .to_string(),
            )
        })
        .into_iter()
        .map(|(at, _)| at)
        .collect()
    }

    #[test]
    fn a_folder_holds_its_build_once_and_only_files_that_can_lie_together() {
        let whole = json!({
            "artifact": "weights",
            "folder": [
                { "path": "config.json", "artifact": "config" },
                { "path": "model.safetensors", "artifact": "weights" },
                { "path": "text_encoder/model.safetensors", "artifact": "encoder" }
            ]
        });
        assert!(problems(&whole).is_empty());
        // A build with no folder is not looked at.
        assert!(problems(&json!({ "artifact": "weights" })).is_empty());

        // The build's own artifact: not there, and there twice.
        let without =
            json!({ "artifact": "weights", "folder": [{ "path": "a", "artifact": "config" }] });
        assert_eq!(problems(&without), [""]);
        let twice = json!({
            "artifact": "weights",
            "folder": [{ "path": "a", "artifact": "weights" }, { "path": "b", "artifact": "weights" }]
        });
        assert_eq!(problems(&twice), [""]);

        // A file that is not a model file.
        let archive = json!({
            "artifact": "weights",
            "folder": [{ "path": "a", "artifact": "weights" }, { "path": "b", "artifact": "an-archive" }]
        });
        assert_eq!(problems(&archive), ["/1/artifact"]);

        // One path but for letter case; a file where a folder is needed; too deep.
        let case = json!({
            "artifact": "weights",
            "folder": [{ "path": "Config.json", "artifact": "weights" }, { "path": "config.JSON", "artifact": "config" }]
        });
        assert_eq!(problems(&case), ["/1/path"]);
        let nested = json!({
            "artifact": "weights",
            "folder": [{ "path": "tokenizer", "artifact": "weights" }, { "path": "Tokenizer/vocab.json", "artifact": "config" }]
        });
        assert_eq!(problems(&nested), ["/1/path"]);
        let deep = json!({
            "artifact": "weights",
            "folder": [{ "path": "a/b/c/d/e/f/g/h/i", "artifact": "weights" }]
        });
        assert_eq!(problems(&deep), ["/0/path"]);
        let eight = json!({
            "artifact": "weights",
            "folder": [{ "path": "a/b/c/d/e/f/g/h", "artifact": "weights" }]
        });
        assert!(problems(&eight).is_empty());
    }
}
