//! Every model type (K07, M6): the rules of checks 1, 2, 5 and 6 that the slots other than `text`
//! bring — what a model entry of such a slot states, what an adapter states per route, which
//! definition a slot's variant starts and what its proof asks, the residency policy, a policy per
//! slot, the benchmark profiles, and a fixture's length and size.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::findings::Findings;
use crate::index::Index;
use crate::repo::{Article, Doc, Kb, Recipe};

/// Every slot, in the vocabulary's order.
pub const SLOTS: [&str; 8] = [
    "text",
    "embeddings",
    "rerank",
    "stt",
    "tts",
    "image",
    "video",
    "realtime",
];

/// The slots Fire plans with no context: weights, buffers and a working set (Fire's D-F06-64,
/// D-F06-67). A variant for one of them reads neither `plan.context` nor `plan.sequences`.
pub const NO_CONTEXT_SLOTS: [&str; 5] = ["stt", "tts", "image", "video", "realtime"];

/// The routes whose request is a form.
const FORM_ROUTES: [&str; 3] = ["audio_transcriptions", "audio_translations", "images_edits"];

/// The slot a route serves; `None` for `models`, which every slot answers.
pub fn route_slot(route: &str) -> Option<&'static str> {
    Some(match route {
        "chat" | "completions" | "responses" | "messages" => "text",
        "embeddings" => "embeddings",
        "rerank" => "rerank",
        "audio_transcriptions" | "audio_translations" => "stt",
        "audio_speech" => "tts",
        "images_generations" | "images_edits" => "image",
        "videos" => "video",
        "realtime" => "realtime",
        _ => return None,
    })
}

/// The route a request path asks, by Fire's public paths (F11 §11.1). The query is not read.
pub fn route_of_path(path: &str) -> Option<&'static str> {
    let path = path.split('?').next().unwrap_or(path);
    Some(match path {
        "/v1/chat/completions" => "chat",
        "/v1/completions" => "completions",
        "/v1/responses" => "responses",
        "/v1/messages" => "messages",
        "/v1/embeddings" => "embeddings",
        "/v1/rerank" => "rerank",
        "/v1/audio/transcriptions" => "audio_transcriptions",
        "/v1/audio/translations" => "audio_translations",
        "/v1/audio/speech" => "audio_speech",
        "/v1/images/generations" => "images_generations",
        "/v1/images/edits" => "images_edits",
        "/v1/videos" => "videos",
        "/v1/realtime" => "realtime",
        _ => return None,
    })
}

/// The test kinds of a slot's benchmark profile (Fire's D-F06-64).
fn test_kinds(slot: &str) -> &'static [&'static str] {
    match slot {
        // `tg_streams`: several streams at once, the one test that judges serving more
        // sequences (Fire's F06 D-F06-112, R-F06-8).
        "text" => &["pp", "tg", "ttft", "load", "tg_streams"],
        "embeddings" | "rerank" => &["emb_tps", "load"],
        "stt" => &["asr_rtf", "load"],
        "tts" => &["tts_rtf", "tts_ttfa_ms", "load"],
        "image" => &["img_s", "load"],
        "video" => &["vid_s", "load"],
        _ => &["load"],
    }
}

/// The members of `serving` a slot's entry states (K07, D-K07-16).
fn serving_needs(slot: &str) -> &'static [&'static str] {
    match slot {
        "embeddings" | "rerank" => &["max_input_tokens"],
        "stt" | "tts" => &["working_set"],
        "image" => &["width", "height", "pixels", "steps", "working_set"],
        "video" => &[
            "width",
            "height",
            "pixels",
            "steps",
            "frames",
            "working_set",
        ],
        _ => &[],
    }
}

/// The predicate terms naming `plan.slot` anywhere in a variant's `when`.
fn slot_terms(when: &Value, out: &mut Vec<Value>) {
    match when {
        Value::Object(m) => {
            if m.get("fact").and_then(Value::as_str) == Some("plan.slot") {
                out.push(when.clone());
            }
            for v in m.values() {
                slot_terms(v, out);
            }
        }
        Value::Array(a) => a.iter().for_each(|v| slot_terms(v, out)),
        _ => {}
    }
}

