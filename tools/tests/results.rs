//! `kb results`: shared and measured rows become measured priors (K09, D-K09-4 … D-K09-6).
//!
//! Every tree here is the valid base with `stats` added to its thresholds and rows written from the
//! base's own row, each a hardware configuration (a fingerprint) with a figure for the processor's
//! bandwidth fraction (`prior.example-ram.fraction`) or the card's achieved bandwidth
//! (`prior.example-card.achieved`).

mod common;

use std::path::{Path, PathBuf};

use common::*;
use kb::findings::{Findings, Severity};
use serde_json::{Value, json};

const ROWS: &str = "results/rows/example/2026-11.jsonl";
const STATS: &str = "stats: { bucket_min_rows: 5, outlier_mad: 3, min_rows_for_measured_prior: 8, estimator_version: 1, basis: proposal, note: \"Invented for the fixture.\" }\n";

/// The base's one row, as a value.
fn base_row() -> Value {
    let text = std::fs::read_to_string(
        fixtures()
            .join("valid")
            .join("base")
            .join("results/rows/example/2026-11.jsonl"),
    )
    .unwrap();
    serde_json::from_str(text.lines().next().unwrap()).unwrap()
}

/// A row of configuration `config` with `figure` as its bandwidth fraction, made on `day`.
fn row(n: usize, config: usize, figure: f64, day: &str) -> Value {
    let mut row = base_row();
    row["row_id"] = json!(format!("row-pool-{n:04}"));
    row["submitted"] = json!(day);
    row["hardware"]["fingerprint"] = json!(format!("{config:016x}"));
    row["coefficients"]["bandwidth_fraction"] = json!(figure);
    row
}

/// The base, with the policy, and `rows` as its row file.
fn tree(name: &str, rows: &[Value]) -> PathBuf {
    let tree = base_copy(name);
    let thresholds = tree.join("policy/thresholds.yaml");
    let mut text = std::fs::read_to_string(&thresholds).unwrap();
    text.push_str(STATS);
    std::fs::write(&thresholds, text).unwrap();
    let mut lines = String::new();
    for row in rows {
        lines.push_str(&serde_json::to_string(row).unwrap());
        lines.push('\n');
    }
    std::fs::write(tree.join(ROWS), lines).unwrap();
    tree
}

fn generated(tree: &Path) -> Value {
    let kb = kb::repo::load(tree, &mut Findings::default()).unwrap();
    kb::results::generate(&kb)
}

fn errors(tree: &Path) -> Vec<String> {
    kb::checks::validate(tree, &options(None, None))
        .unwrap()
        .findings
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| f.code.to_string())
        .collect()
}

/// The prior of `id` as `kb compile` ships it.
fn compiled_prior(tree: &Path, id: &str) -> Value {
    let out = temp_dir(&format!(
        "{}-out",
        tree.parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_string_lossy()
    ));
    let c = compile(tree, "edge", &out.join("out"), 7);
    let unpacked = kb::bundle::unpack(
        &std::fs::read(&c.bundle_path).unwrap(),
        kb::bundle::Limits::default(),
    )
    .unwrap();
    let results: Value = serde_json::from_slice(&unpacked["index/results.json"]).unwrap();
    results["priors"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == id)
        .unwrap()
        .clone()
}

/// Eight configurations at 0.30, 0.31, … 0.37.
fn eight() -> Vec<Value> {
    (0..8)
        .map(|i| row(i, i, 0.30 + 0.01 * i as f64, "2026-11-05"))
        .collect()
}

#[test]
fn below_the_minimum_a_group_is_pending_and_the_tables_row_stands() {
    let rows: Vec<Value> = (0..3).map(|i| row(i, i, 0.4, "2026-11-05")).collect();
    let tree = tree("results-pending", &rows);
    let doc = generated(&tree);
    assert_eq!(doc["measured"], json!([]));
    assert_eq!(
        doc["pending"],
        json!([{ "id": "prior.example-ram.fraction", "coefficient": "bandwidth_fraction",
                 "rows": 3, "rows_pooled": 3, "left_out": { "outliers": 0, "mismatched": 0 } }])
    );
    kb::results::write(&tree).unwrap();
    assert_eq!(errors(&tree), Vec::<String>::new());
    let prior = compiled_prior(&tree, "prior.example-ram.fraction");
    assert_eq!(prior["basis"], "proposal");
    assert_eq!(prior["rows"], 0);
}

