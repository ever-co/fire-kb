//! Published figures (spec K20): one line per set-up another project measured. What a line must
//! hold, where it stands, the credit it needs, and that nothing else reads it.
//!
//! Every project, device and figure here is invented.

mod common;

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use common::*;

const FILE: &str = "results/published/nvidia/2026-11.jsonl";
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const CREDITS: &str = "# Credits\n\n## example/one-box\n\n- Licence: MIT, Copyright 2026 Example Author\n- Taken: invented speeds (`results/published/nvidia/`)\n- Read: 0123456 on 2026-11-20\n";

fn line() -> Value {
    json!({
        "schema": "ever-fire/published@1",
        "id": "pub.example-model.example-box.1",
        "source_url": format!("https://github.com/example/one-box/blob/{COMMIT}/README.md#speed"),
        "licence": "MIT",
        "read": "2026-11-20",
        "measured": "2026-10-20",
        "hardware": { "vendor": "nvidia", "device": "Example Box", "machines": 1, "devices": 1, "memory_gib": 128 },
        "engine": { "id": "engine.example", "version": "1.2.3", "patched": false },
        "model": { "name": "Example Model 30B", "repo": "example/model-30b", "quant": "FP8" },
        "settings": { "context": 262144, "streams_max": 4, "kv": "fp8" },
        "drafting": { "method": "dflash2", "drafter": "example/model-30b-drafter", "commercial": true },
        "memory": { "kv_bytes_per_token": 15176.0, "kv_tokens": 400000 },
        "figures": [
            { "test": "generate", "streams": 1, "tps": 80.0, "ttft_ms": 120.0, "text": "prose", "sampling": "sampled" },
            { "test": "generate", "streams": 4, "tps": 200.0, "tps_per_stream": 50.4, "text": "code", "sampling": "greedy" },
            { "test": "prompt", "streams": 1, "prompt_tokens": 4096, "tps": 6000.0 }
        ],
        "method": "Median of five runs."
    })
}

fn tree_with(name: &str, lines: &[Value]) -> PathBuf {
    let tree = base_copy(name);
    std::fs::write(tree.join("CREDITS.md"), CREDITS).unwrap();
    write_lines(&tree, FILE, lines);
    tree
}

fn write_lines(tree: &Path, rel: &str, lines: &[Value]) {
    let path = tree.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
    std::fs::write(path, text).unwrap();
}

fn validate(tree: &Path) -> kb::checks::Report {
    kb::checks::validate(tree, &options(None, None)).unwrap()
}

/// The codes of the findings about published figures, in order.
fn codes(tree: &Path) -> Vec<String> {
    validate(tree)
        .findings
        .iter()
        .filter(|f| f.file.starts_with("results/published/"))
        .map(|f| f.code.to_string())
        .collect()
}

/// The codes given for the sound line with one member changed; `Value::Null` takes it out.
fn changed(name: &str, pointer: &str, value: Value) -> Vec<String> {
    let mut l = line();
    let (parent, key) = pointer.rsplit_once('/').unwrap();
    let holder = match l.pointer_mut(parent) {
        Some(Value::Object(map)) => map,
        _ => panic!("{parent} is not an object"),
    };
    match value {
        Value::Null => holder.remove(key),
        v => holder.insert(key.to_string(), v),
    };
    codes(&tree_with(name, &[l]))
}

#[test]
fn a_sound_line_is_accepted_and_counted() {
    let tree = tree_with("published-sound", &[line()]);
    let report = validate(&tree);
    assert_eq!(codes(&tree), Vec::<String>::new());
    assert_eq!(report.counts["published"], 1);
    // It is not a result row, and nothing pools it.
    let before = validate(&base_copy("published-none"));
    assert_eq!(report.counts["rows"], before.counts["rows"]);
}

#[test]
fn a_line_states_what_was_drafted_and_what_was_written() {
    let schema = vec!["C01_DATA_SCHEMA".to_string()];
    assert_eq!(changed("published-a", "/drafting", Value::Null), schema);
    assert_eq!(
        changed("published-b", "/figures/0/text", Value::Null),
        schema
    );
    assert_eq!(
        changed("published-c", "/figures/0/sampling", Value::Null),
        schema
    );
    assert_eq!(
        changed("published-d", "/figures/2/prompt_tokens", Value::Null),
        schema
    );
    assert_eq!(
        changed("published-e", "/licence", json!("AGPL-3.0-only")),
        schema
    );
    assert_eq!(changed("published-f", "/surprise", json!(1)), schema);
}