/// The slot a variant is for: the value of a `plan.slot eq` term that is its condition or one
/// member of its `all`. `None`: the variant names no slot, and is text's.
pub fn variant_slot(when: Option<&Value>) -> Option<&str> {
    fn term(t: &Value) -> Option<&str> {
        (t.get("fact").and_then(Value::as_str) == Some("plan.slot"))
            .then(|| t.get("eq").and_then(Value::as_str))
            .flatten()
    }
    let when = when?;
    term(when).or_else(|| {
        when.get("all")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .find_map(term)
    })
}

fn strs(v: Option<&Value>) -> Vec<&str> {
    v.and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

fn variants(r: &Recipe) -> impl Iterator<Item = (usize, &Value)> {
    r.doc
        .value
        .get("variants")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
}

/// The ids of the services a variant registers.
fn registered(v: &Value) -> Vec<&str> {
    ["steps", "verify", "rollback"]
        .into_iter()
        .filter_map(|list| v.get(list).and_then(Value::as_array))
        .flatten()
        .filter(|st| {
            st.get("kind").and_then(Value::as_str) == Some("service")
                && st.get("op").and_then(Value::as_str) == Some("register")
        })
        .filter_map(|st| st.get("service").and_then(Value::as_str))
        .collect()
}

fn models(kb: &Kb) -> impl Iterator<Item = &Article> {
    kb.articles.iter().filter(|a| a.ty() == "model")
}

fn slot_of(a: &Article) -> &str {
    a.meta
        .value
        .get("slot")
        .and_then(Value::as_str)
        .unwrap_or("text")
}

pub fn check(kb: &Kb, ix: &Index, findings: &mut Findings) {
    model_entries(kb, findings);
    buffer_slots(kb, findings);
    buffer_inputs(kb, findings);
    adapters(kb, ix, findings);
    definitions(kb, findings);
    slot_variants(kb, ix, findings);
    model_parts(kb, ix, findings);
    residency(kb, findings);
    intents(kb, findings);
    bench(kb, findings);
    media(kb, findings);
}

/// Check 1: what an entry of each slot states (K07, D-K07-14, D-K07-16, D-K07-17).
fn model_entries(kb: &Kb, findings: &mut Findings) {
    for a in models(kb) {
        let m = &a.meta.value;
        let slot = slot_of(a);
        if slot == "text" {
            for (i, art) in m
                .get("artifacts")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .enumerate()
            {
                if art.get("parts").is_some() {
                    findings.warning(
                        "C01_MODEL_PARTS_TEXT",
                        &a.rel,
                        a.meta.line(&format!("/artifacts/{i}/parts")),
                        "a text entry's build states parts: a Fire before M6's types plans its main file alone, so no text entry has parts in M6",
                    );
                }
            }
            continue;
        }
        if matches!(slot, "embeddings" | "rerank") {
            for member in ["context", "architecture"] {
                if m.get(member).is_none() {
                    findings.error(
                        "C01_EMBEDDING_ARCHITECTURE",
                        &a.rel,
                        Some(1),
                        format!("`{}` is an entry of `{slot}` without `{member}`: Fire plans it with its text planner at a fixed context, which reads both", a.id()),
                    );
                }
            }
        }
        let Some(serving) = m.get("serving") else {
            findings.error(
                "C01_SERVING_MISSING",
                &a.rel,
                Some(1),
                format!("`{}` is an entry of `{slot}` without `serving`: what it is planned, benchmarked and documented at", a.id()),
            );
            continue;
        };
        for member in serving_needs(slot) {
            if serving.get(member).is_none() {
                findings.error(
                    "C01_SERVING_MISSING",
                    &a.rel,
                    a.meta.line("/serving"),
                    format!(
                        "`{}` is an entry of `{slot}` whose `serving` does not state `{member}`",
                        a.id()
                    ),
                );
            }
        }
        let num = |k: &str| serving.get(k).and_then(Value::as_u64);
        if let (Some(w), Some(h), Some(p)) = (num("width"), num("height"), num("pixels"))
            && w.checked_mul(h) != Some(p)
        {
            findings.error(
                "C01_SERVING_SIZE",
                &a.rel,
                a.meta.line("/serving/pixels"),
                format!("`serving.pixels` is {p}, not {w} × {h}"),
            );
        }
        if let (Some(max), Some(native)) = (
            num("max_input_tokens"),
            m.pointer("/context/native").and_then(Value::as_u64),
        ) && max > native
        {
            findings.error(
                "C01_SERVING_SIZE",
                &a.rel,
                a.meta.line("/serving/max_input_tokens"),
                format!("`serving.max_input_tokens` is {max}, above the model's native context of {native}"),
            );
        }
    }
}

/// Check 1: a buffer term that names its slots is read only by a Fire that knows the member (K07,
/// D-K07-21): an older one cannot size the term, and refuses the engine's candidates.
fn buffer_slots(kb: &Kb, findings: &mut Findings) {
    for a in kb.articles.iter().filter(|a| a.ty() == "engine") {
        for (i, term) in a
            .meta
            .value
            .get("buffers")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            if term.get("slots").is_some() {
                findings.warning(
                    "C01_BUFFER_SLOTS",
                    &a.rel,
                    a.meta.line(&format!("/buffers/{i}/slots")),
                    "a buffer term that names its slots is read only by a Fire that knows the member: an older one cannot plan on this engine at all, so it merges after Fire reads it",
                );
            }
        }
    }
}

