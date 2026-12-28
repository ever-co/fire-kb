//! Service definitions: what a definition may refer to, that it tells Fire where the program
//! listens and how it takes its credential, that an engine's routes are stated once, and that a
//! `serve` recipe hands the engine what the plan was computed for.
//!
//! A definition has no parameters of its own. Its references are the parameters of the recipe
//! that registers it and the three Fire fills in at the moment of a start
//! (service.schema.json, `service_ref`).

use std::collections::BTreeSet;

use serde_json::{Map, Value};

use super::recipes::{
    SERVICE_REFS, builtin_problem, check_argv, check_env, check_path, looks_like_url, strings,
};
use crate::findings::Findings;
use crate::index::{Index, param_ref, placeholders};
use crate::repo::{Doc, Kb, Recipe};

/// The facts a memory plan rests on that every engine has to be told: the context it serves.
const CONTEXT: &str = "plan.context";
/// How many sequences are served at once: told to every engine that can serve more than one.
const SEQUENCES: &str = "plan.sequences";

pub fn check(kb: &Kb, ix: &Index, findings: &mut Findings) {
    for (folder, doc) in &kb.services {
        check_definition(folder, doc, kb, ix, findings);
    }
    for (folder, doc) in &kb.adapters {
        routes_offered(folder, doc, ix, findings);
    }
    for r in &kb.recipes {
        plan_facts_applied(r, ix, findings);
    }
}

/// Whether a recipe registers the service definition `id` in any of its variants.
fn registers(r: &Recipe, id: &str) -> bool {
    r.doc
        .value
        .get("variants")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .flat_map(|v| {
            ["steps", "verify", "rollback"]
                .into_iter()
                .filter_map(move |list| v.get(list).and_then(Value::as_array))
                .flatten()
        })
        .any(|st| {
            st.get("kind").and_then(Value::as_str) == Some("service")
                && st.get("op").and_then(Value::as_str) == Some("register")
                && st.get("service").and_then(Value::as_str) == Some(id)
        })
}

fn params_of(r: &Recipe) -> Option<&Map<String, Value>> {
    r.doc.value.get("params").and_then(Value::as_object)
}

/// The whole-value references of a definition's `exec`: (pointer, name), for every argument and
/// environment value that is exactly one `{name}`.
fn exec_refs(svc: &Value) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (i, a) in svc
        .pointer("/exec/args")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        if let Some(name) = a.as_str().and_then(param_ref) {
            out.push((format!("/service/exec/args/{i}"), name.to_string()));
        }
        // A conditional element may add one whole reference (Fire's R-K01-3).
        if let Some(name) = a.get("then").and_then(Value::as_str).and_then(param_ref) {
            out.push((format!("/service/exec/args/{i}/then"), name.to_string()));
        }
        // A prefixed element ends in one whole reference (KR-FREQ-3).
        if let Some(name) = a.get("ref").and_then(Value::as_str).and_then(param_ref) {
            out.push((format!("/service/exec/args/{i}/ref"), name.to_string()));
        }
    }
    for (key, v) in svc
        .pointer("/exec/env")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        if let Some(name) = v.as_str().and_then(param_ref) {
            out.push((
                format!("/service/exec/env/{}", crate::yaml::escape_segment(key)),
                name.to_string(),
            ));
        }
        if let Some(name) = v.get("ref").and_then(Value::as_str).and_then(param_ref) {
            out.push((
                format!("/service/exec/env/{}/ref", crate::yaml::escape_segment(key)),
                name.to_string(),
            ));
        }
    }
    out
}

