//! The credited sources (spec K19): a project whose content is used here under its licence, with
//! credit. Where its name and its address are accepted, where they are still refused, the section
//! `CREDITS.md` owes it, and the address a bundle carries.
//!
//! Every term, address and list here is thrown away after the test: `zorblax`, `zorblax lab` and
//! `quuxly` name nothing.

mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use common::*;

const REPO: &str = "https://example.org/zorblax/one-spark";
const PAGE: &str = "https://example.org/zorblax/one-spark/blob/0123/README.md#speed";
const UNLISTED: &str = "https://example.org/zorblax/another-spark/blob/0123/README.md";
const LIST: &str = "policy/citable-sources.yaml";
const PRIORS: &str = "results/priors.yaml";
const GUIDE: &str = "guides/example-guide.md";
const SERVE: &str = "engines/example/recipes/serve.yaml";
const ROWS: &str = "results/rows/example/2026-11.jsonl";

const ENTRY: &str = "  - id: example-recipes\n    credit: true\n    url_prefix: \"https://example.org/zorblax/\"\n    repositories: [one-spark, zorblax-two]\n    names: [\"Zorblax Lab\"]\n    licence: Apache-2.0\n    what: Invented recipes.\n    decided: 2026-11-01\n    by: nobody\n";

const CREDITS: &str = "# Credits\n\nWhat this repository uses of other projects.\n\n## zorblax/one-spark, zorblax/zorblax-two\n\n- Licence: Apache-2.0, Copyright 2026 Zorblax Lab\n- Taken: invented speeds (`results/rows/example/`)\n- Read: 0123 on 2026-11-01\n";

fn list(entry: &str) -> String {
    format!(
        "# Synthetic test fixture (not KB content).\ncitable_version: 1\nsources:\n{entry}reviewed: 2026-11-01\n"
    )
}

fn read(tree: &Path, rel: &str) -> String {
    kb::util::normalise_text(&std::fs::read_to_string(tree.join(rel)).unwrap())
}

fn write(tree: &Path, rel: &str, text: &str) {
    std::fs::write(tree.join(rel), text).unwrap();
}

fn change(tree: &Path, rel: &str, from: &str, to: &str) {
    let text = read(tree, rel);
    assert!(text.contains(from), "`{from}` is not in {rel}");
    write(tree, rel, &text.replacen(from, to, 1));
}

/// The base tree with one credited entry and its section in `CREDITS.md`.
fn crediting_tree(name: &str) -> PathBuf {
    let tree = base_copy(name);
    write(&tree, LIST, &list(ENTRY));
    write(&tree, "CREDITS.md", CREDITS);
    tree
}

/// The same, with the source cited in every place a citation stands.
fn citing_tree(name: &str) -> PathBuf {
    let tree = crediting_tree(name);
    change(&tree, GUIDE, "https://example.org/guide", PAGE);
    change(&tree, SERVE, "https://example.org/engine/server", REPO);
    change(&tree, PRIORS, "https://example.org/benchmarks", PAGE);
    change(
        &tree,
        PRIORS,
        "sources:\n  - { url: \"https://example.org/benchmarks\"",
        &format!("sources:\n  - {{ url: \"{REPO}\""),
    );
    change(
        &tree,
        ROWS,
        "\"source\":\"ours\",\"source_url\":null",
        &format!("\"source\":\"public\",\"source_url\":\"{PAGE}\""),
    );
    tree
}

fn denylist() -> PathBuf {
    let p = temp_dir("credited-list").join("denylist.txt");
    std::fs::write(&p, "zorblax\nzorblax lab\nquuxly\n").unwrap();
    p
}

fn validate(tree: &Path) -> kb::checks::Report {
    kb::checks::validate(tree, &options(Some(&denylist()), None)).unwrap()
}

/// The files the naming rule refuses something in, each with its line.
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

fn messages<'a>(report: &'a kb::checks::Report, code: &str) -> Vec<&'a str> {
    report
        .findings
        .iter()
        .filter(|f| f.code == code)
        .map(|f| f.message.as_str())
        .collect()
}

