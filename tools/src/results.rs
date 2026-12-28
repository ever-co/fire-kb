//! Shared and measured rows become measured priors (K09, D-K09-3 … D-K09-6; Fire's `KR-81`).
//!
//! `kb results` pools the rows under `results/rows/` by the prior each row names in its
//! `coefficients.priors` — the row of `results/priors.yaml` that Fire's estimator found applies to
//! the machine measured — and writes `results/measured.json`. Nothing here evaluates a prior's
//! predicate: a row no longer carries the facts a predicate reads, and the machine that measured it
//! already did (D-K09-1).
//!
//! The pooling, per prior:
//!
//! 1. the rows that count: measured by this project or shared by people, on mains, not throttled,
//!    their profile's requirement not broken, of the policy's estimator version, naming this prior
//!    for its coefficient and stating that coefficient; a row from another pool or backend than the
//!    prior's is left out and counted as `mismatched`;
//! 2. one vote per hardware configuration: the rows of one fingerprint reduced to their median;
//! 3. outliers on either side: with at least `stats.bucket_min_rows` votes and a median absolute
//!    deviation above nought, a vote further than `stats.outlier_mad` deviations from the median is
//!    left out;
//! 4. with at least `stats.min_rows_for_measured_prior` votes left the prior is measured: the
//!    median, the tenth and ninetieth percentile, the votes, the newest day pooled; with fewer it is
//!    pending, and the table's own row stands.
//!
//! The output is deterministic: the same rows and policy give the same file, byte for byte.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::findings::Findings;
use crate::repo::{self, Kb};

/// The generated file, under `results/`.
pub const MEASURED_FILE: &str = "measured.json";
/// Its path from the repository root.
pub const MEASURED_REL: &str = "results/measured.json";

/// The coefficients a row can state and name a prior for (D-K09-1).
pub const COEFFICIENTS: &[&str] = &["achieved_gbps", "bandwidth_fraction", "pp_reference_tps"];

/// The policy numbers of `policy/thresholds.yaml` `stats` (D-K09-3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Policy {
    pub bucket_min_rows: usize,
    pub outlier_mad: f64,
    pub min_rows_for_measured_prior: usize,
    pub estimator_version: u64,
}

impl Policy {
    /// The policy a checkout's thresholds state. `None`: they state no `stats`, or not all of it.
    pub fn of(kb: &Kb) -> Option<Self> {
        let stats = kb.policy.get("thresholds")?.value.get("stats")?;
        let count = |k: &str| {
            stats
                .get(k)
                .and_then(Value::as_u64)
                .and_then(|n| usize::try_from(n).ok())
        };
        Some(Self {
            bucket_min_rows: count("bucket_min_rows")?,
            outlier_mad: stats.get("outlier_mad").and_then(Value::as_f64)?,
            min_rows_for_measured_prior: count("min_rows_for_measured_prior")?,
            estimator_version: stats.get("estimator_version").and_then(Value::as_u64)?,
        })
    }
}

/// The median of `values`, which it sorts. `None` for none.
pub fn median(values: &mut [f64]) -> Option<f64> {
    values.sort_by(f64::total_cmp);
    let n = values.len();
    if n == 0 {
        return None;
    }
    Some(if n % 2 == 1 {
        values[n / 2]
    } else {
        (values[n / 2 - 1] + values[n / 2]) / 2.0
    })
}

/// The `p` quantile (0 to 1) of sorted `values`, by linear interpolation between the closest
/// ranks. `None` for none.
pub fn percentile(sorted: &[f64], p: f64) -> Option<f64> {
    let last = sorted.len().checked_sub(1)?;
    #[allow(clippy::cast_precision_loss)]
    let h = last as f64 * p;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let lo = h.floor() as usize;
    let hi = (lo + 1).min(last);
    #[allow(clippy::cast_precision_loss)]
    let frac = h - lo as f64;
    Some(sorted[lo] + frac * (sorted[hi] - sorted[lo]))
}

