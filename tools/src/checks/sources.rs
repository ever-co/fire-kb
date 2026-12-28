//! Check 7: sources and dates. Every article has a source with a read date (the schema enforces
//! presence; see `schema.rs` for the codes); no date lies in the future; a `reviewed` date past the
//! type's review interval is a warning.

use serde_json::Value;

use crate::findings::Findings;
use crate::repo::{Doc, Kb};
use crate::util::parse_date;

/// Review intervals in days per article type, unless policy/thresholds.yaml overrides them.
pub fn default_interval(ty: &str) -> Option<i64> {
    match ty {
        "engine" | "runtime" | "driver" | "brain" | "provider" => Some(90),
        "model" | "family" => Some(120),
        "class" | "guide" | "tuning" | "fix" => Some(180),
        // Measured results are generated on every release.
        _ => None,
    }
}

pub fn check(kb: &Kb, today: i64, findings: &mut Findings) {
    let overrides = kb
        .policy
        .get("thresholds")
        .and_then(|d| d.value.get("review_interval_days"))
        .cloned();
    for a in &kb.articles {
        let d = &a.meta;
        future_dates(d, today, findings);
        let Some(reviewed) = d
            .value
            .get("reviewed")
            .and_then(Value::as_str)
            .and_then(parse_date)
        else {
            continue;
        };
        let ty = a.ty();
        let interval = overrides
            .as_ref()
            .and_then(|o| o.get(ty))
            .and_then(Value::as_i64)
            .or_else(|| default_interval(ty));
        if let Some(days) = interval
            && today - reviewed > days
        {
            findings.warning(
                "C07_REVIEW_OVERDUE",
                &a.rel,
                d.line("/reviewed"),
                format!(
                    "last reviewed {} days ago; the {ty} review interval is {days} days",
                    today - reviewed
                ),
            );
        }
    }
    let mut docs: Vec<&Doc> = kb.recipes.iter().map(|r| &r.doc).collect();
    docs.extend(kb.scans.iter());
    docs.extend(kb.bench.iter());
    docs.extend(kb.policy.values());
    docs.extend(kb.citable.iter());
    docs.extend(kb.class_rules.iter());
    docs.extend(kb.class_cards.iter());
    docs.extend(kb.priors.iter());
    docs.extend(kb.brains.iter());
    docs.extend(kb.providers.iter());
    docs.extend(kb.questions.iter());
    docs.extend(kb.reasons.iter());
    docs.extend(kb.candidate_sources.iter());
    docs.extend(kb.candidate_licences.iter());
    docs.extend(kb.candidate_summary.iter());
    docs.extend(kb.prompts.iter().map(|p| &p.meta));
    for d in docs {
        future_dates(d, today, findings);
    }
    for row in &kb.published {
        let Some(read) = row.value.get("read").and_then(Value::as_str) else {
            continue;
        };
        if parse_date(read).is_some_and(|day| day > today) {
            let message = format!("{read} is in the future");
            findings.error("C07_FUTURE_DATE", &row.rel, Some(row.line), message);
        }
    }
}

/// Dates that claim to be read, reviewed, verified, derived or decided tomorrow or later.
fn future_dates(d: &Doc, today: i64, findings: &mut Findings) {
    fn walk(v: &Value, ptr: String, out: &mut Vec<(String, String)>) {
        match v {
            Value::Object(m) => {
                for (k, x) in m {
                    let p = format!("{ptr}/{}", crate::yaml::escape_segment(k));
                    if matches!(
                        k.as_str(),
                        "read"
                            | "reviewed"
                            | "date"
                            | "verified"
                            | "pinned"
                            | "derived"
                            | "decided"
                    ) && let Some(s) = x.as_str()
                    {
                        out.push((p.clone(), s.to_string()));
                    }
                    walk(x, p, out);
                }
            }
            Value::Array(a) => {
                for (i, x) in a.iter().enumerate() {
                    walk(x, format!("{ptr}/{i}"), out);
                }
            }
            _ => {}
        }
    }
    let mut dates = Vec::new();
    walk(&d.value, String::new(), &mut dates);
    for (ptr, s) in dates {
        if let Some(day) = parse_date(&s)
            && day > today
        {
            findings.error(
                "C07_FUTURE_DATE",
                &d.rel,
                d.line(&ptr),
                format!("{s} is in the future"),
            );
        }
    }
}
