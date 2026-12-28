//! The unverified tier (spec K13, §8): the candidates' lines, their two hand-written tables and
//! their generated summary are held to their schemas and to each other.
//!
//! A candidate is generated, so most of these checks ask one question in several ways: is this
//! what `kb candidates build` writes? A line in the wrong shard, out of order, not in canonical
//! form, with a licence block that is not the table's, or a build that is already a curated pin,
//! was edited by hand or made against another checkout.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::pins;
use crate::candidates::{self, Licences, Sources};
use crate::findings::Findings;
use crate::repo::{Doc, Kb, Row};
use crate::schemas;
use crate::util::canonical_json;

const SOURCES_REL: &str = "candidates/sources.yaml";
const LICENCES_REL: &str = "candidates/licences.yaml";

fn schema(target: &str, doc: &Doc, findings: &mut Findings) -> bool {
    let errors = schemas::get().validate(target, &doc.value);
    for e in &errors {
        findings.error(
            "C01_CANDIDATE_SCHEMA",
            &doc.rel,
            doc.line(&e.pointer),
            format!(
                "{}: {}",
                if e.pointer.is_empty() {
                    "(top level)"
                } else {
                    &e.pointer
                },
                e.message
            ),
        );
    }
    errors.is_empty()
}

/// Whether an https URL is one the host policy accepts for a download, and why not.
fn url_refused(url: &str, rules: &[pins::HostRule]) -> Option<String> {
    match pins::split_url(url) {
        Err(why) => Some(why),
        Ok((host, path)) => match rules.iter().find(|r| r.host == host) {
            None => Some(format!("host `{host}` is not in policy/hosts.yaml")),
            Some(r) if r.role != "download" => {
                Some(format!("host `{host}` is not a download host"))
            }
            Some(r) if !r.patterns.iter().any(|p| p.is_match(&path)) => Some(format!(
                "the path does not name an immutable revision on `{host}`"
            )),
            Some(_) => None,
        },
    }
}

/// The licence block of a line is the table's, to the letter.
fn licence_block(row: &Row, table: &Licences, findings: &mut Findings) {
    let text = |pointer: &str| row.value.pointer(pointer).and_then(Value::as_str);
    let repo = text("/repo").unwrap_or("");
    let tag = text("/licence/tag").unwrap_or("");
    // The terms are the claimed licence's, or the stricter licence of the model the line itself
    // points to: recomputed from the line's own fields.
    let model = text("/base").unwrap_or(repo);
    let expected = table
        .terms(tag, text("/licence/name"), text("/architecture"), model)
        .ok();
    if expected.as_ref() != row.value.get("licence") {
        findings.error(
            "C11_CANDIDATE_LICENCE",
            &row.rel,
            Some(row.line),
            format!(
                "`{repo}`: its licence block is not what candidates/licences.yaml maps `{tag}` to"
            ),
        );
    }
}

/// The URL of a line's file is one the host policy accepts.
fn file_url(
    row: &Row,
    file: &str,
    sources: &Sources,
    rules: &[pins::HostRule],
    findings: &mut Findings,
) {
    let text = |field: &str| row.value.get(field).and_then(Value::as_str).unwrap_or("");
    let repo = text("repo");
    let url = sources.build_url(repo, text("revision"), file);
    if let Some(why) = url_refused(&url, rules) {
        findings.error(
            "C06_CANDIDATE_URL",
            &row.rel,
            Some(row.line),
            format!("`{repo}`: `{file}`: {why}"),
        );
    }
}

