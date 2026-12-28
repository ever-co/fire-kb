//! Check 11: licences. Models and engines carry a licence block (the schema requires it: code
//! C11_NO_LICENCE); a restricted licence is flagged, down to the artifacts that carry the weights;
//! a copyleft engine runs as a separate process.

use serde_json::Value;

use crate::findings::Findings;
use crate::index::Index;
use crate::repo::Kb;

/// SPDX prefixes that always carry a non-commercial restriction.
const NON_COMMERCIAL_SPDX: &[&str] = &["CC-BY-NC-", "CC-BY-NC-SA-", "CC-BY-NC-ND-"];

fn spdx_restriction(kb: &Kb, spdx: &str) -> Option<String> {
    if NON_COMMERCIAL_SPDX.iter().any(|p| spdx.starts_with(p)) {
        return Some("non-commercial".into());
    }
    kb.policy
        .get("licences")
        .and_then(|d| d.value.get("restricted_spdx"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|e| e.get("spdx").and_then(Value::as_str) == Some(spdx))
        .and_then(|e| {
            e.get("restricted")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
}

fn is_copyleft(spdx: &str) -> bool {
    spdx.split([' ', '(', ')'])
        .any(|t| t.starts_with("GPL-") || t.starts_with("AGPL-") || t.starts_with("LGPL-"))
}

/// Check one licence block; `ptr` points at it.
fn check_block(
    kb: &Kb,
    rel: &str,
    line: Option<usize>,
    lic: &Value,
    findings: &mut Findings,
) -> String {
    let restricted = lic
        .get("restricted")
        .and_then(Value::as_str)
        .unwrap_or("none")
        .to_string();
    let commercial = lic.get("commercial").and_then(Value::as_str);
    if restricted == "none" && matches!(commercial, Some("no" | "limited")) {
        findings.error(
            "C11_RESTRICTION_NOT_FLAGGED",
            rel,
            line,
            format!(
                "commercial use is `{}` but `restricted` is `none`; name the restriction",
                commercial.unwrap_or("")
            ),
        );
    }
    if let Some(spdx) = lic.get("spdx").and_then(Value::as_str)
        && let Some(want) = spdx_restriction(kb, spdx)
        && restricted == "none"
    {
        findings.error(
            "C11_RESTRICTION_NOT_FLAGGED",
            rel,
            line,
            format!("licence `{spdx}` is {want}, but `restricted` is `none`"),
        );
    }
    restricted
}

pub fn check(kb: &Kb, ix: &Index, findings: &mut Findings) {
    for a in &kb.articles {
        let m = &a.meta.value;
        let Some(lic) = m.get("licence") else {
            continue;
        };
        let line = a.meta.line("/licence");
        match a.ty() {
            "engine" => {
                if let Some(spdx) = lic.get("spdx").and_then(Value::as_str)
                    && is_copyleft(spdx)
                    && lic.get("boundary").and_then(Value::as_str) != Some("separate-process")
                {
                    findings.error(
                        "C11_COPYLEFT_BOUNDARY",
                        &a.rel,
                        line,
                        format!("`{spdx}` is copyleft: Fire only launches it, so `boundary: separate-process` is required"),
                    );
                }
                check_block(kb, &a.rel, line, lic, findings);
            }
            "model" => {
                let restricted = check_block(kb, &a.rel, line, lic, findings);
                // The weights carry the same restriction, so the consent flag follows the download.
                if restricted != "none" {
                    for (i, art) in m
                        .get("artifacts")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .enumerate()
                    {
                        let Some(id) = art.get("artifact").and_then(Value::as_str) else {
                            continue;
                        };
                        if let Some(pin) = ix.pins.get(id)
                            && pin.str("restricted").unwrap_or("none") != restricted
                        {
                            findings.error(
                                "C11_ARTIFACT_RESTRICTION",
                                &a.rel,
                                a.meta.line(&format!("/artifacts/{i}/artifact")),
                                format!("the model is `{restricted}` but artifact `{id}` is not marked `restricted: {restricted}`"),
                            );
                        }
                    }
                    // A family whose members are restricted is not "permissive".
                    if let Some(fam) = m
                        .get("family")
                        .and_then(Value::as_str)
                        .and_then(|f| ix.articles.get(f))
                        && fam.meta.value.get("licence_class").and_then(Value::as_str)
                            == Some("permissive")
                    {
                        findings.error(
                            "C11_RESTRICTION_NOT_FLAGGED",
                            &fam.rel,
                            fam.meta.line("/licence_class"),
                            format!(
                                "family is `permissive` but member `{}` is `{restricted}`",
                                a.id()
                            ),
                        );
                    }
                }
            }
            _ => {
                check_block(kb, &a.rel, line, lic, findings);
            }
        }
    }
    if let Some(d) = &kb.brains {
        for (i, b) in d
            .value
            .get("brains")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            if let Some(lic) = b.get("licence") {
                check_block(
                    kb,
                    &d.rel,
                    d.line(&format!("/brains/{i}/licence")),
                    lic,
                    findings,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copyleft() {
        assert!(is_copyleft("GPL-3.0-only"));
        assert!(is_copyleft("MIT OR AGPL-3.0-or-later"));
        assert!(!is_copyleft("Apache-2.0"));
    }
}