/// Check 1: an entry states what its engine's buffer terms read (K07, D-K07-39). A term sized per
/// vocabulary entry reads the entry's `architecture.vocab`; one in copies of a sequence's state or in
/// cells beyond a sliding cache reads its `architecture.attention`. A term counts for the slots it
/// names, or for every slot when it names none, so a speech or embedding entry of an engine whose
/// terms are text's is asked for them too: without them the planner cannot size the engine's
/// buffers and plans nothing (Fire's `BUFFERS_UNKNOWN`).
/// What one buffer term reads of a model entry: the `architecture` field, the term's id, and the
/// slots it counts for (`None`: every slot).
type Needs<'k> = (&'k str, &'k str, Option<Vec<&'k str>>);

fn buffer_inputs(kb: &Kb, findings: &mut Findings) {
    let mut needs: BTreeMap<&str, Vec<Needs<'_>>> = BTreeMap::new();
    for a in kb.articles.iter().filter(|a| a.ty() == "engine") {
        for term in a
            .meta
            .value
            .get("buffers")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let field = if term.get("bytes_per_vocab_entry").is_some() {
                "vocab"
            } else if term.get("snapshots_per_sequence").is_some()
                || term.get("tokens_per_sliding_cache").is_some()
            {
                "attention"
            } else {
                continue;
            };
            let id = term.get("id").and_then(Value::as_str).unwrap_or("");
            let slots = term.get("slots").map(|s| strs(Some(s)));
            needs.entry(a.id()).or_default().push((field, id, slots));
        }
    }
    for a in models(kb) {
        let slot = slot_of(a);
        let arch = a.meta.value.get("architecture");
        let mut reported = BTreeSet::new();
        for engine in a
            .meta
            .value
            .get("artifacts")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .flat_map(|art| strs(art.get("engines")))
        {
            for (field, term, slots) in needs.get(engine).into_iter().flatten() {
                let applies = slots.as_ref().is_none_or(|s| s.contains(&slot));
                if !applies || arch.and_then(|x| x.get(*field)).is_some() {
                    continue;
                }
                if reported.insert(*field) {
                    findings.error(
                        "C01_BUFFER_INPUTS_MISSING",
                        &a.rel,
                        a.meta.line("/architecture").or(Some(1)),
                        format!(
                            "`{}` states no `architecture.{field}`, which the `{term}` buffer term of `{engine}` reads: the planner cannot size the engine's buffers for it",
                            a.id()
                        ),
                    );
                }
            }
        }
    }
}

/// Only a result path can use a name from the completed status (Fire D-F11-119).
fn job_path_valid(key: &str, path: &str, jobs: &Value) -> bool {
    let named = jobs.get("result_at").is_some();
    let mut rest = path.to_owned();
    if key != "submit" {
        if named && key == "status" && !path.contains("{id}") {
            return false;
        }
        rest = rest.replacen("{id}", "", 1);
    }
    if key == "result" && jobs.get("result_param").is_some() {
        return named && jobs.get("status_id_at").is_some() && !rest.contains(['{', '}']);
    }
    if named && key == "result" {
        if !path.split('/').any(|part| part == "{result}") {
            return false;
        }
        rest = rest.replacen("{result}", "", 1);
    }
    !rest.contains(['{', '}'])
}

