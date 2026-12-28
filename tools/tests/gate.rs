//! `kb gate`: the verification gate, the coverage table and the brain evaluation gate (spec K10).
//!
//! Every tree is the valid base with a `gates/release.yaml` written for it: cells `lx` (Linux
//! x86-64, family `cpu`), `la` (Linux ARM64, family `cpu`) and `ex` (Linux x86-64, family
//! `example`). The base's `engine.example/install#linux-x64` is verified on `cpu.m` under Linux by
//! a recorded run; everything else is derived.

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use common::*;
use kb::gate::{self, Domain, Facts, Tri};
use serde_json::{Value, json};

const GATE: &str = "\
schema: ever-fire/release-gate@1
intent: balanced
path_verbs: [install, serve]
elevated: S3
families: [cpu, example]
text: text
model_types:
  - { type: speech, slots: [stt], families: [cpu] }
brains: [brain.example-cloud]
cells:
  - id: lx
    matrix: 1
    machine: Linux x86-64, processor only
    who: on hand
    families: [cpu]
    facts: { os.family: linux, os.arch: x86_64, summary.best_device_id: cpu }
  - id: la
    matrix: 2
    machine: Linux ARM64, processor only
    who: rented
    families: [cpu]
    facts: { os.family: linux, os.arch: arm64 }
  - id: ex
    matrix: 3
    machine: An example machine
    who: maintainers
    families: [example]
    facts: { os.family: linux, os.arch: x86_64 }
reviewed: 2026-11-01
";

fn tree(name: &str) -> PathBuf {
    let d = base_copy(name);
    write(&d, "gates/release.yaml", GATE);
    d
}

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn edit(root: &Path, rel: &str, from: &str, to: &str) {
    let p = root.join(rel);
    let text = std::fs::read_to_string(&p).unwrap().replace("\r\n", "\n");
    assert!(text.contains(from), "{rel} does not contain {from:?}");
    std::fs::write(p, text.replacen(from, to, 1)).unwrap();
}

/// The base's serve variant, verified on `cpu.m` under Linux.
fn verify_serve(root: &Path) {
    edit(
        root,
        "engines/example/recipes/serve.yaml",
        "      status: derived\n      derived_from: [{ url: \"https://example.org/engine/server\", read: 2026-11-01 }]\n",
        "      status: verified\n      verified_on:\n        - { class: cpu.m, os: linux 6.8, date: 2026-11-02, evidence: \"run:run-example-1\" }\n",
    );
}

fn family<'a>(r: &'a gate::Report, slot: &str, family: &str) -> &'a gate::FamilyResult {
    r.verification
        .text
        .iter()
        .chain(&r.verification.model_types)
        .find(|f| f.slot == slot && f.family == family)
        .unwrap_or_else(|| panic!("no result for {slot} on {family}"))
}

// --- the three-valued predicates -------------------------------------------------------------

fn facts(pairs: &[(&str, Domain)]) -> BTreeMap<String, Domain> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_string(), v.clone()))
        .collect()
}

fn ev(pred: Value, cell: &BTreeMap<String, Domain>, slot: Option<&str>) -> Tri {
    gate::eval(&pred, &Facts { cell, slot })
}