#[test]
fn a_credited_source_is_cited_wherever_a_citation_stands() {
    let tree = citing_tree("credited-accepted");
    let report = validate(&tree);
    assert_eq!(naming(&report), vec![], "{}", report.to_text());
    assert_eq!(messages(&report, "C11_CREDIT_MISSING"), Vec::<&str>::new());

    // Without the entry every one of those places is refused: the test reads what it means to.
    write(
        &tree,
        LIST,
        "citable_version: 1\nsources: []\nreviewed: 2026-11-01\n",
    );
    let files: Vec<String> = naming(&validate(&tree))
        .into_iter()
        .map(|(f, _)| f)
        .collect();
    for rel in ["CREDITS.md", GUIDE, SERVE, PRIORS, ROWS] {
        assert!(files.iter().any(|f| f == rel), "{rel} is not in {files:?}");
    }
}

#[test]
fn its_name_is_refused_in_prose_and_everywhere_else() {
    // The body of an article, and its title: prose, where a credited source has no name.
    let tree = citing_tree("credited-prose");
    let guide = read(&tree, GUIDE) + &format!("\nSee the zorblax recipes, {PAGE}.\n");
    write(&tree, GUIDE, &guide);
    let last = line_of(&tree, GUIDE, "See the zorblax recipes");
    assert_eq!(
        naming(&validate(&tree)),
        vec![(GUIDE.to_string(), Some(last))]
    );

    // A comment, and a note beside an accepted address.
    let tree = citing_tree("credited-comment");
    let recipe = read(&tree, SERVE) + &format!("# from {REPO}\n");
    write(&tree, SERVE, &recipe);
    change(
        &tree,
        PRIORS,
        "note: Six invented rows.",
        "note: Six rows of zorblax.",
    );
    assert_eq!(
        naming(&validate(&tree)),
        vec![
            (SERVE.to_string(), Some(line_of(&tree, SERVE, "# from "))),
            (
                PRIORS.to_string(),
                Some(line_of(&tree, PRIORS, "Six rows of"))
            ),
        ]
    );

    // A file named for it.
    let tree = crediting_tree("credited-file-name");
    write(&tree, "guides/zorblax-notes.md", "nothing\n");
    assert!(
        naming(&validate(&tree))
            .iter()
            .any(|(_, line)| line.is_none())
    );
}

#[test]
fn only_the_repositories_the_entry_names_are_citable() {
    // Another repository of the same owner, whose licence nobody read.
    let tree = crediting_tree("credited-unlisted");
    change(&tree, GUIDE, "https://example.org/guide", UNLISTED);
    let line = line_of(&tree, GUIDE, UNLISTED);
    assert_eq!(
        naming(&validate(&tree)),
        vec![(GUIDE.to_string(), Some(line))]
    );

    // A repository whose name only begins like a listed one.
    let tree = crediting_tree("credited-longer-name");
    change(
        &tree,
        GUIDE,
        "https://example.org/guide",
        &format!("{REPO}s"),
    );
    assert_eq!(naming(&validate(&tree)).len(), 1);

    // A second refused term inside an accepted address.
    let tree = crediting_tree("credited-second-term");
    change(
        &tree,
        GUIDE,
        "https://example.org/guide",
        &format!("{REPO}/quuxly"),
    );
    assert_eq!(naming(&validate(&tree)).len(), 1);

    // An address that climbs from a listed repository to another one, and one whose prefix ends
    // where a name goes on.
    for (i, path) in ["/../another-spark", "/%2e%2E/another-spark", "/./../x"]
        .into_iter()
        .enumerate()
    {
        let tree = crediting_tree(&format!("credited-climbs-{i}"));
        change(
            &tree,
            GUIDE,
            "https://example.org/guide",
            &format!("{REPO}{path}"),
        );
        assert_eq!(naming(&validate(&tree)).len(), 1, "{path}");
    }
}

#[test]
fn the_front_page_of_a_repository_is_citable() {
    for (i, rest) in ["", "/", "#speed", "?tab=readme#speed", "/issues/7"]
        .into_iter()
        .enumerate()
    {
        let tree = crediting_tree(&format!("credited-front-page-{i}"));
        change(
            &tree,
            GUIDE,
            "https://example.org/guide",
            &format!("{REPO}{rest}"),
        );
        let report = validate(&tree);
        assert_eq!(naming(&report), vec![], "{rest}: {}", report.to_text());
    }
}