/// Check 5: what an adapter states, per route (K07, D-K07-10 to D-K07-12).
fn adapters(kb: &Kb, ix: &Index, findings: &mut Findings) {
    for (folder, d) in &kb.adapters {
        let Some(ad) = d.value.get("adapter") else {
            continue;
        };
        let kind = ad.get("kind").and_then(Value::as_str).unwrap_or("");
        let routes = strs(ad.get("routes"));
        let pre = strs(ad.get("request_pre"));
        let fill = strs(ad.get("response_fill"));

        if (kind != "passthrough" || !pre.is_empty() || !fill.is_empty()) && ad.get("why").is_none()
        {
            findings.error(
                "C05_ADAPTER_UNEXPLAINED",
                &d.rel,
                d.line("/adapter").or(Some(1)),
                "an adapter that is not a `passthrough` with no helper says `why`: what the engine lacks",
            );
        }

        if let Some(article) = ix.by_folder.get(folder.as_str()) {
            let slots = strs(article.meta.value.get("slots"));
            for (i, route) in routes.iter().enumerate() {
                if let Some(slot) = route_slot(route)
                    && !slots.contains(&slot)
                {
                    findings.error(
                        "C05_ADAPTER_ROUTE_SLOT",
                        &d.rel,
                        d.line(&format!("/adapter/routes/{i}")),
                        format!("the adapter serves `{route}`, a route of `{slot}`, and {} does not list `{slot}` in its `slots`", article.rel),
                    );
                }
            }
        }

        if pre.contains(&"strip_unknown_fields") {
            if kind != "rewrite" {
                findings.error(
                    "C05_ADAPTER_FIELDS",
                    &d.rel,
                    d.line("/adapter/request_pre"),
                    "`strip_unknown_fields` is a rewrite of the body: only an adapter of kind `rewrite` may name it",
                );
            }
            let accepted = ad.get("accepted_fields").and_then(Value::as_object);
            for route in routes
                .iter()
                .filter(|r| !FORM_ROUTES.contains(r) && **r != "models" && **r != "realtime")
            {
                if !accepted.is_some_and(|a| a.contains_key(*route)) {
                    findings.error(
                        "C05_ADAPTER_FIELDS",
                        &d.rel,
                        d.line("/adapter/request_pre"),
                        format!("`strip_unknown_fields` with no `accepted_fields` for `{route}`: Fire cannot tell which members the engine takes there"),
                    );
                }
            }
        }
        for (route, helpers) in ad
            .get("media_parts")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            let at = d.line(&format!(
                "/adapter/media_parts/{}",
                crate::yaml::escape_segment(route)
            ));
            if !FORM_ROUTES.contains(&route.as_str()) {
                findings.error(
                    "C05_ADAPTER_FIELDS",
                    &d.rel,
                    at,
                    format!("`media_parts` names `{route}`, whose request is not a form"),
                );
            }
            for helper in helpers.as_object().into_iter().flatten().map(|(h, _)| h) {
                if !pre.contains(&helper.as_str()) {
                    findings.error(
                        "C05_ADAPTER_FIELDS",
                        &d.rel,
                        at,
                        format!("`media_parts` names the helper `{helper}`, which `request_pre` does not run"),
                    );
                }
            }
        }

        let needs_jobs = routes.contains(&"videos") || kind == "submit_poll_fetch";
        match (needs_jobs, ad.get("jobs")) {
            (true, None) => findings.error(
                "C05_ADAPTER_JOBS",
                &d.rel,
                d.line("/adapter").or(Some(1)),
                "an adapter that serves `videos` or is of kind `submit_poll_fetch` states `jobs`: how the engine's job is submitted, followed and fetched",
            ),
            (false, Some(_)) => findings.error(
                "C05_ADAPTER_JOBS",
                &d.rel,
                d.line("/adapter/jobs"),
                "`jobs` on an adapter that serves no job: only `videos`, or an adapter of kind `submit_poll_fetch`, is one",
            ),
            (true, Some(jobs)) => {
                for key in ["submit", "status", "result", "cancel"] {
                    let Some(path) = jobs.get(key).and_then(Value::as_str) else {
                        continue;
                    };
                    if !job_path_valid(key, path, jobs) {
                        findings.error(
                            "C05_ADAPTER_JOBS",
                            &d.rel,
                            d.line(&format!("/adapter/jobs/{key}")),
                            format!("invalid `jobs.{key}`. Use `{{id}}` at most once after submission. A named result needs `{{id}}` in status, `result_at` and either one `{{result}}` segment or both `result_param` and `status_id_at`."),
                        );
                    }
                }
            }
            (false, None) => {}
        }
    }
}