#[test]
fn a_drafter_is_named_or_its_absence_explained() {
    let code = vec!["C01_PUBLISHED_DRAFTING".to_string()];
    let none = json!({ "method": "none", "tokens": 3 });
    assert_eq!(changed("published-g", "/drafting", none), code);
    let unnamed = json!({ "method": "dspark" });
    assert_eq!(changed("published-h", "/drafting", unnamed.clone()), code);
    let mut l = line();
    l["drafting"] = unnamed;
    l["note"] = json!("The source does not name the drafter.");
    assert!(codes(&tree_with("published-i", &[l])).is_empty());
    // A small model of the ordinary kind can draft too.
    let small = json!({ "method": "draft-model" });
    assert_eq!(changed("published-small", "/drafting", small), code);
    let named = json!({ "method": "draft-model", "drafter": "example/model-1b" });
    assert!(changed("published-small-named", "/drafting", named).is_empty());
    // A head inside the model's own weights has no repository to name.
    assert!(changed("published-j", "/drafting", json!({ "method": "mtp" })).is_empty());
}

#[test]
fn figures_that_contradict_each_other_are_refused() {
    let code = vec!["C01_PUBLISHED_FIGURE".to_string()];
    assert_eq!(
        changed("published-k", "/figures/1/tps_per_stream", json!(210.0)),
        code
    );
    // The top of a range is the total too.
    let ranged = json!([{ "test": "generate", "streams": 4, "tps_low": 40.0, "tps_high": 50.0, "tps_per_stream": 500.0, "text": "code", "sampling": "greedy" }]);
    assert_eq!(changed("published-k-range", "/figures", ranged), code);
    // A total over the whole time, prompts included, can be below what one stream writes after
    // its first token, and the line says so.
    let mut l = line();
    l["figures"][0]["tps_per_stream"] = json!(110.0);
    assert_eq!(codes(&tree_with("published-k-wait", &[l.clone()])), code);
    l["note"] = json!("The total counts the wait for the first token.");
    assert!(codes(&tree_with("published-k-note", &[l])).is_empty());
    let range = json!([{ "test": "generate", "streams": 1, "tps_low": 47.0, "tps_high": 44.0, "text": "structured", "sampling": "unstated" }]);
    assert_eq!(changed("published-l", "/figures", range), code);
    // More streams than the engine serves wait in a queue, and the line says so.
    assert_eq!(
        changed("published-m", "/settings/streams_max", json!(3)),
        code
    );
    // JSON may write a whole number with a decimal point.
    assert_eq!(
        changed("published-m-point", "/settings/streams_max", json!(3.0)),
        code
    );
    assert_eq!(
        changed("published-m-streams", "/figures/1/streams", json!(5.0)),
        code
    );
    let mut l = line();
    l["settings"]["streams_max"] = json!(3);
    l["note"] = json!("The fourth stream waited.");
    assert!(codes(&tree_with("published-n", &[l])).is_empty());
}

#[test]
fn a_line_needs_a_commit_and_a_credit() {
    let code = vec!["C11_PUBLISHED_SOURCE".to_string()];
    let moving = "https://github.com/example/one-box/blob/main/README.md";
    assert_eq!(changed("published-o", "/source_url", json!(moving)), code);
    let climbing = format!(
        "https://github.com/example/one-box/blob/{COMMIT}/../../../other-box/blob/main/README.md"
    );
    let encoded = climbing.replace("..", "%2e%2e");
    let whole = format!("https://github.com/example/one-box/blob/{COMMIT}");
    let empty = format!("https://github.com/example/one-box/blob/{COMMIT}/#speed");
    for (i, url) in [climbing, encoded, whole, empty].iter().enumerate() {
        let name = format!("published-address-{i}");
        assert_eq!(changed(&name, "/source_url", json!(url)), code, "{url}");
    }
    let uncredited = format!("https://github.com/example/other-box/blob/{COMMIT}/README.md");
    assert_eq!(
        changed("published-p", "/source_url", json!(uncredited)),
        code
    );
    assert_eq!(
        changed("published-q", "/licence", json!("Apache-2.0")),
        code
    );
}

