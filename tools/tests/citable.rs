//! The citable sources (spec K14, D-K14-1 to D-K14-8): the naming rule's one exception, held to
//! the address of a source on a derived row. Both sides of it, through `kb validate` over a
//! fixture tree and through `kb naming-check` over a diff.
//!
//! Every term, address and list here is thrown away after the test: `zorblax` and `quuxly` name
//! nothing.

mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use common::*;

const PREFIX: &str = "https://example.org/someone/zorblax/";
const URL: &str = "https://example.org/someone/zorblax/tree/0123/zorblax-core/rows";
const PRIORS: &str = "results/priors.yaml";
const LIST: &str = "policy/citable-sources.yaml";

fn list(cited_in: &str, what: &str) -> String {
    format!(
        "# Synthetic test fixture (not KB content).\ncitable_version: 1\nsources:\n  - id: example-rows\n    kind: open-community-data\n    url_prefix: \"{PREFIX}\"\n    licence: MIT\n    what: {what}\n    cited_in: [{cited_in}]\n    decided: 2026-11-01\n    by: nobody\nreviewed: 2026-11-01\n"
    )
}

fn read(tree: &Path, rel: &str) -> String {
    kb::util::normalise_text(&std::fs::read_to_string(tree.join(rel)).unwrap())
}

fn write(tree: &Path, rel: &str, text: &str) {
    std::fs::write(tree.join(rel), text).unwrap();
}

/// The base tree with a list that names the prior table, and the table's first derived row citing
/// the listed source.
fn citing_tree(name: &str) -> PathBuf {
    let tree = base_copy(name);
    write(
        &tree,
        LIST,
        &list(PRIORS, "Invented rows that people shared."),
    );
    let table = read(&tree, PRIORS);
    assert!(table.contains("https://example.org/benchmarks"));
    write(
        &tree,
        PRIORS,
        &table.replacen("https://example.org/benchmarks", URL, 1),
    );
    tree
}

fn denylist() -> PathBuf {
    let p = temp_dir("citable-list").join("denylist.txt");
    std::fs::write(&p, "zorblax\nquuxly\n").unwrap();
    p
}

fn validate(tree: &Path) -> kb::checks::Report {
    kb::checks::validate(tree, &options(Some(&denylist()), None)).unwrap()
}

/// The naming findings as (file, line).
fn naming(report: &kb::checks::Report) -> Vec<(String, Option<usize>)> {
    let mut v: Vec<(String, Option<usize>)> = report
        .findings
        .iter()
        .filter(|f| f.code == "C09_NAMING")
        .map(|f| (f.file.clone(), f.line))
        .collect();
    v.sort();
    v
}

fn line_of(tree: &Path, rel: &str, needle: &str) -> usize {
    read(tree, rel)
        .lines()
        .position(|l| l.contains(needle))
        .unwrap_or_else(|| panic!("`{needle}` is not in {rel}"))
        + 1
}

#[test]
fn a_derived_row_cites_a_listed_source() {
    let tree = citing_tree("citable-accepted");
    let report = validate(&tree);
    assert_eq!(naming(&report), vec![], "{}", report.to_text());
    assert_eq!(report.errors(), 0, "{}", report.to_text());
    // Without the list the same tree fails on the row and nowhere else.
    std::fs::remove_file(tree.join(LIST)).unwrap();
    let report = validate(&tree);
    assert_eq!(
        naming(&report),
        vec![(PRIORS.to_string(), Some(line_of(&tree, PRIORS, URL)))]
    );
}

#[test]
fn the_report_never_shows_the_name() {
    let tree = citing_tree("citable-quiet");
    // A second, refused use of the name, so that the report has something to say.
    let table =
        read(&tree, PRIORS).replacen("note: Six invented rows.", "note: Six rows of zorblax.", 1);
    write(&tree, PRIORS, &table);
    let report = validate(&tree);
    assert_eq!(naming(&report).len(), 1);
    let text = report.to_text() + &report.to_json().to_string();
    assert!(
        !text.to_lowercase().contains("zorblax"),
        "the report leaks the deny-listed term"
    );
}