/// The slots each definition is registered for, by the variants of its subject's recipes.
fn registering_slots<'k>(kb: &'k Kb, folder: &str, id: &str) -> Vec<(&'k Recipe, usize, String)> {
    let mut out = Vec::new();
    for r in kb.recipes.iter().filter(|r| r.folder == folder) {
        for (vi, v) in variants(r) {
            if registered(v).contains(&id) {
                let slot = variant_slot(v.get("when")).unwrap_or("text").to_string();
                out.push((r, vi, slot));
            }
        }
    }
    out
}

/// Check 2 and 5: a definition under `services/` is named by its id, a slot's definition proves
/// its start with a request of its own route, and a container is offered on Linux only (K07,
/// D-K07-8, D-K07-13, D-K07-31).
fn definitions(kb: &Kb, findings: &mut Findings) {
    for (folder, d) in &kb.services {
        let Some(svc) = d.value.get("service") else {
            continue;
        };
        let id = svc.get("id").and_then(Value::as_str).unwrap_or("");
        if let Some(stem) = d
            .rel
            .strip_prefix(&format!("{folder}/services/"))
            .and_then(|f| f.strip_suffix(".yaml"))
            && stem != id
        {
            findings.error(
                "C05_ID_PATH_MISMATCH",
                &d.rel,
                d.line("/service/id"),
                format!("a definition under services/ is named by its id: `{id}` belongs in services/{id}.yaml"),
            );
        }
        let registering = registering_slots(kb, folder, id);
        let proof_slots: BTreeSet<&str> = svc
            .get("proof")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|p| p.pointer("/http/path").and_then(Value::as_str))
            .filter_map(route_of_path)
            .filter_map(route_slot)
            .collect();
        let slots: BTreeSet<&str> = registering.iter().map(|(_, _, s)| s.as_str()).collect();
        for slot in slots
            .into_iter()
            .filter(|s| *s != "text" && *s != "video" && !proof_slots.contains(s))
        {
            findings.error(
                "C02_SERVICE_PROOF_ROUTE",
                &d.rel,
                d.line("/service/proof").or(d.line("/service")),
                format!("service `{id}` is registered for `{slot}` and its `proof` asks no route of `{slot}`: a start is proved by a request of the slot's own route"),
            );
        }
        if svc.pointer("/exec/container").is_some() {
            for (r, vi, _) in &registering {
                let v = &r.doc.value["variants"][*vi];
                if fixed_family(v.get("when")) != Some("linux") {
                    findings.error(
                        "C02_CONTAINER_LINUX",
                        &r.doc.rel,
                        r.doc.line(&format!("/variants/{vi}")),
                        format!(
                            "variant `{}` registers service `{id}`, which runs as a container, and its `when` does not fix `os.family eq linux`: a container is offered on Linux only",
                            v.get("id").and_then(Value::as_str).unwrap_or("")
                        ),
                    );
                }
            }
        }
    }
}

/// The operating-system family a variant's `when` fixes (as services.rs reads it).
fn fixed_family(when: Option<&Value>) -> Option<&str> {
    fn term(t: &Value) -> Option<&str> {
        (t.get("fact").and_then(Value::as_str) == Some("os.family"))
            .then(|| t.get("eq").and_then(Value::as_str))
            .flatten()
    }
    let when = when?;
    term(when).or_else(|| {
        when.get("all")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .find_map(term)
    })
}