/// A refused term that holds a credited name is another name: it stays refused in an accepted
/// address and in the files that give credit.
#[test]
fn a_longer_refused_term_is_not_excused_by_a_credited_name() {
    let longer = temp_dir("credited-longer-terms").join("denylist.txt");
    std::fs::write(
        &longer,
        "zorblax\nzorblax-studio\nframble zorblax\nzorblax/one-spark\n",
    )
    .unwrap();
    let found = |tree: &Path| {
        let report = kb::checks::validate(tree, &options(Some(&longer), None)).unwrap();
        naming(&report)
    };
    // The entry that is the repository's own full name is the credited name itself.
    let tree = crediting_tree("credited-longer-own");
    change(&tree, GUIDE, "https://example.org/guide", PAGE);
    assert_eq!(found(&tree), vec![]);

    let tree = crediting_tree("credited-longer-address");
    let address = format!("{REPO}/blob/0123/zorblax-studio.md");
    change(&tree, GUIDE, "https://example.org/guide", &address);
    assert_eq!(found(&tree).len(), 1);

    let tree = crediting_tree("credited-longer-credits");
    let sound = [
        "Zorblax Lab, by zorblax (zorblax/one-spark).",
        "See https://example.org/zorblax/one-spark/ and https://example.org/zorblax/one-spark/.",
    ];
    let refused = [
        "Of zorblax-studio.",
        "Of framble zorblax.",
        "Of zorblax/another-spark.",
        "https://example.org/zorblax/another-spark/",
        "https://example.org/zorblax/one-spark/../another-spark",
        "https://example.org/stranger/zorblax-two/",
    ];
    write(
        &tree,
        "NOTICE",
        &[&sound[..], &refused[..]].concat().join("\n"),
    );
    let lines: Vec<Option<usize>> = found(&tree).into_iter().map(|(_, line)| line).collect();
    let expected: Vec<Option<usize>> = (3..=8).map(Some).collect();
    assert_eq!(lines, expected);

    // A repository named like its owner, and a holder of that name, open no other repository.
    let same = ENTRY
        .replace("[one-spark, zorblax-two]", "[zorblax]")
        .replace("Zorblax Lab", "Zorblax");
    let tree = crediting_tree("credited-same-name");
    write(&tree, LIST, &list(&same));
    let section = "## zorblax/zorblax\n\n- Licence: Apache-2.0, Copyright 2026 Zorblax\n- Taken: invented speeds\n- Read: 0123 on 2026-11-01\n";
    write(&tree, "CREDITS.md", section);
    assert_eq!(found(&tree), vec![]);
    write(
        &tree,
        "CREDITS.md",
        &format!("{section}\nOf zorblax/another-spark.\n"),
    );
    assert_eq!(found(&tree), vec![("CREDITS.md".to_string(), Some(7))]);
}

/// The deny-list may hold an address as far as a listed prefix reaches, its last `/` included.
#[test]
fn a_refused_term_that_is_the_prefix_itself_is_excused() {
    for (i, term) in [
        "zorblax/one-spark/",
        "example.org/zorblax/one-spark/",
        "example.org/zorblax",
    ]
    .into_iter()
    .enumerate()
    {
        let terms = temp_dir(&format!("credited-prefix-term-{i}")).join("denylist.txt");
        std::fs::write(&terms, format!("{term}\n")).unwrap();
        let tree = crediting_tree(&format!("credited-prefix-{i}"));
        change(&tree, GUIDE, "https://example.org/guide", PAGE);
        let entry = ENTRY
            .replace("zorblax/\"", "zorblax/one-spark/\"")
            .replace("    repositories: [one-spark, zorblax-two]\n", "");
        write(&tree, LIST, &list(&entry));
        write(&tree, "NOTICE", &format!("See {REPO}/ for it.\n"));
        let report = kb::checks::validate(&tree, &options(Some(&terms), None)).unwrap();
        assert_eq!(naming(&report), vec![], "{term}: {}", report.to_text());
    }
}

