//! Lookup tables over a loaded KB, shared by the checks and the compiler.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::repo::{Article, Doc, Kb, Recipe};

/// The default "large download" threshold when policy/thresholds.yaml does not set one: 2 GiB.
pub const DEFAULT_LARGE_DOWNLOAD_BYTES: u64 = 2 * 1024 * 1024 * 1024;

/// One artifact pin and where it is written.
#[derive(Debug, Clone)]
pub struct Pin<'a> {
    pub doc: &'a Doc,
    pub pointer: String,
    pub value: &'a Value,
}

impl Pin<'_> {
    pub fn str(&self, key: &str) -> Option<&str> {
        self.value.get(key).and_then(Value::as_str)
    }
    pub fn bytes(&self) -> u64 {
        self.value.get("bytes").and_then(Value::as_u64).unwrap_or(0)
    }
    pub fn group(&self) -> String {
        self.doc
            .rel
            .strip_prefix("artifacts/")
            .and_then(|s| s.strip_suffix(".yaml"))
            .unwrap_or(&self.doc.rel)
            .to_string()
    }
    /// A download (URL or image) rather than a file shipped in the bundle.
    pub fn is_download(&self) -> bool {
        self.value.get("urls").is_some() || self.value.get("image").is_some()
    }
}

/// A service definition and the engine folder it belongs to.
#[derive(Debug, Clone)]
pub struct Service<'a> {
    pub folder: &'a str,
    pub doc: &'a Doc,
    pub value: &'a Value,
}

impl Service<'_> {
    pub fn lifecycle(&self) -> &str {
        self.value
            .get("lifecycle")
            .and_then(Value::as_str)
            .unwrap_or("managed")
    }
    pub fn scope(&self) -> &str {
        self.value
            .get("scope")
            .and_then(Value::as_str)
            .unwrap_or("user")
    }
}

pub struct Index<'a> {
    pub kb: &'a Kb,
    pub articles: BTreeMap<String, &'a Article>,
    /// Subject folder → article (engines/<x>, runtimes/<x>, drivers/<v>/<o>).
    pub by_folder: BTreeMap<String, &'a Article>,
    pub recipes: BTreeMap<String, &'a Recipe>,
    pub pins: BTreeMap<String, Pin<'a>>,
    pub services: BTreeMap<String, Service<'a>>,
    pub scans: BTreeSet<String>,
    pub bench: BTreeSet<String>,
    pub questions: BTreeSet<String>,
    pub reasons: BTreeSet<String>,
    pub brains: BTreeSet<String>,
    pub providers: BTreeSet<String>,
    pub large_download_bytes: u64,
}

impl<'a> Index<'a> {
    pub fn build(kb: &'a Kb) -> Index<'a> {
        let mut articles = BTreeMap::new();
        let mut by_folder = BTreeMap::new();
        for a in &kb.articles {
            articles.entry(a.id().to_string()).or_insert(a);
            if matches!(a.expected_type, "engine" | "runtime" | "driver") {
                by_folder.insert(a.folder.clone(), a);
            }
        }
        let mut recipes = BTreeMap::new();
        for r in &kb.recipes {
            recipes.entry(r.id().to_string()).or_insert(r);
        }
        let mut pins = BTreeMap::new();
        for doc in &kb.artifacts {
            if let Some(list) = doc.value.as_array() {
                for (i, p) in list.iter().enumerate() {
                    if let Some(id) = p.get("id").and_then(Value::as_str) {
                        pins.entry(id.to_string()).or_insert(Pin {
                            doc,
                            pointer: format!("/{i}"),
                            value: p,
                        });
                    }
                }
            }
        }
        let mut services = BTreeMap::new();
        for (folder, doc) in &kb.services {
            if let Some(s) = doc.value.get("service")
                && let Some(id) = s.get("id").and_then(Value::as_str)
            {
                services.entry(id.to_string()).or_insert(Service {
                    folder,
                    doc,
                    value: s,
                });
            }
        }
        let ids = |docs: &'a [Doc]| -> BTreeSet<String> {
            docs.iter()
                .filter_map(|d| {
                    d.value
                        .get("id")
                        .and_then(Value::as_str)
                        .map(str::to_string)
                })
                .collect()
        };
        let list_ids = |doc: &Option<Doc>, key: &str| -> BTreeSet<String> {
            doc.as_ref()
                .and_then(|d| d.value.get(key))
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.get("id").and_then(Value::as_str).map(str::to_string))
                        .collect()
                })
                .unwrap_or_default()
        };
        let large_download_bytes = kb
            .policy
            .get("thresholds")
            .and_then(|d| d.value.get("large_download_bytes"))
            .and_then(Value::as_u64)
            .unwrap_or(DEFAULT_LARGE_DOWNLOAD_BYTES);
        Index {
            kb,
            articles,
            by_folder,
            recipes,
            pins,
            services,
            scans: ids(&kb.scans),
            bench: ids(&kb.bench),
            questions: list_ids(&kb.questions, "questions"),
            reasons: list_ids(&kb.reasons, "reasons"),
            brains: list_ids(&kb.brains, "brains"),
            providers: list_ids(&kb.providers, "providers"),
            large_download_bytes,
        }
    }

    /// The article a recipe's folder belongs to.
    pub fn subject_of(&self, r: &Recipe) -> Option<&'a Article> {
        self.by_folder.get(&r.folder).copied()
    }
}

/// Every step list of a variant: (list name, steps).
pub fn variant_step_lists(variant: &Value) -> Vec<(&'static str, &Vec<Value>)> {
    let mut out = Vec::new();
    for key in ["steps", "verify"] {
        if let Some(a) = variant.get(key).and_then(Value::as_array) {
            out.push((key, a));
        }
    }
    if let Some(a) = variant.get("rollback").and_then(Value::as_array) {
        out.push(("rollback", a));
    }
    out
}

/// Placeholders `{name}` / `{pin.field}` in a template string.
pub fn placeholders(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(i) = rest.find('{') {
        let after = &rest[i + 1..];
        match after.find('}') {
            Some(j) => {
                out.push(after[..j].to_string());
                rest = &after[j + 1..];
            }
            None => {
                out.push(after.to_string());
                break;
            }
        }
    }
    out
}

/// The name of a whole-value parameter reference `{name}`, if `s` is exactly one.
pub fn param_ref(s: &str) -> Option<&str> {
    let inner = s.strip_prefix('{')?.strip_suffix('}')?;
    if !inner.is_empty()
        && inner
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    {
        Some(inner)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_placeholders() {
        assert_eq!(
            placeholders("{engine_dir}/bin/{pin.build}"),
            vec!["engine_dir", "pin.build"]
        );
        assert_eq!(param_ref("{port}"), Some("port"));
        assert_eq!(param_ref("--port={port}"), None);
    }
}
