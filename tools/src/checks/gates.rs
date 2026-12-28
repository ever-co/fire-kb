//! The release gates' data (spec K10): `gates/release.yaml` against its schema and against what it
//! names — families of the class rules, brains of the catalogue, facts of the machine profile —
//! and every brain record under `brains/eval/` against `ever-fire/brain-eval@1`. What the gates
//! conclude is `kb gate`'s; this check keeps their data well formed where it is written.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::findings::Findings;
use crate::index::Index;
use crate::repo::{Doc, Kb};
use crate::schemas;

const GATE: &str = "release-gate.schema.json";

pub fn check(kb: &Kb, ix: &Index, findings: &mut Findings) {
    if let Some(doc) = &kb.release_gate {
        for e in schemas::get().validate(GATE, &doc.value) {
            findings.error(
                "C01_DATA_SCHEMA",
                &doc.rel,
                doc.line(&e.pointer),
                format!("{}: {}", place(&e.pointer), e.message),
            );
        }
        references(kb, ix, doc, findings);
    }
    for doc in &kb.brain_evals {
        for e in schemas::get().validate(crate::gate::BRAIN_EVAL_SCHEMA, &doc.value) {
            findings.error(
                "C01_DATA_SCHEMA",
                &doc.rel,
                Some(1),
                format!("{}: {}", place(&e.pointer), e.message),
            );
        }
        // brains/eval/<major>/<slug>.json holds the record of brain.<slug>.
        let stem = doc
            .rel
            .rsplit('/')
            .next()
            .and_then(|f| f.strip_suffix(".json"))
            .unwrap_or("");
        if let Some(brain) = doc.value.get("brain").and_then(Value::as_str)
            && brain != format!("brain.{stem}")
        {
            findings.error(
                "C05_ID_PATH_MISMATCH",
                &doc.rel,
                Some(1),
                format!("the record is of `{brain}` and the file is named for `brain.{stem}`"),
            );
        }
    }
}

fn place(pointer: &str) -> &str {
    if pointer.is_empty() {
        "(top level)"
    } else {
        pointer
    }
}

fn references(kb: &Kb, ix: &Index, doc: &Doc, findings: &mut Findings) {
    let families: BTreeSet<&str> = kb
        .class_rules
        .as_ref()
        .and_then(|d| d.value.get("families"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|f| f.get("id").and_then(Value::as_str))
        .collect();
    let v = &doc.value;
    let mut named: Vec<(String, &str)> = Vec::new();
    let list = |key: &str| -> Vec<&str> {
        v.get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect()
    };
    for (i, f) in list("families").into_iter().enumerate() {
        named.push((format!("/families/{i}"), f));
    }
    for (i, m) in v
        .get("model_types")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        for (j, f) in m
            .get("families")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .enumerate()
        {
            named.push((format!("/model_types/{i}/families/{j}"), f));
        }
    }
    let mut cell_ids = BTreeSet::new();
    for (i, c) in v
        .get("cells")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        for (j, f) in c
            .get("families")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .enumerate()
        {
            named.push((format!("/cells/{i}/families/{j}"), f));
        }
        if let Some(id) = c.get("id").and_then(Value::as_str)
            && !cell_ids.insert(id)
        {
            findings.error(
                "C05_DUPLICATE_ID",
                &doc.rel,
                doc.line(&format!("/cells/{i}/id")),
                format!("cell `{id}` is listed twice"),
            );
        }
        for fact in c
            .get("facts")
            .and_then(Value::as_object)
            .into_iter()
            .flat_map(|o| o.keys())
        {
            if let Err(why) = super::predicates::resolve(fact) {
                findings.error(
                    "C04_UNKNOWN_FACT",
                    &doc.rel,
                    doc.line(&format!("/cells/{i}/facts")),
                    format!("/cells/{i}/facts: {why}"),
                );
            }
        }
    }
    if !families.is_empty() {
        for (ptr, f) in named {
            if !families.contains(f) {
                findings.error(
                    "C05_UNRESOLVED_REF",
                    &doc.rel,
                    doc.line(&ptr),
                    format!("{ptr}: `{f}` is not a family of classes/rules.yaml"),
                );
            }
        }
    }
    for (i, b) in list("brains").into_iter().enumerate() {
        if !ix.brains.contains(b) {
            findings.error(
                "C05_UNRESOLVED_REF",
                &doc.rel,
                doc.line(&format!("/brains/{i}")),
                format!("/brains/{i}: `{b}` is not a brain of brains/catalogue.yaml"),
            );
        }
    }
}