#[test]
fn every_other_place_in_the_table_is_refused() {
    // A proposal row may not cite it.
    let tree = citing_tree("citable-proposal");
    let cite = format!("    sources: [{{ url: \"{URL}\", read: 2026-11-01 }}]\n");
    let table = read(&tree, PRIORS).replacen(
        "    note: Nothing measured; an invented fallback.\n",
        &format!("    note: Nothing measured; an invented fallback.\n{cite}"),
        1,
    );
    write(&tree, PRIORS, &table);
    let report = validate(&tree);
    let proposal_line = read(&tree, PRIORS)
        .lines()
        .enumerate()
        .filter(|(_, l)| l.contains(URL))
        .map(|(i, _)| i + 1)
        .nth(1)
        .unwrap();
    assert_eq!(
        naming(&report),
        vec![(PRIORS.to_string(), Some(proposal_line))],
        "{}",
        report.to_text()
    );

    // The file's own list of sources may not, nor a comment, nor a note.
    let tree = citing_tree("citable-around");
    let table = read(&tree, PRIORS)
        .replacen(
            "sources:\n  - { url: \"https://example.org/benchmarks\", read: 2026-11-01 }",
            &format!("sources:\n  - {{ url: \"{URL}\", read: 2026-11-01 }}"),
            1,
        )
        .replacen(
            "note: Six invented rows.",
            "note: Six rows, see the zorblax files.",
            1,
        )
        + &format!("# {URL}\n");
    write(&tree, PRIORS, &table);
    let report = validate(&tree);
    let lines: Vec<usize> = naming(&report).into_iter().filter_map(|(_, l)| l).collect();
    let text = read(&tree, PRIORS);
    let expect: Vec<usize> = text
        .lines()
        .enumerate()
        .filter(|(i, l)| {
            l.to_lowercase().contains("zorblax") && *i + 1 != line_of(&tree, PRIORS, URL)
        })
        .map(|(i, _)| i + 1)
        .collect();
    assert_eq!(expect.len(), 3, "the fixture has three refused lines");
    assert_eq!(lines, expect, "{}", report.to_text());

    // A second deny-listed term inside an accepted address.
    let tree = citing_tree("citable-second-term");
    let table = read(&tree, PRIORS).replacen(URL, &format!("{PREFIX}quuxly/rows"), 1);
    write(&tree, PRIORS, &table);
    assert_eq!(naming(&validate(&tree)).len(), 1);

    // An address of another prefix that holds the name.
    let tree = citing_tree("citable-other-prefix");
    let table = read(&tree, PRIORS).replacen(URL, "https://example.org/a-blog/about-zorblax", 1);
    write(&tree, PRIORS, &table);
    assert_eq!(naming(&validate(&tree)).len(), 1);
}

#[test]
fn a_file_the_list_does_not_name_is_refused() {
    // The list names another file: the table's row fails.
    let tree = citing_tree("citable-other-file");
    write(&tree, LIST, &list("classes/rules.yaml", "Invented rows."));
    assert_eq!(
        naming(&validate(&tree)),
        vec![(PRIORS.to_string(), Some(line_of(&tree, PRIORS, URL)))]
    );

    // An article's sources are no derived row, whatever the list says.
    let tree = citing_tree("citable-article");
    let guide = "guides/example-guide.md";
    let text = read(&tree, guide).replacen("https://example.org/guide", URL, 1);
    write(&tree, guide, &text);
    assert_eq!(
        naming(&validate(&tree)),
        vec![(guide.to_string(), Some(line_of(&tree, guide, URL)))]
    );

    // A file named for it is refused as a name, with no line.
    let tree = citing_tree("citable-file-name");
    write(&tree, "guides/zorblax-notes.md", "nothing\n");
    let report = validate(&tree);
    assert!(
        naming(&report).iter().any(|(_, line)| line.is_none()),
        "{}",
        report.to_text()
    );
}

