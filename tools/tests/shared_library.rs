//! A shared library the system must provide (spec K16, R-K16-2; Fire's F02 D-F02-83): the scan kind and the
//! facts a variant reads. Schema only: no specification of the kind is in the knowledge base yet.

mod common;

use std::path::Path;

use common::*;
use kb::findings::Severity;

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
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

const LIBGOMP: &str = "# Synthetic test fixture (not KB content).
id: scan.libgomp
tool: GNU OpenMP runtime
kind: shared-library
library:
  - { os: linux, file: libgomp.so.1 }
sources:
  - { url: \"https://example.org/libgomp\", read: 2026-11-01 }
reviewed: 2026-11-01
";

#[test]
fn a_shared_library_is_named_by_its_file_and_nothing_of_a_store() {
    let d = base_copy("lib-ok");
    write(&d, "scan/libgomp.yaml", LIBGOMP);
    assert_eq!(errors(&d), [], "a library the loader is asked for by name");

    // The kind takes nothing of a store's.
    let d = base_copy("lib-layout");
    write(
        &d,
        "scan/libgomp.yaml",
        &LIBGOMP.replace("library:", "layout: plain-files\nlibrary:"),
    );
    assert!(
        errors(&d)
            .iter()
            .any(|(c, f)| c == "C01_DATA_SCHEMA" && f == "scan/libgomp.yaml")
    );

    // A path is never a library's name.
    let d = base_copy("lib-path");
    write(
        &d,
        "scan/libgomp.yaml",
        &LIBGOMP.replace("file: libgomp.so.1", "file: /usr/lib/libgomp.so.1"),
    );
    assert!(
        errors(&d)
            .iter()
            .any(|(c, f)| c == "C01_DATA_SCHEMA" && f == "scan/libgomp.yaml")
    );

    // Without its library the kind says nothing.
    let d = base_copy("lib-none");
    write(
        &d,
        "scan/libgomp.yaml",
        &LIBGOMP.replace("library:\n  - { os: linux, file: libgomp.so.1 }\n", ""),
    );
    assert!(
        errors(&d)
            .iter()
            .any(|(c, f)| c == "C01_DATA_SCHEMA" && f == "scan/libgomp.yaml")
    );
}

#[test]
fn a_store_names_no_library() {
    let d = base_copy("lib-store");
    let rel = "scan/example-store.yaml";
    let text = std::fs::read_to_string(d.join(rel))
        .unwrap()
        .replace("\r\n", "\n");
    write(
        &d,
        rel,
        &format!("{text}library:\n  - {{ os: linux, file: libgomp.so.1 }}\n"),
    );
    assert!(
        errors(&d)
            .iter()
            .any(|(c, f)| c == "C01_DATA_SCHEMA" && f == rel)
    );
}

#[test]
fn one_library_name_for_each_system() {
    // Fire's F02 D-F02-83: one `{ os, file }` per system the library applies to.
    let d = base_copy("lib-twice");
    write(
        &d,
        "scan/libgomp.yaml",
        &LIBGOMP.replace(
            "  - { os: linux, file: libgomp.so.1 }\n",
            "  - { os: linux, file: libgomp.so.1 }\n  - { os: linux, file: libgomp.so.2 }\n",
        ),
    );
    assert!(
        errors(&d)
            .iter()
            .any(|(c, f)| c == "C01_DATA_SCHEMA" && f == "scan/libgomp.yaml")
    );

    let d = base_copy("lib-two-systems");
    write(
        &d,
        "scan/libgomp.yaml",
        &LIBGOMP.replace(
            "  - { os: linux, file: libgomp.so.1 }\n",
            "  - { os: linux, file: libgomp.so.1 }\n  - { os: windows, file: libgomp-1.dll }\n",
        ),
    );
    assert_eq!(errors(&d), [], "one name for each of two systems");
}

#[test]
fn a_found_list_may_be_null_as_its_description_says() {
    let schemas = kb::schemas::get();
    for value in [
        serde_json::json!({ "found": { "libraries": null, "libraries_missing": null } }),
        serde_json::json!({ "found": { "libraries": ["scan.libgomp"], "libraries_missing": [] } }),
    ] {
        let errs: Vec<_> = schemas
            .validate("machine-profile.schema.json", &value)
            .into_iter()
            .filter(|e| e.pointer.starts_with("/found"))
            .map(|e| format!("{} {}", e.pointer, e.message))
            .collect();
        assert!(errs.is_empty(), "{value}: {errs:?}");
    }
}