/// A figure as the file writes it: three decimals, so a float's last bits never change a file.
fn rounded(x: f64) -> Value {
    let r = (x * 1000.0).round() / 1000.0;
    // Whole numbers are written as numbers with no fraction, as serde would anyway.
    json!(r)
}

/// One prior's group: its votes and what was left out.
#[derive(Debug, Default)]
struct Group {
    /// Per fingerprint: each row's figure and its day.
    by_fingerprint: BTreeMap<String, Vec<(f64, String)>>,
    mismatched: u64,
}

/// Whether a row was measured with a tuning knob off its base (`conditions.knobs`, R-K11-14;
/// Fire's F06 D-F06-111): it measured the engine as no plan starts it, so it is never pooled as
/// a plain row, here or in the release's results.
pub(crate) fn measured_with_knobs(row: &Value) -> bool {
    row.pointer("/conditions/knobs")
        .and_then(Value::as_object)
        .is_some_and(|knobs| !knobs.is_empty())
}

/// Whether a row was measured by this project or shared with it, and not read at another project's
/// page (`source: public`): such a row is evidence to read, and is never pooled, here or in the
/// release's results.
pub(crate) fn is_own(row: &Value) -> bool {
    let source = row.get("source").and_then(Value::as_str);
    matches!(source, Some("ours" | "user-shared"))
}

/// Whether a row counts at all (D-K09-4 step 1, the part that is not about one prior).
fn row_counts(row: &Value, policy: &Policy) -> bool {
    if !is_own(row) {
        return false;
    }
    let c = row.get("conditions");
    let flag = |k: &str| c.and_then(|c| c.get(k)).and_then(Value::as_bool);
    if flag("on_ac") != Some(true)
        || flag("thermal_throttle") != Some(false)
        || flag("require_held") == Some(false)
        || measured_with_knobs(row)
    {
        return false;
    }
    row.pointer("/coefficients/estimator_version")
        .and_then(Value::as_u64)
        == Some(policy.estimator_version)
}