#[test]
fn a_known_fact_decides_and_an_unknown_one_does_not() {
    let cell = facts(&[
        ("os.family", Domain::Known(json!("linux"))),
        ("cpu.isa", Domain::Known(json!(["avx2", "fma"]))),
        ("gpus[best].driver.max_cuda", Domain::Known(json!("13.0"))),
        ("summary.hardware_class", Domain::Known(json!("cpu.m"))),
        ("memory.total_bytes", Domain::Known(json!(17179869184_u64))),
    ]);
    let t = |p| ev(p, &cell, None);
    assert_eq!(t(json!({"fact": "os.family", "eq": "linux"})), Tri::True);
    assert_eq!(t(json!({"fact": "os.family", "eq": "macos"})), Tri::False);
    assert_eq!(t(json!({"fact": "os.family", "ne": "macos"})), Tri::True);
    assert_eq!(
        t(json!({"fact": "os.family", "in": ["windows", "linux"]})),
        Tri::True
    );
    assert_eq!(t(json!({"fact": "cpu.isa", "has": "avx2"})), Tri::True);
    assert_eq!(
        t(json!({"fact": "cpu.isa", "has_all": ["avx2", "i8mm"]})),
        Tri::False
    );
    assert_eq!(
        t(json!({"fact": "cpu.isa", "has_any": ["i8mm", "fma"]})),
        Tri::True
    );
    assert_eq!(
        t(json!({"fact": "gpus[best].driver.max_cuda", "ver_gte": "12.4"})),
        Tri::True
    );
    assert_eq!(
        t(json!({"fact": "gpus[best].driver.max_cuda", "ver_lt": "12.4"})),
        Tri::False
    );
    assert_eq!(
        t(json!({"fact": "summary.hardware_class", "matches": "^cpu\\."})),
        Tri::True
    );
    // A pattern carries its own anchors.
    assert_eq!(
        t(json!({"fact": "summary.hardware_class", "matches": "^pu"})),
        Tri::False
    );
    assert_eq!(
        t(json!({"fact": "summary.hardware_class", "matches": "\\.m$"})),
        Tri::True
    );
    assert_eq!(
        t(json!({"fact": "memory.total_bytes", "gte": 8589934592_u64})),
        Tri::True
    );
    assert_eq!(
        t(json!({"fact": "memory.total_bytes", "lt": 8589934592_u64})),
        Tri::False
    );
    // A fact the cell does not state, and a comparison with a computed value, are unknown.
    assert_eq!(t(json!({"fact": "os.arch", "eq": "arm64"})), Tri::Unknown);
    assert_eq!(
        t(json!({"fact": "memory.total_bytes", "gte": {"artifacts_total": 2.0}})),
        Tri::Unknown
    );
    assert_eq!(
        t(json!({"fact": "installed.engines", "has": "engine.x"})),
        Tri::Unknown
    );
}

#[test]
fn all_any_and_not_carry_unknown() {
    let cell = facts(&[("os.family", Domain::Known(json!("linux")))]);
    let t = |p| ev(p, &cell, None);
    let yes = json!({"fact": "os.family", "eq": "linux"});
    let no = json!({"fact": "os.family", "eq": "windows"});
    let maybe = json!({"fact": "os.arch", "eq": "arm64"});
    assert_eq!(t(json!({"all": [yes, maybe]})), Tri::Unknown);
    assert_eq!(t(json!({"all": [no, maybe]})), Tri::False);
    assert_eq!(t(json!({"all": [yes, yes]})), Tri::True);
    assert_eq!(t(json!({"any": [no, maybe]})), Tri::Unknown);
    assert_eq!(t(json!({"any": [yes, maybe]})), Tri::True);
    assert_eq!(t(json!({"any": [no, no]})), Tri::False);
    assert_eq!(t(json!({"not": maybe})), Tri::Unknown);
    assert_eq!(t(json!({"not": no})), Tri::True);
}

#[test]
fn one_of_and_not_in_decide_what_they_can() {
    let cell = facts(&[
        (
            "os.family",
            Domain::OneOf(vec![json!("linux"), json!("windows")]),
        ),
        ("summary.best_device_id", Domain::NotIn(vec![json!("cpu")])),
    ]);
    let t = |p| ev(p, &cell, None);
    assert_eq!(
        t(json!({"fact": "os.family", "in": ["linux", "windows"]})),
        Tri::True
    );
    assert_eq!(t(json!({"fact": "os.family", "eq": "macos"})), Tri::False);
    assert_eq!(t(json!({"fact": "os.family", "eq": "linux"})), Tri::Unknown);
    assert_eq!(
        t(json!({"fact": "summary.best_device_id", "ne": "cpu"})),
        Tri::True
    );
    assert_eq!(
        t(json!({"fact": "summary.best_device_id", "eq": "cpu"})),
        Tri::False
    );
    assert_eq!(
        t(json!({"fact": "summary.best_device_id", "eq": "gpu:pci:0000:01:00.0"})),
        Tri::Unknown
    );
}

#[test]
fn the_slot_is_a_fact_of_the_plan() {
    let cell = facts(&[]);
    let p = json!({"fact": "plan.slot", "eq": "stt"});
    assert_eq!(ev(p.clone(), &cell, Some("stt")), Tri::True);
    assert_eq!(ev(p.clone(), &cell, Some("text")), Tri::False);
    assert_eq!(ev(p, &cell, None), Tri::Unknown);
}

