//! Check 4: predicate lint. Every `fact` path must exist in the (provisional) machine-profile
//! schema, and its operator must fit the fact's type; literal values must be in the fact's enum.

use std::cmp::Ordering;

use regex::Regex;
use serde_json::Value;

use crate::findings::Findings;
use crate::repo::{Doc, Kb};
use crate::schemas;

const PROFILE: &str = "machine-profile.schema.json";

/// The key of a recipe that holds its parameters, whose `fact` is not a predicate term.
const RECIPE_PARAMS: &str = "params";

/// The one document, and the one place in it, where `gpus[candidate]` means anything.
const CANDIDATE_DOC: &str = "classes/rules.yaml";
const CANDIDATE_AT: &str = "/best_device/";

/// The fact root that holds what the machine was doing while a measurement ran, and the one
/// place a condition may read it: the `require` of a benchmark profile.
const LOAD_ROOT: &str = "load";
const LOAD_DOCS: &str = "bench/profiles/";
const LOAD_AT: &str = "/require";

/// Whether a fact path is one of the load a measurement ran under.
pub fn is_load_fact(fact: &str) -> bool {
    fact == LOAD_ROOT
        || fact
            .strip_prefix(LOAD_ROOT)
            .is_some_and(|rest| rest.starts_with('.'))
}

/// What is wrong with reading a load fact here, for a place that is not a benchmark profile's
/// `require`.
///
/// The load is sampled around a measurement: it does not exist when a profile is taken, when a
/// plan is made or when a recipe's variant is selected, so a condition over it there could never
/// hold. Refusing it also keeps it out of every document a Fire built before the root existed
/// reads through a type.
pub fn load_outside_bench(fact: &str) -> String {
    format!(
        "`{fact}` is what the machine was doing while a measurement ran: it exists only then, \
         and only the `require` of a benchmark profile may read it"
    )
}

/// The type of a fact, read from the schema.
#[derive(Debug, Clone, PartialEq)]
pub enum FactType {
    Number,
    Bool,
    Str {
        enumeration: Option<Vec<Value>>,
        version: bool,
    },
    Array(Box<FactType>),
    Object,
    Unknown,
}

pub fn check(kb: &Kb, findings: &mut Findings) {
    let mut docs: Vec<&Doc> = kb.articles.iter().map(|a| &a.meta).collect();
    docs.extend(kb.class_rules.iter());
    docs.extend(kb.policy.values());
    docs.extend(kb.bench.iter());
    docs.extend(kb.brains.iter());
    docs.extend(kb.priors.iter());
    for doc in docs {
        lint_doc(doc, &[], findings);
    }
    // A recipe's parameters carry a `fact` too, and it is not a predicate term: it names the fact
    // a parameter reads and has no operator. Check 2 lints it where the parameter's type is known.
    for recipe in &kb.recipes {
        lint_doc(&recipe.doc, &[RECIPE_PARAMS], findings);
    }
    // results/priors.yaml: `of` names the fact a fraction is taken of, so it has to be a number
    // the profile carries. A fraction of a name, or of a fact no probe reports, is a prior the
    // estimator can never apply.
    if let Some(priors) = &kb.priors {
        for (i, p) in priors
            .value
            .get("priors")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let Some(of) = p.get("of").and_then(Value::as_str) else {
                continue;
            };
            let line = priors.line(&format!("/priors/{i}/of"));
            match resolve(of) {
                Ok(_) if is_load_fact(of) => findings.error(
                    "C04_LOAD_OUTSIDE_BENCH",
                    &priors.rel,
                    line,
                    load_outside_bench(of),
                ),
                Ok(FactType::Number) => {}
                Ok(_) => findings.error(
                    "C04_OPERATOR_TYPE",
                    &priors.rel,
                    line,
                    format!("`{of}` is not a number"),
                ),
                Err(e) => findings.error("C04_UNKNOWN_FACT", &priors.rel, line, e),
            }
        }
    }
    // classes/rules.yaml: `value.from` and `rank_by.fact` both name a numeric fact. A memory figure
    // is arithmetic and a rank is an ordering, and neither means anything over a name.
    if let Some(rules) = &kb.class_rules {
        let mut numeric = |fact: &str, ptr: &str| match resolve(fact) {
            Ok(_) if is_load_fact(fact) => findings.error(
                "C04_LOAD_OUTSIDE_BENCH",
                &rules.rel,
                rules.line(ptr),
                load_outside_bench(fact),
            ),
            Ok(FactType::Number) => {}
            Ok(_) => findings.error(
                "C04_OPERATOR_TYPE",
                &rules.rel,
                rules.line(ptr),
                format!("`{fact}` is not a number"),
            ),
            Err(e) => findings.error("C04_UNKNOWN_FACT", &rules.rel, rules.line(ptr), e),
        };
        for (i, r) in rules
            .value
            .get("usable_model_memory")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            if let Some(from) = r.pointer("/value/from").and_then(Value::as_str) {
                numeric(from, &format!("/usable_model_memory/{i}/value/from"));
            }
        }
        for (i, r) in rules
            .value
            .pointer("/best_device/prefer")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            if let Some(fact) = r.pointer("/rank_by/fact").and_then(Value::as_str) {
                numeric(fact, &format!("/best_device/prefer/{i}/rank_by/fact"));
            }
        }
    }
}