/// How this repository is built is no content: a spec, a schema or a test cites no one.
#[test]
fn a_spec_cites_no_credited_source() {
    let tree = crediting_tree("credited-in-a-spec");
    std::fs::create_dir_all(tree.join("specs/K99-example")).unwrap();
    let rel = "specs/K99-example/notes.yaml";
    write(
        &tree,
        rel,
        &format!("sources:\n  - {{ url: \"{PAGE}\" }}\nsource: \"{PAGE}\"\n"),
    );
    let lines: Vec<(String, Option<usize>)> = naming(&validate(&tree));
    assert_eq!(
        lines,
        vec![(rel.to_string(), Some(2)), (rel.to_string(), Some(3))]
    );
}

#[test]
fn the_credit_files_name_credited_sources_and_no_other() {
    let tree = crediting_tree("credited-notice");
    let notice = "Recipes of Zorblax Lab (zorblax/zorblax-two), Apache-2.0.\n";
    write(&tree, "NOTICE", notice);
    let report = validate(&tree);
    assert_eq!(naming(&report), vec![], "{}", report.to_text());

    // Another refused term stays refused there.
    write(&tree, "NOTICE", &format!("{notice}Not of quuxly.\n"));
    assert_eq!(
        naming(&validate(&tree)),
        vec![("NOTICE".to_string(), Some(2))]
    );

    // A file of the same name that is not the repository's own gives no credit.
    let tree = crediting_tree("credited-nested");
    std::fs::create_dir_all(tree.join("specs")).unwrap();
    write(&tree, "specs/CREDITS.md", CREDITS);
    assert!(
        naming(&validate(&tree))
            .iter()
            .all(|(f, _)| f == "specs/CREDITS.md")
    );
    assert!(!naming(&validate(&tree)).is_empty());
}

#[test]
fn every_credited_source_has_its_section() {
    let code = "C11_CREDIT_MISSING";
    // No file at all: one finding per repository, and none shows the name.
    let tree = crediting_tree("credited-no-file");
    std::fs::remove_file(tree.join("CREDITS.md")).unwrap();
    let report = validate(&tree);
    let found = messages(&report, code);
    assert_eq!(found.len(), 2, "{}", report.to_text());
    assert!(found[1].contains("`example-recipes` (its `repositories` entry 2)"));
    assert!(
        !(report.to_text() + &report.to_json().to_string())
            .to_lowercase()
            .contains("zorblax"),
        "the report leaks the deny-listed term"
    );

    // A section without a line it owes, and one that states another licence.
    let tree = crediting_tree("credited-no-read");
    change(&tree, "CREDITS.md", "- Read: 0123 on 2026-11-01\n", "");
    let report = validate(&tree);
    let found = messages(&report, code);
    assert_eq!(found.len(), 2, "{}", report.to_text());
    assert!(found[0].contains("no line `- Read:`"), "{}", found[0]);

    let tree = crediting_tree("credited-other-licence");
    change(&tree, "CREDITS.md", "Licence: Apache-2.0", "Licence: MIT");
    let report = validate(&tree);
    assert!(
        messages(&report, code)
            .iter()
            .all(|m| m.contains("another licence")),
        "{}",
        report.to_text()
    );
    assert_eq!(messages(&report, code).len(), 2);

    // A licence that only begins like the listed one, or that offers another beside it.
    for (i, stated) in [
        "Apache-2.0-like",
        "Apache-2.0 OR GPL-3.0-only",
        "Apache-2.0x",
    ]
    .into_iter()
    .enumerate()
    {
        let tree = crediting_tree(&format!("credited-licence-more-{i}"));
        change(
            &tree,
            "CREDITS.md",
            "Licence: Apache-2.0,",
            &format!("Licence: {stated},"),
        );
        assert_eq!(messages(&validate(&tree), code).len(), 2, "{stated}");
    }
    // A line with nothing on it, and a second section that would state something else.
    let tree = crediting_tree("credited-empty-line");
    change(
        &tree,
        "CREDITS.md",
        "- Read: 0123 on 2026-11-01",
        "- Read: ",
    );
    assert_eq!(messages(&validate(&tree), code).len(), 2);
    let tree = crediting_tree("credited-twice");
    let twice = format!("{CREDITS}\n## zorblax/one-spark\n\n- Licence: GPL-3.0-only\n");
    write(&tree, "CREDITS.md", &twice);
    let report = validate(&tree);
    let found = messages(&report, code);
    assert_eq!(found.len(), 1, "{}", report.to_text());
    assert!(found[0].contains("2 sections"), "{}", found[0]);
}