#[test]
fn the_list_is_checked_like_any_other_text() {
    // Its `what` may not name the source.
    let tree = citing_tree("citable-what");
    write(&tree, LIST, &list(PRIORS, "The rows of zorblax."));
    assert_eq!(
        naming(&validate(&tree)),
        vec![(LIST.to_string(), Some(line_of(&tree, LIST, "what:")))]
    );

    // A path that is no file of the repository.
    let tree = citing_tree("citable-missing-file");
    write(&tree, LIST, &list("results/none.yaml", "Invented rows."));
    let report = validate(&tree);
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.code == "C05_UNRESOLVED_REF" && f.file == LIST),
        "{}",
        report.to_text()
    );

    // Two entries with one id.
    let tree = citing_tree("citable-twice");
    let one = list(PRIORS, "Invented rows.");
    let entry: String = one
        .lines()
        .skip_while(|l| !l.starts_with("  - id:"))
        .take_while(|l| !l.starts_with("reviewed:"))
        .map(|l| format!("{l}\n"))
        .collect();
    write(
        &tree,
        LIST,
        &one.replacen("reviewed:", &format!("{entry}reviewed:"), 1),
    );
    let report = validate(&tree);
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.code == "C05_DUPLICATE_ID" && f.file == LIST),
        "{}",
        report.to_text()
    );

    // A prefix with no path segment names nothing, and the schema refuses it.
    let tree = citing_tree("citable-bare-host");
    write(
        &tree,
        LIST,
        &list(PRIORS, "Invented rows.").replacen(PREFIX, "https://zorblax.example/", 1),
    );
    let report = validate(&tree);
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.code == "C01_DATA_SCHEMA" && f.file == LIST),
        "{}",
        report.to_text()
    );
    assert!(!naming(&report).is_empty());

    // A day that has not come.
    let tree = citing_tree("citable-future");
    write(
        &tree,
        LIST,
        &list(PRIORS, "Invented rows.").replacen("decided: 2026-11-01", "decided: 2099-01-01", 1),
    );
    assert!(validate(&tree).findings.has_code("C07_FUTURE_DATE"));
}

#[test]
fn the_list_is_in_no_bundle() {
    let tree = citing_tree("citable-bundle");
    let out = temp_dir("citable-bundle-out");
    let c = compile(&tree, "edge", &out, 1);
    let unpacked = kb::bundle::unpack(
        &std::fs::read(&c.bundle_path).unwrap(),
        kb::bundle::Limits::default(),
    )
    .unwrap();
    assert!(
        unpacked.keys().all(|k| !k.contains("citable")),
        "{:?}",
        unpacked.keys().collect::<Vec<_>>()
    );
    let policy: serde_json::Value = serde_json::from_slice(&unpacked["index/policy.json"]).unwrap();
    assert!(policy.get("citable-sources").is_none());
    assert!(policy.get("citable").is_none());
}

fn compile_with_list(tree: &Path, out: &Path) -> Result<kb::compile::Compiled, kb::compile::Error> {
    kb::compile::compile(&kb::compile::Options {
        root: tree.to_path_buf(),
        channel: "edge".into(),
        out: out.to_path_buf(),
        release: Some(1),
        commit: Some(COMMIT.to_string()),
        source_date_epoch: Some(CREATED),
        repo: None,
        min_fire_version: None,
        test: false,
        validate: options(Some(&denylist()), None),
    })
}