pub fn check(kb: &Kb, findings: &mut Findings) {
    let any = !kb.candidates.is_empty()
        || !kb.candidate_parts.is_empty()
        || kb.candidate_summary.is_some();
    if kb.candidate_sources.is_none() && kb.candidate_licences.is_none() && !any {
        return;
    }
    // The rules were reported by check 6 already; here they are only read.
    let rules = pins::host_rules(kb, &mut Findings::default());

    // sources.yaml: its schema, and both addresses on a download host of the policy.
    let sources = match &kb.candidate_sources {
        None => {
            findings.error(
                "C01_CANDIDATE_SCHEMA",
                SOURCES_REL,
                None,
                "missing: the tier's generator and its checks read the API address, the URL form and the limit from it",
            );
            None
        }
        Some(doc) => {
            let ok = schema("candidates-sources.schema.json", doc, findings);
            let sources = match Sources::from_value(&doc.value) {
                Ok(sources) if ok => Some(sources),
                // What its schema cannot say: a listing that takes repositories with no task
                // needs the architectures that tell their slot.
                Err(e) if ok => {
                    findings.error("C01_CANDIDATE_SCHEMA", &doc.rel, doc.line("/listings"), e);
                    None
                }
                _ => None,
            };
            if let Some(s) = &sources {
                // The architecture names are those of one engine build: when the engine's pin
                // moves, the list is read again (a warning, so that a pin can move first).
                if let Some((engine, build)) = &s.architectures_read_at {
                    match kb.articles.iter().find(|a| a.id() == engine.as_str()) {
                        None => findings.error(
                            "C05_UNRESOLVED_REF",
                            &doc.rel,
                            doc.line("/architectures/engine"),
                            format!("`architectures.engine` names `{engine}`, which is no article"),
                        ),
                        Some(a) => {
                            let pinned = a.meta.value.pointer("/pin/build").and_then(Value::as_str);
                            if pinned != Some(build.as_str()) {
                                findings.warning(
                                    "C05_CANDIDATE_ARCHITECTURES",
                                    &doc.rel,
                                    doc.line("/architectures/build"),
                                    format!(
                                        "the architecture names were read at build `{build}` of `{engine}`, whose pin is now `{}`: read the list again at the pin",
                                        pinned.unwrap_or("not stated")
                                    ),
                                );
                            }
                        }
                    }
                }
                let api_host = pins::split_url(&s.api).map(|(host, _)| host);
                if !api_host
                    .is_ok_and(|h| rules.iter().any(|r| r.host == h && r.role == "download"))
                {
                    findings.error(
                        "C06_CANDIDATE_URL",
                        &doc.rel,
                        doc.line("/hub/api"),
                        "`hub.api` is not on a download host of policy/hosts.yaml",
                    );
                }
                for placeholder in ["{repo}", "{revision}", "{file}"] {
                    if s.url.matches(placeholder).count() != 1 {
                        findings.error(
                            "C06_CANDIDATE_URL",
                            &doc.rel,
                            doc.line("/hub/url"),
                            format!("`hub.url` names `{placeholder}` exactly once"),
                        );
                    }
                }
                let mut ids = BTreeSet::new();
                for (i, l) in s.listings.iter().enumerate() {
                    if !ids.insert(l.id.as_str()) {
                        findings.error(
                            "C01_CANDIDATE_SCHEMA",
                            &doc.rel,
                            doc.line(&format!("/listings/{i}/id")),
                            format!("two listings are named `{}`", l.id),
                        );
                    }
                }
            }
            sources
        }
    };

    // licences.yaml: its schema, classes the policy has, restricted identifiers flagged.
    let licences = match &kb.candidate_licences {
        None => {
            findings.error(
                "C01_CANDIDATE_SCHEMA",
                LICENCES_REL,
                None,
                "missing: a candidate's licence block is what this table maps its tag to",
            );
            None
        }
        Some(doc) => {
            let ok = schema("candidates-licences.schema.json", doc, findings);
            licence_table(kb, doc, findings);
            licence_families(doc, findings);
            ok.then(|| Licences::from_value(&doc.value))
        }
    };

    let ladder = candidates::ladder(kb);
    let place: BTreeMap<&str, usize> = ladder
        .iter()
        .enumerate()
        .map(|(i, l)| (l.as_str(), i))
        .collect();
    let pins_held = candidates::curated_digests(kb);
    let models = candidates::curated_models(kb);
    let model_repo: BTreeMap<&str, &str> = models
        .iter()
        .filter_map(|(repo, id)| id.as_deref().map(|id| (id, repo.as_str())))
        .collect();

    // The form of each line, from the file's own text: canonical JSON, one object a line.
    for (rel, text) in &kb.texts {
        let is_shard = rel.starts_with(candidates::HUB_DIR) && rel.ends_with(".jsonl");
        if !is_shard && rel != candidates::PARTS_REL {
            continue;
        }
        for (i, raw) in text.lines().enumerate() {
            let canonical = serde_json::from_str::<Value>(raw)
                .ok()
                .map(|v| canonical_json(&v));
            if canonical.as_deref().map(str::trim_end) != Some(raw) {
                findings.error(
                    "C05_CANDIDATE_FORM",
                    rel,
                    Some(i + 1),
                    "not a line as `kb candidates build` writes it (canonical JSON, keys sorted, no space, no blank line)",
                );
            }
        }
    }

    let mut seen: BTreeMap<String, (&str, usize)> = BTreeMap::new();
    let mut last: Option<(&str, &str)> = None;
    for row in &kb.candidates {
        let v = &row.value;
        let line = Some(row.line);
        let errors = schemas::get().validate("candidate.schema.json", v);
        for e in &errors {
            findings.error(
                "C01_CANDIDATE_SCHEMA",
                &row.rel,
                line,
                format!("{}: {}", e.pointer, e.message),
            );
        }
        let repo = v.get("repo").and_then(Value::as_str).unwrap_or("");
        if !errors.is_empty() || repo.is_empty() {
            last = None;
            continue;
        }

        // Its shard, its place in it, and no second line for the same repository.
        if row.rel != candidates::shard_rel(&candidates::shard_of(repo)) {
            findings.error(
                "C05_CANDIDATE_SHARD",
                &row.rel,
                line,
                format!(
                    "`{repo}` belongs in {}",
                    candidates::shard_rel(&candidates::shard_of(repo))
                ),
            );
        }
        if let Some((rel, before)) = last
            && rel == row.rel
            && before >= repo
        {
            findings.error(
                "C05_CANDIDATE_ORDER",
                &row.rel,
                line,
                format!("`{repo}` stands after `{before}`: a shard's lines are sorted by `repo` in byte order"),
            );
        }
        last = Some((row.rel.as_str(), repo));
        if let Some((rel, at)) =
            seen.insert(repo.to_ascii_lowercase(), (row.rel.as_str(), row.line))
        {
            findings.error(
                "C05_CANDIDATE_ORDER",
                &row.rel,
                line,
                format!("`{repo}` is a candidate twice (also {rel}:{at}); case is not regarded"),
            );
        }

        if let Some(table) = &licences {
            licence_block(row, table, findings);
        }

        // Builds: labels of the ladder, each once, in the ladder's order; no file that is a pin;
        // every URL one the host policy accepts.
        let mut before: Option<usize> = None;
        for b in v
            .get("builds")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let quant = b.get("quant").and_then(Value::as_str).unwrap_or("");
            let file = b.get("file").and_then(Value::as_str).unwrap_or("");
            // The unquantised types are on the ladder for folder builds only (D-K17-6, K-61): a
            // GGUF build labelled with one is a line the generator never writes.
            let gguf = b.get("format").and_then(Value::as_str) == Some("gguf")
                || file.to_ascii_lowercase().ends_with(".gguf");
            if gguf
                && candidates::UNQUANTISED
                    .iter()
                    .any(|u| u.eq_ignore_ascii_case(quant))
            {
                findings.error(
                    "C05_CANDIDATE_QUANT",
                    &row.rel,
                    line,
                    format!("`{repo}`: a GGUF build is never labelled `{quant}`, an unquantised type the ladder holds for folder builds only (K-61)"),
                );
            }
            match place.get(quant) {
                None => findings.error(
                    "C05_CANDIDATE_QUANT",
                    &row.rel,
                    line,
                    format!("`{repo}`: `{quant}` is not a label of `quant_ladder` in policy/intents.yaml"),
                ),
                Some(at) => {
                    if before.is_some_and(|b| b >= *at) {
                        findings.error(
                            "C05_CANDIDATE_QUANT",
                            &row.rel,
                            line,
                            format!("`{repo}`: `{quant}` repeats or stands out of the ladder's order"),
                        );
                    }
                    before = Some(*at);
                }
            }
            if b.get("sha256")
                .and_then(Value::as_str)
                .is_some_and(|d| pins_held.contains(d))
            {
                findings.error(
                    "C05_CANDIDATE_CURATED",
                    &row.rel,
                    line,
                    format!("`{repo}`: `{file}` is a pin in artifacts/, so it is curated and no candidate"),
                );
            }
            if let Some(s) = &sources {
                file_url(row, file, s, &rules, findings);
            }
        }

        // `like` is exact: a curated model whose hub repository is this line's base or repository.
        if let Some(like) = v.get("like").and_then(Value::as_str) {
            let base = v.get("base").and_then(Value::as_str).unwrap_or("");
            let exact = model_repo
                .get(like)
                .is_some_and(|r| r.eq_ignore_ascii_case(base) || r.eq_ignore_ascii_case(repo));
            if !exact {
                findings.error(
                    "C05_CANDIDATE_LIKE",
                    &row.rel,
                    line,
                    format!("`{repo}`: `{like}` is no curated model whose hub repository is this line's `base` or `repo`"),
                );
            }
        }
    }

    if let Some(s) = &sources
        && kb.candidates.len() > s.limit
    {
        findings.error(
            "C05_CANDIDATE_LIMIT",
            SOURCES_REL,
            None,
            format!(
                "{} candidates, and `limits.candidates` is {}",
                kb.candidates.len(),
                s.limit
            ),
        );
    }

    // One line for each base: no more candidates of one model than the selection holds.
    if let Some(most) = sources.as_ref().and_then(|s| s.per_base) {
        let mut of: BTreeMap<String, usize> = BTreeMap::new();
        for row in &kb.candidates {
            let key = ["base", "repo"]
                .iter()
                .find_map(|k| row.value.get(*k).and_then(Value::as_str));
            if let Some(key) = key {
                *of.entry(key.to_ascii_lowercase()).or_insert(0) += 1;
            }
        }
        for (model, count) in of.iter().filter(|(_, count)| **count > most) {
            findings.error(
                "C05_CANDIDATE_LIMIT",
                SOURCES_REL,
                None,
                format!("{count} candidates stand for `{model}`, and `limits.per_base` is {most}"),
            );
        }
    }

    parts(kb, licences.as_ref(), sources.as_ref(), &rules, findings);
    summary(kb, findings);
}