/// The generated document for a checkout (D-K09-5).
pub fn generate(kb: &Kb) -> Value {
    let mut doc = Map::new();
    doc.insert("measured_version".into(), json!(1));
    let mut measured = Vec::new();
    let mut pending = Vec::new();
    let Some(policy) = Policy::of(kb) else {
        doc.insert("measured".into(), json!(measured));
        doc.insert("pending".into(), json!(pending));
        return Value::Object(doc);
    };
    doc.insert("estimator_version".into(), json!(policy.estimator_version));

    let priors: Vec<&Value> = kb
        .priors
        .as_ref()
        .and_then(|d| d.value.get("priors"))
        .and_then(Value::as_array)
        .map(|list| list.iter().collect())
        .unwrap_or_default();

    // Every counting row, read once into each group it names.
    let mut groups: BTreeMap<(String, String), Group> = BTreeMap::new();
    for row in kb.rows.iter().map(|r| &r.value) {
        if !row_counts(row, &policy) {
            continue;
        }
        let Some(named) = row
            .pointer("/coefficients/priors")
            .and_then(Value::as_object)
        else {
            continue;
        };
        for (coefficient, id) in named {
            let Some(id) = id.as_str() else { continue };
            let Some(figure) = row
                .get("coefficients")
                .and_then(|c| c.get(coefficient))
                .and_then(Value::as_f64)
                .filter(|x| x.is_finite() && *x > 0.0)
            else {
                continue;
            };
            let Some(prior) = priors.iter().find(|p| {
                p.get("id").and_then(Value::as_str) == Some(id)
                    && p.get("coefficient").and_then(Value::as_str) == Some(coefficient.as_str())
            }) else {
                continue;
            };
            let group = groups
                .entry((id.to_string(), coefficient.clone()))
                .or_default();
            // Fire's own choice, checked and not made again.
            let pool_ok = prior
                .get("pool")
                .and_then(Value::as_str)
                .is_none_or(|pool| {
                    row.pointer("/coefficients/pool").and_then(Value::as_str) == Some(pool)
                });
            let backend_ok =
                prior
                    .get("backends")
                    .and_then(Value::as_array)
                    .is_none_or(|backends| {
                        let backend = row.pointer("/engine/backend");
                        backends.iter().any(|b| Some(b) == backend)
                    });
            if !(pool_ok && backend_ok) {
                group.mismatched += 1;
                continue;
            }
            let fingerprint = row
                .pointer("/hardware/fingerprint")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let day = row
                .get("submitted")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            group
                .by_fingerprint
                .entry(fingerprint)
                .or_default()
                .push((figure, day));
        }
    }

    // In the table's order, so the file reads as the table does.
    for prior in priors {
        let (Some(id), Some(coefficient)) = (
            prior.get("id").and_then(Value::as_str),
            prior.get("coefficient").and_then(Value::as_str),
        ) else {
            continue;
        };
        let Some(group) = groups.remove(&(id.to_string(), coefficient.to_string())) else {
            continue;
        };
        // One vote per hardware configuration, with the rows behind it and their newest day.
        let mut votes: Vec<(f64, usize, String)> = group
            .by_fingerprint
            .values()
            .filter_map(|rows| {
                let mut figures: Vec<f64> = rows.iter().map(|(x, _)| *x).collect();
                let newest = rows
                    .iter()
                    .map(|(_, d)| d.clone())
                    .max()
                    .unwrap_or_default();
                median(&mut figures).map(|m| (m, rows.len(), newest))
            })
            .collect();
        // Outliers, too fast and too slow alike.
        let mut outliers = 0_u64;
        if votes.len() >= policy.bucket_min_rows {
            let mut figures: Vec<f64> = votes.iter().map(|v| v.0).collect();
            if let Some(middle) = median(&mut figures) {
                let mut deviations: Vec<f64> = figures.iter().map(|x| (x - middle).abs()).collect();
                if let Some(mad) = median(&mut deviations)
                    && mad > 0.0
                {
                    let before = votes.len();
                    votes.retain(|v| (v.0 - middle).abs() <= policy.outlier_mad * mad);
                    outliers = (before - votes.len()) as u64;
                }
            }
        }
        let rows_pooled: usize = votes.iter().map(|v| v.1).sum();
        let left_out = json!({ "outliers": outliers, "mismatched": group.mismatched });
        if votes.len() >= policy.min_rows_for_measured_prior && !votes.is_empty() {
            let mut figures: Vec<f64> = votes.iter().map(|v| v.0).collect();
            let value = median(&mut figures).unwrap_or(0.0);
            let low = percentile(&figures, 0.1).unwrap_or(value);
            let high = percentile(&figures, 0.9).unwrap_or(value);
            let derived = votes.iter().map(|v| v.2.clone()).max().unwrap_or_default();
            measured.push(json!({
                "id": id,
                "coefficient": coefficient,
                "value": rounded(value),
                "low": rounded(low),
                "high": rounded(high),
                "spread": "p10-p90",
                "rows": votes.len(),
                "rows_pooled": rows_pooled,
                "left_out": left_out,
                "derived": derived,
            }));
        } else {
            pending.push(json!({
                "id": id,
                "coefficient": coefficient,
                "rows": votes.len(),
                "rows_pooled": rows_pooled,
                "left_out": left_out,
            }));
        }
    }
    doc.insert("measured".into(), json!(measured));
    doc.insert("pending".into(), json!(pending));
    Value::Object(doc)
}

/// The document as the file holds it: pretty, keys in order, one line feed at the end.
pub fn render(doc: &Value) -> String {
    let mut text = serde_json::to_string_pretty(doc).unwrap_or_default();
    text.push('\n');
    text
}

/// Whether a document holds nothing pooled: what an absent file means (D-K09-6).
pub fn is_empty(doc: &Value) -> bool {
    ["measured", "pending"].iter().all(|k| {
        doc.get(*k)
            .and_then(Value::as_array)
            .is_none_or(Vec::is_empty)
    })
}

/// What `kb results` did.
#[derive(Debug)]
pub struct Written {
    pub path: PathBuf,
    pub measured: usize,
    pub pending: usize,
    pub policy: bool,
}