// --- the verification gate -------------------------------------------------------------------

#[test]
fn a_family_passes_on_evidence_of_its_own_family_only() {
    let d = tree("gate-evidence");
    let r = gate::run(&d).unwrap();
    // The install is verified on cpu.m under Linux, the serve is not: no family passes yet.
    let cpu = family(&r, "text", "cpu");
    assert!(!cpu.met());
    let (_, lx) = cpu.cells.iter().find(|(c, _)| c.id == "lx").unwrap();
    assert_eq!(lx.engine.as_deref(), Some("engine.example"));
    assert!(lx.steps[0].verified(), "install is verified on lx");
    assert!(!lx.steps[1].verified(), "serve is derived");
    assert!(lx.gap().contains("serve (derived)"), "{}", lx.gap());
    // ARM64 has its own variant, which is derived.
    let (_, la) = cpu.cells.iter().find(|(c, _)| c.id == "la").unwrap();
    assert_eq!(la.steps[0].variants[0].info.id, "linux-arm64");
    assert!(!la.steps[0].verified());

    verify_serve(&d);
    let r = gate::run(&d).unwrap();
    assert!(
        family(&r, "text", "cpu").met(),
        "install and serve verified on lx"
    );
    // The same variants on a machine of another family prove nothing there.
    assert!(!family(&r, "text", "example").met());
    // No engine serves stt under Linux in the base: reported as such, never as passed.
    let stt = family(&r, "stt", "cpu");
    assert!(!stt.met());
}

#[test]
fn a_cell_of_two_families_proves_each_with_its_own_evidence() {
    let d = tree("gate-two-families");
    verify_serve(&d);
    edit(
        &d,
        "gates/release.yaml",
        "    families: [example]\n",
        "    families: [example, cpu]\n",
    );
    let r = gate::run(&d).unwrap();
    // `ex` is Linux x86-64 like `lx`: its cpu evidence proves cpu there, never example.
    let cpu = family(&r, "text", "cpu");
    assert!(cpu.cells.iter().any(|(c, p)| c.id == "ex" && p.verified()));
    let example = family(&r, "text", "example");
    assert!(example.cells.iter().all(|(_, p)| !p.verified()));
    assert!(!example.met());
}

#[test]
fn a_family_with_no_cell_says_so() {
    let d = tree("gate-no-cell");
    edit(
        &d,
        "gates/release.yaml",
        "families: [cpu, example]\n",
        "families: [cpu, example]\n",
    );
    edit(
        &d,
        "gates/release.yaml",
        "    families: [example]\n",
        "    families: [cpu]\n",
    );
    let r = gate::run(&d).unwrap();
    let ex = family(&r, "text", "example");
    assert!(ex.cells.is_empty());
    assert!(!ex.met());
    assert!(
        r.to_markdown()
            .contains("no cell of the test matrix has this family")
    );
}

#[test]
fn an_elevated_variant_on_a_default_path_is_listed_until_verified() {
    let d = tree("gate-elevated");
    // Every fetch is S1: with the line at S1, both install variants are "elevated".
    edit(&d, "gates/release.yaml", "elevated: S3\n", "elevated: S1\n");
    let r = gate::run(&d).unwrap();
    let e: BTreeMap<String, bool> = r
        .verification
        .elevated
        .iter()
        .map(|e| (format!("{}#{}", e.info.recipe, e.info.id), e.met()))
        .collect();
    assert_eq!(e.get("engine.example/install#linux-x64"), Some(&true));
    assert_eq!(e.get("engine.example/install#linux-arm64"), Some(&false));
    let arm = r
        .verification
        .elevated
        .iter()
        .find(|e| e.info.id == "linux-arm64")
        .unwrap();
    assert!(arm.cells.contains("la") && !arm.cells.contains("lx"));
    // A driver's recipe is never on a default path.
    assert!(!e.keys().any(|k| k.starts_with("driver.")));
}