/// D-K14-9: the address stays in the repository. The compiled row says what kind of source it
/// rests on and where the citation stands, and nothing in the bundle holds the name.
#[test]
fn a_bundle_carries_a_neutral_reference_and_no_address() {
    let tree = citing_tree("citable-neutral");
    // A second row cites the listed source beside an ordinary one.
    let table = read(&tree, PRIORS);
    let ordinary = "    sources: [{ url: \"https://example.org/benchmarks\", read: 2026-11-01 }]\n    note: Six invented rows.";
    assert!(table.contains(ordinary));
    let both = format!(
        "    sources: [{{ url: \"https://example.org/benchmarks\", read: 2026-11-01 }}, {{ url: \"{URL}\", read: 2026-11-02 }}]\n    note: Six invented rows."
    );
    write(&tree, PRIORS, &table.replacen(ordinary, &both, 1));
    assert_eq!(naming(&validate(&tree)), vec![]);

    let out = temp_dir("citable-neutral-out");
    let c = match compile_with_list(&tree, &out) {
        Ok(c) => c,
        Err(kb::compile::Error::Invalid(r)) => panic!("{}", r.to_text()),
        Err(kb::compile::Error::Other(e)) => panic!("{e}"),
    };
    assert!(
        c.notes.iter().any(|n| n.contains("2 cited source(s)")),
        "{:?}",
        c.notes
    );
    let unpacked = kb::bundle::unpack(
        &std::fs::read(&c.bundle_path).unwrap(),
        kb::bundle::Limits::default(),
    )
    .unwrap();
    let deny = kb::naming::DenyList::parse("zorblax\nquuxly\n").unwrap();
    assert!(
        kb::compile::scan_bundle(&unpacked, &deny, &kb::citable::Citable::default()).is_empty()
    );
    for (path, data) in &unpacked {
        assert!(
            !String::from_utf8_lossy(data)
                .to_lowercase()
                .contains("zorblax"),
            "{path} holds the name"
        );
    }
    for file in [&c.manifest_path, &c.latest_path] {
        assert!(
            !std::fs::read_to_string(file)
                .unwrap()
                .to_lowercase()
                .contains("zorblax")
        );
    }
    let results: serde_json::Value =
        serde_json::from_slice(&unpacked["index/results.json"]).unwrap();
    let prior = |id: &str| {
        results["priors"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == id)
            .unwrap_or_else(|| panic!("no {id}"))
            .clone()
    };
    // The row whose one source was cited: a reference, and no `sources`.
    let first = prior("prior.example-card.pp");
    assert!(first.get("sources").is_none(), "{first}");
    assert_eq!(
        first["source_refs"],
        serde_json::json!([{ "kind": "open-community-data", "ref": "prior.example-card.pp", "read": "2026-11-01" }])
    );
    // The row with two: the ordinary one stays, the cited one is a reference.
    let second = prior("prior.example-card.achieved");
    assert_eq!(
        second["sources"],
        serde_json::json!([{ "url": "https://example.org/benchmarks", "read": "2026-11-01" }])
    );
    assert_eq!(
        second["source_refs"],
        serde_json::json!([{ "kind": "open-community-data", "ref": "prior.example-card.achieved", "read": "2026-11-02" }])
    );
    // A row that cites nothing is as it was.
    let third = prior("prior.example-unified.fraction");
    assert!(third.get("source_refs").is_none());
    assert!(third.get("sources").is_some());
}

/// `source_refs` is the compiler's word: typed into the table it is refused.
#[test]
fn a_reference_written_by_hand_is_refused() {
    let tree = base_copy("citable-refs-by-hand");
    let table = read(&tree, PRIORS).replacen(
        "    note: Six invented rows.",
        "    note: Six invented rows.\n    source_refs: [{ kind: open-community-data, ref: prior.example-card.achieved, read: 2026-11-01 }]",
        1,
    );
    write(&tree, PRIORS, &table);
    let report = validate(&tree);
    assert!(
        report.findings.has_code("C01_PRIOR_REFS_BY_HAND"),
        "{}",
        report.to_text()
    );
}

/// D-K14-10: the scan of what is packed excepts nothing, and names the file and never the term.
#[test]
fn the_bundle_scan_excepts_nothing() {
    let deny = kb::naming::DenyList::parse("zorblax\n").unwrap();
    let mut files = std::collections::BTreeMap::new();
    files.insert(
        "index/results.json".to_string(),
        format!("{{\n  \"sources\": [{{ \"url\": \"{URL}\" }}]\n}}\n").into_bytes(),
    );
    files.insert("index/clean.json".to_string(), b"{}".to_vec());
    files.insert("files/zorblax.txt".to_string(), b"nothing\n".to_vec());
    files.insert("files/binary.bin".to_string(), b"\0zorblax".to_vec());
    let hits = kb::compile::scan_bundle(&files, &deny, &kb::citable::Citable::default());
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!(hits.iter().any(|h| h == "index/results.json:2"), "{hits:?}");
    assert!(hits.iter().any(|h| h.ends_with("(name)")), "{hits:?}");
    assert!(
        hits.iter().all(|h| !h.to_lowercase().contains("zorblax")),
        "{hits:?}"
    );
}

