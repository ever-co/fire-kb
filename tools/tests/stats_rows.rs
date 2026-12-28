//! `kb stats-rows-check`: CI merges a `stats-rows` pull request only when it appends rows
//! (K09, D-K09-8).

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use common::*;
use kb::stats_rows::{Verdict, check};

const ROWS: &str = "results/rows/example/2026-11.jsonl";

/// The base checkout, and a copy of it as the pull request's.
fn pair(name: &str) -> (PathBuf, PathBuf) {
    (
        base_copy(&format!("{name}-base")),
        base_copy(&format!("{name}-head")),
    )
}

fn append(tree: &Path, rel: &str, line: &str) {
    let path = tree.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut text = std::fs::read_to_string(&path).unwrap_or_default();
    text.push_str(line);
    text.push('\n');
    std::fs::write(&path, text).unwrap();
}

fn a_row() -> String {
    std::fs::read_to_string(fixtures().join("valid/base").join(ROWS))
        .unwrap()
        .lines()
        .next()
        .unwrap()
        .replace("row-example-0001", "row-example-0002")
}

fn reasons(verdict: Verdict) -> Vec<String> {
    match verdict {
        Verdict::NotMergeable(why) => why,
        Verdict::Mergeable { .. } => panic!("expected the pull request to wait for a reviewer"),
    }
}

#[test]
fn rows_appended_with_the_generated_file_may_be_merged_by_the_job() {
    let (base, head) = pair("stats-appended");
    append(&head, ROWS, &a_row());
    append(&head, "results/rows/cpu/2026-12.jsonl", &a_row());
    std::fs::write(head.join("results/measured.json"), "{}\n").unwrap();
    assert_eq!(
        check(&base, &head).unwrap(),
        Verdict::Mergeable {
            rows: 2,
            files: vec![
                "results/rows/cpu/2026-12.jsonl".to_string(),
                ROWS.to_string()
            ],
        }
    );

    // Through the binary: exit 0, and the line says so.
    let out = Command::new(kb_bin())
        .args(["stats-rows-check", "--base"])
        .arg(&base)
        .arg("--head")
        .arg(&head)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("mergeable: 2 row(s)"));
}

#[test]
fn a_changed_or_removed_line_waits_for_a_reviewer() {
    let (base, head) = pair("stats-changed");
    let path = head.join(ROWS);
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, text.replace("\"tps\":31.2", "\"tps\":99.9")).unwrap();
    append(&head, ROWS, &a_row());
    let why = reasons(check(&base, &head).unwrap());
    assert!(why[0].contains("changed or removed"), "{why:?}");

    let (base, head) = pair("stats-removed-line");
    std::fs::write(head.join(ROWS), format!("{}\n", a_row())).unwrap();
    let why = reasons(check(&base, &head).unwrap());
    assert!(why[0].contains("changed or removed"), "{why:?}");

    let out = Command::new(kb_bin())
        .args(["stats-rows-check", "--base"])
        .arg(&base)
        .arg("--head")
        .arg(&head)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("not mergeable by the job"));
}

#[test]
fn any_other_path_waits_for_a_reviewer() {
    let (base, head) = pair("stats-other-path");
    append(&head, ROWS, &a_row());
    let priors = head.join("results/priors.yaml");
    let text = std::fs::read_to_string(&priors).unwrap();
    std::fs::write(&priors, text.replacen("value: 0.5", "value: 0.6", 1)).unwrap();
    let why = reasons(check(&base, &head).unwrap());
    assert_eq!(why.len(), 1, "{why:?}");
    assert!(
        why[0].starts_with("results/priors.yaml: changed"),
        "{why:?}"
    );

    // A file added anywhere else, or one removed.
    let (base, head) = pair("stats-added-file");
    append(&head, ROWS, &a_row());
    append(&head, "results/rows/example/notes.txt", "a note");
    let why = reasons(check(&base, &head).unwrap());
    assert!(why[0].contains("added"), "{why:?}");
    let (base, head) = pair("stats-removed-file");
    std::fs::remove_file(head.join("results/runs/run-example-1.json")).unwrap();
    append(&head, ROWS, &a_row());
    let why = reasons(check(&base, &head).unwrap());
    assert!(why[0].ends_with("removed"), "{why:?}");
}

#[test]
fn a_pull_request_that_adds_no_row_waits_for_a_reviewer() {
    let (base, head) = pair("stats-no-row");
    std::fs::write(head.join("results/measured.json"), "{}\n").unwrap();
    assert_eq!(
        reasons(check(&base, &head).unwrap()),
        vec!["no row was added".to_string()]
    );
}
