//! The JSON Schemas of schema major 1, compiled into the binary, and validators built from them.
//!
//! Validation is offline: every `$ref` resolves inside this set; nothing is ever fetched.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use jsonschema::{Draft, Registry, Validator};
use serde_json::Value;

pub const BASE: &str = "https://schemas.ever.co/ever-fire/kb@1/";
pub const MAJOR: u32 = 1;
pub const KB_SCHEMA: &str = "ever-fire/kb@1";

macro_rules! schema_files {
    ($($name:literal),* $(,)?) => {
        /// (file name, contents) of every schema of major 1.
        pub const FILES: &[(&str, &str)] = &[
            $(($name, include_str!(concat!("../../schema/1/", $name)))),*
        ];
    };
}

schema_files!(
    "common.schema.json",
    "predicate.schema.json",
    "machine-profile.schema.json",
    "article-engine.schema.json",
    "article-runtime.schema.json",
    "article-driver.schema.json",
    "article-class.schema.json",
    "article-family.schema.json",
    "article-model.schema.json",
    "article-guide.schema.json",
    "article-tuning.schema.json",
    "article-fix.schema.json",
    "article-result.schema.json",
    "article-brain.schema.json",
    "article-provider.schema.json",
    "recipe.schema.json",
    "artifacts.schema.json",
    "service.schema.json",
    "adapter.schema.json",
    "scan.schema.json",
    "bench-profile.schema.json",
    "policy-intents.schema.json",
    "policy-residency.schema.json",
    "policy-licences.schema.json",
    "policy-thresholds.schema.json",
    "policy-hosts.schema.json",
    "policy-citable-sources.schema.json",
    "class-rules.schema.json",
    "class-cards.schema.json",
    "best-device.schema.json",
    "brains-catalogue.schema.json",
    "live-brain.schema.json",
    "provider-capabilities.schema.json",
    "agent-questions.schema.json",
    "agent-reasons.schema.json",
    "agent-prompt.schema.json",
    "result-row.schema.json",
    "published-figures.schema.json",
    "result-priors.schema.json",
    "result-measured.schema.json",
    "candidate.schema.json",
    "candidate-parts.schema.json",
    "candidates-sources.schema.json",
    "candidates-licences.schema.json",
    "candidates-summary.schema.json",
    "test-overlay.schema.json",
    "run-log.schema.json",
    "eval-gate.schema.json",
    "eval-injection.schema.json",
    "eval-derivation.schema.json",
    "eval-failure.schema.json",
    "release-gate.schema.json",
    "brain-eval.schema.json",
    "manifest.schema.json",
    "latest.schema.json",
    "index-articles.schema.json",
    "index-recipes.schema.json",
    "index-data.schema.json",
);

/// One schema error: the JSON pointer of the instance location, what failed, and the message.
#[derive(Debug, Clone)]
pub struct SchemaError {
    pub pointer: String,
    pub keyword: Keyword,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Keyword {
    Required(String),
    AdditionalProperty(Vec<String>),
    Enum,
    MaxLength,
    MinItems,
    Other,
}

pub struct Schemas {
    docs: BTreeMap<&'static str, Value>,
    validators: BTreeMap<String, Validator>,
}

static SCHEMAS: OnceLock<Schemas> = OnceLock::new();

/// The compiled-in schema set (built once).
pub fn get() -> &'static Schemas {
    SCHEMAS.get_or_init(|| Schemas::build().expect("the compiled-in schemas are valid"))
}