/// The definition's programs: (pointer, path), one for a `bin` that is one path, one per family
/// for a `bin` that names a path per operating-system family (Fire's R-K01-1).
fn programs(svc: &Value) -> Vec<(String, &str)> {
    match svc.pointer("/exec/bin") {
        Some(Value::String(bin)) => vec![("/service/exec/bin".to_string(), bin.as_str())],
        Some(Value::Object(per)) => per
            .iter()
            .filter_map(|(family, bin)| {
                bin.as_str()
                    .map(|bin| (format!("/service/exec/bin/{family}"), bin))
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// The operating-system family a variant's `when` fixes: the value of an `os.family eq` term that
/// is the condition or one member of its `all`. `None`: the condition fixes none.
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

/// A definition that names a program per family has one for every family a variant registering it
/// is for: Fire refuses to register it on a family it names no program for (Fire's R-K01-1).
fn program_per_system(
    id: &str,
    svc: &Value,
    registering: &[&Recipe],
    doc: &Doc,
    findings: &mut Findings,
) {
    let Some(per) = svc.pointer("/exec/bin").and_then(Value::as_object) else {
        return;
    };
    for r in registering {
        for v in r
            .doc
            .value
            .get("variants")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let registers_it = ["steps", "verify", "rollback"]
                .into_iter()
                .filter_map(|list| v.get(list).and_then(Value::as_array))
                .flatten()
                .any(|st| {
                    st.get("kind").and_then(Value::as_str) == Some("service")
                        && st.get("op").and_then(Value::as_str) == Some("register")
                        && st.get("service").and_then(Value::as_str) == Some(id)
                });
            let Some(family) = fixed_family(v.get("when")).filter(|_| registers_it) else {
                continue;
            };
            if !per.contains_key(family) {
                findings.error(
                    "C02_SERVICE_NO_PROGRAM",
                    &doc.rel,
                    doc.line("/service/exec/bin"),
                    format!(
                        "variant `{}` of `{}` registers service `{id}` on `{family}`, and the definition names no program for `{family}`",
                        v.get("id").and_then(Value::as_str).unwrap_or(""),
                        r.id()
                    ),
                );
            }
        }
    }
}

fn check_definition(folder: &str, doc: &Doc, kb: &Kb, ix: &Index, findings: &mut Findings) {
    let Some(svc) = doc.value.get("service") else {
        return;
    };
    let id = svc.get("id").and_then(Value::as_str).unwrap_or("");
    let subject = ix.by_folder.get(folder).copied();
    if subject.is_none() {
        findings.error(
            "C05_UNRESOLVED_REF",
            &doc.rel,
            Some(1),
            format!("no article.md in {folder} for this service definition's subject"),
        );
    }

    // The recipes whose parameters this definition's references are read from: the ones that
    // register it. A definition nothing registers yet is read against its subject's recipes.
    let own: Vec<&Recipe> = kb.recipes.iter().filter(|r| r.folder == folder).collect();
    let registering: Vec<&Recipe> = own.iter().copied().filter(|r| registers(r, id)).collect();
    let readers: &[&Recipe] = if registering.is_empty() {
        &own
    } else {
        &registering
    };
    let empty = Map::new();
    let mut path_params = Map::new();
    for r in readers {
        for (k, v) in params_of(r).unwrap_or(&empty) {
            path_params.entry(k.clone()).or_insert_with(|| v.clone());
        }
    }

    for (ptr, s) in strings(svc, "/service") {
        if looks_like_url(s) {
            findings.error(
                "C02_URL_IN_RECIPE",
                &doc.rel,
                doc.line(&ptr),
                "a service definition cannot carry a URL",
            );
        }
        for name in placeholders(s) {
            if name.contains('.') {
                let in_path = ptr == "/service/exec/bin" || ptr.starts_with("/service/exec/bin/");
                if let Some(why) = builtin_problem(&name, in_path, subject) {
                    findings.error("C02_BUILTIN_REF", &doc.rel, doc.line(&ptr), why);
                }
            } else if SERVICE_REFS.contains(&name.as_str()) {
                if let Some(why) = service_ref_problem(&name, &ptr) {
                    findings.error("C02_SERVICE_REF", &doc.rel, doc.line(&ptr), why);
                }
            } else if registering.is_empty() {
                if !path_params.contains_key(&name) {
                    findings.error(
                        "C02_UNTYPED_PARAM",
                        &doc.rel,
                        doc.line(&ptr),
                        format!("`{{{name}}}` is not a parameter of any recipe of this subject"),
                    );
                }
            } else {
                for r in registering
                    .iter()
                    .filter(|r| !params_of(r).is_some_and(|p| p.contains_key(&name)))
                {
                    findings.error(
                        "C02_UNTYPED_PARAM",
                        &doc.rel,
                        doc.line(&ptr),
                        format!(
                            "`{{{name}}}` is not a parameter of `{}`, which registers this service: a definition has no parameters of its own",
                            r.id()
                        ),
                    );
                }
            }
        }
    }
    if let Some(args) = svc.pointer("/exec/args").and_then(Value::as_array) {
        check_argv(args, "/service/exec/args", None, doc, findings);
    }
    if let Some(env) = svc.pointer("/exec/env").and_then(Value::as_object) {
        check_env(env, "/service/exec/env", None, doc, findings);
    }
    device_selectors(svc, doc, findings);
    for (ptr, bin) in programs(svc) {
        if let Err(why) = check_path(bin, &path_params, 0) {
            findings.error("C02_PATH_OUTSIDE_ROOTS", &doc.rel, doc.line(&ptr), why);
        }
    }
    program_per_system(id, svc, &registering, doc, findings);

    let managed = svc.get("lifecycle").and_then(Value::as_str) == Some("managed");
    let used: BTreeSet<String> = exec_refs(svc).into_iter().map(|(_, name)| name).collect();

    // Fire chooses the port. A program that is not told it listens where Fire cannot find it.
    if managed && svc.get("exec").is_some() && !used.contains("port") {
        findings.error(
            "C02_SERVICE_REF",
            &doc.rel,
            doc.line("/service/exec"),
            format!("service `{id}` never uses `{{port}}`: Fire chooses the port a managed service listens on, and a definition that does not pass it cannot be started"),
        );
    }

    // The form of a file nothing names would be a key the definition's author believes is handed over.
    if svc.pointer("/exec/key_file").is_some() && !used.contains("upstream_key_file") {
        findings.error(
            "C02_SERVICE_REF",
            &doc.rel,
            doc.line("/service/exec/key_file"),
            format!("service `{id}` states `key_file` and its `exec` never uses `{{upstream_key_file}}`: the program is not told where the file is"),
        );
    }

    // What network a program Fire starts may use is stated, never left to a default (Fire's KR-62,
    // its D-F10-65): an unstated network is asked as `none` on Linux and macOS and left unconfined on
    // Windows, so one definition would mean two things.
    if managed && svc.pointer("/hardening/network").is_none() {
        findings.error(
            "C02_SERVICE_NETWORK",
            &doc.rel,
            doc.line("/service/hardening"),
            format!("service `{id}` does not state `hardening.network`: a managed service says what its processes may connect to (`none`, `loopback` or `any`)"),
        );
    }

    // The credential and how a request presents it are one statement in two places.
    let takes_key = used.contains("upstream_key") || used.contains("upstream_key_file");
    match svc.pointer("/api/auth").and_then(Value::as_str) {
        Some("bearer") if !takes_key => findings.error(
            "C02_SERVICE_AUTH",
            &doc.rel,
            doc.line("/service/api/auth"),
            format!("service `{id}` states `auth: bearer` and its `exec` hands the program no credential: use `{{upstream_key}}` as an environment value or `{{upstream_key_file}}`, or state `auth: none`"),
        ),
        Some("none") if takes_key => findings.error(
            "C02_SERVICE_AUTH",
            &doc.rel,
            doc.line("/service/api/auth"),
            format!("service `{id}` hands the program a credential and states `auth: none`: a request would then not present it"),
        ),
        _ => {}
    }

    // An engine's routes are stated once, in its adapter file; the definition repeats them.
    if managed && subject.is_some_and(|a| a.expected_type == "engine") {
        match kb.adapters.iter().find(|(f, _)| f == folder) {
            None => findings.error(
                "C05_NO_ADAPTER",
                &doc.rel,
                doc.line("/service/api").or(Some(1)),
                format!("{folder} has a service definition and no adapter.yaml: the adapter file is the one statement of an engine's routes Fire reads"),
            ),
            Some((_, adapter)) => {
                let kind = adapter.value.pointer("/adapter/kind");
                if svc.pointer("/api/adapter").is_some() && svc.pointer("/api/adapter") != kind {
                    findings.error(
                        "C05_ROUTES_DISAGREE",
                        &doc.rel,
                        doc.line("/service/api/adapter"),
                        format!("service `{id}` states another adapter kind than {}", adapter.rel),
                    );
                }
                let routes = |v: Option<&Value>| -> BTreeSet<String> {
                    v.and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(|r| r.as_str().map(str::to_string))
                        .collect()
                };
                let (ours, theirs) = (
                    routes(svc.pointer("/api/routes")),
                    routes(adapter.value.pointer("/adapter/routes")),
                );
                if svc.pointer("/api/routes").is_some() && ours != theirs {
                    findings.error(
                        "C05_ROUTES_DISAGREE",
                        &doc.rel,
                        doc.line("/service/api/routes"),
                        format!(
                            "service `{id}` states the routes [{}] and {} states [{}]: the adapter file is the one statement, and the definition repeats it exactly",
                            ours.iter().cloned().collect::<Vec<_>>().join(", "),
                            adapter.rel,
                            theirs.iter().cloned().collect::<Vec<_>>().join(", "),
                        ),
                    );
                }
            }
        }
    }
}

/// A device selector hands its value in a variable of its own: one the definition's `exec.env`
/// also states would give the program two values for one name (Fire's D-F10-63). Names compare
/// without regard to case, as the strictest system compares them.
fn device_selectors(svc: &Value, doc: &Doc, findings: &mut Findings) {
    let Some(devices) = svc.get("devices").and_then(Value::as_object) else {
        return;
    };
    let stated: Vec<&str> = svc
        .pointer("/exec/env")
        .and_then(Value::as_object)
        .map(|env| env.keys().map(String::as_str).collect())
        .unwrap_or_default();
    for (backend, select) in devices {
        let Some(name) = select.get("env").and_then(Value::as_str) else {
            continue;
        };
        if stated.iter().any(|other| other.eq_ignore_ascii_case(name)) {
            findings.error(
                "C02_DEVICE_ENV_TWICE",
                &doc.rel,
                doc.line(&format!(
                    "/service/devices/{}/env",
                    crate::yaml::escape_segment(backend)
                )),
                format!("`{name}` hands the {backend} device selector and is also stated in `exec.env`: a program is given one value for a name"),
            );
        }
    }
}

/// Why one of a definition's own references cannot stand where it stands, if it cannot.
///
/// Each is one whole value of `exec`. The secret is an environment value only: another user of
/// the machine can read the arguments a process was started with.
fn service_ref_problem(name: &str, ptr: &str) -> Option<String> {
    let in_args = ptr.starts_with("/service/exec/args/");
    let in_env = ptr.starts_with("/service/exec/env/");
    if name == "upstream_key" && in_args {
        return Some(
            "`{upstream_key}` is an argument here: the secret is handed over as an environment value, or as a file through `{upstream_key_file}`, never as an argument".to_string(),
        );
    }
    if in_args || in_env {
        return None;
    }
    Some(format!(
        "`{{{name}}}` stands outside `exec`: Fire fills it in when it starts the process, as one whole argument or environment value"
    ))
}

/// The member of an engine article's `api` that offers a route of the adapter vocabulary.
fn offered_as(route: &str) -> (&'static str, &str) {
    match route {
        "messages" => ("anthropic", "messages"),
        "rerank" => ("other", "rerank"),
        "images_generations" | "images_edits" => ("openai", "images"),
        other => ("openai", other),
    }
}

/// Every route an adapter states is one the engine's article says the engine offers.
fn routes_offered(folder: &str, adapter: &Doc, ix: &Index, findings: &mut Findings) {
    let Some(article) = ix.by_folder.get(folder) else {
        return;
    };
    for (i, route) in adapter
        .value
        .pointer("/adapter/routes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        let Some(route) = route.as_str() else {
            continue;
        };
        let (group, member) = offered_as(route);
        let offered = article
            .meta
            .value
            .pointer(&format!("/api/{group}"))
            .and_then(Value::as_array)
            .is_some_and(|l| l.iter().any(|m| m.as_str() == Some(member)));
        if !offered {
            findings.error(
                "C05_ROUTE_NOT_OFFERED",
                &adapter.rel,
                adapter.line(&format!("/adapter/routes/{i}")),
                format!(
                    "the adapter serves `{route}`, which {} does not list under `api.{group}` as `{member}`",
                    article.rel
                ),
            );
        }
    }
}

/// A `serve` recipe of an engine hands the engine what the plan was computed for.
///
/// The memory plan of a slot rests on the context it serves and on how many sequences are served
/// at once. An engine started without one of them runs with its own default, which is not the
/// plan a person approved. So each service a `serve` variant registers or starts must read, in
/// its `exec`, a parameter whose `fact` is `plan.context`, and one whose `fact` is
/// `plan.sequences` unless the engine's article says it serves one sequence at a time
/// (`capabilities.batching: none`).
fn plan_facts_applied(r: &Recipe, ix: &Index, findings: &mut Findings) {
    if r.doc.value.get("verb").and_then(Value::as_str) != Some("serve") {
        return;
    }
    let Some(article) = ix.subject_of(r).filter(|a| a.expected_type == "engine") else {
        return;
    };
    let one_at_a_time = article
        .meta
        .value
        .pointer("/capabilities/batching")
        .and_then(Value::as_str)
        == Some("none");
    let empty = Map::new();
    let params = params_of(r).unwrap_or(&empty);
    for (vi, v) in r
        .doc
        .value
        .get("variants")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        let vid = v.get("id").and_then(Value::as_str).unwrap_or("");
        // A slot Fire plans as weights, buffers and a working set has no context to hand on
        // (K07, D-K07-9).
        if super::slots::variant_slot(v.get("when"))
            .is_some_and(|slot| super::slots::NO_CONTEXT_SLOTS.contains(&slot))
        {
            continue;
        }
        let started: BTreeSet<&str> = v
            .get("steps")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|st| {
                st.get("kind").and_then(Value::as_str) == Some("service")
                    && matches!(
                        st.get("op").and_then(Value::as_str),
                        Some("register" | "start")
                    )
            })
            .filter_map(|st| st.get("service").and_then(Value::as_str))
            .collect();
        for sid in started {
            let Some(svc) = ix.services.get(sid) else {
                continue;
            };
            let read: BTreeSet<&str> = exec_refs(svc.value)
                .iter()
                .filter_map(|(_, name)| params.get(name))
                .filter_map(|p| p.get("fact").and_then(Value::as_str))
                .collect();
            let mut needed = vec![CONTEXT];
            if !one_at_a_time {
                needed.push(SEQUENCES);
            }
            for fact in needed.into_iter().filter(|f| !read.contains(f)) {
                findings.error(
                    "C02_PLAN_FACT_NOT_APPLIED",
                    &r.doc.rel,
                    r.doc.line(&format!("/variants/{vi}")),
                    format!(
                        "variant `{vid}` starts service `{sid}`, whose `exec` reads no parameter with `fact: {fact}`: the engine would be started with its own value and not the plan's"
                    ),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_definitions_own_references_stand_in_exec_only() {
        let at_arg = "/service/exec/args/3";
        let at_env = "/service/exec/env/EXAMPLE_KEY";
        assert!(service_ref_problem("port", at_arg).is_none());
        assert!(service_ref_problem("port", at_env).is_none());
        assert!(service_ref_problem("upstream_key", at_env).is_none());
        assert!(service_ref_problem("upstream_key_file", at_arg).is_none());
        assert!(
            service_ref_problem("upstream_key", at_arg)
                .is_some_and(|w| w.contains("never as an argument"))
        );
        for elsewhere in ["/service/exec/bin", "/service/ready/0/http/path"] {
            for name in SERVICE_REFS {
                assert!(
                    service_ref_problem(name, elsewhere).is_some(),
                    "{name} at {elsewhere}"
                );
            }
        }
    }

    #[test]
    fn exec_refs_are_whole_values() {
        let svc = json!({
            "exec": {
                "bin": "{engine_dir}/server",
                "args": [
                    "--port", "{port}", "-c", "{context}", { "if": "verbose", "then": "-v" },
                    { "prefix": "--home=", "ref": "{state_dir}" }
                ],
                "env": {
                    "EXAMPLE_KEY": "{upstream_key}",
                    "MODE": "plain",
                    "LISTEN": { "prefix": "127.0.0.1:", "ref": "{port}" }
                }
            }
        });
        let names: Vec<String> = exec_refs(&svc).into_iter().map(|(_, n)| n).collect();
        assert_eq!(
            names,
            ["port", "context", "state_dir", "upstream_key", "port"]
        );
    }

    #[test]
    fn a_route_is_offered_under_the_articles_own_grouping() {
        assert_eq!(offered_as("chat"), ("openai", "chat"));
        assert_eq!(offered_as("messages"), ("anthropic", "messages"));
        assert_eq!(offered_as("rerank"), ("other", "rerank"));
        assert_eq!(offered_as("images_edits"), ("openai", "images"));
        assert_eq!(offered_as("audio_speech"), ("openai", "audio_speech"));
    }
}
