//! classes/cards.yaml beyond its schema (K14, D-K14-11): the rated memory bandwidth per graphics
//! card.
//!
//! Three things a schema cannot say. A `vram_gib` range that holds nothing answers for no card.
//! A row that states its bus width and its data rate states a bandwidth that is their product
//! over eight, so a figure typed wrong in one of the three is caught here and not on a user's
//! machine. And no two rows may answer for one device: Fire takes the row that answers, and with
//! two it would be the order of a file that decided what a card is rated for.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::findings::Findings;
use crate::repo::{Doc, Kb};

/// How far a rated figure may stand from bus width times data rate over eight, in GB/s: a maker
/// that prints a whole figure rounds it.
const ROUNDING_GBPS: f64 = 0.5;

pub fn check(kb: &Kb, findings: &mut Findings) {
    let Some(d) = &kb.class_cards else {
        return;
    };
    let rows: Vec<&Value> = d
        .value
        .get("cards")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .collect();
    // (vendor id, device id) → the rows that name it.
    let mut by_id: BTreeMap<(String, String), Vec<usize>> = BTreeMap::new();
    for (i, row) in rows.iter().enumerate() {
        let name = name(row);
        if let Some((min, max)) = range(row)
            && min >= max
        {
            findings.error(
                "C01_CARD_RANGE",
                &d.rel,
                d.line(&format!("/cards/{i}/vram_gib")),
                format!("card `{name}`: `vram_gib` from {min} to below {max} holds no memory size, so the row answers for no card"),
            );
        }
        let num = |ptr: &str| row.pointer(ptr).and_then(Value::as_f64);
        if let (Some(bits), Some(rate), Some(rated)) = (
            num("/memory/bus_bits"),
            num("/memory/gbps_per_pin"),
            num("/rated_bandwidth_gbps"),
        ) {
            let product = bits * rate / 8.0;
            if (product - rated).abs() > ROUNDING_GBPS {
                findings.error(
                    "C01_CARD_BANDWIDTH",
                    &d.rel,
                    d.line(&format!("/cards/{i}/rated_bandwidth_gbps")),
                    format!("card `{name}`: `rated_bandwidth_gbps` {rated} is not its {bits}-bit bus times {rate} Gbps over eight ({product})"),
                );
            }
        }
        let vendor = row
            .pointer("/pci/vendor_id")
            .and_then(Value::as_str)
            .unwrap_or("");
        for device in row
            .pointer("/pci/device_ids")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            by_id
                .entry((vendor.to_string(), device.to_string()))
                .or_default()
                .push(i);
        }
    }
    for ((vendor, device), list) in &by_id {
        for (n, &b) in list.iter().enumerate() {
            for &a in &list[..n] {
                if meet(rows[a], rows[b]) {
                    overlap(d, findings, (vendor, device), (a, rows[a]), (b, rows[b]));
                }
            }
        }
    }
}

fn name(row: &Value) -> &str {
    row.get("name").and_then(Value::as_str).unwrap_or("")
}

/// A row's `vram_gib`, as (min, max).
fn range(row: &Value) -> Option<(f64, f64)> {
    Some((
        row.pointer("/vram_gib/min")?.as_f64()?,
        row.pointer("/vram_gib/max")?.as_f64()?,
    ))
}

fn is_laptop(row: &Value) -> bool {
    row.get("form").and_then(Value::as_str) == Some("laptop")
}

/// Whether two rows of one id can answer for one device: on the same kind of machine (a laptop
/// row answers only on a laptop, any other row never there), with memory sizes that meet. A row
/// that states no range answers for every size.
fn meet(a: &Value, b: &Value) -> bool {
    if is_laptop(a) != is_laptop(b) {
        return false;
    }
    match (range(a), range(b)) {
        (Some((a_min, a_max)), Some((b_min, b_max))) => a_min < b_max && b_min < a_max,
        _ => true,
    }
}

fn overlap(
    d: &Doc,
    findings: &mut Findings,
    (vendor, device): (&str, &str),
    (a, first): (usize, &Value),
    (b, second): (usize, &Value),
) {
    let why = match (range(first), range(second)) {
        (Some(_), Some(_)) => "their `vram_gib` ranges meet",
        _ => "one of them states no `vram_gib`, and so answers for every memory size",
    };
    let at = d
        .line(&format!("/cards/{a}/pci"))
        .map(|l| format!(" (line {l})"))
        .unwrap_or_default();
    findings.error(
        "C05_CARD_OVERLAP",
        &d.rel,
        d.line(&format!("/cards/{b}/pci")),
        format!(
            "`{vendor}:{device}` is answered by card `{}` and by card `{}`{at}: {why}",
            name(second),
            name(first)
        ),
    );
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::meet;

    #[test]
    fn rows_of_one_id_meet_unless_their_ranges_or_their_machines_part() {
        let whole = json!({ "form": "desktop" });
        let small = json!({ "form": "desktop", "vram_gib": { "min": 7, "max": 9 } });
        let next = json!({ "form": "desktop", "vram_gib": { "min": 9, "max": 11 } });
        let wide = json!({ "form": "workstation", "vram_gib": { "min": 8, "max": 14 } });
        let laptop = json!({ "form": "laptop" });
        // No range answers for every size.
        assert!(meet(&whole, &small));
        assert!(meet(&whole, &whole));
        // A range ends below its `max`, so two that touch do not meet.
        assert!(!meet(&small, &next));
        assert!(meet(&small, &wide));
        assert!(meet(&next, &wide));
        // A workstation card sits in the same machines as a desktop card; a laptop part does not.
        assert!(!meet(&whole, &laptop));
        assert!(meet(&laptop, &laptop));
    }
}