impl Schemas {
    fn build() -> Result<Schemas, String> {
        let mut docs = BTreeMap::new();
        let mut builder = Registry::new();
        for (name, text) in FILES {
            let v: Value = serde_json::from_str(text).map_err(|e| format!("{name}: {e}"))?;
            builder = builder
                .add(format!("{BASE}{name}"), v.clone())
                .map_err(|e| format!("{name}: {e}"))?;
            docs.insert(*name, v);
        }
        let registry = builder
            .prepare()
            .map_err(|e| format!("schema registry: {e}"))?;
        let mut validators = BTreeMap::new();
        let mut targets: Vec<String> = FILES.iter().map(|(n, _)| (*n).to_string()).collect();
        for def in [
            "models",
            "artifacts",
            "classes",
            "policy",
            "services",
            "adapters",
            "bench",
            "scan",
            "providers",
            "brains",
            "prompts",
            "results",
        ] {
            targets.push(format!("index-data.schema.json#/$defs/{def}"));
        }
        for target in targets {
            let wrapper = serde_json::json!({ "$ref": format!("{BASE}{target}") });
            let v = jsonschema::options()
                .with_draft(Draft::Draft202012)
                .with_registry(&registry)
                .offline()
                .build(&wrapper)
                .map_err(|e| format!("{target}: {e}"))?;
            validators.insert(target, v);
        }
        Ok(Schemas { docs, validators })
    }

    /// The parsed schema document `name` (for the predicate lint).
    pub fn doc(&self, name: &str) -> Option<&Value> {
        self.docs.get(name)
    }

    /// Validate `instance` against schema `target` (a file name, or `file#/$defs/x`).
    pub fn validate(&self, target: &str, instance: &Value) -> Vec<SchemaError> {
        let Some(v) = self.validators.get(target) else {
            return vec![SchemaError {
                pointer: String::new(),
                keyword: Keyword::Other,
                message: format!("internal: no schema named {target}"),
            }];
        };
        v.iter_errors(instance)
            .map(|e| {
                use jsonschema::error::ValidationErrorKind as K;
                let keyword = match e.kind() {
                    K::Required { property } => {
                        Keyword::Required(property.as_str().unwrap_or_default().to_string())
                    }
                    K::AdditionalProperties { unexpected } => {
                        Keyword::AdditionalProperty(unexpected.clone())
                    }
                    K::UnevaluatedProperties { unexpected } => {
                        Keyword::AdditionalProperty(unexpected.clone())
                    }
                    K::Enum { .. } | K::Constant { .. } => Keyword::Enum,
                    K::MaxLength { .. } => Keyword::MaxLength,
                    K::MinItems { .. } => Keyword::MinItems,
                    _ => Keyword::Other,
                };
                SchemaError {
                    pointer: e.instance_path().as_str().to_string(),
                    keyword,
                    message: short_message(&e.to_string()),
                }
            })
            .collect()
    }

    pub fn is_valid(&self, target: &str, instance: &Value) -> bool {
        self.validators
            .get(target)
            .is_some_and(|v| v.is_valid(instance))
    }
}

/// Keep messages to one readable line: long instance dumps are cut.
fn short_message(m: &str) -> String {
    let one_line = m.replace('\n', " ");
    if one_line.chars().count() > 240 {
        let cut: String = one_line.chars().take(237).collect();
        format!("{cut}...")
    } else {
        one_line
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn every_schema_compiles() {
        let s = get();
        assert!(s.validators.len() >= FILES.len());
    }

    #[test]
    fn predicate_shapes() {
        let s = get();
        assert!(s.is_valid(
            "predicate.schema.json",
            &json!({"fact": "os.family", "eq": "windows"})
        ));
        assert!(s.is_valid(
            "predicate.schema.json",
            &json!({"all": [{"fact": "os.family", "eq": "windows"}, {"not": {"fact": "summary.tags", "has_any": ["wsl2"]}}]})
        ));
        assert!(!s.is_valid(
            "predicate.schema.json",
            &json!({"fact": "os.family", "eq": "a", "ne": "b"})
        ));
        assert!(!s.is_valid("predicate.schema.json", &json!({"fact": "os.family"})));
        assert!(!s.is_valid(
            "predicate.schema.json",
            &json!({"fact": "hostname", "eq": "x"})
        ));
        assert!(!s.is_valid(
            "predicate.schema.json",
            &json!({"fact": "os.family", "matches": "windows"})
        ));
    }
}
