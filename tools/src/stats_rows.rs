//! Whether a `stats-rows` pull request only adds rows, so CI may merge it by itself (K09, D-K09-8;
//! Fire's `KR-82`).
//!
//! Two checkouts are compared file by file — the base branch's and the pull request's — so the
//! answer does not depend on how either was fetched. The pull request may change two kinds of path
//! only: a row file, `results/rows/<family>/<yyyy-mm>.jsonl`, by adding lines at its end, and the
//! generated `results/measured.json`. It must add at least one row. Anything else — a line of the
//! base changed or removed, a file removed, any other path — and the job leaves the pull request
//! to a reviewer. Every other check (each row's schema, the generated file's freshness) is
//! `kb validate`'s and has run before this one.

use std::collections::BTreeMap;
use std::path::Path;

use crate::results::MEASURED_REL;

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Only rows were appended (and the generated file regenerated): CI may merge.
    Mergeable {
        /// Rows added, over every file.
        rows: usize,
        /// The row files that gained them.
        files: Vec<String>,
    },
    /// A reviewer's: why, one sentence per path.
    NotMergeable(Vec<String>),
}

/// Folders that are not the pull request's content: the version control's own, and what local
/// tools write inside a checkout.
const SKIPPED: &[&str] = &[".git", "tools/target", "out", "graphify-out"];

fn walk(root: &Path, dir: &Path, files: &mut BTreeMap<String, Vec<u8>>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let rel = path
            .strip_prefix(root)
            .map_err(std::io::Error::other)?
            .to_string_lossy()
            .replace('\\', "/");
        if SKIPPED.contains(&rel.as_str()) {
            continue;
        }
        let kind = entry.file_type()?;
        if kind.is_dir() {
            walk(root, &path, files)?;
        } else if kind.is_file() {
            files.insert(rel, std::fs::read(&path)?);
        }
    }
    Ok(())
}

/// Every file of a checkout, by its path from the root.
fn files(root: &Path) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mut out = BTreeMap::new();
    walk(root, root, &mut out).map_err(|e| format!("{}: {e}", root.display()))?;
    Ok(out)
}

/// `results/rows/<family>/<yyyy-mm>.jsonl`.
fn is_row_file(rel: &str) -> bool {
    let parts: Vec<&str> = rel.split('/').collect();
    let [results, rows, family, file] = parts.as_slice() else {
        return false;
    };
    let month = file.strip_suffix(".jsonl").unwrap_or("");
    *results == "results"
        && *rows == "rows"
        && !family.is_empty()
        && family
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && month.len() == 7
        && month.as_bytes()[4] == b'-'
        && month
            .chars()
            .enumerate()
            .all(|(i, c)| i == 4 || c.is_ascii_digit())
}

/// The non-empty lines of a text, line endings normalised.
fn lines(bytes: &[u8]) -> Option<Vec<String>> {
    let text = std::str::from_utf8(bytes).ok()?;
    Some(
        text.replace("\r\n", "\n")
            .split('\n')
            .filter(|l| !l.trim().is_empty())
            .map(str::to_string)
            .collect(),
    )
}

/// Compares the pull request's checkout `head` with the base branch's `base`.
///
/// # Errors
///
/// Either checkout cannot be read.
pub fn check(base: &Path, head: &Path) -> Result<Verdict, String> {
    let before = files(base)?;
    let after = files(head)?;
    let mut why = Vec::new();
    let mut rows = 0;
    let mut grown = Vec::new();
    for (rel, old) in &before {
        if !after.contains_key(rel) {
            why.push(format!("{rel}: removed"));
        } else if after[rel] != *old && !is_row_file(rel) && rel != MEASURED_REL {
            why.push(format!(
                "{rel}: changed, and only row files and {MEASURED_REL} may be"
            ));
        }
    }
    for (rel, new) in &after {
        let old = before.get(rel);
        if old == Some(new) {
            continue;
        }
        if rel == MEASURED_REL {
            continue;
        }
        if !is_row_file(rel) {
            if old.is_none() {
                why.push(format!(
                    "{rel}: added, and only row files and {MEASURED_REL} may be"
                ));
            }
            continue;
        }
        let Some(new_lines) = lines(new) else {
            why.push(format!("{rel}: not UTF-8 text"));
            continue;
        };
        let old_lines = match old {
            None => Vec::new(),
            Some(bytes) => match lines(bytes) {
                Some(l) => l,
                None => {
                    why.push(format!("{rel}: the base's file is not UTF-8 text"));
                    continue;
                }
            },
        };
        if new_lines.len() < old_lines.len() || new_lines[..old_lines.len()] != old_lines[..] {
            why.push(format!(
                "{rel}: a line of the base was changed or removed; rows are only ever appended"
            ));
            continue;
        }
        let added = new_lines.len() - old_lines.len();
        if added > 0 {
            rows += added;
            grown.push(rel.clone());
        }
    }
    if why.is_empty() && rows == 0 {
        why.push("no row was added".to_string());
    }
    Ok(if why.is_empty() {
        Verdict::Mergeable { rows, files: grown }
    } else {
        Verdict::NotMergeable(why)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_file_is_named_by_family_and_month() {
        assert!(is_row_file("results/rows/nvidia/2026-11.jsonl"));
        assert!(is_row_file("results/rows/cpu/2027-01.jsonl"));
        for other in [
            "results/rows/nvidia/2026-11.json",
            "results/rows/2026-11.jsonl",
            "results/rows/Nvidia/2026-11.jsonl",
            "results/rows/nvidia/2026-1.jsonl",
            "results/rows/nvidia/x/2026-11.jsonl",
            "results/priors.yaml",
        ] {
            assert!(!is_row_file(other), "{other}");
        }
    }
}
