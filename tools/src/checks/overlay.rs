//! The test catalogue (spec K16): what `test/` may add to the catalogue, what it may stand in place
//! of, and the names it gives what it adds.
//!
//! Run over both trees. Over the catalogue it holds one rule: no id of the catalogue is a test
//! entry's (D-K16-5). Over the test tree it holds the rest: the list of replacements
//! (`test/overlay.yaml`, D-K16-4), the two files that are never replaced, an edited copy held to the
//! catalogue's file it was made from, and the names of what `test/` adds.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::findings::Findings;
use crate::repo::{Doc, Kb, TEST_DIR, TEST_OVERLAY, TEST_README, Tree};
use crate::schemas;
use crate::util::{normalise_text, sha256_hex};

/// The prefix of the name of every article and pin `test/` adds (D-K16-5).
pub const TEST_PREFIX: &str = "test-";

/// Files a test build never replaces: it downloads from the hosts a public release allows, under
/// its licence policy, and the naming rule's one exception stays the catalogue's (D-K16-4).
const NEVER_REPLACED: &[&str] = &[
    "policy/hosts.yaml",
    "policy/licences.yaml",
    "policy/citable-sources.yaml",
];

/// Every article and pin id of a tree.
pub fn ids(kb: &Kb) -> BTreeSet<String> {
    kb.articles
        .iter()
        .map(|a| a.id().to_string())
        .chain(pins(kb).map(|(_, _, id)| id.to_string()))
        .collect()
}

/// `known`: the catalogue's ids, for the test tree (see [`ids`]).
pub fn check(kb: &Kb, known: Option<&BTreeSet<String>>, findings: &mut Findings) {
    match kb.tree {
        Tree::Catalogue => catalogue_ids(kb, findings),
        Tree::Test => {
            if !kb.test_readme {
                findings.error(
                    "C16_TEST_README",
                    TEST_DIR,
                    None,
                    format!(
                        "{TEST_README} is missing: it says what a test build is, and a test build carries it as its mark (spec K16, D-K16-6)"
                    ),
                );
            }
            replacements(kb, findings);
            added_ids(kb, known, findings);
        }
    }
}

/// The name part of an article id (`model.test-x` → `test-x`), or a pin's whole id.
fn name_of(id: &str) -> &str {
    id.split_once('.').map_or(id, |(_, name)| name)
}

fn is_test_name(name: &str) -> bool {
    name.starts_with(TEST_PREFIX)
}

/// No article or pin of the catalogue takes a test entry's name.
fn catalogue_ids(kb: &Kb, findings: &mut Findings) {
    for a in &kb.articles {
        if is_test_name(name_of(a.id())) {
            findings.error(
                "C16_TEST_ID",
                &a.rel,
                a.meta.line("/id"),
                format!(
                    "`{}`: a name that starts with `{TEST_PREFIX}` is a test entry's, and test entries live under {TEST_DIR}/ (spec K16, D-K16-5)",
                    a.id()
                ),
            );
        }
    }
    for (doc, i, id) in pins(kb) {
        if is_test_name(id) {
            findings.error(
                "C16_TEST_ID",
                &doc.rel,
                doc.line(&format!("/{i}/id")),
                format!(
                    "pin `{id}`: a name that starts with `{TEST_PREFIX}` is a test pin's, and test pins live under {TEST_DIR}/ (spec K16, D-K16-5)"
                ),
            );
        }
    }
}

/// What `test/` adds is named as a test entry: an id of the test tree that the catalogue does not
/// have, in a file `test/` adds or in one it stands in place of (a pin added to a replaced group).
fn added_ids(kb: &Kb, known: Option<&BTreeSet<String>>, findings: &mut Findings) {
    let laid = |rel: &str| kb.overlay.contains_key(rel);
    let added = |rel: &str, id: &str| match known {
        Some(known) => laid(rel) && !known.contains(id),
        None => kb.overlay.get(rel) == Some(&false),
    };
    for a in kb.articles.iter().filter(|a| added(&a.rel, a.id())) {
        if !is_test_name(name_of(a.id())) {
            findings.error(
                "C16_TEST_ID",
                &a.rel,
                a.meta.line("/id"),
                format!(
                    "`{}` is added by {TEST_DIR}/: its name starts with `{TEST_PREFIX}`, so that a plan and a log show it is a test entry (spec K16, D-K16-5)",
                    a.id()
                ),
            );
        }
    }
    for (doc, i, id) in pins(kb).filter(|(doc, _, id)| added(&doc.rel, id)) {
        if !is_test_name(id) {
            findings.error(
                "C16_TEST_ID",
                &doc.rel,
                doc.line(&format!("/{i}/id")),
                format!(
                    "pin `{id}` is added by {TEST_DIR}/: its name starts with `{TEST_PREFIX}` (spec K16, D-K16-5)"
                ),
            );
        }
    }
}