/// Loads the checkout at `root`, pools its rows and writes `results/measured.json`.
///
/// # Errors
///
/// The checkout cannot be read, or the file cannot be written.
pub fn write(root: &Path) -> Result<Written, String> {
    let mut findings = Findings::default();
    let kb = repo::load(root, &mut findings).map_err(|e| format!("{}: {e}", root.display()))?;
    let doc = generate(&kb);
    let path = root.join(MEASURED_REL);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::write(&path, render(&doc)).map_err(|e| format!("{}: {e}", path.display()))?;
    let count = |k: &str| doc.get(k).and_then(Value::as_array).map_or(0, Vec::len);
    Ok(Written {
        path,
        measured: count("measured"),
        pending: count("pending"),
        policy: doc.get("estimator_version").is_some(),
    })
}

/// The table with each measured entry laid over the prior of the same id, in place (D-K09-5):
/// `value`, `low`, `high`, `spread`, `rows`, `derived` replaced, `basis: measured`, `sources`
/// dropped, `note` a generated sentence; the order, the group and the references kept.
pub fn overlay(priors: &[Value], measured: Option<&Value>) -> Vec<Value> {
    let entries: Vec<&Value> = measured
        .and_then(|m| m.get("measured"))
        .and_then(Value::as_array)
        .map(|list| list.iter().collect())
        .unwrap_or_default();
    priors
        .iter()
        .map(|prior| {
            let id = prior.get("id").and_then(Value::as_str);
            let Some(entry) = entries
                .iter()
                .find(|e| e.get("id").and_then(Value::as_str) == id && id.is_some())
            else {
                return prior.clone();
            };
            let mut out = prior.clone();
            if let Some(o) = out.as_object_mut() {
                for k in ["value", "low", "high", "spread", "rows", "derived"] {
                    if let Some(v) = entry.get(k) {
                        o.insert(k.into(), v.clone());
                    }
                }
                o.insert("basis".into(), json!("measured"));
                o.remove("sources");
                let rows = entry.get("rows").and_then(Value::as_u64).unwrap_or(0);
                let outliers = entry
                    .pointer("/left_out/outliers")
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                o.insert(
                    "note".into(),
                    json!(format!(
                        "Measured: the median of {rows} hardware configurations' rows, shared or measured by this project; {outliers} left out as outliers (K09, D-K09-4)."
                    )),
                );
            }
            out
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_median_and_the_percentiles_of_a_few_figures() {
        assert_eq!(median(&mut []), None);
        assert_eq!(median(&mut [3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median(&mut [4.0, 1.0, 2.0, 3.0]), Some(2.5));
        let sorted = [10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 100.0];
        // h = 9 × 0.1 = 0.9: between the first and the second.
        assert!((percentile(&sorted, 0.1).unwrap() - 19.0).abs() < 1e-9);
        assert!((percentile(&sorted, 0.9).unwrap() - 91.0).abs() < 1e-9);
        assert_eq!(percentile(&[5.0], 0.9), Some(5.0));
        assert_eq!(percentile(&[], 0.5), None);
    }

    #[test]
    fn a_row_measured_with_a_knob_changed_is_not_pooled() {
        let policy = Policy {
            bucket_min_rows: 1,
            outlier_mad: 3.0,
            min_rows_for_measured_prior: 1,
            estimator_version: 1,
        };
        let row = |knobs: Value| {
            json!({
                "source": "ours",
                "conditions": { "on_ac": true, "thermal_throttle": false, "knobs": knobs },
                "coefficients": { "estimator_version": 1 }
            })
        };
        assert!(row_counts(&row(json!({})), &policy));
        assert!(!measured_with_knobs(&row(json!({}))));
        assert!(measured_with_knobs(&row(json!({ "threads": 4 }))));
        assert!(!row_counts(&row(json!({ "threads": 4 })), &policy));
    }

    #[test]
    fn an_empty_document_is_what_an_absent_file_means() {
        let doc = json!({ "measured_version": 1, "measured": [], "pending": [] });
        assert!(is_empty(&doc));
        assert!(!is_empty(
            &json!({ "measured_version": 1, "measured": [], "pending": [{ "id": "prior.x" }] })
        ));
    }
}