#[test]
fn at_the_minimum_the_value_is_the_votes_median_and_the_range_their_percentiles() {
    let mut rows = eight();
    rows[7]["submitted"] = json!("2026-11-09");
    let tree = tree("results-measured", &rows);
    let written = kb::results::write(&tree).unwrap();
    assert_eq!((written.measured, written.pending), (1, 0));
    let doc = generated(&tree);
    let entry = &doc["measured"][0];
    assert_eq!(entry["id"], "prior.example-ram.fraction");
    // 0.30 … 0.37: the median is between 0.33 and 0.34; h = 7 × 0.1 = 0.7.
    assert_eq!(entry["value"], json!(0.335));
    assert_eq!(entry["low"], json!(0.307));
    assert_eq!(entry["high"], json!(0.363));
    assert_eq!(entry["spread"], "p10-p90");
    assert_eq!(entry["rows"], 8);
    assert_eq!(entry["derived"], "2026-11-09", "the newest day pooled");
    assert_eq!(errors(&tree), Vec::<String>::new());

    // Laid over its prior in place: the id, the group and the order stay.
    let prior = compiled_prior(&tree, "prior.example-ram.fraction");
    assert_eq!(prior["basis"], "measured");
    assert_eq!(prior["value"], json!(0.335));
    assert_eq!(prior["rows"], 8);
    assert_eq!(prior["pool"], "ram");
    assert_eq!(prior["of"], "memory.measured_bandwidth_gbps");
    assert!(prior.get("sources").is_none());
    assert!(
        prior["note"]
            .as_str()
            .unwrap()
            .starts_with("Measured: the median of 8")
    );
    let schema = kb::schemas::get();
    let table = json!({ "priors_version": 1, "priors": [prior], "sources": [{ "url": "https://example.org/x", "read": "2026-11-01" }], "reviewed": "2026-11-01" });
    assert!(
        schema
            .validate("result-priors.schema.json", &table)
            .is_empty(),
        "a measured prior passes the table's schema"
    );
}

#[test]
fn one_configuration_with_many_rows_is_one_vote() {
    let mut rows = eight();
    // A ninth configuration sharing twenty rows, all fast: one vote, at its median.
    for n in 0..20 {
        rows.push(row(100 + n, 99, 0.36, "2026-11-05"));
    }
    let tree = tree("results-one-vote", &rows);
    let doc = generated(&tree);
    let entry = &doc["measured"][0];
    assert_eq!(entry["rows"], 9);
    assert_eq!(entry["rows_pooled"], 28);
    assert_eq!(entry["value"], json!(0.34), "nine votes: the fifth");
}

#[test]
fn a_vote_far_above_and_one_far_below_are_left_out() {
    let mut rows: Vec<Value> = (0..10)
        .map(|i| row(i, i, 0.40 + 0.002 * i as f64, "2026-11-05"))
        .collect();
    rows.push(row(20, 20, 4.0, "2026-11-05"));
    rows.push(row(21, 21, 0.01, "2026-11-05"));
    let tree = tree("results-outliers", &rows);
    let doc = generated(&tree);
    let entry = &doc["measured"][0];
    assert_eq!(entry["rows"], 10);
    assert_eq!(entry["left_out"]["outliers"], 2);
    assert!(entry["high"].as_f64().unwrap() < 0.5);
    assert!(entry["low"].as_f64().unwrap() > 0.3);
}

#[test]
fn with_no_deviation_nothing_is_left_out() {
    let mut rows: Vec<Value> = (0..8).map(|i| row(i, i, 0.4, "2026-11-05")).collect();
    rows.push(row(8, 8, 0.9, "2026-11-05"));
    let tree = tree("results-no-deviation", &rows);
    let doc = generated(&tree);
    assert_eq!(doc["measured"][0]["left_out"]["outliers"], 0);
    assert_eq!(doc["measured"][0]["rows"], 9);
}