/// CC BY 4.0 is taken for figures (D-K19-6); its variants that bind more are not.
#[test]
fn figures_under_cc_by_are_taken_and_its_stricter_variants_are_not() {
    for (licence, expected) in [
        ("CC-BY-4.0", vec![]),
        ("CC-BY-SA-4.0", vec!["C01_DATA_SCHEMA".to_string()]),
        ("CC-BY-NC-4.0", vec!["C01_DATA_SCHEMA".to_string()]),
        ("CC-BY-ND-4.0", vec!["C01_DATA_SCHEMA".to_string()]),
    ] {
        let mut l = line();
        l["licence"] = json!(licence);
        let name = format!("published-{}", licence.to_lowercase());
        let tree = tree_with(&name, &[l]);
        let credits = CREDITS.replace("Licence: MIT", &format!("Licence: {licence}"));
        std::fs::write(tree.join("CREDITS.md"), credits).unwrap();
        assert_eq!(codes(&tree), expected, "{licence}");
    }
}

#[test]
fn a_source_is_credited_once_and_under_one_licence() {
    let code = vec!["C11_PUBLISHED_SOURCE".to_string()];
    let another = "## example/one-box\n\n- Licence: AGPL-3.0, Copyright 2026 Example Author\n";
    let twice = format!("{CREDITS}\n{another}");
    let both = CREDITS.replace("- Taken:", "- Licence: AGPL-3.0\n- Taken:");
    for (i, credits) in [twice, both].iter().enumerate() {
        let tree = tree_with(&format!("published-credit-{i}"), &[line()]);
        std::fs::write(tree.join("CREDITS.md"), credits).unwrap();
        assert_eq!(codes(&tree), code, "{credits}");
    }
}

#[test]
fn a_line_stands_in_its_vendors_file_of_the_month_it_was_read() {
    let path = vec!["C05_ID_PATH_MISMATCH".to_string()];
    assert_eq!(
        changed("published-r", "/hardware/vendor", json!("amd")),
        path
    );
    assert_eq!(changed("published-s", "/read", json!("2026-10-31")), path);
    let dates = vec!["C01_PUBLISHED_DATES".to_string()];
    assert_eq!(
        changed("published-t", "/measured", json!("2026-11-21")),
        dates
    );
    // The fixtures' day is 2026-11-21.
    let future = vec!["C07_FUTURE_DATE".to_string()];
    assert_eq!(
        changed("published-future", "/read", json!("2026-11-22")),
        future
    );
    let twice = tree_with("published-u", &[line(), line()]);
    assert_eq!(codes(&twice), vec!["C05_DUPLICATE_ID".to_string()]);
}

#[test]
fn memory_alone_is_worth_a_line() {
    let mut l = line();
    l["figures"] = json!([]);
    assert!(codes(&tree_with("published-v", &[l.clone()])).is_empty());
    l.as_object_mut().unwrap().remove("memory");
    let schema = vec!["C01_DATA_SCHEMA".to_string()];
    assert_eq!(codes(&tree_with("published-w", &[l])), schema);
}

#[test]
fn the_measured_priors_are_the_same_with_and_without_them() {
    let summary = |tree: PathBuf| {
        kb::results::write(&tree).unwrap();
        std::fs::read_to_string(tree.join("results/measured.json")).unwrap()
    };
    let with = summary(tree_with("published-z", &[line()]));
    let without = summary(tree_with("published-z-none", &[]));
    assert_eq!(with, without);
}

#[test]
fn a_bundle_is_the_same_with_and_without_them() {
    let bundle = |tree: PathBuf, out: &str| {
        let compiled = kb::compile::compile(&kb::compile::Options {
            root: tree,
            channel: "edge".into(),
            out: temp_dir(out),
            release: Some(1),
            commit: Some(COMMIT.to_string()),
            source_date_epoch: Some(1_793_534_400),
            repo: None,
            min_fire_version: None,
            test: false,
            validate: options(None, None),
        });
        match compiled {
            Ok(c) => std::fs::read(c.bundle_path).unwrap(),
            Err(kb::compile::Error::Invalid(r)) => panic!("{}", r.to_text()),
            Err(kb::compile::Error::Other(e)) => panic!("{e}"),
        }
    };
    let with = bundle(tree_with("published-x", &[line()]), "published-x-out");
    let without = bundle(tree_with("published-y", &[]), "published-y-out");
    assert!(with == without, "a published figure reached the bundle");
}