/// candidates/parts.jsonl (D-K13-30): one line a repository, in order, under the licence table's
/// terms, with files the host policy accepts, and none of them a build of a candidate.
fn parts(
    kb: &Kb,
    licences: Option<&Licences>,
    sources: Option<&Sources>,
    rules: &[pins::HostRule],
    findings: &mut Findings,
) {
    let repo_of = |row: &Row| {
        let repo = row.value.get("repo").and_then(Value::as_str);
        repo.unwrap_or("").to_string()
    };
    let builds_of: BTreeMap<String, &Value> = kb
        .candidates
        .iter()
        .filter_map(|row| Some((repo_of(row), row.value.get("builds")?)))
        .collect();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut before = String::new();
    for row in &kb.candidate_parts {
        let line = Some(row.line);
        let errors = schemas::get().validate("candidate-parts.schema.json", &row.value);
        for e in &errors {
            findings.error(
                "C01_CANDIDATE_SCHEMA",
                &row.rel,
                line,
                format!("{}: {}", e.pointer, e.message),
            );
        }
        if !errors.is_empty() {
            continue;
        }
        let repo = repo_of(row);
        let is_new = seen.insert(repo.to_ascii_lowercase());
        if !is_new || before >= repo {
            findings.error(
                "C05_CANDIDATE_ORDER",
                &row.rel,
                line,
                format!("`{repo}` stands after `{before}`: the lines are sorted by `repo` in byte order, and a repository has one"),
            );
        }
        if let Some(table) = licences {
            licence_block(row, table, findings);
        }
        let files = row.value.get("files").and_then(Value::as_array);
        let mut last = "";
        for file in files.into_iter().flatten() {
            let path = file.get("file").and_then(Value::as_str).unwrap_or("");
            if last >= path {
                findings.error(
                    "C05_CANDIDATE_ORDER",
                    &row.rel,
                    line,
                    format!("`{repo}`: `{path}` stands after `{last}`: the files are sorted by path, each once"),
                );
            }
            last = path;
            let is_build = builds_of
                .get(&repo)
                .and_then(|builds| builds.as_array())
                .is_some_and(|builds| builds.iter().any(|b| b.get("file") == file.get("file")));
            if is_build {
                findings.error(
                    "C05_CANDIDATE_PART",
                    &row.rel,
                    line,
                    format!("`{repo}`: `{path}` is a build of its candidate, so it is no part"),
                );
            }
            if let Some(sources) = sources {
                file_url(row, path, sources, rules, findings);
            }
        }
        before = repo;
    }
}