/// Lint every predicate term of a document, stepping over the top-level keys named in `skip`.
fn lint_doc(doc: &Doc, skip: &[&str], findings: &mut Findings) {
    let mut terms = Vec::new();
    match &doc.value {
        Value::Object(m) if !skip.is_empty() => {
            for (k, x) in m.iter().filter(|(k, _)| !skip.contains(&k.as_str())) {
                collect(
                    x,
                    format!("/{}", crate::yaml::escape_segment(k)),
                    &mut terms,
                );
            }
        }
        v => collect(v, String::new(), &mut terms),
    }
    for (ptr, term) in terms {
        if let Err((code, msg)) = lint_term(term) {
            findings.error(code, &doc.rel, doc.line(&ptr), msg);
        }
        // `gpus[candidate]` is the card a best-device rule is being tried against, so it means
        // nothing anywhere else: outside that section the chosen card is `gpus[best]`.
        let fact = term.get("fact").and_then(Value::as_str).unwrap_or("");
        if fact.starts_with("gpus[candidate]")
            && !(doc.rel == CANDIDATE_DOC && ptr.starts_with(CANDIDATE_AT))
        {
            findings.error(
                "C04_CANDIDATE_OUTSIDE_BEST_DEVICE",
                &doc.rel,
                doc.line(&ptr),
                format!(
                    "`{fact}` is only a fact while {CANDIDATE_DOC} `best_device` is choosing a \
                     device; elsewhere the card it chose is `gpus[best]`"
                ),
            );
        }
        if is_load_fact(fact) && !(doc.rel.starts_with(LOAD_DOCS) && ptr.starts_with(LOAD_AT)) {
            findings.error(
                "C04_LOAD_OUTSIDE_BENCH",
                &doc.rel,
                doc.line(&ptr),
                load_outside_bench(fact),
            );
        }
    }
}

/// Every object with a string `fact` key: the predicate terms of the document.
///
/// A `rank_by` is not one of them. It names a fact and an order rather than a fact and an operator,
/// because it chooses between devices instead of testing one, so it is linted where it is read —
/// in [`check`], which asks that its fact be numeric.
fn collect<'a>(v: &'a Value, ptr: String, out: &mut Vec<(String, &'a Value)>) {
    match v {
        Value::Object(m) => {
            if m.get("fact").is_some_and(Value::is_string) {
                out.push((ptr.clone(), v));
            }
            for (k, x) in m.iter().filter(|(k, _)| k.as_str() != "rank_by") {
                collect(x, format!("{ptr}/{}", crate::yaml::escape_segment(k)), out);
            }
        }
        Value::Array(a) => {
            for (i, x) in a.iter().enumerate() {
                collect(x, format!("{ptr}/{i}"), out);
            }
        }
        _ => {}
    }
}