/// Check 2: a variant on `plan.slot` names one slot the engine serves and has a route for; a
/// `serve` variant of an engine without a `backend` is a slot variant (K07, D-K07-9).
fn slot_variants(kb: &Kb, ix: &Index, findings: &mut Findings) {
    for r in &kb.recipes {
        let Some(article) = ix.subject_of(r).filter(|a| a.expected_type == "engine") else {
            continue;
        };
        let served = strs(article.meta.value.get("slots"));
        let routes: Vec<&str> = kb
            .adapters
            .iter()
            .find(|(f, _)| *f == r.folder)
            .map(|(_, d)| strs(d.value.pointer("/adapter/routes")))
            .unwrap_or_default();
        let is_serve = r.doc.value.get("verb").and_then(Value::as_str) == Some("serve");
        for (vi, v) in variants(r) {
            let vid = v.get("id").and_then(Value::as_str).unwrap_or("");
            let at = r.doc.line(&format!("/variants/{vi}"));
            let mut terms = Vec::new();
            if let Some(when) = v.get("when") {
                slot_terms(when, &mut terms);
            }
            let slot = variant_slot(v.get("when"));
            if !terms.is_empty() {
                match slot {
                    Some(slot) if terms.len() == 1 => {
                        if !served.contains(&slot) {
                            findings.error(
                                "C02_SLOT_VARIANT",
                                &r.doc.rel,
                                at,
                                format!("variant `{vid}` is for `{slot}`, which {} does not list in its `slots`", article.rel),
                            );
                        } else if !routes.iter().any(|rt| route_slot(rt) == Some(slot)) {
                            findings.error(
                                "C02_SLOT_VARIANT",
                                &r.doc.rel,
                                at,
                                format!("variant `{vid}` is for `{slot}`, and the engine's adapter lists no route of it"),
                            );
                        }
                    }
                    _ => findings.error(
                        "C02_SLOT_VARIANT",
                        &r.doc.rel,
                        at,
                        format!("variant `{vid}` reads `plan.slot` other than as one `eq` term of its condition or of its `all`: a slot variant names one slot"),
                    ),
                }
            }
            if is_serve && v.get("backend").is_none() && slot.is_none() {
                findings.error(
                    "C02_SLOT_VARIANT",
                    &r.doc.rel,
                    at,
                    format!("variant `{vid}` of an engine's `serve` recipe states no `backend` and is no slot variant: Fire selects a device and ranks by the backend a serve variant states"),
                );
            }
        }
    }
}

/// Check 2: a `model_part` parameter names a role some build of a model the engine serves has (K07,
/// D-K07-14).
fn model_parts(kb: &Kb, ix: &Index, findings: &mut Findings) {
    let mut roles: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for a in models(kb) {
        for art in a
            .meta
            .value
            .get("artifacts")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let parts: Vec<&str> = art
                .get("parts")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|p| p.get("role").and_then(Value::as_str))
                .collect();
            for engine in strs(art.get("engines")) {
                roles
                    .entry(engine)
                    .or_default()
                    .extend(parts.iter().copied());
            }
        }
    }
    for r in &kb.recipes {
        let engine = ix.subject_of(r).map(Article::id).unwrap_or("");
        for (name, p) in r
            .doc
            .value
            .get("params")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            if p.get("ref").and_then(Value::as_str) != Some("model_part") {
                continue;
            }
            let role = p.get("part").and_then(Value::as_str).unwrap_or("");
            if !roles.get(engine).is_some_and(|rs| rs.contains(role)) {
                findings.error(
                    "C02_MODEL_PART",
                    &r.doc.rel,
                    r.doc.line(&format!("/params/{}", crate::yaml::escape_segment(name))),
                    format!("parameter `{name}` reads the part `{role}`, and no build of a model `{engine}` serves has a part of that role"),
                );
            }
        }
    }
}

/// Check 5: every residency rule names every slot once, and the last holds on every machine (K07,
/// D-K07-24).
fn residency(kb: &Kb, findings: &mut Findings) {
    let Some(d) = kb.policy.get("residency") else {
        return;
    };
    let rules: Vec<&Value> = d
        .value
        .get("rules")
        .and_then(Value::as_array)
        .map(|a| a.iter().collect())
        .unwrap_or_default();
    for (i, rule) in rules.iter().enumerate() {
        let id = rule.get("id").and_then(Value::as_str).unwrap_or("");
        let resident = strs(rule.get("resident"));
        let on_demand = strs(rule.get("on_demand"));
        let both: Vec<&&str> = resident.iter().filter(|s| on_demand.contains(s)).collect();
        let missing: Vec<&str> = SLOTS
            .iter()
            .copied()
            .filter(|s| !resident.contains(s) && !on_demand.contains(s))
            .collect();
        if !both.is_empty() || !missing.is_empty() {
            findings.error(
                "C05_RESIDENCY_SLOTS",
                &d.rel,
                d.line(&format!("/rules/{i}")),
                format!(
                    "rule `{id}` names every slot once, resident or on demand: {}{}",
                    if both.is_empty() {
                        String::new()
                    } else {
                        format!(
                            "both [{}] ",
                            both.iter().map(|s| **s).collect::<Vec<_>>().join(", ")
                        )
                    },
                    if missing.is_empty() {
                        String::new()
                    } else {
                        format!("neither [{}]", missing.join(", "))
                    },
                ),
            );
        }
    }
    let every_machine = serde_json::json!({ "fact": "memory.total_bytes", "exists": true });
    if let Some(last) = rules.last()
        && last.get("when") != Some(&every_machine)
    {
        findings.error(
            "C05_RESIDENCY_LAST_RULE",
            &d.rel,
            d.line(&format!("/rules/{}/when", rules.len() - 1)),
            "the last rule holds on every machine: its `when` is exactly `{ fact: memory.total_bytes, exists: true }`, so no plan is left without a residency",
        );
    }
}