/// licences.yaml against the licence policy: every class exists there, no tag twice, and an SPDX
/// identifier the policy lists as restricted carries that restriction.
/// The order of the classes and the families of `candidates/licences.yaml` (D-K13-24).
fn licence_families(doc: &Doc, findings: &mut Findings) {
    let table = Licences::from_value(&doc.value);
    let mut err = |pointer: &str, message: String| {
        findings.error(
            "C11_CANDIDATE_LICENCE",
            &doc.rel,
            doc.line(pointer),
            message,
        );
    };
    // Every class a row carries has its place among the classes, once.
    let order = table.strictness();
    let mut seen = BTreeSet::new();
    for (i, class) in order.iter().enumerate() {
        if !seen.insert(class.as_str()) {
            err(
                &format!("/strictness/{i}"),
                format!("`strictness` names `{class}` twice"),
            );
        }
    }
    for (i, t) in doc.value["tags"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
    {
        let class = t.get("class").and_then(Value::as_str).unwrap_or("");
        if !order.iter().any(|c| c == class) {
            err(
                &format!("/tags/{i}"),
                format!("`strictness` does not say where the class `{class}` stands"),
            );
        }
    }
    let mut ids = BTreeSet::new();
    for (i, family) in table.families().iter().enumerate() {
        let at = format!("/families/{i}");
        if !ids.insert(family.id.as_str()) {
            err(&at, format!("two families are named `{}`", family.id));
        }
        if family.row.is_some() && table.family_row(family).is_none() {
            err(
                &at,
                format!("family `{}`: its `row` is no row of this table", family.id),
            );
        }
        if family.architectures.is_empty() && family.bases.is_empty() {
            err(
                &at,
                format!(
                    "family `{}` names no architecture and no repository: nothing points to it",
                    family.id
                ),
            );
        }
    }
}

fn licence_table(kb: &Kb, doc: &Doc, findings: &mut Findings) {
    let policy = kb.policy.get("licences").map(|d| &d.value);
    let classes: BTreeSet<&str> = policy
        .and_then(|p| p.get("classes"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|c| c.get("id").and_then(Value::as_str))
        .collect();
    let restricted: BTreeMap<&str, &str> = policy
        .and_then(|p| p.get("restricted_spdx"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|r| {
            Some((
                r.get("spdx").and_then(Value::as_str)?,
                r.get("restricted").and_then(Value::as_str)?,
            ))
        })
        .collect();
    let mut tags = BTreeSet::new();
    for (i, t) in doc.value["tags"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
    {
        let at = doc.line(&format!("/tags/{i}"));
        let field = |k: &str| t.get(k).and_then(Value::as_str).unwrap_or("");
        let (tag, class, flag) = (field("tag"), field("class"), field("restricted"));
        let name = t.get("name").and_then(Value::as_str);
        if !tags.insert(Licences::key(tag, name)) {
            findings.error(
                "C11_CANDIDATE_LICENCE",
                &doc.rel,
                at,
                format!("`{tag}` is mapped twice"),
            );
        }
        // A name is the licence a card states behind the hub's tag `other`, written as the
        // generator reads it; any other tag is a licence by itself.
        if let Some(name) = name
            && (tag != "other" || candidates::licence_name(name) != name)
        {
            findings.error(
                "C11_CANDIDATE_LICENCE",
                &doc.rel,
                at,
                format!("`{tag}` with the name `{name}`: only the tag `other` carries a name, in lower case"),
            );
        }
        if !classes.contains(class) {
            findings.error(
                "C11_CANDIDATE_LICENCE",
                &doc.rel,
                at,
                format!("`{tag}`: `{class}` is no class of policy/licences.yaml"),
            );
        }
        if let Some(must) = restricted.get(field("spdx"))
            && *must != flag
        {
            findings.error(
                "C11_CANDIDATE_LICENCE",
                &doc.rel,
                at,
                format!("`{tag}`: policy/licences.yaml lists its SPDX identifier as `{must}`, and the table says `{flag}`"),
            );
        }
        // A restriction, its class and its answer on commercial use say one thing.
        let commercial = field("commercial");
        let agree = match flag {
            "none" => class == "permissive" && commercial == "yes",
            "non-commercial" | "research-only" => class == flag && commercial == "no",
            _ => class == flag,
        };
        if !agree {
            findings.error(
                "C11_CANDIDATE_LICENCE",
                &doc.rel,
                at,
                format!("`{tag}`: `class`, `commercial` and `restricted` disagree: with no restriction the class is `permissive` and commercial use `yes`; with one the class is the restriction, and `non-commercial` and `research-only` are `no`"),
            );
        }
        // What a licence restricts is said in words Fire can show; a permissive one says nothing.
        if (class == "permissive") == t.get("says").is_some() {
            findings.error(
                "C11_CANDIDATE_LICENCE",
                &doc.rel,
                at,
                format!("`{tag}`: a row of every class but `permissive` says what its licence restricts (`says`), and a permissive row says nothing"),
            );
        }
    }
}

/// summary.json counts what the shards hold, and is no partial build's.
fn summary(kb: &Kb, findings: &mut Findings) {
    let Some(doc) = &kb.candidate_summary else {
        if !kb.candidates.is_empty() || !kb.candidate_parts.is_empty() {
            findings.error(
                "C05_CANDIDATES_STALE",
                candidates::SUMMARY_REL,
                None,
                "missing: run `kb candidates build`, which writes it with the shards",
            );
        }
        return;
    };
    if !schema("candidates-summary.schema.json", doc, findings) {
        return;
    }
    let held = candidates::tally(kb.candidates.iter().map(|r| &r.value));
    for key in ["candidates", "builds", "shards", "by_licence", "by_quant"] {
        if doc.value.get(key) != held.get(key) {
            findings.error(
                "C05_CANDIDATES_STALE",
                &doc.rel,
                None,
                format!("`{key}` is not what the shards hold: run `kb candidates build` (the file is generated, never edited)"),
            );
        }
    }
    // A summary of before there were parts says nothing of them, and none may be there then.
    let parts_held = candidates::tally_parts(kb.candidate_parts.iter().map(|r| &r.value));
    let parts_stated = doc.value.get("parts");
    let is_stale = match parts_stated {
        Some(stated) => *stated != parts_held,
        None => !kb.candidate_parts.is_empty(),
    };
    if is_stale {
        findings.error(
            "C05_CANDIDATES_STALE",
            &doc.rel,
            None,
            "`parts` is not what candidates/parts.jsonl holds: run `kb candidates build` (the file is generated, never edited)",
        );
    }
    if doc
        .value
        .pointer("/left_out/not-read")
        .and_then(Value::as_u64)
        .is_some_and(|n| n > 0)
    {
        findings.error(
            "C05_CANDIDATES_STALE",
            &doc.rel,
            None,
            "this is a partial build (`left_out.not-read`): finish `kb candidates fetch` and build again before committing",
        );
    }
}
