//! The test catalogue (spec K16): `test/` laid over the catalogue, what a public build and a test
//! build hold, and the rules that keep the two apart.

mod common;

use std::path::{Path, PathBuf};

use common::*;
use kb::findings::Severity;
use kb::verify::{self, Failure, Keys, Request, Role};

const README: &str = "# test/\n\nSynthetic test fixture: the test catalogue's own README.\n";
const NOTHING_REPLACED: &str = "replaces: []\nreviewed: 2026-11-01\n";

/// A guide that `test/` adds: named as a test entry.
const TEST_GUIDE: &str = "---
# Synthetic test fixture (not KB content).
id: guide.test-example
type: guide
title: A test guide
brief: A synthetic guide that only the test catalogue holds.
slots: [text]
sources:
  - { url: \"https://example.org/test-guide\", read: 2026-11-01 }
reviewed: 2026-11-01
decides: engine
rules:
  - when: { fact: summary.hardware_class, matches: \"^cpu\\\\.\" }
    prefer: [engine.example]
    because: \"The example engine is the only synthetic engine.\"
---

## Summary

On a CPU-class machine the example engine is preferred, in a test build.
";

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn read(p: &Path) -> Vec<u8> {
    std::fs::read(p).unwrap()
}

/// The valid base with a test catalogue that adds one guide and replaces nothing.
fn with_test(name: &str) -> PathBuf {
    let d = base_copy(name);
    write(&d, "test/README.md", README);
    write(&d, "test/overlay.yaml", NOTHING_REPLACED);
    write(&d, "test/guides/test-example.md", TEST_GUIDE);
    d
}

fn options_test(root: &Path, out: &Path, channel: &str, test: bool) -> kb::compile::Options {
    kb::compile::Options {
        root: root.to_path_buf(),
        channel: channel.into(),
        out: out.to_path_buf(),
        release: Some(7),
        commit: Some(COMMIT.into()),
        source_date_epoch: Some(CREATED),
        test,
        validate: kb::checks::Options {
            today: Some(today()),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn compile_test(root: &Path, out: &Path) -> kb::compile::Compiled {
    match kb::compile::compile(&options_test(root, out, "edge", true)) {
        Ok(c) => c,
        Err(kb::compile::Error::Invalid(r)) => panic!("does not validate:\n{}", r.to_text()),
        Err(kb::compile::Error::Other(e)) => panic!("compile failed: {e}"),
    }
}

fn errors(root: &Path) -> Vec<(String, String)> {
    let report = kb::checks::validate(root, &options(None, None)).unwrap();
    report
        .findings
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| (f.code.to_string(), f.file.clone()))
        .collect()
}

fn has(errors: &[(String, String)], code: &str, file: &str) -> bool {
    errors.iter().any(|(c, f)| c == code && f == file)
}

fn request<'a>(manifest: &'a Path, keys: &'a Keys, allow_test: bool) -> Request<'a> {
    Request {
        manifest,
        signature: None,
        keys,
        channel: Some("edge"),
        now: CREATED + 86_400,
        min_release: None,
        bundle: None,
        unpacked: None,
        limits: kb::bundle::Limits::default(),
        allow_test,
    }
}

// --- a public build ------------------------------------------------------------------------------

#[test]
fn a_public_build_is_the_same_bytes_with_the_test_catalogue_and_without_it() {
    let plain = base_copy("tc-plain");
    let laid = with_test("tc-laid");
    let (a, b) = (temp_dir("tc-plain-out"), temp_dir("tc-laid-out"));
    compile(&plain, "edge", &a, 7);
    compile(&laid, "edge", &b, 7);
    for name in ["kb-1-edge-7.tar.zst", "manifest.json", "latest.json"] {
        assert_eq!(
            read(&a.join(name)),
            read(&b.join(name)),
            "{name} differs when test/ is there"
        );
    }
}

#[test]
fn the_test_catalogue_is_validated_and_counted() {
    let d = with_test("tc-valid");
    let report = kb::checks::validate(&d, &options(None, None)).unwrap();
    assert_eq!(report.errors(), 0, "{}", report.to_text());
    assert_eq!(report.counts["test"]["added"], 1);
    assert_eq!(report.counts["test"]["replaced"], 0);
}

// --- a test build --------------------------------------------------------------------------------

#[test]
fn a_test_build_holds_the_test_entries_and_carries_its_mark() {
    let d = with_test("tc-build");
    let out = temp_dir("tc-build-out");
    let c = compile_test(&d, &out);
    let files = kb::bundle::unpack(&read(&c.bundle_path), kb::bundle::Limits::default()).unwrap();
    assert!(files.contains_key(kb::repo::TEST_MARK), "no mark");
    let articles = String::from_utf8(files["index/articles.json"].clone()).unwrap();
    assert!(articles.contains("guide.test-example"));
    assert!(articles.contains("guide.example-guide"));
    // A public build of the same checkout holds neither.
    let public = temp_dir("tc-build-public");
    let p = compile(&d, "edge", &public, 7);
    let files = kb::bundle::unpack(&read(&p.bundle_path), kb::bundle::Limits::default()).unwrap();
    assert!(!files.contains_key(kb::repo::TEST_MARK));
    let articles = String::from_utf8(files["index/articles.json"].clone()).unwrap();
    assert!(!articles.contains("guide.test-example"));
}

#[test]
fn kb_verify_refuses_a_test_build_unless_asked_for_one() {
    let tmp = temp_dir("tc-verify");
    let d = with_test("tc-verify-src");
    let c = compile_test(&d, &tmp.join("out"));
    let (sk, pk) = throwaway_key(&tmp.join("keys"), "dev-test");
    verify::sign_manifest(&c.manifest_path, &sk, Role::Dev).unwrap();
    let mut keys = Keys::default();
    keys.add(Role::Dev, pk);
    match verify::verify(&request(&c.manifest_path, &keys, false)) {
        Err(f @ Failure::TestBuild) => assert_eq!(f.code(), "TEST_BUILD"),
        other => panic!("expected TEST_BUILD, got {:?}", other.map(|_| ())),
    }
    verify::verify(&request(&c.manifest_path, &keys, true)).unwrap();
    // A public build is not a test build.
    let public = compile(&d, "edge", &tmp.join("public"), 7);
    verify::sign_manifest(&public.manifest_path, &sk, Role::Dev).unwrap();
    verify::verify(&request(&public.manifest_path, &keys, false)).unwrap();
}

#[test]
fn a_test_build_is_an_edge_build_with_its_readme() {
    let d = with_test("tc-channel");
    let out = temp_dir("tc-channel-out");
    match kb::compile::compile(&options_test(&d, &out, "beta", true)) {
        Err(kb::compile::Error::Other(e)) => assert!(e.contains("edge build"), "{e}"),
        other => panic!("expected a refusal, got {:?}", other.map(|c| c.release)),
    }
    std::fs::remove_file(d.join("test/README.md")).unwrap();
    assert!(has(&errors(&d), "C16_TEST_README", "test"));
}

// --- the rules -----------------------------------------------------------------------------------

#[test]
fn what_test_adds_is_named_as_a_test_entry_and_the_catalogue_never_is() {
    let d = with_test("tc-ids");
    write(
        &d,
        "test/guides/test-example.md",
        &TEST_GUIDE.replace("guide.test-example", "guide.plain-example"),
    );
    std::fs::rename(
        d.join("test/guides/test-example.md"),
        d.join("test/guides/plain-example.md"),
    )
    .unwrap();
    assert!(has(
        &errors(&d),
        "C16_TEST_ID",
        "test/guides/plain-example.md"
    ));

    let d = base_copy("tc-ids-catalogue");
    write(&d, "guides/test-example.md", TEST_GUIDE);
    assert!(has(&errors(&d), "C16_TEST_ID", "guides/test-example.md"));
}

#[test]
fn nothing_of_the_catalogue_refers_to_a_test_entry() {
    // The test catalogue adds a fix, and the catalogue's model names it as a known issue: the
    // test tree resolves the reference, the catalogue does not, and the catalogue is the one a
    // public release is made of.
    let d = with_test("tc-refer");
    let fix = std::fs::read_to_string(d.join("fixes/example-problem.md"))
        .unwrap()
        .replace("\r\n", "\n")
        .replace("fix.example-problem", "fix.test-problem");
    write(&d, "test/fixes/test-problem.md", &fix);
    let rel = "models/example-family/example-model-1b.md";
    let text = std::fs::read_to_string(d.join(rel))
        .unwrap()
        .replace("\r\n", "\n");
    write(
        &d,
        rel,
        &text.replacen("known_issues: []", "known_issues: [fix.test-problem]", 1),
    );
    let errs = errors(&d);
    assert!(has(&errs, "C05_UNRESOLVED_REF", rel), "{errs:?}");
    assert_eq!(
        errs.len(),
        1,
        "only the catalogue's reference fails: {errs:?}"
    );
}

#[test]
fn a_replacement_is_listed_with_its_reason() {
    let d = with_test("tc-unlisted");
    let original = std::fs::read_to_string(d.join("guides/example-guide.md")).unwrap();
    write(&d, "test/guides/example-guide.md", &original);
    assert!(has(
        &errors(&d),
        "C16_TEST_REPLACES_UNLISTED",
        "test/guides/example-guide.md"
    ));

    let d = with_test("tc-nothing");
    write(
        &d,
        "test/overlay.yaml",
        "replaces:\n  - { path: guides/example-guide.md, why: \"A stand-in that is not there.\" }\nreviewed: 2026-11-01\n",
    );
    assert!(has(
        &errors(&d),
        "C16_TEST_REPLACES_NOTHING",
        "test/overlay.yaml"
    ));
}

#[test]
fn the_download_hosts_and_the_licence_policy_are_never_replaced() {
    let d = with_test("tc-forbidden");
    let hosts = std::fs::read_to_string(d.join("policy/hosts.yaml")).unwrap();
    write(&d, "test/policy/hosts.yaml", &hosts);
    write(
        &d,
        "test/overlay.yaml",
        "replaces:\n  - { path: policy/hosts.yaml, why: \"An attempt to allow another host.\" }\nreviewed: 2026-11-01\n",
    );
    assert!(has(
        &errors(&d),
        "C16_TEST_REPLACES_FORBIDDEN",
        "test/policy/hosts.yaml"
    ));
}

#[test]
fn an_edited_copy_is_held_to_the_file_it_was_made_from() {
    let d = with_test("tc-copy");
    let rel = "guides/example-guide.md";
    let original = std::fs::read_to_string(d.join(rel))
        .unwrap()
        .replace("\r\n", "\n");
    let digest = kb::util::sha256_hex(original.as_bytes());
    write(
        &d,
        &format!("test/{rel}"),
        &original.replace("is preferred.", "is preferred, in a test build."),
    );
    write(
        &d,
        "test/overlay.yaml",
        &format!(
            "replaces:\n  - {{ path: {rel}, why: \"The test build says it is one.\", made_from: \"{digest}\" }}\nreviewed: 2026-11-01\n"
        ),
    );
    assert_eq!(errors(&d), [], "a listed copy of the file as it is");

    // The catalogue's file changes: the copy has fallen behind.
    write(
        &d,
        rel,
        &original.replace("On a CPU-class", "On every CPU-class"),
    );
    assert!(has(&errors(&d), "C16_TEST_COPY_STALE", "test/overlay.yaml"));
}

#[test]
fn a_finding_in_a_file_of_test_names_that_file() {
    let d = with_test("tc-where");
    let text = TEST_GUIDE.replace("decides: engine", "decides: nothing-known");
    write(&d, "test/guides/test-example.md", &text);
    let errs = errors(&d);
    assert!(
        errs.iter().any(|(_, f)| f == "test/guides/test-example.md"),
        "{errs:?}"
    );
    assert!(
        !errs.iter().any(|(_, f)| f == "guides/test-example.md"),
        "{errs:?}"
    );
}

#[test]
fn test_holds_files_of_the_content_folders_only() {
    let d = with_test("tc-layout");
    write(&d, "test/candidates/sources.yaml", "sources: []\n");
    write(&d, "test/schema/1/extra.json", "{}\n");
    let errs = errors(&d);
    assert!(has(
        &errs,
        "C05_UNEXPECTED_FILE",
        "test/candidates/sources.yaml"
    ));
    assert!(has(
        &errs,
        "C05_UNEXPECTED_FILE",
        "test/schema/1/extra.json"
    ));
}

// --- more cases of the overlay rules ---------------------------------------------------------------

#[test]
fn a_public_build_walks_past_a_test_catalogue_that_does_not_validate() {
    let plain = base_copy("tc-broken-plain");
    let laid = with_test("tc-broken-laid");
    // A replacement nobody listed: an error of the test tree.
    let original = std::fs::read_to_string(laid.join("guides/example-guide.md")).unwrap();
    write(&laid, "test/guides/example-guide.md", &original);
    assert!(has(
        &errors(&laid),
        "C16_TEST_REPLACES_UNLISTED",
        "test/guides/example-guide.md"
    ));
    let (a, b) = (temp_dir("tc-broken-a"), temp_dir("tc-broken-b"));
    compile(&plain, "edge", &a, 7);
    compile(&laid, "edge", &b, 7);
    for name in ["kb-1-edge-7.tar.zst", "manifest.json", "latest.json"] {
        assert_eq!(read(&a.join(name)), read(&b.join(name)), "{name}");
    }
    // A test build needs both trees to validate.
    let out = temp_dir("tc-broken-test");
    assert!(matches!(
        kb::compile::compile(&options_test(&laid, &out, "edge", true)),
        Err(kb::compile::Error::Invalid(_))
    ));
}

#[test]
fn a_pin_added_to_a_replaced_group_is_named_as_a_test_pin() {
    let d = with_test("tc-group");
    let group = std::fs::read_to_string(d.join("artifacts/example.yaml"))
        .unwrap()
        .replace("\r\n", "\n");
    let added = "
- id: example-shadow-1b.gguf.q4-k-m
  kind: model-file
  urls: [\"https://example.org/models/example-shadow-1b/resolve/0123456789abcdef0123456789abcdef01234567/model.gguf\"]
  bytes: 1048576
  sha256: \"4444444444444444444444444444444444444444444444444444444444444444\"
  licence: Apache-2.0
  restricted: none
  requires_acceptance: false
  gated: false
  supply_chain: hashed-archive
  format: gguf
";
    write(
        &d,
        "test/artifacts/example.yaml",
        &format!("{group}{added}"),
    );
    write(
        &d,
        "test/overlay.yaml",
        "replaces:\n  - { path: artifacts/example.yaml, why: \"A group with one more pin.\" }\nreviewed: 2026-11-01\n",
    );
    let errs = errors(&d);
    assert!(
        has(&errs, "C16_TEST_ID", "test/artifacts/example.yaml"),
        "{errs:?}"
    );
    // The catalogue's own pins in the copy are not test pins, and need no such name.
    let named = errs
        .iter()
        .filter(|(c, f)| c == "C16_TEST_ID" && f == "test/artifacts/example.yaml")
        .count();
    assert_eq!(named, 1, "{errs:?}");
}

#[test]
fn a_catalogue_file_a_stand_in_no_longer_names_is_not_reported_by_the_test_tree() {
    // A stand-in recipe that names no proof file leaves the catalogue's proof unused in the test
    // tree; the catalogue uses it, and that is the only judgement that counts.
    let d = with_test("tc-unused");
    let rel = "engines/example/recipes/serve.yaml";
    let text = std::fs::read_to_string(d.join(rel))
        .unwrap()
        .replace("\r\n", "\n");
    assert!(text.contains("proof/one-token.json"), "the fixture's proof");
    write(
        &d,
        &format!("test/{rel}"),
        &text.replace("proof/one-token.json", "proof/test-turn.json"),
    );
    let proof = std::fs::read_to_string(d.join("engines/example/proof/one-token.json")).unwrap();
    write(&d, "test/engines/example/proof/test-turn.json", &proof);
    write(
        &d,
        "test/overlay.yaml",
        &format!(
            "replaces:\n  - {{ path: {rel}, why: \"A stand-in for the test build.\" }}\nreviewed: 2026-11-01\n"
        ),
    );
    let report = kb::checks::validate(&d, &options(None, None)).unwrap();
    assert_eq!(report.errors(), 0, "{}", report.to_text());
    assert!(
        !report.findings.iter().any(|f| f.code == "C05_UNUSED_FILE"),
        "{}",
        report.to_text()
    );
}