fn lint_term(term: &Value) -> Result<(), (&'static str, String)> {
    let fact = term.get("fact").and_then(Value::as_str).unwrap_or("");
    let ty = resolve(fact).map_err(|e| ("C04_UNKNOWN_FACT", e))?;
    let Some((op, val)) = term
        .as_object()
        .and_then(|m| m.iter().find(|(k, _)| k.as_str() != "fact"))
    else {
        return Err(("C04_OPERATOR_TYPE", format!("`{fact}` has no operator")));
    };
    let bad = |why: &str| {
        Err((
            "C04_OPERATOR_TYPE",
            format!("`{op}` does not fit `{fact}`: {why}"),
        ))
    };
    let enum_check = |t: &FactType, v: &Value| -> Result<(), (&'static str, String)> {
        if let FactType::Str {
            enumeration: Some(e),
            ..
        } = t
            && !e.contains(v)
        {
            return Err((
                "C04_ENUM_VALUE",
                format!(
                    "{v} is not a value of `{fact}` (one of {})",
                    e.iter()
                        .map(Value::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ));
        }
        if !scalar_fits(t, v) {
            return Err((
                "C04_OPERATOR_TYPE",
                format!("{v} is not the type of `{fact}`"),
            ));
        }
        Ok(())
    };
    match op.as_str() {
        "exists" => Ok(()),
        "eq" | "ne" => match (&ty, val) {
            (FactType::Number, Value::Object(_)) => Ok(()),
            (FactType::Number | FactType::Bool | FactType::Str { .. }, v) if !v.is_object() => {
                enum_check(&ty, v)
            }
            _ => bad("it compares one plain value"),
        },
        "in" => match &ty {
            FactType::Number | FactType::Bool | FactType::Str { .. } => {
                for v in val.as_array().into_iter().flatten() {
                    enum_check(&ty, v)?;
                }
                Ok(())
            }
            _ => bad("it compares one plain value"),
        },
        "has" | "has_any" | "has_all" => match &ty {
            FactType::Array(item) => {
                let vals: Vec<&Value> = match val {
                    Value::Array(a) => a.iter().collect(),
                    v => vec![v],
                };
                for v in vals {
                    enum_check(item, v)?;
                }
                Ok(())
            }
            _ => bad("it needs a list fact"),
        },
        "gt" | "gte" | "lt" | "lte" => match ty {
            FactType::Number => Ok(()),
            _ => bad("it needs a number"),
        },
        "ver_gte" | "ver_lt" => match ty {
            FactType::Str { version: true, .. } => Ok(()),
            _ => bad("it needs a version fact"),
        },
        "matches" => match ty {
            FactType::Str { .. } => {
                let pat = val.as_str().unwrap_or("");
                if !pat.starts_with('^') {
                    return Err((
                        "C04_BAD_REGEX",
                        format!("`{pat}` must be anchored with `^`"),
                    ));
                }
                Regex::new(pat).map_err(|_| {
                    (
                        "C04_BAD_REGEX",
                        format!("`{pat}` is not a valid regular expression"),
                    )
                })?;
                Ok(())
            }
            _ => bad("it needs a string fact"),
        },
        other => Err(("C04_OPERATOR_TYPE", format!("`{other}` is not an operator"))),
    }
}

fn scalar_fits(t: &FactType, v: &Value) -> bool {
    match t {
        FactType::Number => v.is_number(),
        FactType::Bool => v.is_boolean(),
        FactType::Str { .. } => v.is_string(),
        _ => true,
    }
}

/// Resolve a fact path against the machine-profile schema.
pub fn resolve(fact: &str) -> Result<FactType, String> {
    let (doc, node) = locate(fact)?;
    Ok(fact_type(doc, node))
}

/// Whether a fact is a whole number: what an `int` parameter of a recipe can read as it stands.
/// A fact the table does not know is not one.
pub fn is_integer(fact: &str) -> bool {
    locate(fact).is_ok_and(|(doc, node)| {
        deref(doc, node).1.get("type").and_then(Value::as_str) == Some("integer")
    })
}

/// The schema node a fact path names, and the schema file that holds it.
fn locate(fact: &str) -> Result<(&'static str, &'static Value), String> {
    let s = schemas::get();
    let profile = s
        .doc(PROFILE)
        .ok_or("internal: no machine-profile schema")?;
    let mut segments = fact.split('.');
    let root = segments.next().unwrap_or("");
    let (name, selector) = match root.split_once('[') {
        Some((n, sel)) => (n, Some(sel.trim_end_matches(']'))),
        None => (root, None),
    };
    let unknown = || {
        format!("`{fact}` is not a fact of the machine profile (schema/1/{PROFILE}, provisional)")
    };
    let mut node = profile
        .pointer(&format!("/properties/{name}"))
        .ok_or_else(unknown)?;
    let mut doc = PROFILE;
    match (name, selector) {
        // A card picked from the list of cards.
        ("gpus", Some("best" | "candidate" | "any" | "all")) => {
            let (d, n) = deref(doc, node);
            node = n.get("items").ok_or_else(unknown)?;
            doc = d;
        }
        // The volume that holds a role: a key of `storage`, as Fire's adapter hands it to the
        // rules (K-60).
        ("storage", Some(role @ ("model_store" | "state_root"))) => {
            let (d, n) = deref(doc, node);
            node = n
                .get("properties")
                .and_then(|p| p.get(role))
                .ok_or_else(unknown)?;
            doc = d;
        }
        (_, None) if !matches!(name, "gpus" | "storage") => {}
        _ => {
            return Err(format!(
                "`{root}` needs a selector: gpus[best|candidate|any|all] or \
                 storage[model_store|state_root]"
            ));
        }
    }
    for seg in segments {
        let (d, n) = deref(doc, node);
        node = n
            .get("properties")
            .and_then(|p| p.get(seg))
            .ok_or_else(unknown)?;
        doc = d;
    }
    Ok((doc, node))
}

/// Follow `$ref`s (local or into common.schema.json) to the schema that holds the shape.
fn deref<'a>(doc: &'a str, node: &'a Value) -> (&'a str, &'a Value) {
    let s = schemas::get();
    let mut doc = doc;
    let mut node = node;
    for _ in 0..8 {
        let Some(r) = node.get("$ref").and_then(Value::as_str) else {
            break;
        };
        let (file, frag) = r.split_once('#').unwrap_or((r, ""));
        if !file.is_empty() {
            doc = schemas::FILES
                .iter()
                .map(|(n, _)| *n)
                .find(|n| file.ends_with(n))
                .unwrap_or(doc);
        }
        match s.doc(doc).and_then(|d| d.pointer(frag)) {
            Some(n) => node = n,
            None => break,
        }
    }
    (doc, node)
}

fn is_version_ref(node: &Value) -> bool {
    node.get("$ref")
        .and_then(Value::as_str)
        .is_some_and(|r| r.ends_with("#/$defs/version"))
}

fn fact_type(doc: &str, node: &Value) -> FactType {
    let version = is_version_ref(node);
    let (doc, n) = deref(doc, node);
    if let Some(e) = n.get("enum").and_then(Value::as_array) {
        return if e.iter().all(Value::is_string) {
            FactType::Str {
                enumeration: Some(e.clone()),
                version: false,
            }
        } else {
            FactType::Unknown
        };
    }
    // A fact that may also be null is its other type: null is an unknown value to a predicate.
    let ty = match n.get("type") {
        Some(Value::Array(types)) => {
            let mut other = types
                .iter()
                .filter_map(Value::as_str)
                .filter(|t| *t != "null");
            match (other.next(), other.next()) {
                (Some(one), None) => Some(one),
                _ => None,
            }
        }
        Some(Value::String(one)) => Some(one.as_str()),
        _ => None,
    };
    match ty {
        Some("integer" | "number") => FactType::Number,
        Some("boolean") => FactType::Bool,
        Some("string") => FactType::Str {
            enumeration: None,
            version,
        },
        Some("array") => match n.get("items") {
            Some(items) => FactType::Array(Box::new(fact_type(doc, items))),
            None => FactType::Array(Box::new(FactType::Unknown)),
        },
        Some("object") => FactType::Object,
        _ => FactType::Unknown,
    }
}

/// Compare dotted versions part by part: numbers numerically, other parts as text.
pub fn version_cmp(a: &str, b: &str) -> Ordering {
    let pa: Vec<&str> = a.split(['.', '-', '+', '_']).collect();
    let pb: Vec<&str> = b.split(['.', '-', '+', '_']).collect();
    for i in 0..pa.len().max(pb.len()) {
        let x = pa.get(i).copied().unwrap_or("0");
        let y = pb.get(i).copied().unwrap_or("0");
        let o = match (x.parse::<u64>(), y.parse::<u64>()) {
            (Ok(m), Ok(n)) => m.cmp(&n),
            _ => x.cmp(y),
        };
        if o != Ordering::Equal {
            return o;
        }
    }
    Ordering::Equal
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_load_root_resolves_and_is_told_apart() {
        assert_eq!(resolve("load.cpu_other_percent"), Ok(FactType::Number));
        assert_eq!(resolve("load.memory_available_bytes"), Ok(FactType::Number));
        assert!(resolve("load.cpu_busy").is_err());
        assert!(is_load_fact("load.cpu_other_percent"));
        assert!(is_load_fact("load"));
        // A fact that merely begins with the same letters is not one.
        assert!(!is_load_fact("loaded.models"));
        assert!(!is_load_fact("plan.load"));
    }

    #[test]
    fn resolves_the_scans_found_facts() {
        // Fire's F02 D-F02-83: which shared libraries the release's scan found, and which not.
        for fact in ["found.libraries", "found.libraries_missing"] {
            assert!(
                matches!(resolve(fact), Ok(FactType::Array(_))),
                "{fact}: {:?}",
                resolve(fact)
            );
        }
        assert!(resolve("found.engines").is_err());
    }

    #[test]
    fn resolves_profile_facts() {
        assert!(matches!(
            resolve("os.family"),
            Ok(FactType::Str {
                enumeration: Some(_),
                ..
            })
        ));
        assert_eq!(
            resolve("storage[state_root].free_bytes"),
            Ok(FactType::Number)
        );
        assert!(matches!(
            resolve("gpus[best].driver.version"),
            Ok(FactType::Str { version: true, .. })
        ));
        assert!(matches!(
            resolve("summary.usable_backends"),
            Ok(FactType::Array(_))
        ));
        assert!(resolve("gpus.vendor").is_err());
        assert!(resolve("os.hostname").is_err());
        assert!(resolve("installed.engines").is_ok());
    }

    /// `storage` is the object Fire's adapter hands the rules, keyed by what a volume holds
    /// (K-60): a selector names a key, and every key is a role a volume's `holds` can name.
    #[test]
    fn storage_is_keyed_by_role() {
        for fact in [
            "storage[model_store].seq_read_mbps",
            "storage[model_store].free_bytes",
            "storage[state_root].free_bytes",
        ] {
            assert_eq!(resolve(fact), Ok(FactType::Number), "{fact}");
        }
        assert!(matches!(
            resolve("storage[model_store].bus"),
            Ok(FactType::Str {
                enumeration: Some(_),
                ..
            })
        ));
        // Fire's grammar selects only these two roles, and a volume is not a list.
        assert!(resolve("storage[system].free_bytes").is_err());
        assert!(resolve("storage.free_bytes").is_err());
        assert!(resolve("storage[model_store].nothing").is_err());

        let s = schemas::get();
        let profile = s.doc(PROFILE).unwrap();
        let keys: Vec<&str> = profile
            .pointer("/properties/storage/properties")
            .and_then(Value::as_object)
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        let mut roles: Vec<&str> = profile
            .pointer("/$defs/storage_volume/properties/holds/items/enum")
            .and_then(Value::as_array)
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let mut keys = keys;
        keys.sort_unstable();
        roles.sort_unstable();
        assert_eq!(
            keys, roles,
            "the keys of `storage` are the roles of `holds`"
        );
    }

    #[test]
    fn a_candidate_card_resolves_like_any_other_card() {
        // `gpus[candidate]` is the card a best-device rule is being tried against, so it has the
        // shape of a card; where it may be written is check 4's business, not the schema's.
        assert_eq!(
            resolve("gpus[candidate].vram_total_bytes"),
            Ok(FactType::Number)
        );
        assert_eq!(
            resolve("gpus[candidate].shared_memory_bytes"),
            Ok(FactType::Number)
        );
        assert!(matches!(
            resolve("gpus[candidate].kind"),
            Ok(FactType::Str {
                enumeration: Some(_),
                ..
            })
        ));
        assert!(resolve("gpus[candidate].nonsense").is_err());
        assert!(resolve("gpus[chosen].kind").is_err());
    }

    #[test]
    fn a_rank_is_not_a_predicate_term() {
        // `{fact, order}` would be read as a term with an unknown operator if it were collected.
        let rule = json!({
            "when": { "fact": "gpus[candidate].kind", "ne": "virtual" },
            "rank_by": { "fact": "gpus[candidate].vram_free_bytes", "order": "largest" }
        });
        let mut terms = Vec::new();
        collect(&rule, String::new(), &mut terms);
        let paths: Vec<&str> = terms.iter().map(|(ptr, _)| ptr.as_str()).collect();
        assert_eq!(paths, ["/when"]);
    }

    #[test]
    fn lints_operators() {
        assert!(lint_term(&json!({"fact": "os.family", "eq": "windows"})).is_ok());
        assert_eq!(
            lint_term(&json!({"fact": "os.family", "eq": "windwos"}))
                .unwrap_err()
                .0,
            "C04_ENUM_VALUE"
        );
        assert_eq!(
            lint_term(&json!({"fact": "os.family", "gte": 3}))
                .unwrap_err()
                .0,
            "C04_OPERATOR_TYPE"
        );
        assert!(lint_term(&json!({"fact": "summary.usable_backends", "has": "cuda13"})).is_ok());
        assert_eq!(
            lint_term(&json!({"fact": "summary.usable_backends", "has": "cuda99"}))
                .unwrap_err()
                .0,
            "C04_ENUM_VALUE"
        );
        assert!(
            lint_term(&json!({"fact": "gpus[best].compute.cuda_cc", "ver_gte": "7.5"})).is_ok()
        );
        assert_eq!(
            lint_term(&json!({"fact": "memory.total_bytes", "ver_gte": "7.5"}))
                .unwrap_err()
                .0,
            "C04_OPERATOR_TYPE"
        );
        assert!(
            lint_term(
                &json!({"fact": "storage[state_root].free_bytes", "gte": {"artifacts_total": 2.0}})
            )
            .is_ok()
        );
        assert!(
            lint_term(
                &json!({"fact": "summary.hardware_class", "matches": "^(nvidia|nvidia-legacy)\\."})
            )
            .is_ok()
        );
        assert_eq!(
            lint_term(&json!({"fact": "summary.hardware_class", "matches": "^(nvidia"}))
                .unwrap_err()
                .0,
            "C04_BAD_REGEX"
        );
        assert_eq!(
            lint_term(&json!({"fact": "os.kernel_name", "eq": "x"}))
                .unwrap_err()
                .0,
            "C04_UNKNOWN_FACT"
        );
    }

    #[test]
    fn versions() {
        assert_eq!(version_cmp("580.0", "551.61"), Ordering::Greater);
        assert_eq!(version_cmp("7.5", "12.0"), Ordering::Less);
        assert_eq!(version_cmp("12", "12.0"), Ordering::Equal);
    }
}