/// A model hub puts the kind of repository before the owner for all but its models.
#[test]
fn a_dataset_is_credited_by_its_owner_and_name() {
    let hub = "    url_prefix: \"https://example.org/datasets/zorblax/one-spark/\"\n";
    let entry = ENTRY
        .replace("    url_prefix: \"https://example.org/zorblax/\"\n", hub)
        .replace("    repositories: [one-spark, zorblax-two]\n", "");
    let tree = crediting_tree("credited-dataset");
    write(&tree, LIST, &list(&entry));
    change(&tree, "CREDITS.md", ", zorblax/zorblax-two", "");
    let report = validate(&tree);
    assert_eq!(messages(&report, "C11_CREDIT_MISSING"), Vec::<&str>::new());
    assert_eq!(naming(&report), vec![], "{}", report.to_text());
}

/// Figures and text under CC BY 4.0 are used with credit too (D-K19-6).
#[test]
fn a_source_under_cc_by_is_credited_like_the_others() {
    let tree = crediting_tree("credited-cc-by");
    let entry = ENTRY.replace("licence: Apache-2.0", "licence: CC-BY-4.0");
    write(&tree, LIST, &list(&entry));
    change(
        &tree,
        "CREDITS.md",
        "Licence: Apache-2.0",
        "Licence: CC-BY-4.0",
    );
    let report = validate(&tree);
    assert_eq!(messages(&report, "C11_CREDIT_MISSING"), Vec::<&str>::new());
    assert_eq!(messages(&report, "C01_DATA_SCHEMA"), Vec::<&str>::new());
    assert_eq!(naming(&report), vec![], "{}", report.to_text());
}

#[test]
fn the_list_holds_a_credited_entry_to_its_shape() {
    let refused = |name: &str, entry: String| {
        let tree = crediting_tree(name);
        write(&tree, LIST, &list(&entry));
        let report = validate(&tree);
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.code == "C01_DATA_SCHEMA" && f.file == LIST),
            "{name}: {}",
            report.to_text()
        );
    };
    // Only the three licences the rule is for.
    for licence in [
        "AGPL-3.0-only",
        "CC-BY-SA-4.0",
        "CC-BY-NC-4.0",
        "CC-BY-ND-4.0",
    ] {
        refused(
            &format!("credited-{}", licence.to_lowercase()),
            ENTRY.replace("licence: Apache-2.0", &format!("licence: {licence}")),
        );
    }
    // An owner alone, with no repository named, is every repository of theirs.
    refused(
        "credited-owner",
        ENTRY.replace("    repositories: [one-spark, zorblax-two]\n", ""),
    );
    refused(
        "credited-dataset-owner",
        ENTRY
            .replace("    repositories: [one-spark, zorblax-two]\n", "")
            .replace("example.org/zorblax/", "example.org/datasets/zorblax/"),
    );
    // Nor is the kind of repository an owner, with an owner listed as its repository.
    refused(
        "credited-dataset-kind",
        ENTRY
            .replace("example.org/zorblax/", "example.org/datasets/")
            .replace("[one-spark, zorblax-two]", "[zorblax]"),
    );
    // A credited source is cited anywhere: a list of files would say something it does not do.
    refused(
        "credited-cited-in",
        format!("{ENTRY}    cited_in: [results/priors.yaml]\n"),
    );
    // Without credit the entry is what it was: a kind, its files, and no repositories.
    refused("credited-not", ENTRY.replace("    credit: true\n", ""));
}