#[test]
fn rows_that_do_not_count_are_not_pooled() {
    let mut rows = Vec::new();
    // Another estimator's arithmetic.
    let mut r = row(0, 0, 0.4, "2026-11-05");
    r["coefficients"]["estimator_version"] = json!(2);
    rows.push(r);
    // Measured on battery, throttled, or with its profile's requirement broken.
    for (n, (key, value)) in [
        ("on_ac", json!(false)),
        ("thermal_throttle", json!(true)),
        ("require_held", json!(false)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut r = row(1 + n, 1 + n, 0.4, "2026-11-05");
        r["conditions"][key] = value;
        rows.push(r);
    }
    // A public row.
    let mut r = row(5, 5, 0.4, "2026-11-05");
    r["source"] = json!("public");
    r["source_url"] = json!("https://example.org/table");
    rows.push(r);
    // Naming the processor's prior from a card's pool: Fire's own choice, refused and counted.
    let mut r = row(6, 6, 0.4, "2026-11-05");
    r["coefficients"]["pool"] = json!("vram");
    rows.push(r);
    // Naming the card's prior from another backend.
    let mut r = row(7, 7, 0.4, "2026-11-05");
    r["coefficients"]["pool"] = json!("vram");
    r["coefficients"]["achieved_gbps"] = json!(300.0);
    r["coefficients"]["priors"] = json!({ "achieved_gbps": "prior.example-card.achieved" });
    rows.push(r);
    // Naming a prior of another coefficient, and one the table does not hold.
    let mut r = row(8, 8, 0.4, "2026-11-05");
    r["coefficients"]["priors"] = json!({ "bandwidth_fraction": "prior.example-card.pp" });
    rows.push(r);
    let mut r = row(9, 9, 0.4, "2026-11-05");
    r["coefficients"]["priors"] = json!({ "bandwidth_fraction": "prior.nobody" });
    rows.push(r);

    let tree = tree("results-not-pooled", &rows);
    let doc = generated(&tree);
    assert_eq!(doc["measured"], json!([]));
    assert_eq!(
        doc["pending"],
        json!([
            { "id": "prior.example-card.achieved", "coefficient": "achieved_gbps", "rows": 0,
              "rows_pooled": 0, "left_out": { "outliers": 0, "mismatched": 1 } },
            { "id": "prior.example-ram.fraction", "coefficient": "bandwidth_fraction", "rows": 0,
              "rows_pooled": 0, "left_out": { "outliers": 0, "mismatched": 1 } }
        ])
    );
}

#[test]
fn the_same_rows_give_the_same_file_byte_for_byte() {
    let tree = tree("results-deterministic", &eight());
    let path = kb::results::write(&tree).unwrap().path;
    let first = std::fs::read(&path).unwrap();
    kb::results::write(&tree).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), first);
    // And so a checkout whose rows are the same in another order.
    let mut reversed = eight();
    reversed.reverse();
    let other = self::tree("results-deterministic-reversed", &reversed);
    let path = kb::results::write(&other).unwrap().path;
    assert_eq!(std::fs::read(&path).unwrap(), first);
}

#[test]
fn a_file_that_is_not_what_the_generator_writes_is_refused() {
    let tree = tree("results-stale", &eight());
    // Missing while the rows give a measured prior.
    assert!(errors(&tree).contains(&"C05_RESULTS_STALE".to_string()));
    kb::results::write(&tree).unwrap();
    assert_eq!(errors(&tree), Vec::<String>::new());

    // A row added and the generator not run again.
    let mut rows = eight();
    rows.push(row(50, 50, 0.5, "2026-11-06"));
    let mut text = String::new();
    for r in &rows {
        text.push_str(&serde_json::to_string(r).unwrap());
        text.push('\n');
    }
    std::fs::write(tree.join(ROWS), text).unwrap();
    assert!(errors(&tree).contains(&"C05_RESULTS_STALE".to_string()));
    kb::results::write(&tree).unwrap();
    assert_eq!(errors(&tree), Vec::<String>::new());

    // Edited by hand.
    let measured = tree.join("results/measured.json");
    let mut doc: Value =
        serde_json::from_str(&std::fs::read_to_string(&measured).unwrap()).unwrap();
    doc["measured"][0]["value"] = json!(0.9);
    std::fs::write(&measured, kb::results::render(&doc)).unwrap();
    assert!(errors(&tree).contains(&"C05_RESULTS_STALE".to_string()));

    // Naming a prior the table does not hold.
    kb::results::write(&tree).unwrap();
    let text = std::fs::read_to_string(&measured).unwrap();
    std::fs::write(
        &measured,
        text.replacen("prior.example-ram.fraction", "prior.example-gone", 1),
    )
    .unwrap();
    let found = errors(&tree);
    assert!(
        found.contains(&"C05_MEASURED_UNKNOWN_PRIOR".to_string()),
        "{found:?}"
    );
}

#[test]
fn the_table_never_says_measured_by_hand() {
    let tree = base_copy("results-by-hand");
    let priors = tree.join("results/priors.yaml");
    let text = std::fs::read_to_string(&priors).unwrap();
    let edited = text.replacen(
        "    rows: 0\n    basis: proposal\n    note: Nothing measured; an invented fallback.\n",
        "    low: 0.4\n    high: 0.6\n    spread: p10-p90\n    rows: 9\n    basis: measured\n    derived: 2026-11-01\n",
        1,
    );
    assert_ne!(edited, text);
    std::fs::write(&priors, edited).unwrap();
    let found = errors(&tree);
    assert!(
        found.contains(&"C01_PRIOR_MEASURED_BY_HAND".to_string()),
        "{found:?}"
    );
}

#[test]
fn without_a_policy_nothing_is_pooled_and_no_file_is_needed() {
    let tree = base_copy("results-no-policy");
    let doc = generated(&tree);
    assert!(kb::results::is_empty(&doc));
    assert!(doc.get("estimator_version").is_none());
    assert_eq!(errors(&tree), Vec::<String>::new());
}