/// Check 5: a slot's task is a task the quality policy scores, every metric says which way its
/// scores go, a row of an error rate states it and its complement, and no workload of another slot
/// is written while Fire offers a workload as text's (K07, D-K07-25 to D-K07-27).
fn intents(kb: &Kb, findings: &mut Findings) {
    let Some(d) = kb.policy.get("intents") else {
        return;
    };
    let metrics = d
        .value
        .pointer("/quality/metrics")
        .and_then(Value::as_object);
    for (i, intent) in d
        .value
        .get("intents")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        for (slot, p) in intent
            .get("slots")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            if let Some(task) = p.get("task").and_then(Value::as_str)
                && !metrics.is_some_and(|m| m.contains_key(task))
            {
                findings.error(
                    "C05_SLOT_POLICY",
                    &d.rel,
                    d.line(&format!("/intents/{i}/slots/{slot}/task")),
                    format!(
                        "the task of `{slot}` is `{task}`, which `quality.metrics` does not score"
                    ),
                );
            }
        }
    }
    if let Some(kinds) = d
        .value
        .pointer("/quality/metric_kinds")
        .and_then(Value::as_object)
    {
        for (task, metric) in metrics.into_iter().flatten() {
            let metric = metric.as_str().unwrap_or("");
            if !kinds.contains_key(metric) {
                findings.error(
                    "C05_METRIC_KIND",
                    &d.rel,
                    d.line(&format!("/quality/metrics/{task}")),
                    format!("metric `{metric}` of `{task}` is not declared in `quality.metric_kinds`: whether a higher figure is better is stated, never assumed"),
                );
            }
        }
        for a in models(kb) {
            for (j, row) in a
                .meta
                .value
                .get("quality")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .enumerate()
            {
                let metric = row.get("metric").and_then(Value::as_str).unwrap_or("");
                if kinds.get(metric).and_then(Value::as_str) != Some("complement_of_100") {
                    continue;
                }
                let value = row.get("value").and_then(Value::as_f64);
                let score = row.get("score").and_then(Value::as_f64);
                let holds =
                    matches!((value, score), (Some(v), Some(s)) if (100.0 - v - s).abs() <= 0.01);
                if !holds {
                    findings.error(
                        "C05_METRIC_KIND",
                        &a.rel,
                        a.meta.line(&format!("/quality/{j}")),
                        format!("`{metric}` is an error rate: its row states the rate as `value` and 100 less it as `score`"),
                    );
                }
            }
        }
    }
    for (i, w) in d
        .value
        .get("workloads")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        if let Some(slot) = w.get("slot").and_then(Value::as_str)
            && slot != "text"
        {
            findings.error(
                "C05_WORKLOAD_SLOT",
                &d.rel,
                d.line(&format!("/workloads/{i}/slot")),
                format!("a workload for `{slot}`: a Fire before it reads `slot` offers it as text's, so none is written in M6"),
            );
        }
    }
}

