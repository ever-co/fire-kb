//! Check 10: provenance. A variant that claims `verified` cites, per entry, an `ours` result row
//! (`row:<row_id>`) or a recorded run (`run:<run_id>`) on the same hardware class.

use serde_json::Value;

use crate::findings::Findings;
use crate::index::Index;
use crate::repo::Kb;

pub fn check(kb: &Kb, ix: &Index, findings: &mut Findings) {
    let _ = ix;
    for r in &kb.recipes {
        let subject = r
            .doc
            .value
            .get("subject")
            .and_then(Value::as_str)
            .unwrap_or("");
        for (vi, v) in r
            .doc
            .value
            .get("variants")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            if v.pointer("/provenance/status").and_then(Value::as_str) != Some("verified") {
                continue;
            }
            let vid = v.get("id").and_then(Value::as_str).unwrap_or("");
            for (ei, e) in v
                .pointer("/provenance/verified_on")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .enumerate()
            {
                let ptr = format!("/variants/{vi}/provenance/verified_on/{ei}");
                let class = e.get("class").and_then(Value::as_str).unwrap_or("");
                let evidence = e.get("evidence").and_then(Value::as_str).unwrap_or("");
                let ok = match evidence.split_once(':') {
                    Some(("row", id)) => kb.rows.iter().any(|row| {
                        let rv = &row.value;
                        rv.get("row_id").and_then(Value::as_str) == Some(id)
                            && rv.get("source").and_then(Value::as_str) == Some("ours")
                            && rv.pointer("/hardware/class").and_then(Value::as_str) == Some(class)
                            && (!subject.starts_with("engine.")
                                || rv.pointer("/engine/id").and_then(Value::as_str)
                                    == Some(subject))
                    }),
                    Some(("run", id)) => kb.runs.iter().any(|run| {
                        let rv = &run.value;
                        rv.get("run_id").and_then(Value::as_str) == Some(id)
                            && rv.get("source").and_then(Value::as_str) == Some("ours")
                            && rv.get("recipe").and_then(Value::as_str) == Some(r.id())
                            && rv.get("variant").and_then(Value::as_str) == Some(vid)
                            && rv.get("class").and_then(Value::as_str) == Some(class)
                            && rv.get("outcome").and_then(Value::as_str) == Some("ok")
                    }),
                    _ => false,
                };
                if !ok {
                    findings.error(
                        "C10_UNVERIFIED_CLAIM",
                        &r.doc.rel,
                        r.doc.line(&ptr),
                        format!(
                            "variant `{vid}` claims verified on {class} with `{evidence}`, but no matching `ours` row or successful run of this variant exists"
                        ),
                    );
                }
            }
        }
    }
}
