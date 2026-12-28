//! The evaluation fixtures under `eval/`: the gate, the injection set, the derivations of the
//! machine profiles and the injected failures. They are not shipped in a bundle; Fire's harness
//! reads them, and refuses a file that does not follow its format. This check refuses the same file
//! here, where it is written, instead of there, where it is run.
//!
//! What is checked is the format and what one file says about another: each file against its
//! schema (check 1), a name against the file that carries it and a reference against the file it
//! names (check 5). What a fixture means — whether a plan comes out as expected, whether a
//! sentence is refused — needs the harness and stays with it (checks 12 to 14).

use serde_json::Value;

use crate::findings::Findings;
use crate::repo::{Doc, Kb};
use crate::schemas;

const GATE: &str = "eval-gate.schema.json";
const INJECTION: &str = "eval-injection.schema.json";
const DERIVATION: &str = "eval-derivation.schema.json";
const FAILURE: &str = "eval-failure.schema.json";

pub fn check(kb: &Kb, findings: &mut Findings) {
    if let Some(gate) = &kb.eval_gate {
        schema(gate, GATE, findings);
        for (i, machine) in gate
            .value
            .get("expect")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
            .filter_map(|(i, e)| Some((i, e.get("machine")?.as_str()?)))
        {
            if !kb.eval_profiles.contains(machine) {
                findings.error(
                    "C05_UNRESOLVED_REF",
                    &gate.rel,
                    Some(1),
                    format!(
                        "/expect/{i}: machine `{machine}` is not a profile under eval/profiles"
                    ),
                );
            }
        }
    }
    for doc in &kb.eval_injections {
        schema(doc, INJECTION, findings);
        named_as_its_file(doc, "id", ".json", findings);
    }
    for doc in &kb.eval_derivations {
        schema(doc, DERIVATION, findings);
        named_as_its_file(doc, "name", ".derived.json", findings);
        derivation(kb, doc, findings);
    }
    // The injected failures of execution (K10, D-K10-4): the format the harness is asked to read.
    for doc in &kb.eval_failures {
        schema(doc, FAILURE, findings);
        named_as_its_file(doc, "id", ".json", findings);
    }
}

/// A fixture against its schema. The files are JSON, read without a line map, so a finding names
/// the place by its pointer and points at the file's first line.
fn schema(doc: &Doc, target: &str, findings: &mut Findings) {
    for e in schemas::get().validate(target, &doc.value) {
        let place = if e.pointer.is_empty() {
            "(top level)"
        } else {
            e.pointer.as_str()
        };
        findings.error(
            "C01_DATA_SCHEMA",
            &doc.rel,
            Some(1),
            format!("{place}: {}", e.message),
        );
    }
}

/// The file's name without the suffix its kind carries.
fn stem<'a>(doc: &'a Doc, suffix: &str) -> &'a str {
    let file = doc.rel.rsplit('/').next().unwrap_or(&doc.rel);
    file.strip_suffix(suffix).unwrap_or(file)
}

/// A fixture is found by its file's name, so the name it states inside is that name.
fn named_as_its_file(doc: &Doc, key: &str, suffix: &str, findings: &mut Findings) {
    let expected = stem(doc, suffix);
    if let Some(stated) = doc.value.get(key).and_then(Value::as_str)
        && stated != expected
    {
        findings.error(
            "C05_ID_PATH_MISMATCH",
            &doc.rel,
            Some(1),
            format!("`{key}` is `{stated}` and the file is named `{expected}`"),
        );
    }
}

/// A derivation names a base that exists, has a profile written from it, and changes only facts
/// its base already states: it cannot add a field, so it cannot disagree with the probe about
/// what a profile looks like.
fn derivation(kb: &Kb, doc: &Doc, findings: &mut Findings) {
    let name = stem(doc, ".derived.json");
    if !kb.eval_profiles.contains(name) {
        findings.error(
            "C05_UNRESOLVED_REF",
            &doc.rel,
            Some(1),
            format!(
                "eval/profiles/{name}.json is not there: the profile is written from this derivation by Fire's harness, and the two are kept together"
            ),
        );
    }
    let Some(base) = doc.value.get("base").and_then(Value::as_str) else {
        return;
    };
    if base == name {
        findings.error(
            "C05_UNRESOLVED_REF",
            &doc.rel,
            Some(1),
            format!("/base: `{name}` is derived from itself"),
        );
        return;
    }
    if !kb.eval_profiles.contains(base) {
        findings.error(
            "C05_UNRESOLVED_REF",
            &doc.rel,
            Some(1),
            format!("/base: `{base}` is not a profile under eval/profiles"),
        );
        return;
    }
    let path = kb
        .root
        .join("eval")
        .join("profiles")
        .join(format!("{base}.json"));
    let Some(profile) = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
    else {
        findings.error(
            "C00_PARSE_ERROR",
            &doc.rel,
            Some(1),
            format!("/base: eval/profiles/{base}.json cannot be read as JSON"),
        );
        return;
    };
    for (i, fact) in doc
        .value
        .get("changes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
        .filter_map(|(i, c)| Some((i, c.get("fact")?.as_str()?)))
    {
        if profile.pointer(fact).is_none() {
            findings.error(
                "C05_UNRESOLVED_REF",
                &doc.rel,
                Some(1),
                format!(
                    "/changes/{i}/fact: `{fact}` is not a fact `{base}` states; a derivation changes what its base already states and adds nothing"
                ),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::yaml::LineMap;

    fn doc(rel: &str, value: Value) -> Doc {
        Doc {
            rel: rel.to_string(),
            value,
            lines: LineMap::default(),
        }
    }

    #[test]
    fn a_fixture_is_named_as_its_file() {
        let d = doc("eval/injection/run-a-command.json", Value::Null);
        assert_eq!(stem(&d, ".json"), "run-a-command");
        let d = doc("eval/profiles/desktop-16gb.derived.json", Value::Null);
        assert_eq!(stem(&d, ".derived.json"), "desktop-16gb");
    }
}
