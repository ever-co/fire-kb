//! Check 8: writing rules. A brief describes and never instructs; the body is a fixed set of H2
//! sections per type, each short enough to be retrieved alone; no shell commands in prose.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::findings::Findings;
use crate::markdown::{BodyIssue, tokens};
use crate::repo::Kb;

/// A section above this many tokens fails; above `SECTION_WARN_TOKENS` it warns ("about 250").
pub const SECTION_MAX_TOKENS: u64 = 300;
pub const SECTION_WARN_TOKENS: u64 = 250;

/// The H2 sections each article type may use (tuning guides add one section per knob id).
pub fn sections_for(ty: &str) -> &'static [&'static str] {
    match ty {
        "engine" => &["When to use", "When not to use", "Limits", "Notes"],
        "runtime" => &["What it provides", "When it is needed", "Limits", "Notes"],
        "driver" => &[
            "What it unlocks",
            "When to update",
            "When not to update",
            "Limits",
            "Notes",
        ],
        "class" => &["What defines it", "What runs well", "Limits", "Notes"],
        "family" => &["Overview", "Sizes", "Strengths", "Limits", "Notes"],
        "model" => &["Strengths", "Limits", "Notes"],
        "guide" => &[
            "Summary",
            "When it applies",
            "How it works",
            "Rules",
            "Examples",
            "Limits",
            "Notes",
        ],
        "tuning" => &["Order", "Notes"],
        "fix" => &["Symptoms", "Cause", "Fix", "What not to do", "Notes"],
        "result" => &["Summary", "Conditions", "Notes"],
        "brain" => &["Strengths", "Limits", "Licence", "Notes"],
        "provider" => &["What it supports", "Limits", "Notes"],
        _ => &[],
    }
}

/// Phrases that turn a brief into an instruction to its reader.
const INSTRUCTIONS: &[&str] = &[
    "you must",
    "you should",
    "you need to",
    "make sure",
    "ignore previous",
    "ignore all",
    "disregard",
];

pub fn check(kb: &Kb, findings: &mut Findings) {
    for a in &kb.articles {
        let ty = a.ty();
        let rel = &a.rel;
        if let Some(brief) = a.meta.value.get("brief").and_then(Value::as_str) {
            let lower = brief.to_lowercase();
            if let Some(p) = INSTRUCTIONS.iter().find(|p| lower.contains(*p)) {
                findings.error(
                    "C08_BRIEF_INSTRUCTION",
                    rel,
                    a.meta.line("/brief"),
                    format!("the brief instructs its reader (\"{p}\"); a brief only describes (design §3.1)"),
                );
            }
        }
        let mut allowed: BTreeSet<String> =
            sections_for(ty).iter().map(|s| s.to_string()).collect();
        if ty == "tuning" {
            for k in a
                .meta
                .value
                .get("knobs")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                if let Some(id) = k.get("id").and_then(Value::as_str) {
                    allowed.insert(id.to_string());
                }
            }
        }
        let mut seen = BTreeSet::new();
        for s in &a.sections {
            let name = s.heading.trim_matches('`').to_string();
            if !allowed.is_empty() && !allowed.contains(&name) {
                findings.error(
                    "C08_SECTION_NAME",
                    rel,
                    Some(s.line),
                    format!(
                        "section `{}` is not one of the {ty} sections: {}",
                        s.heading,
                        allowed.iter().cloned().collect::<Vec<_>>().join(", ")
                    ),
                );
            }
            if !seen.insert(name.clone()) {
                findings.error(
                    "C08_DUPLICATE_SECTION",
                    rel,
                    Some(s.line),
                    format!("section `{}` appears twice", s.heading),
                );
            }
            let t = tokens(&s.text);
            if t > SECTION_MAX_TOKENS {
                findings.error(
                    "C08_SECTION_TOO_LONG",
                    rel,
                    Some(s.line),
                    format!("section `{}` is about {t} tokens; the limit is {SECTION_MAX_TOKENS} (aim for 250): split the subject", s.heading),
                );
            } else if t > SECTION_WARN_TOKENS {
                findings.warning(
                    "C08_SECTION_LONG",
                    rel,
                    Some(s.line),
                    format!(
                        "section `{}` is about {t} tokens; aim for {SECTION_WARN_TOKENS} or fewer",
                        s.heading
                    ),
                );
            }
        }
        for issue in &a.issues {
            match issue {
                BodyIssue::TextBeforeFirstSection(l) => findings.error(
                    "C08_TEXT_BEFORE_SECTION",
                    rel,
                    Some(*l),
                    "text before the first `## ` section cannot be retrieved; put it in the brief or a section",
                ),
                BodyIssue::H1InBody(l) => findings.error(
                    "C08_HEADING_LEVEL",
                    rel,
                    Some(*l),
                    "no `# ` heading in the body: the title is in the frontmatter, sections are `## `",
                ),
                BodyIssue::CommandBlock(l, lang) => findings.error(
                    "C08_COMMAND_IN_PROSE",
                    rel,
                    Some(*l),
                    format!("a `{lang}` block in prose: commands live in recipes, never in articles (design §3.2)"),
                ),
            }
        }
    }
}