fn naming_check(args: &[&str], stdin: &str) -> (i32, String) {
    use std::io::Write;
    let list = denylist();
    let mut child = Command::new(kb_bin())
        .arg("naming-check")
        .args(args)
        .arg("--denylist")
        .arg(&list)
        .env_remove("FIRE_KB_DENYLIST")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let text =
        String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
    assert!(
        !text.to_lowercase().contains("zorblax"),
        "the output shows the term: {text}"
    );
    (out.status.code().unwrap(), text)
}

fn diff_of(file: &str, added: &[String]) -> String {
    let mut s = format!(
        "diff --git a/{file} b/{file}\nindex 1111111..2222222 100644\n--- a/{file}\n+++ b/{file}\n@@ -1,1 +1,{} @@\n context\n",
        added.len() + 1
    );
    for l in added {
        s.push_str(&format!("+{l}\n"));
    }
    s
}

#[test]
fn a_diff_is_checked_by_the_shape_of_its_lines() {
    let tree = citing_tree("citable-cli");
    let list = tree.join(LIST);
    let list = list.to_str().unwrap();
    let cite = format!("    sources: [{{ url: \"{URL}\", read: 2026-11-01 }}]");

    // The cited row, and the list's own entry, in one diff.
    let good = diff_of(PRIORS, std::slice::from_ref(&cite))
        + &diff_of(LIST, &[format!("    url_prefix: \"{PREFIX}\"")]);
    let (code, text) = naming_check(&["-", "--citable", list], &good);
    assert_eq!(code, 0, "{text}");
    // Without the list the command is as strict as it always was.
    let (code, text) = naming_check(&["-"], &good);
    assert_eq!(code, 1);
    assert!(text.contains("-:7: C09_NAMING"), "{text}");
    assert!(text.contains("-:14: C09_NAMING"), "{text}");

    // A commit message is no diff.
    let message = format!("feat: rows\n\nurl: \"{URL}\"\n");
    let (code, text) = naming_check(&["-", "--citable", list], &message);
    assert_eq!(code, 1);
    assert!(text.contains("-:3: C09_NAMING"), "{text}");

    // Another file's section; a note and a comment in the table's own.
    let bad = diff_of("guides/example-guide.md", std::slice::from_ref(&cite))
        + &diff_of(
            PRIORS,
            &[
                "    note: from the zorblax files".to_string(),
                format!("    # url: \"{URL}\""),
                cite.clone(),
            ],
        );
    let (code, text) = naming_check(&["-", "--citable", list], &bad);
    assert_eq!(code, 1);
    for line in [7, 14, 15] {
        assert!(text.contains(&format!("-:{line}: C09_NAMING")), "{text}");
    }
    assert!(!text.contains("-:16: C09_NAMING"), "{text}");
    assert!(text.contains("3 naming finding(s)"), "{text}");
}

#[test]
fn a_path_is_read_by_its_structure() {
    let tree = citing_tree("citable-cli-paths");
    let list = tree.join(LIST);
    let list = list.to_str().unwrap();
    let table = tree.join(PRIORS);
    let table = table.to_str().unwrap();

    let (code, text) = naming_check(&[table, list, "--citable", list], "");
    assert_eq!(code, 0, "{text}");
    let (code, _) = naming_check(&[table], "");
    assert_eq!(code, 1);

    // The same address on a proposal row: the structure says no, where a diff could not.
    let cite = format!("    sources: [{{ url: \"{URL}\", read: 2026-11-01 }}]\n");
    let changed = read(&tree, PRIORS).replacen(
        "    note: Nothing measured; an invented fallback.\n",
        &format!("    note: Nothing measured; an invented fallback.\n{cite}"),
        1,
    );
    write(&tree, PRIORS, &changed);
    let (code, text) = naming_check(&[table, "--citable", list], "");
    assert_eq!(code, 1);
    assert!(text.contains("1 naming finding(s)"), "{text}");

    // A list that does not match its schema is refused whole: exit 2, nothing scanned.
    write(&tree, LIST, "sources: []\n");
    let (code, text) = naming_check(&[table, "--citable", list], "");
    assert_eq!(code, 2, "{text}");
}