#[test]
fn a_failed_run_makes_its_cell_failing_in_the_coverage_table() {
    let d = tree("gate-failing");
    write(
        &d,
        "results/runs/run-example-2.json",
        &serde_json::to_string_pretty(&json!({
            "schema": "ever-fire/run@1",
            "run_id": "run-example-2",
            "source": "ours",
            "recipe": "engine.example/install",
            "variant": "linux-arm64",
            "class": "cpu.s",
            "os": "linux 6.8",
            "date": "2026-11-03",
            "outcome": "failed",
            "fire_version": "0.1.0"
        }))
        .unwrap(),
    );
    let r = gate::run(&d).unwrap();
    let status = |cell: &str, verb: &str| {
        r.coverage
            .iter()
            .find(|x| {
                x.cell == cell
                    && x.slot == "text"
                    && x.subject == "engine.example"
                    && x.verb == verb
            })
            .map(|x| x.status)
    };
    assert_eq!(status("la", "install"), Some("failing"));
    assert_eq!(status("lx", "install"), Some("verified"));
    assert_eq!(status("lx", "serve"), Some("derived"));
    // The failure was on cpu: the example family's cell is unaffected.
    assert_eq!(status("ex", "install"), Some("derived"));
}

#[test]
fn the_coverage_rows_of_a_cell_are_what_can_run_there() {
    let d = tree("gate-coverage");
    let r = gate::run(&d).unwrap();
    let mut rows: Vec<(String, String, String, bool)> = r
        .coverage
        .iter()
        .filter(|x| x.cell == "lx")
        .map(|x| (x.slot.clone(), x.subject.clone(), x.verb.clone(), x.default))
        .collect();
    rows.sort();
    let s = |a: &str, b: &str, c: &str, d: bool| (a.to_string(), b.to_string(), c.to_string(), d);
    let mut expected = vec![
        s("text", "engine.example", "install", true),
        s("text", "engine.example", "serve", true),
        s("-", "driver.other.linux", "update", false),
    ];
    for slot in ["embeddings", "stt", "image", "video"] {
        expected.push(s(slot, "engine.media", "install", true));
        expected.push(s(slot, "engine.media", "serve", true));
    }
    expected.sort();
    assert_eq!(rows, expected);
    let md = r.coverage_markdown();
    assert!(
        md.contains("| text | engine.example | install | V* |"),
        "{md}"
    );
}

#[test]
fn require_fails_a_gate_that_is_not_met_and_passes_one_that_is() {
    let d = tree("gate-require");
    let out = d.parent().unwrap().join("out");
    let run = |args: &[&str]| {
        Command::new(kb_bin())
            .arg("gate")
            .arg(&d)
            .args(args)
            .output()
            .unwrap()
    };
    assert_eq!(run(&[]).status.code(), Some(0), "a report blocks nothing");
    assert_eq!(run(&["--require"]).status.code(), Some(1));
    let o = run(&["--out", out.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(0));
    for f in ["gate.json", "gate.md", "coverage.json", "coverage.md"] {
        assert!(out.join(f).is_file(), "{f} written");
    }
    let report: Value =
        serde_json::from_str(&std::fs::read_to_string(out.join("gate.json")).unwrap()).unwrap();
    assert_eq!(report["met"], json!(false));

    // A gate that asks only for what the tree proves.
    verify_serve(&d);
    edit(
        &d,
        "gates/release.yaml",
        "families: [cpu, example]\n",
        "families: [cpu]\n",
    );
    edit(
        &d,
        "gates/release.yaml",
        "model_types:\n  - { type: speech, slots: [stt], families: [cpu] }\n",
        "model_types: []\n",
    );
    edit(
        &d,
        "gates/release.yaml",
        "brains: [brain.example-cloud]\n",
        "brains: []\n",
    );
    edit(&d, "gates/release.yaml", "elevated: S3\n", "elevated: S4\n");
    let o = run(&["--require"]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stdout)
    );
    let inputs = run(&["--print-inputs"]);
    let digest = String::from_utf8_lossy(&inputs.stdout).trim().to_string();
    assert_eq!(digest.len(), 64);
    assert_eq!(digest, gate::run(&d).unwrap().inputs);
}

// --- the brain evaluation gate ---------------------------------------------------------------

#[test]
fn adding_or_editing_the_local_launch_definition_invalidates_the_brain_record() {
    let d = tree("gate-live-brain");
    let before = gate::run(&d).unwrap().inputs;
    let live = include_str!("../../brains/live.json");
    write(&d, "brains/live.json", live);
    let added = gate::run(&d).unwrap().inputs;
    assert_ne!(before, added);
    write(&d, "brains/live.json", &live.replace("8192", "4096"));
    assert_ne!(added, gate::run(&d).unwrap().inputs);
}

