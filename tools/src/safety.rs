//! The safety class and consent flags of recipe variants (architecture §7.3, design §5.2).
//!
//! Computed from the steps, never written by authors: the class of a step follows from its kind
//! and fields, a variant takes the highest class of its steps, a recipe the highest of its variants.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::index::{Index, param_ref, variant_step_lists};
use crate::repo::Recipe;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Class(pub u8);

impl Class {
    pub fn as_str(self) -> &'static str {
        ["S0", "S1", "S2", "S3", "S4"][self.0.min(4) as usize]
    }
    pub fn parse(s: &str) -> Option<Class> {
        match s {
            "S0" => Some(Class(0)),
            "S1" => Some(Class(1)),
            "S2" => Some(Class(2)),
            "S3" => Some(Class(3)),
            "S4" => Some(Class(4)),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariantSafety {
    pub id: String,
    pub class: Class,
    pub consent: BTreeSet<&'static str>,
    /// (artifact id, bytes) of every artifact the variant may download, sorted by id.
    pub downloads: Vec<(String, u64)>,
    pub download_bytes: u64,
    /// How many of its `steps` can make a run wait for a restart or a sign-in (`reboots`).
    pub reboots: u64,
}

#[derive(Debug, Clone)]
pub struct RecipeSafety {
    pub id: String,
    pub class: Class,
    pub consent: BTreeSet<&'static str>,
    pub variants: Vec<VariantSafety>,
}

/// The class of one step. `params` are the recipe's, through which an artifact reference may name
/// its pin.
///
/// Where Fire's own table (spec F04, D-F04-80) is stricter, this one follows it (K04, D-K04-2):
/// a power plan is the machine's, for every user (S3); an image lives in the container runtime's
/// store, outside Fire's root (S2); a container that is kept outlives the step (S2).
pub fn step_class(step: &Value, params: Option<&Value>, ix: &Index) -> Class {
    let kind = step.get("kind").and_then(Value::as_str).unwrap_or("");
    let s = |k: &str| step.get(k).and_then(Value::as_str).unwrap_or("");
    Class(match kind {
        "probe" | "http_check" | "ask" | "wait" => 0,
        "fetch" => {
            let image = expand_artifact(s("artifact"), params)
                .iter()
                .filter_map(|a| ix.pins.get(a))
                .any(|p| p.str("kind") == Some("container-image"));
            if image { 2 } else { 1 }
        }
        "container" => {
            if step.pointer("/run/remove").and_then(Value::as_bool) == Some(false) {
                2
            } else {
                1
            }
        }
        "unpack" | "py_env" | "run" | "benchmark" => 1,
        "link" => 2,
        "write_file" => {
            if step.get("dest").is_some_and(Value::is_object) {
                2
            } else {
                1
            }
        }
        "os_setting" => match s("setting") {
            "user_env" | "launchd_env" => 2,
            "registry_value" if s("hive") == "hkcu" => 2,
            _ => 3,
        },
        "pkg" | "installer" => 3,
        "service" => match ix.services.get(s("service")) {
            Some(svc) if svc.lifecycle() == "external" => {
                if matches!(s("op"), "stop" | "restart" | "unregister") {
                    // Stopping software Fire did not start is disruptive.
                    4
                } else if svc.scope() == "system" {
                    3
                } else {
                    2
                }
            }
            _ => 1,
        },
        "reboot" => 4,
        // Unknown kinds are rejected by check 2; treat them as the highest class meanwhile.
        _ => 4,
    })
}

/// An artifact reference: a literal id, or `{param}` expanded to the enum values of the parameter.
pub fn expand_artifact(v: &str, params: Option<&Value>) -> Vec<String> {
    match param_ref(v) {
        None => vec![v.to_string()],
        Some(name) => params
            .and_then(|p| p.get(name))
            .filter(|p| p.get("type").and_then(Value::as_str) == Some("enum"))
            .and_then(|p| p.get("values"))
            .and_then(Value::as_array)
            .map(|vals| {
                vals.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
    }
}

pub fn recipe_safety(r: &Recipe, ix: &Index) -> RecipeSafety {
    let params = r.doc.value.get("params");
    let mut variants = Vec::new();
    for v in r
        .doc
        .value
        .get("variants")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let id = v
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let mut class = Class(0);
        // Every artifact the variant may download; `unpack` only names one fetched before.
        let mut literal_ids = BTreeSet::new();
        let mut param_names = BTreeSet::new();
        for (_, steps) in variant_step_lists(v) {
            for st in steps {
                class = class.max(step_class(st, params, ix));
                if st.get("kind").and_then(Value::as_str) == Some("unpack") {
                    continue;
                }
                for raw in step_artifact_refs(st) {
                    match param_ref(&raw) {
                        Some(name) => {
                            param_names.insert(name.to_string());
                        }
                        None => {
                            literal_ids.insert(raw);
                        }
                    }
                }
            }
        }
        let mut all_ids: BTreeSet<String> = literal_ids.clone();
        for name in &param_names {
            all_ids.extend(expand_artifact(&format!("{{{name}}}"), params));
        }
        let mut consent = BTreeSet::new();
        let mut downloads = Vec::new();
        for a in &all_ids {
            let Some(pin) = ix.pins.get(a) else { continue };
            if pin
                .value
                .get("requires_acceptance")
                .and_then(Value::as_bool)
                == Some(true)
                || pin.value.get("gated").and_then(Value::as_bool) == Some(true)
            {
                consent.insert("licence");
            }
            if pin.str("restricted").is_some_and(|r| r != "none") {
                consent.insert("restricted_licence");
            }
            if pin.is_download() {
                consent.insert("metered_network");
                downloads.push((a.clone(), pin.bytes()));
            }
        }
        // Literal downloads count once each; an enum parameter counts its largest value.
        let mut total: u64 = literal_ids
            .iter()
            .filter_map(|a| ix.pins.get(a))
            .filter(|p| p.is_download())
            .map(|p| p.bytes())
            .fold(0u64, u64::saturating_add);
        for name in &param_names {
            let m = expand_artifact(&format!("{{{name}}}"), params)
                .iter()
                .filter_map(|a| ix.pins.get(a))
                .filter(|p| p.is_download())
                .map(|p| p.bytes())
                .max()
                .unwrap_or(0);
            total = total.saturating_add(m);
        }
        if total > ix.large_download_bytes {
            consent.insert("large_download");
        }
        variants.push(VariantSafety {
            id,
            class,
            consent,
            downloads,
            download_bytes: total,
            reboots: variant_reboots(v),
        });
    }
    let class = variants.iter().map(|v| v.class).max().unwrap_or(Class(0));
    let consent = variants
        .iter()
        .flat_map(|v| v.consent.iter().copied())
        .collect();
    RecipeSafety {
        id: r.id().to_string(),
        class,
        consent,
        variants,
    }
}

/// How many steps of a variant's `steps` can make a run wait for a restart or a new sign-in, as
/// Fire counts them (spec F04, D-F04-78; K04, D-K04-8): a `reboot`; an `installer` with
/// `reboot_required` exit codes; a `kernel_module_option`, a `boot_param`, a `group_member`.
pub fn variant_reboots(variant: &Value) -> u64 {
    let waits = |st: &Value| match st.get("kind").and_then(Value::as_str) {
        Some("reboot") => true,
        Some("installer") => st
            .pointer("/exit_codes/reboot_required")
            .and_then(Value::as_array)
            .is_some_and(|codes| !codes.is_empty()),
        Some("os_setting") => matches!(
            st.get("setting").and_then(Value::as_str),
            Some("kernel_module_option" | "boot_param" | "group_member")
        ),
        _ => false,
    };
    variant
        .get("steps")
        .and_then(Value::as_array)
        .map_or(0, |steps| {
            steps.iter().filter(|st| waits(st)).count() as u64
        })
}

/// The formats of a pin an `installer` step runs that Fire undoes as packages (D-F04-80).
pub const PACKAGE_FILE_FORMATS: &[&str] = &["deb", "rpm"];

/// Whether an `installer` step of `variant`'s `steps` has no inverse Fire can apply (spec F04,
/// D-F04-80; K04, D-K04-8): the variant declares no `rollback` steps, the recipe's subject has no
/// `uninstall` recipe, and a pin the step may name is not a package file. A pin that is not found
/// is not a package file.
pub fn installer_has_no_inverse(r: &Recipe, variant: &Value, step: &Value, ix: &Index) -> bool {
    if step.get("kind").and_then(Value::as_str) != Some("installer") {
        return false;
    }
    if variant.get("rollback").is_some_and(Value::is_array) {
        return false;
    }
    let subject = r
        .doc
        .value
        .get("subject")
        .and_then(Value::as_str)
        .unwrap_or("");
    if ix.recipes.contains_key(&format!("{subject}/uninstall")) {
        return false;
    }
    let params = r.doc.value.get("params");
    step_artifact_refs(step)
        .iter()
        .flat_map(|raw| expand_artifact(raw, params))
        .any(|a| {
            !ix.pins
                .get(&a)
                .and_then(|p| p.str("format"))
                .is_some_and(|f| PACKAGE_FILE_FORMATS.contains(&f))
        })
}

/// The raw artifact references of a step (literal ids or `{param}`), unexpanded.
pub fn step_artifact_refs(step: &Value) -> Vec<String> {
    let kind = step.get("kind").and_then(Value::as_str).unwrap_or("");
    let fields: &[&str] = match kind {
        "fetch" | "unpack" | "installer" => &["artifact"],
        // `interpreter`: the pinned archive an environment is built on (KR-FREQ-5).
        "py_env" => &["lock", "tool", "interpreter"],
        "container" => &["image"],
        "pkg" => &["repo"],
        _ => &[],
    };
    let mut out: Vec<String> = fields
        .iter()
        .filter_map(|f| step.get(*f).and_then(Value::as_str).map(str::to_string))
        .collect();
    // The further archives an unpack takes into the same folder (Fire's R-K01-2), and the ones it
    // lays over what is there (KR-FREQ-1).
    if kind == "unpack" {
        for list in ["also", "over"] {
            out.extend(
                step.get(list)
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_string),
            );
        }
    }
    if kind == "http_check"
        && let Some(mp) = step
            .pointer("/request/multipart")
            .and_then(Value::as_object)
    {
        for v in mp.values() {
            if let Some(a) = v.get("artifact").and_then(Value::as_str) {
                out.push(a.to_string());
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::repo::{Doc, Kb};
    use crate::yaml::LineMap;
    use serde_json::json;

    #[test]
    fn class_names() {
        assert_eq!(Class(3).as_str(), "S3");
        assert_eq!(Class::parse("S4"), Some(Class(4)));
        assert!(Class(1) < Class(2));
    }

    /// The three places Fire's table was stricter (K04, D-K04-2), and their neighbours unchanged.
    #[test]
    fn class_table() {
        let kb = Kb {
            artifacts: vec![Doc {
                rel: "artifacts/x.yaml".into(),
                value: json!([
                    { "id": "an-image", "kind": "container-image" },
                    { "id": "an-archive", "kind": "engine-archive" }
                ]),
                lines: LineMap::default(),
            }],
            ..Kb::default()
        };
        let ix = Index::build(&kb);
        let params = json!({ "pick": { "type": "enum", "values": ["an-archive", "an-image"], "from": "plan" } });
        let class = |step: Value| step_class(&step, Some(&params), &ix).as_str();
        let setting = |name: &str| json!({ "kind": "os_setting", "setting": name, "key": "k" });
        assert_eq!(class(setting("power_plan")), "S3");
        assert_eq!(class(setting("linger")), "S3");
        assert_eq!(class(setting("user_env")), "S2");
        assert_eq!(class(setting("launchd_env")), "S2");
        assert_eq!(
            class(json!({ "kind": "fetch", "artifact": "an-image" })),
            "S2"
        );
        assert_eq!(
            class(json!({ "kind": "fetch", "artifact": "{pick}" })),
            "S2"
        );
        assert_eq!(
            class(json!({ "kind": "fetch", "artifact": "an-archive" })),
            "S1"
        );
        assert_eq!(
            class(json!({ "kind": "container", "image": "an-image", "run": { "remove": false } })),
            "S2"
        );
        assert_eq!(
            class(json!({ "kind": "container", "image": "an-image", "run": { "remove": true } })),
            "S1"
        );
        assert_eq!(
            class(json!({ "kind": "container", "image": "an-image", "run": {} })),
            "S1"
        );
    }

    #[test]
    fn restarts_a_variant_can_ask_for() {
        let variant = json!({ "steps": [
            { "kind": "reboot", "reason": "reason.x" },
            { "kind": "installer", "exit_codes": { "ok": [0], "reboot_required": [3010] } },
            { "kind": "installer", "exit_codes": { "ok": [0], "reboot_required": [] } },
            { "kind": "installer", "exit_codes": { "ok": [0] } },
            { "kind": "os_setting", "setting": "boot_param" },
            { "kind": "os_setting", "setting": "kernel_module_option" },
            { "kind": "os_setting", "setting": "group_member" },
            { "kind": "os_setting", "setting": "linger" },
            { "kind": "fetch" }
        ], "verify": [{ "kind": "reboot" }], "rollback": [{ "kind": "reboot" }] });
        assert_eq!(variant_reboots(&variant), 5);
    }
}