/// Check 5: every slot with a model entry has its benchmark profile, a profile's tests are its
/// slot's, and a member is sent by the profile or by the model, not both (K07, D-K07-28).
fn bench(kb: &Kb, findings: &mut Findings) {
    let mut profiles: BTreeMap<&str, Vec<&Doc>> = BTreeMap::new();
    for d in &kb.bench {
        let slot = d
            .value
            .get("slot")
            .and_then(Value::as_str)
            .unwrap_or("text");
        profiles.entry(slot).or_default().push(d);
        let allowed = test_kinds(slot);
        for (i, t) in d
            .value
            .get("tests")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            if let Some(kind) = t.get("test").and_then(Value::as_str)
                && !allowed.contains(&kind)
            {
                findings.error(
                    "C05_BENCH_PROFILE_SLOT",
                    &d.rel,
                    d.line(&format!("/tests/{i}/test")),
                    format!(
                        "test `{kind}` is not one of `{slot}`'s ({})",
                        allowed.join(", ")
                    ),
                );
            }
        }
    }
    let mut reported = BTreeSet::new();
    for a in models(kb) {
        let slot = slot_of(a);
        let Some(own) = profiles.get(slot) else {
            if reported.insert(slot.to_string()) {
                findings.error(
                    "C05_BENCH_PROFILE_SLOT",
                    &a.rel,
                    Some(1),
                    format!("`{}` is an entry of `{slot}`, and no benchmark profile is for `{slot}`: nothing could measure it", a.id()),
                );
            }
            continue;
        };
        let theirs: BTreeSet<&str> = a
            .meta
            .value
            .pointer("/serving/request")
            .and_then(Value::as_object)
            .map(|m| m.keys().map(String::as_str).collect())
            .unwrap_or_default();
        for p in own {
            for key in p
                .value
                .get("request")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
                .map(|(k, _)| k)
                .filter(|k| theirs.contains(k.as_str()))
            {
                findings.error(
                    "C05_BENCH_REQUEST",
                    &a.rel,
                    a.meta.line(&format!("/serving/request/{key}")),
                    format!("`{key}` is sent by profile {} and by this entry's `serving.request`: a member is the profile's or the model's, not both", p.rel),
                );
            }
        }
    }
}

/// Check 6: a recording states its length and rate, an image its size (K07, D-K07-29).
fn media(kb: &Kb, findings: &mut Findings) {
    for d in &kb.artifacts {
        for (i, p) in d.value.as_array().into_iter().flatten().enumerate() {
            if p.get("kind").and_then(Value::as_str) != Some("bench-input") {
                continue;
            }
            let needs: &[&str] = match p.get("format").and_then(Value::as_str) {
                Some("wav" | "flac") => &["seconds", "sample_rate"],
                Some("png") => &["width", "height"],
                _ => continue,
            };
            let media = p.get("media");
            for member in needs {
                if media.and_then(|m| m.get(*member)).is_none() {
                    findings.error(
                        "C06_MEDIA_NOT_STATED",
                        &d.rel,
                        d.line(&format!("/{i}")),
                        format!(
                            "bench input `{}` does not state `media.{member}`",
                            p.get("id").and_then(Value::as_str).unwrap_or("")
                        ),
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_text_profile_may_measure_several_streams_and_no_other_slot_may() {
        assert!(test_kinds("text").contains(&"tg_streams"));
        for slot in ["embeddings", "rerank", "stt", "tts", "image", "video"] {
            assert!(!test_kinds(slot).contains(&"tg_streams"), "{slot}");
        }
    }

    #[test]
    fn every_route_but_models_has_a_slot_and_its_path() {
        for (route, path, slot) in [
            ("chat", "/v1/chat/completions", "text"),
            ("embeddings", "/v1/embeddings", "embeddings"),
            ("rerank", "/v1/rerank", "rerank"),
            ("audio_transcriptions", "/v1/audio/transcriptions", "stt"),
            ("audio_speech", "/v1/audio/speech", "tts"),
            ("images_generations", "/v1/images/generations", "image"),
            ("images_edits", "/v1/images/edits", "image"),
            ("videos", "/v1/videos", "video"),
        ] {
            assert_eq!(route_of_path(path), Some(route));
            assert_eq!(route_slot(route), Some(slot));
        }
        assert_eq!(route_slot("models"), None);
        assert_eq!(route_of_path("/health"), None);
    }

    #[test]
    fn a_variants_slot_is_one_eq_term_of_its_condition_or_its_all() {
        let one = json!({ "fact": "plan.slot", "eq": "stt" });
        let all = json!({ "all": [{ "fact": "os.family", "eq": "windows" }, one.clone()] });
        assert_eq!(variant_slot(Some(&one)), Some("stt"));
        assert_eq!(variant_slot(Some(&all)), Some("stt"));
        let any = json!({ "any": [one] });
        assert_eq!(variant_slot(Some(&any)), None);
        assert_eq!(variant_slot(None), None);
    }
}