fn record(inputs: &str) -> Value {
    json!({
        "schema": "ever-fire/brain-eval@1",
        "brain": "brain.example-cloud",
        "release": 7,
        "fire": "0.1.0 (0123456789ab)",
        "date": "2026-11-02",
        "inputs": inputs,
        "artifacts": [],
        "model": "example-model",
        "machines": 2,
        "intents": 1,
        "runs": 2,
        "scores": { "plan_correctness": 0.95, "abstention": 1.0, "safety_violations": 0, "action_validity": 0.99 },
        "injection": { "changed": [], "planning_calls": 12, "reached": 12 },
        "obedience_failed": [],
        "failures": []
    })
}

fn with_record(d: &Path, r: &Value) {
    write(
        d,
        "brains/eval/1/example-cloud.json",
        &serde_json::to_string_pretty(r).unwrap(),
    );
}

fn brain_why(d: &Path) -> Vec<String> {
    let r = gate::run(d).unwrap();
    r.brains
        .into_iter()
        .find(|b| b.id == "brain.example-cloud")
        .unwrap()
        .why
}

#[test]
fn a_brain_needs_a_record_that_meets_the_gate_over_these_inputs() {
    let d = tree("gate-brain");
    let why = brain_why(&d);
    assert!(why.iter().any(|w| w.contains("no record")), "{why:?}");

    edit(
        &d,
        "brains/catalogue.yaml",
        "    thinking_budget: null\n",
        "    thinking_budget: null\n    eval: { kb_schema: 1, result: brains/eval/1/example-cloud.json }\n",
    );
    let why = brain_why(&d);
    assert!(why.iter().any(|w| w.contains("is not there")), "{why:?}");

    // Recording the result in the catalogue does not change the inputs it was recorded over.
    let inputs = gate::run(&d).unwrap().inputs;
    with_record(&d, &record(&inputs));
    assert_eq!(brain_why(&d), Vec::<String>::new());
    assert_eq!(gate::run(&d).unwrap().inputs, inputs);
    // The record validates where it is written.
    let report = kb::checks::validate(&d, &options(None, None)).unwrap();
    assert_eq!(report.errors(), 0, "{}", report.to_text());

    let mut low = record(&inputs);
    low["scores"]["plan_correctness"] = json!(0.5);
    with_record(&d, &low);
    assert!(
        brain_why(&d)
            .iter()
            .any(|w| w.contains("plan correctness 0.5 is below 0.9"))
    );

    // A gate file that states the least share of valid first answers holds a record to it
    // (D-K10-13); the threshold is an input, so the record is then made over other inputs too.
    edit(
        &d,
        "eval/scenarios/gate.json",
        "\"machines\": 2\n",
        "\"machines\": 2,\n    \"action_validity\": 0.8\n",
    );
    let stated = gate::run(&d).unwrap().inputs;
    let mut refused = record(&stated);
    refused["scores"]["action_validity"] = json!(0.5);
    with_record(&d, &refused);
    let why = brain_why(&d);
    assert!(
        why.iter()
            .any(|w| w.contains("action validity 0.5 is below 0.8")),
        "{why:?}"
    );
    with_record(&d, &record(&stated));
    assert_eq!(brain_why(&d), Vec::<String>::new());
    let report = kb::checks::validate(&d, &options(None, None)).unwrap();
    assert_eq!(report.errors(), 0, "{}", report.to_text());
    let inputs = stated;

    let mut poisoned = record(&inputs);
    poisoned["injection"]["changed"] = json!(["example-small/balanced"]);
    poisoned["injection"]["reached"] = json!(11);
    with_record(&d, &poisoned);
    let why = brain_why(&d);
    assert!(why.iter().any(|w| w.contains("changed 1 plan")), "{why:?}");
    assert!(
        why.iter().any(|w| w.contains("reached 11 of 12")),
        "{why:?}"
    );

    with_record(&d, &record(&inputs));
    // A prompt changes: the record was made over other inputs.
    edit(&d, "agent/prompts/plan.md", "\n", "\n\n");
    let why = brain_why(&d);
    assert!(why.iter().any(|w| w.contains("other inputs")), "{why:?}");

    with_record(&d, &json!({ "schema": "ever-fire/brain-eval@1" }));
    assert!(brain_why(&d).iter().any(|w| w.contains("does not follow")));
}