/// Every pin: (its file, its index in the file, its id).
fn pins(kb: &Kb) -> impl Iterator<Item = (&Doc, usize, &str)> {
    kb.artifacts.iter().flat_map(|doc| {
        doc.value
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
            .filter_map(move |(i, pin)| {
                pin.get("id").and_then(Value::as_str).map(|id| (doc, i, id))
            })
    })
}

/// The list of replacements against what `test/` replaces.
fn replacements(kb: &Kb, findings: &mut Findings) {
    let mut listed: BTreeMap<String, (usize, Option<String>)> = BTreeMap::new();
    if let Some(doc) = &kb.test_overlay {
        let errors = schemas::get().validate("test-overlay.schema.json", &doc.value);
        for e in &errors {
            findings.error(
                "C01_DATA_SCHEMA",
                &doc.rel,
                doc.line(&e.pointer),
                format!(
                    "{}: {}",
                    if e.pointer.is_empty() {
                        "(top level)"
                    } else {
                        &e.pointer
                    },
                    e.message
                ),
            );
        }
        if !errors.is_empty() {
            return;
        }
        for (i, r) in doc
            .value
            .get("replaces")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let path = r.get("path").and_then(Value::as_str).unwrap_or("");
            let made_from = r
                .get("made_from")
                .and_then(Value::as_str)
                .map(str::to_string);
            if listed.insert(path.to_string(), (i, made_from)).is_some() {
                findings.error(
                    "C01_DATA_SCHEMA",
                    &doc.rel,
                    doc.line(&format!("/replaces/{i}/path")),
                    format!("`{path}` is listed twice"),
                );
            }
        }
    }
    let line = |i: usize, member: &str| {
        kb.test_overlay
            .as_ref()
            .and_then(|d| d.line(&format!("/replaces/{i}/{member}")))
    };

    // What test/ replaces is listed, and may be replaced at all.
    for (rel, replaces) in &kb.overlay {
        if !*replaces {
            continue;
        }
        let disk = kb.disk_rel(rel);
        if NEVER_REPLACED.contains(&rel.as_str()) {
            findings.error(
                "C16_TEST_REPLACES_FORBIDDEN",
                &disk,
                None,
                format!(
                    "`{rel}` is never replaced in a test build: it downloads from the hosts a public release allows, under the same licence policy and naming rule (spec K16, D-K16-4)"
                ),
            );
        } else if !listed.contains_key(rel) {
            findings.error(
                "C16_TEST_REPLACES_UNLISTED",
                &disk,
                None,
                format!(
                    "this file stands in place of the catalogue's `{rel}` and {TEST_OVERLAY} does not list it with its reason (spec K16, D-K16-4)"
                ),
            );
        }
    }

    // What is listed replaces something, and an edited copy is held to its original.
    for (rel, (i, made_from)) in &listed {
        if kb.overlay.get(rel) != Some(&true) {
            findings.error(
                "C16_TEST_REPLACES_NOTHING",
                TEST_OVERLAY,
                line(*i, "path"),
                format!(
                    "`{rel}` is listed as replaced, and {TEST_DIR}/{rel} does not stand in place of a catalogue file (spec K16, D-K16-4)"
                ),
            );
            continue;
        }
        let Some(made_from) = made_from else {
            continue;
        };
        let original = std::fs::read(kb.root.join(rel))
            .map(|bytes| normalise_text(&String::from_utf8_lossy(&bytes)))
            .map(|text| sha256_hex(text.as_bytes()));
        match original {
            Ok(digest) if digest == *made_from => {}
            Ok(digest) => findings.error(
                "C16_TEST_COPY_STALE",
                TEST_OVERLAY,
                line(*i, "made_from"),
                format!(
                    "{TEST_DIR}/{rel} was made from a catalogue `{rel}` that has changed since (it is now {digest}): carry the change over, then state the new digest (spec K16, D-K16-4)"
                ),
            ),
            Err(e) => findings.error(
                "C00_READ_ERROR",
                rel,
                None,
                format!("cannot read the catalogue's file: {e}"),
            ),
        }
    }
}