#[test]
fn a_bundle_carries_the_address_of_a_credited_source() {
    let tree = crediting_tree("credited-bundle");
    change(&tree, GUIDE, "https://example.org/guide", PAGE);
    change(&tree, SERVE, "https://example.org/engine/server", REPO);
    change(&tree, PRIORS, "https://example.org/benchmarks", PAGE);
    let out = temp_dir("credited-bundle-out");
    let compiled = kb::compile::compile(&kb::compile::Options {
        root: tree.clone(),
        channel: "edge".into(),
        out,
        release: Some(1),
        commit: Some("0123456789abcdef0123456789abcdef01234567".to_string()),
        source_date_epoch: Some(1_793_534_400),
        repo: None,
        min_fire_version: None,
        test: false,
        validate: options(Some(&denylist()), None),
    });
    let compiled = match compiled {
        Ok(c) => c,
        Err(kb::compile::Error::Invalid(r)) => panic!("{}", r.to_text()),
        Err(kb::compile::Error::Other(e)) => panic!("{e}"),
    };
    let unpacked = kb::bundle::unpack(
        &std::fs::read(&compiled.bundle_path).unwrap(),
        kb::bundle::Limits::default(),
    )
    .unwrap();
    let results: serde_json::Value =
        serde_json::from_slice(&unpacked["index/results.json"]).unwrap();
    let prior = results["priors"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["sources"][0]["url"] == PAGE)
        .expect("the row keeps the address of its credited source");
    assert!(prior.get("source_refs").is_none(), "{prior}");
    let texts: Vec<String> = unpacked
        .values()
        .map(|d| String::from_utf8_lossy(d).to_string())
        .collect();
    assert!(texts.iter().any(|t| t.contains(&format!("\"{REPO}\""))));

    // The scan of the bundle excepts that address where it is cited, and nothing beside it.
    let deny = kb::naming::DenyList::parse("zorblax\nzorblax lab\nquuxly\n").unwrap();
    let credited = kb::citable::Citable::parse(&read(&tree, LIST))
        .unwrap()
        .credited();
    assert!(kb::compile::scan_bundle(&unpacked, &deny, &credited).is_empty());
    let nothing = kb::citable::Citable::default();
    assert!(!kb::compile::scan_bundle(&unpacked, &deny, &nothing).is_empty());
    let mut spoiled = unpacked.clone();
    let noted = String::from_utf8_lossy(&unpacked["index/results.json"]).replacen(
        "\"id\":\"prior.",
        &format!("\"aside\":\"{PAGE}\",\"id\":\"prior."),
        1,
    );
    spoiled.insert("index/results.json".into(), noted.into_bytes());
    assert_eq!(
        kb::compile::scan_bundle(&spoiled, &deny, &credited),
        vec!["index/results.json:1".to_string()]
    );
}

#[test]
fn a_credited_source_with_a_kind_keeps_its_neutral_reference() {
    let tree = crediting_tree("credited-kind");
    write(
        &tree,
        LIST,
        &list(&format!("{ENTRY}    kind: open-community-data\n")),
    );
    let citable = kb::citable::Citable::parse(&read(&tree, LIST)).unwrap();
    let source = serde_json::json!({ "url": PAGE, "read": "2026-11-01" });
    let mut index = serde_json::json!({
        "priors": [{ "id": "prior.a", "basis": "derived", "sources": [source] }],
        "articles": [{ "id": "guide.a", "sources": [source] }]
    });
    assert_eq!(citable.neutralise(&mut index), 1);
    assert_eq!(
        index,
        serde_json::json!({
            "priors": [{ "id": "prior.a", "basis": "derived", "sources": [source],
                "source_refs": [{ "kind": "open-community-data", "ref": "prior.a", "read": "2026-11-01" }] }],
            "articles": [{ "id": "guide.a", "sources": [source] }]
        })
    );
}

/// An address two entries hold is a credited one, whichever entry comes first.
#[test]
fn the_order_of_the_list_hides_no_credit() {
    let plain = "  - id: example-rows\n    kind: open-community-data\n    url_prefix: \"https://example.org/zorblax/\"\n    licence: MIT\n    what: Invented rows.\n    cited_in: [results/priors.yaml]\n    decided: 2026-11-01\n    by: nobody\n";
    let source = serde_json::json!({ "url": PAGE, "read": "2026-11-01" });
    for entries in [format!("{plain}{ENTRY}"), format!("{ENTRY}{plain}")] {
        let citable = kb::citable::Citable::parse(&list(&entries)).unwrap();
        let mut index = serde_json::json!({
            "articles": [{ "id": "guide.a", "sources": [source] }],
            "priors": [{ "id": "prior.a", "basis": "derived", "sources": [source] }]
        });
        citable.neutralise(&mut index);
        assert_eq!(index["articles"][0]["sources"][0], source);
        assert_eq!(index["priors"][0]["sources"][0], source);
    }
}