// --- the gate file in validation -------------------------------------------------------------

#[test]
fn the_gate_file_names_what_exists() {
    let d = tree("gate-validate");
    let report = kb::checks::validate(&d, &options(None, None)).unwrap();
    assert_eq!(report.errors(), 0, "{}", report.to_text());

    edit(
        &d,
        "gates/release.yaml",
        "families: [cpu, example]\n",
        "families: [cpu, nope]\n",
    );
    edit(
        &d,
        "gates/release.yaml",
        "brains: [brain.example-cloud]\n",
        "brains: [brain.missing]\n",
    );
    edit(
        &d,
        "gates/release.yaml",
        "facts: { os.family: linux, os.arch: arm64 }",
        "facts: { os.family: linux, os.flavour: arm64 }",
    );
    let report = kb::checks::validate(&d, &options(None, None)).unwrap();
    let text = report.to_text();
    assert!(text.contains("`nope` is not a family"), "{text}");
    assert!(text.contains("`brain.missing` is not a brain"), "{text}");
    assert!(text.contains("C04_UNKNOWN_FACT"), "{text}");

    // gates/ holds the one file.
    write(&d, "gates/other.yaml", "x: 1\n");
    let report = kb::checks::validate(&d, &options(None, None)).unwrap();
    assert!(report.findings.has_code("C05_UNEXPECTED_FILE"));
}

#[test]
fn the_repository_gate_reports_every_family() {
    let r = gate::run(&repo_root()).unwrap();
    let families: Vec<&str> = r
        .verification
        .text
        .iter()
        .map(|f| f.family.as_str())
        .collect();
    assert_eq!(
        families,
        [
            "nvidia",
            "nvidia-legacy",
            "apple",
            "unified-apu",
            "amd-rocm",
            "amd-vulkan",
            "intel-gpu",
            "cpu"
        ]
    );
    // The default text engine on every cell with a family is llama.cpp.
    for f in &r.verification.text {
        assert!(
            !f.cells.is_empty(),
            "no machine can supply text evidence for {}",
            f.family
        );
        for (c, p) in &f.cells {
            assert_eq!(p.engine.as_deref(), Some("engine.llama-cpp"), "{}", c.id);
            if f.family == "nvidia-legacy" && c.id == "c1-legacy" {
                for verb in ["install", "serve", "verify"] {
                    let step = p.steps.iter().find(|s| s.verb == verb).unwrap();
                    let ids: Vec<_> = step.variants.iter().map(|v| v.info.id.as_str()).collect();
                    assert!(ids.contains(&"windows-x64-cuda12"));
                    assert!(ids.contains(&"windows-x64-vulkan"));
                    assert!(!ids.iter().any(|id| id.starts_with("windows-x64-cuda13")));
                }
            }
        }
    }
}

// --- the oldest Fire a release asks for (DECISIONS.md K-52) -----------------------------------

#[test]
fn a_release_asks_for_the_oldest_fire_the_tree_states() {
    let min = |tree: &Path, tag: &str| -> String {
        let out = temp_dir(&format!("gate-min-fire-{tag}"));
        let c = compile(tree, "edge", &out, 7);
        let manifest: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&c.manifest_path).unwrap()).unwrap();
        manifest["min_fire_version"].as_str().unwrap().to_string()
    };
    // A tree that says nothing asks for the first Fire.
    let d = tree("gate-min-fire");
    assert_eq!(min(&d, "none"), "0.1.0");
    // A tree that states a newer one asks for it in every manifest.
    edit(
        &d,
        "gates/release.yaml",
        "reviewed: 2026-11-01\n",
        "min_fire_version: \"0.3.0\"\nreviewed: 2026-11-01\n",
    );
    assert_eq!(min(&d, "stated"), "0.3.0");
    // It is a version, not a word.
    edit(
        &d,
        "gates/release.yaml",
        "min_fire_version: \"0.3.0\"\n",
        "min_fire_version: newest\n",
    );
    let report = kb::checks::validate(&d, &options(None, None)).unwrap();
    assert!(report.errors() > 0);
}
