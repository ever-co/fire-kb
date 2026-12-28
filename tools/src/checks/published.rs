//! Published figures (spec K20): what another project measured, one set-up per line of
//! `results/published/<vendor>/<yyyy-mm>.jsonl`. The schema types each field; these checks compare
//! one with another and with `CREDITS.md`.

use std::collections::BTreeMap;

use serde_json::Value;

use super::schema::{CREDIT_LINES, credit_sections, is_licence};
use crate::findings::Findings;
use crate::repo::{Kb, Row};
use crate::schemas;

const SCHEMA: &str = "published-figures.schema.json";
const GITHUB: &str = "https://github.com/";

/// How far one stream may read above the total before the two contradict each other: both are
/// rounded, and a source takes each over its own span.
const ROUNDING: f64 = 1.02;

pub fn check(kb: &Kb, findings: &mut Findings) {
    let credits = kb
        .texts
        .iter()
        .find(|(rel, _)| rel == crate::citable::CREDITS)
        .map(|(_, text)| text.as_str())
        .unwrap_or_default();
    let mut ids: BTreeMap<&str, String> = BTreeMap::new();
    for row in &kb.published {
        let errors = schemas::get().validate(SCHEMA, &row.value);
        for e in &errors {
            let at = if e.pointer.is_empty() {
                "/"
            } else {
                &e.pointer
            };
            refuse(
                row,
                "C01_DATA_SCHEMA",
                format!("{at}: {}", e.message),
                findings,
            );
        }
        if !errors.is_empty() {
            continue;
        }
        let id = text(&row.value, "/id");
        if let Some(previous) = ids.insert(id, format!("{}:{}", row.rel, row.line)) {
            let message = format!("published figures id `{id}` is also used at {previous}");
            refuse(row, "C05_DUPLICATE_ID", message, findings);
        }
        place(row, findings);
        source(row, credits, findings);
        drafting(row, findings);
        figures(row, findings);
    }
}

/// A line stands in the folder of its vendor and in the file of the month it was read.
fn place(row: &Row, findings: &mut Findings) {
    let read = text(&row.value, "/read");
    let vendor = text(&row.value, "/hardware/vendor");
    let month = read.get(..7).unwrap_or_default();
    let wanted = format!("results/published/{vendor}/{month}.jsonl");
    if row.rel != wanted {
        let message = format!("a line of vendor `{vendor}` read on {read} belongs in {wanted}");
        refuse(row, "C05_ID_PATH_MISMATCH", message, findings);
    }
    let measured = text(&row.value, "/measured");
    if measured > read {
        let message = format!("measured on {measured}, after it was read on {read}");
        refuse(row, "C01_PUBLISHED_DATES", message, findings);
    }
}

/// The address names a commit, so the figure can be found again, and the project has its section
/// in `CREDITS.md` under the licence the line states.
fn source(row: &Row, credits: &str, findings: &mut Findings) {
    let url = text(&row.value, "/source_url");
    let mut parts = url.strip_prefix(GITHUB).unwrap_or_default().split('/');
    let owner = parts.next().unwrap_or_default();
    let repository = parts.next().unwrap_or_default();
    let view = parts.next().unwrap_or_default();
    let commit = parts.next().unwrap_or_default();
    let shows_content = matches!(view, "blob" | "tree");
    let is_commit = commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit());
    let names_content = parts
        .next()
        .and_then(|first| first.split(['?', '#']).next())
        .is_some_and(|first| !first.is_empty());
    let stays_there = !crate::citable::climbs(url);
    if !shows_content || !is_commit || !names_content || !stays_there {
        refuse(
            row,
            "C11_PUBLISHED_SOURCE",
            format!(
                "`source_url` is {GITHUB}<owner>/<repository>/blob/<commit>/<file>, with the full commit and no `..` in the path"
            ),
            findings,
        );
        return;
    }
    let sections = credit_sections(credits, &format!("{owner}/{repository}"));
    let [section] = sections.as_slice() else {
        refuse(
            row,
            "C11_PUBLISHED_SOURCE",
            format!(
                "{} has {} sections headed with the source's owner and repository, and one says what is taken",
                crate::citable::CREDITS,
                sections.len()
            ),
            findings,
        );
        return;
    };
    let licence = text(&row.value, "/licence");
    let stated: Vec<&str> = section
        .iter()
        .filter_map(|l| l.strip_prefix(CREDIT_LINES[0]))
        .collect();
    let states_it = !stated.is_empty() && stated.iter().all(|s| is_licence(s, licence));
    if !states_it {
        refuse(
            row,
            "C11_PUBLISHED_SOURCE",
            format!(
                "the source's section of {} states another licence",
                crate::citable::CREDITS
            ),
            findings,
        );
    }
}

/// What was drafted with is stated when something was drafted with it, and only then.
fn drafting(row: &Row, findings: &mut Findings) {
    let method = text(&row.value, "/drafting/method");
    let has = |field: &str| row.value.pointer(&format!("/drafting/{field}")).is_some();
    let drafts = !matches!(method, "none" | "unstated");
    if !drafts && (has("drafter") || has("tokens") || has("commercial")) {
        let message = format!("`drafting.method` is `{method}`, so it names no drafter");
        refuse(row, "C01_PUBLISHED_DRAFTING", message, findings);
    }
    let needs_drafter = matches!(
        method,
        "dflash" | "dflash2" | "dspark" | "eagle3" | "draft-model"
    );
    let says_why = row.value.get("note").is_some();
    if needs_drafter && !has("drafter") && !says_why {
        refuse(
            row,
            "C01_PUBLISHED_DRAFTING",
            format!(
                "`{method}` drafts with a model of its own: name it in `drafter`, or say in `note` that the source does not"
            ),
            findings,
        );
    }
}

/// One figure against another: a range in order, a total no smaller than one of its streams, and
/// no more streams than the engine was started to serve. The last two can be true: a total often
/// counts the time the prompts took and the speed of one stream does not. Then `note` says so.
fn figures(row: &Row, findings: &mut Findings) {
    let served = row
        .value
        .pointer("/settings/streams_max")
        .and_then(Value::as_f64);
    let explained = row.value.get("note").is_some();
    let list = row.value.get("figures").and_then(Value::as_array);
    for (i, figure) in list.into_iter().flatten().enumerate() {
        let number = |field: &str| figure.get(field).and_then(Value::as_f64);
        let streams = number("streams").unwrap_or(1.0);
        let mut wrong = |why: String| {
            let message = format!("/figures/{i}: {why}");
            refuse(row, "C01_PUBLISHED_FIGURE", message, findings);
        };
        if let (Some(low), Some(high)) = (number("tps_low"), number("tps_high"))
            && low > high
        {
            wrong("`tps_low` is above `tps_high`".to_string());
        }
        let total = number("tps").or_else(|| number("tps_high"));
        if let (Some(total), Some(one)) = (total, number("tps_per_stream"))
            && one > total * ROUNDING
            && !explained
        {
            wrong(format!(
                "one stream writes {one} tokens a second and all {streams} write {total}: say in `note` what each counts"
            ));
        }
        let queued = served.is_some_and(|most| streams > most);
        if queued && !explained {
            wrong(format!(
                "{streams} streams on an engine started for fewer: they queued, which `note` says"
            ));
        }
    }
}

fn text<'a>(value: &'a Value, pointer: &str) -> &'a str {
    value
        .pointer(pointer)
        .and_then(Value::as_str)
        .unwrap_or_default()
}

fn refuse(row: &Row, code: &'static str, message: String, findings: &mut Findings) {
    findings.error(code, &row.rel, Some(row.line), message);
}