/// Run `kb naming-check` over `input` on stdin, with the list of `tree`.
fn naming_check(tree: &Path, input: &str) -> (i32, String) {
    use std::io::Write as _;
    let mut child = Command::new(kb_bin())
        .args(["naming-check", "-", "--citable"])
        .arg(tree.join(LIST))
        .arg("--denylist")
        .arg(denylist())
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
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).to_string(),
    )
}

fn diff_of(file: &str, added: &[&str]) -> String {
    let mut s = format!(
        "diff --git a/{file} b/{file}\n--- a/{file}\n+++ b/{file}\n@@ -0,0 +1,{} @@\n",
        added.len()
    );
    for l in added {
        s.push_str(&format!("+{l}\n"));
    }
    s
}

#[test]
fn a_diff_accepts_the_same_places() {
    let tree = crediting_tree("credited-diff");
    let field = format!("  - {{ url: \"{PAGE}\", read: 2026-11-01 }}");
    let row = format!("{{\"source\":\"public\",\"source_url\":\"{PAGE}\"}}");
    let good = diff_of(GUIDE, &[&field])
        + &diff_of(SERVE, &[&field])
        + &diff_of(ROWS, &[&row])
        + &diff_of("CREDITS.md", &["## zorblax/one-spark", "- Zorblax Lab"])
        + &diff_of(
            LIST,
            &[
                "    url_prefix: \"https://example.org/zorblax/\"",
                "    repositories: [one-spark, zorblax-two]",
                "      - zorblax-two",
                "    names: [\"Zorblax Lab\"]",
            ],
        );
    let (code, text) = naming_check(&tree, &good);
    assert_eq!(code, 0, "{text}");

    // A hunk's header repeats the title of the section it stands in, and a longer name is read
    // before a shorter one it holds.
    let longer = ENTRY.replace(
        "[\"Zorblax Lab\"]",
        "[\"Zorblax Lab\", \"Zorblax Lab of Old\"]",
    );
    let tree_of_longer = crediting_tree("credited-diff-longer");
    write(&tree_of_longer, LIST, &list(&longer));
    let header = diff_of("NOTICE", &["  One line more."]).replace(
        "+1,1 @@",
        "+1,1 @@ Recipes of Zorblax Lab (zorblax/one-spark)",
    );
    let names = diff_of(
        LIST,
        &["    names: [\"Zorblax Lab of Old\", \"Zorblax Lab\"]"],
    );
    let (code, text) = naming_check(&tree_of_longer, &(header + &names));
    assert_eq!(code, 0, "{text}");

    // The credit files are the repository's own two, and a name is accepted once on a line.
    let nested = diff_of("specs/K99/NOTICE", &["Of Zorblax Lab."])
        + &diff_of(LIST, &["    names: [\"Zorblax Lab\"]  # Zorblax Lab"]);
    let (code, text) = naming_check(&tree, &nested);
    assert_eq!(code, 1);
    for line in [5, 10] {
        assert!(text.contains(&format!("-:{line}: C09_NAMING")), "{text}");
    }

    // A comment, prose, another repository, the list's own description, and a file that can hold no
    // citation.
    let bad = diff_of(GUIDE, &[&format!("# {PAGE}"), "The zorblax recipes."])
        + &diff_of(SERVE, &[&format!("  url: {UNLISTED}")])
        + &diff_of(LIST, &["    what: The recipes of zorblax-two."])
        + &diff_of("tools/src/main.rs", &[&field]);
    let (code, text) = naming_check(&tree, &bad);
    assert_eq!(code, 1);
    for line in [5, 6, 11, 16, 21] {
        assert!(text.contains(&format!("-:{line}: C09_NAMING")), "{text}");
    }
    assert_eq!(text.lines().count(), 5, "{text}");
    // A commit message names nobody.
    let (code, _) = naming_check(&tree, &format!("feat: recipes\n\nurl: {PAGE}\n"));
    assert_eq!(code, 1);
}
