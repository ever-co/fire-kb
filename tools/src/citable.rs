//! The citable sources: the one exception of the naming rule (check 9; spec K14, D-K14-1 to
//! D-K14-8).
//!
//! A row derived from someone's published data must cite it, and the address of that data can
//! hold a name the naming rule refuses. `policy/citable-sources.yaml` lists the sources whose
//! address may be written, and this module holds a listed name to the one kind of place it is
//! accepted in:
//!
//! - the `url` of an entry of `sources`,
//! - of a row (an item of a list) that states `basis: derived`,
//! - in a file the listed source names in `cited_in`,
//! - where the address starts with the source's `url_prefix`;
//!
//! and, in the list itself, the value of `url_prefix`. Inside an accepted address only the prefix
//! and the names it spells (its path segments) are forgiven; any other deny-listed term still
//! fails, one that holds such a name within it included.
//!
//! A source that states `credit: true` is wider (spec K19, D-K19-1): it is published under the MIT,
//! the Apache-2.0 or the CC BY 4.0 licence, this project uses its content and says so. Its address is accepted
//! wherever a citation stands ([`citations`]) in any file, and its names in the two files that give
//! credit ([`CREDITS`], [`NOTICE`]). Nowhere else either.
//!
//! Two readers. [`Citable::scan_file`] parses a file and accepts an address only at the pointer
//! described above: `kb validate` uses it, and it is the authority. [`Citable::scan_text`] reads
//! a diff, which has no structure to parse, and accepts the shape of a line inside the sections
//! of the files the list names; a commit message, which is no such section, gets no exception.

use std::ops::Range;
use std::sync::OnceLock;

use regex::Regex;
use serde_json::Value;

use crate::markdown;
use crate::naming::DenyList;
use crate::yaml;

/// Where the list lives in a knowledge base.
pub const FILE: &str = "policy/citable-sources.yaml";

/// The file that names every project this repository uses content of (K19, D-K19-4).
pub const CREDITS: &str = "CREDITS.md";

/// The file that carries the notices those projects' licences ask for.
pub const NOTICE: &str = "NOTICE";

/// The lists whose entries cite a source by its `url`.
const CITATION_LISTS: &[&str] = &["sources", "derived_from"];

/// What stands before the owner in the address of a model hub's repository that is no model.
const HUB_KINDS: &[&str] = &["datasets", "spaces"];

/// The fields whose value is itself the address of a source: a result row's, a quality figure's.
const CITATION_FIELDS: &[&str] = &["source_url", "source"];

/// One repository or page of the list. An entry that names several `repositories` is read as one
/// of these for each.
#[derive(Debug, Clone)]
struct Source {
    /// One word for what the data is: what a bundle carries in place of the address.
    kind: Option<String>,
    prefix: String,
    /// The path segments of the prefix.
    names: Vec<String>,
    /// What an accepted address may hold: the prefix itself, and each of its path segments.
    forgiven: Vec<String>,
    cited_in: Vec<String>,
    /// Used with credit (K19): cited anywhere a citation stands, and its address is shipped.
    credited: bool,
    /// The other names it is credited by, such as its copyright holder's.
    credit_names: Vec<String>,
}

impl Source {
    /// Whether `url` is an address of this source. The address of a credited repository itself,
    /// with no slash after it, is one. An address that climbs out of its prefix is not.
    fn covers(&self, url: &str) -> bool {
        if climbs(url) {
            return false;
        }
        let root = self.prefix.strip_suffix('/').unwrap_or(&self.prefix);
        let is_root = url
            .strip_prefix(root)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(['#', '?']));
        url.starts_with(&self.prefix) || (self.credited && is_root)
    }

    /// `<owner>/<repository>` with the two names apart: how `CREDITS.md` and a reader know it. A
    /// model hub puts the kind of repository before the owner for all but its models.
    fn repository(&self) -> Option<(&str, &str)> {
        let kind = self
            .names
            .first()
            .is_some_and(|n| HUB_KINDS.contains(&n.as_str()));
        let mut names = self.names.iter().skip(usize::from(kind));
        Some((names.next()?, names.next()?))
    }
}

/// A credited source as the list states it, for the check of `CREDITS.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credit {
    /// The entry's `id`: what a finding may say.
    pub id: String,
    /// The position of the entry in the list.
    pub entry: usize,
    /// The position of the repository in the entry's `repositories`, when it names any.
    pub repository: Option<usize>,
    /// `<owner>/<repository>`: the heading of its section.
    pub heading: String,
    pub licence: String,
}

/// The list of citable sources. An empty list excepts nothing.
#[derive(Debug, Clone, Default)]
pub struct Citable {
    sources: Vec<Source>,
}

/// One accepted address: the line it stands on, the address, and the names forgiven in it.
type Accepted = (usize, String, Vec<String>);

impl Citable {
    /// Read the list from its parsed document. An entry that is not well formed is left out: the
    /// schema check reports it, and a malformed entry excepts nothing.
    pub fn from_value(v: &Value) -> Citable {
        let sources = v
            .get("sources")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .flat_map(entry_sources)
            .collect();
        Citable { sources }
    }

    /// The credited sources of the list, one per repository (K19, D-K19-4).
    pub fn credits(v: &Value) -> Vec<Credit> {
        let mut out = Vec::new();
        for (entry, s) in v
            .get("sources")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            if !is_credited(s) {
                continue;
            }
            let text = |key: &str| s.get(key).and_then(Value::as_str).unwrap_or_default();
            let repositories = strings(s, "repositories").len();
            for (i, source) in entry_sources(s).into_iter().enumerate() {
                let Some((owner, name)) = source.repository() else {
                    continue;
                };
                out.push(Credit {
                    id: text("id").to_string(),
                    entry,
                    repository: (repositories > 0).then_some(i),
                    heading: format!("{owner}/{name}"),
                    licence: text("licence").to_string(),
                });
            }
        }
        out
    }

    /// The credited sources alone: what a bundle may carry an address of (D-K19-3).
    pub fn credited(&self) -> Citable {
        Citable {
            sources: self
                .sources
                .iter()
                .filter(|s| s.credited)
                .cloned()
                .collect(),
        }
    }

    /// Read the list from the text of its file, for `kb naming-check --citable`. A file that is
    /// not YAML or does not match the list's schema is refused whole.
    pub fn parse(text: &str) -> Result<Citable, String> {
        let (value, _) = yaml::parse(&crate::util::normalise_text(text))
            .map_err(|e| format!("the citable list: {e}"))?;
        let errors = crate::schemas::get().validate("policy-citable-sources.schema.json", &value);
        if let Some(e) = errors.first() {
            return Err(format!(
                "the citable list does not match its schema at `{}`: {}",
                e.pointer, e.message
            ));
        }
        Ok(Citable::from_value(&value))
    }

    pub fn is_empty(&self) -> bool {
        self.sources.is_empty()
    }

    /// Take every cited address out of a compiled value (K14, D-K14-9), except a credited one.
    ///
    /// Wherever an object has a `sources` list, each entry whose `url` starts with a listed
    /// prefix is removed, and a neutral reference is written beside the list, in `source_refs`:
    /// the listed source's `kind`, the object's own `id` as `ref`, and the entry's `read`. A
    /// `sources` list left empty is removed. Returns how many neutral references were written.
    ///
    /// The address of a credited source stays (K19, D-K19-3): the credit travels with the data. On a
    /// derived row it has its neutral reference too when the list states a `kind`, because Fire
    /// says in words what such a row rests on.
    pub fn neutralise(&self, value: &mut Value) -> usize {
        let mut replaced = 0;
        match value {
            Value::Array(items) => {
                for item in items {
                    replaced += self.neutralise(item);
                }
            }
            Value::Object(map) => {
                let id = map
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                let derived = map.get("basis").and_then(Value::as_str) == Some("derived");
                let mut refs = Vec::new();
                if let Some(Value::Array(sources)) = map.get_mut("sources") {
                    sources.retain(|s| {
                        let url = s.get("url").and_then(Value::as_str).unwrap_or_default();
                        let Some(cited) = self.source_of(url) else {
                            return true;
                        };
                        if cited.credited && !derived {
                            return true;
                        }
                        if let Some(kind) = &cited.kind {
                            let mut entry = serde_json::Map::new();
                            entry.insert("kind".into(), Value::String(kind.clone()));
                            entry.insert("ref".into(), Value::String(id.clone()));
                            if let Some(read) = s.get("read") {
                                entry.insert("read".into(), read.clone());
                            }
                            refs.push(Value::Object(entry));
                        }
                        cited.credited
                    });
                    if sources.is_empty() {
                        map.remove("sources");
                    }
                }
                if !refs.is_empty() {
                    replaced += refs.len();
                    map.insert("source_refs".into(), Value::Array(refs));
                }
                for (key, child) in map.iter_mut() {
                    if key != "source_refs" {
                        replaced += self.neutralise(child);
                    }
                }
            }
            _ => {}
        }
        replaced
    }

    /// The names forgiven in `url` when the file `rel` cites it on a derived row: those of the
    /// first listed source that names the file and whose prefix the address starts with.
    fn names_for(&self, rel: &str, url: &str, exact: bool) -> Option<&[String]> {
        self.sources
            .iter()
            .find(|s| s.covers(url) && s.cited_in.iter().any(|p| is_file(p, rel, exact)))
            .map(|s| s.forgiven.as_slice())
    }

    /// The listed source `url` is an address of. A credited one comes first: where two entries
    /// hold one address, the credit is not lost to the order of the list.
    fn source_of(&self, url: &str) -> Option<&Source> {
        self.sources
            .iter()
            .find(|s| s.credited && s.covers(url))
            .or_else(|| self.sources.iter().find(|s| s.covers(url)))
    }

    /// The names forgiven in `url` wherever a citation stands: those of the credited source it
    /// belongs to.
    fn credited_names_for(&self, url: &str) -> Option<&[String]> {
        self.source_of(url)
            .filter(|s| s.credited)
            .map(|s| s.forgiven.as_slice())
    }

    fn has_credited(&self) -> bool {
        self.sources.iter().any(|s| s.credited)
    }

    /// Whether `rel` is the list, a file a listed source names, or, with a credited source, a
    /// file that can hold a citation or gives credit.
    fn concerns(&self, rel: &str, exact: bool) -> bool {
        is_file(FILE, rel, exact)
            || self
                .sources
                .iter()
                .any(|s| s.cited_in.iter().any(|p| is_file(p, rel, exact)))
            || (self.has_credited()
                && (gives_credit(rel, exact) || (Format::of(rel).is_some() && !is_internal(rel))))
    }

    /// Whether `line` of a file that gives credit holds a refused term beside the names of the
    /// credited sources: `<owner>/<repository>`, the address, each name alone, and the names the
    /// list credits it by. A name beside a `/` is part of another address or of another
    /// repository's name, and is refused.
    fn refused_in_credits(&self, deny: &DenyList, line: &str) -> bool {
        if !deny.hits(line) {
            return false;
        }
        let mut accepted = Vec::new();
        for source in self.sources.iter().filter(|s| s.credited) {
            let Some((owner, name)) = source.repository() else {
                continue;
            };
            accepted.extend(name_spans(line, &format!("{owner}/{name}")));
            accepted.extend(name_spans(line, &source.prefix));
            let alone = |span: &Range<usize>| {
                !line[..span.start].ends_with('/') && !line[span.end..].starts_with('/')
            };
            for named in source
                .credit_names
                .iter()
                .map(String::as_str)
                .chain([owner, name])
            {
                accepted.extend(name_spans(line, named).into_iter().filter(alone));
            }
        }
        accepted.retain(|span| !climbs(word_around(line, span)));
        holds_refused(deny, line, &accepted)
    }

    /// Take the addresses of credited sources out of a compiled value, wherever a citation
    /// stands: what the naming rule then reads of a bundle's index (D-K19-3).
    pub fn without_credited(&self, deny: &DenyList, value: &mut Value) {
        let mut found = Vec::new();
        citations(value, "", &mut found);
        for (pointer, url) in found {
            if let Some(names) = self.credited_names_for(&url)
                && !refused_beside(deny, &url, names)
                && let Some(cited) = value.pointer_mut(&pointer)
            {
                *cited = Value::String(String::new());
            }
        }
    }

    /// The 1-based lines of the file `rel` that hold a deny-listed term, after the exception.
    ///
    /// The file is parsed, and an address is accepted only where the structure says it is one:
    /// `sources[].url` of a list item with `basis: derived`, on the line of its key, and for a
    /// credited source every place a citation stands. In a file that gives credit the names of
    /// the credited sources are accepted in its text. A file that does not parse, or that the list
    /// does not concern, is scanned whole.
    ///
    /// `exact`: `rel` is a path from the repository root (`kb validate`). Otherwise it is a path
    /// as a caller typed it, which names a listed file when it ends in one.
    pub fn scan_file(&self, deny: &DenyList, rel: &str, text: &str, exact: bool) -> Vec<usize> {
        let plain = deny.scan(text);
        if plain.is_empty() {
            return plain;
        }
        if gives_credit(rel, exact) && self.has_credited() {
            return text
                .lines()
                .enumerate()
                .filter(|(_, line)| self.refused_in_credits(deny, line))
                .map(|(i, _)| i + 1)
                .collect();
        }
        let accepted = self.addresses(rel, text, exact);
        if accepted.is_empty() {
            return plain;
        }
        text.lines()
            .enumerate()
            .filter(|(i, raw)| {
                let mut line = (*raw).to_string();
                for (at, value, names) in &accepted {
                    if *at == i + 1 {
                        forgive(deny, &mut line, value, names);
                    }
                }
                deny.hits(&line)
            })
            .map(|(i, _)| i + 1)
            .collect()
    }

    /// Every address the structure of `rel` accepts.
    fn addresses(&self, rel: &str, text: &str, exact: bool) -> Vec<Accepted> {
        if !self.concerns(rel, exact) {
            return Vec::new();
        }
        let mut out = Vec::new();
        if self.has_credited() {
            for (line, url) in file_citations(rel, text) {
                if let Some(names) = self.credited_names_for(&url) {
                    out.push((line, url, names.to_vec()));
                }
            }
        }
        let Ok((value, lines)) = yaml::parse(text) else {
            return out;
        };
        let mut found: Vec<(String, String)> = Vec::new();
        if is_file(FILE, rel, exact) {
            // The list says what it lists: each entry's own prefix.
            for (i, s) in value
                .get("sources")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .enumerate()
            {
                if let Some(prefix) = s.get("url_prefix").and_then(Value::as_str)
                    && let Some(names) = forgiven_names(prefix)
                    && let Some(line) = lines.line(&format!("/sources/{i}/url_prefix"))
                {
                    out.push((line, prefix.to_string(), names));
                }
                // A credited entry also names its repositories and the names it is credited by.
                if !is_credited(s) {
                    continue;
                }
                for key in ["repositories", "names"] {
                    for (j, name) in strings(s, key).into_iter().enumerate() {
                        if let Some(line) = lines.line(&format!("/sources/{i}/{key}/{j}")) {
                            out.push((line, name.clone(), vec![name]));
                        }
                    }
                }
            }
            return out;
        }
        derived_row_sources(&value, "", false, &mut found);
        for (pointer, url) in found {
            if let Some(names) = self.names_for(rel, &url, exact)
                && let Some(line) = lines.line(&pointer)
            {
                out.push((line, url, names.to_vec()));
            }
        }
        out
    }

    /// The 1-based lines of `text` that hold a deny-listed term, where `text` is what a caller
    /// piped in: a unified diff, a commit message, any text.
    ///
    /// Inside a diff, in the hunks of a file the list concerns, a line that is no comment and
    /// holds `url:` followed by an address of a listed prefix is accepted for the names the
    /// prefix spells (in the list's own hunks: `url_prefix:`). Whether the row is `derived`
    /// cannot be seen in a diff; `kb validate` sees it. Everything else — the diff's header
    /// lines, the hunks of any other file, text that is no diff — is scanned as it stands.
    ///
    /// A hunk is as long as its header says (`@@ -a,b +c,d @@`), so the lines after it are header
    /// lines again whatever they start with, and a diff with no `diff` line between its files is
    /// read the same way.
    pub fn scan_text(&self, deny: &DenyList, text: &str) -> Vec<usize> {
        let mut file: Option<String> = None;
        // The lines of the old and of the new side the hunk being read still holds.
        let mut left = (0usize, 0usize);
        let mut out = Vec::new();
        for (i, raw) in text.lines().enumerate() {
            let in_hunk = left != (0, 0);
            let hit = if in_hunk
                && let Some(rel) = &file
                && let Some((mark, body)) = hunk_line(raw)
            {
                match mark {
                    '+' => left.1 = left.1.saturating_sub(1),
                    '-' => left.0 = left.0.saturating_sub(1),
                    _ => left = (left.0.saturating_sub(1), left.1.saturating_sub(1)),
                }
                if self.has_credited() && gives_credit(rel, true) {
                    self.refused_in_credits(deny, body)
                } else {
                    let mut line = body.to_string();
                    for (value, names) in self.line_addresses(rel, body) {
                        forgive(deny, &mut line, &value, &names);
                    }
                    deny.hits(&line)
                }
            } else {
                // "\ No newline at end of file" belongs to the line before it; any other line
                // that is no line of the hunk ends it.
                if in_hunk && !raw.starts_with('\\') {
                    left = (0, 0);
                }
                if raw.starts_with("diff ") {
                    file = None;
                } else if let Some(rest) = raw.strip_prefix("+++ ") {
                    file = diff_path(rest).filter(|p| self.concerns(p, false));
                } else if file.is_some()
                    && let Some(counts) = hunk_header(raw)
                {
                    left = counts;
                }
                // After its counts a hunk's header repeats a line of the file above the hunk.
                let repeats_credit = left != (0, 0)
                    && self.has_credited()
                    && file.as_deref().is_some_and(|rel| gives_credit(rel, true));
                if repeats_credit {
                    self.refused_in_credits(deny, raw)
                } else {
                    deny.hits(raw)
                }
            };
            if hit {
                out.push(i + 1);
            }
        }
        out
    }

    /// The addresses the shape of one line of the file `rel` accepts.
    fn line_addresses(&self, rel: &str, line: &str) -> Vec<(String, Vec<String>)> {
        if line.trim_start().starts_with('#') {
            return Vec::new();
        }
        let in_list = is_file(FILE, rel, false);
        let re = if in_list { prefix_field() } else { url_field() };
        let end = comment_start(line);
        let mut credited: Vec<(String, Vec<String>)> = Vec::new();
        if in_list {
            credited = self.listed_names(&line[..end]);
        } else if Format::of(rel).is_some() {
            credited = citation_field()
                .captures_iter(line)
                .filter_map(|c| c.get(1))
                .filter(|m| m.end() <= end)
                .filter_map(|m| {
                    let names = self.credited_names_for(m.as_str())?;
                    Some((m.as_str().to_string(), names.to_vec()))
                })
                .collect();
        }
        let listed = re
            .captures_iter(line)
            .filter_map(|c| c.get(1))
            .filter(|m| m.end() <= end)
            .filter_map(|m| {
                let value = m.as_str();
                let names = if in_list {
                    forgiven_names(value)?
                } else {
                    self.names_for(rel, value, false)?.to_vec()
                };
                Some((value.to_string(), names))
            });
        credited.extend(listed);
        credited
    }

    /// The names a line of the list itself may hold: those of its credited sources, on a line that
    /// is an item of a list or the field `repositories` or `names`.
    fn listed_names(&self, line: &str) -> Vec<(String, Vec<String>)> {
        if !name_list_line().is_match(line) {
            return Vec::new();
        }
        // Once each, though several repositories share a name: each is forgiven in one place.
        // The longest first, so that a name holding a shorter one is read whole.
        let mut names: Vec<&String> = self
            .sources
            .iter()
            .filter(|s| s.credited)
            .flat_map(|s| s.names.last().into_iter().chain(&s.credit_names))
            .filter(|name| line.contains(name.as_str()))
            .collect();
        names.sort_by(|a, b| b.len().cmp(&a.len()).then(a.cmp(b)));
        names.dedup();
        names
            .into_iter()
            .map(|name| (name.clone(), vec![name.clone()]))
            .collect()
    }
}

/// Whether the names a prefix spells are a kind of repository alone, with no owner.
fn is_kind(names: &[String]) -> bool {
    names.len() == 1 && HUB_KINDS.contains(&names[0].as_str())
}

/// Whether an entry of the list is used with credit.
fn is_credited(s: &Value) -> bool {
    s.get("credit").and_then(Value::as_bool) == Some(true)
}

/// The strings of the list `key` of `s`; none when it states no such list.
fn strings(s: &Value, key: &str) -> Vec<String> {
    s.get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect()
}

/// The sources one entry of the list stands for: one, or one per repository it names. An entry
/// that is not well formed stands for none.
fn entry_sources(s: &Value) -> Vec<Source> {
    let credited = is_credited(s);
    let kind = s.get("kind").and_then(Value::as_str).map(str::to_string);
    let cited_in = strings(s, "cited_in");
    if !credited && (kind.is_none() || cited_in.is_empty()) {
        return Vec::new();
    }
    let Some(prefix) = s.get("url_prefix").and_then(Value::as_str) else {
        return Vec::new();
    };
    // The kind of repository is no owner: an entry that stands for all of it stands for nothing.
    if credited && prefix_names(prefix).is_some_and(|names| is_kind(&names)) {
        return Vec::new();
    }
    let mut prefixes = vec![prefix.to_string()];
    let repositories = strings(s, "repositories");
    if credited && !repositories.is_empty() {
        prefixes = repositories
            .iter()
            .map(|name| format!("{prefix}{name}/"))
            .collect();
    }
    prefixes
        .into_iter()
        .filter_map(|prefix| {
            Some(Source {
                kind: kind.clone(),
                names: prefix_names(&prefix)?,
                forgiven: forgiven_names(&prefix)?,
                prefix,
                cited_in: cited_in.clone(),
                credited,
                credit_names: strings(s, "names"),
            })
        })
        .collect()
}

/// Whether `rel` is a file that gives credit.
fn gives_credit(rel: &str, exact: bool) -> bool {
    is_file(CREDITS, rel, exact) || is_file(NOTICE, rel, exact)
}

/// Whether `rel`, a path from the repository root, is in a folder that says how this repository is
/// built. Nothing there is content, so nothing there cites a credited source (D-K19-2).
fn is_internal(rel: &str) -> bool {
    ["specs/", "schema/", "tools/"]
        .iter()
        .any(|folder| rel.starts_with(folder))
}

/// How a file that can hold a citation is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    Yaml,
    /// The YAML block at the head of an article. Its body is prose, where nothing is a citation.
    Frontmatter,
    Json,
    /// One JSON object per line.
    JsonLines,
}

impl Format {
    fn of(rel: &str) -> Option<Format> {
        match rel.rsplit('/').next()?.rsplit_once('.')?.1 {
            "yaml" | "yml" => Some(Format::Yaml),
            "md" => Some(Format::Frontmatter),
            "json" => Some(Format::Json),
            "jsonl" => Some(Format::JsonLines),
            _ => None,
        }
    }
}

/// Every address the structure of a file cites, with its 1-based line. A file that does not parse
/// cites nothing.
fn file_citations(rel: &str, text: &str) -> Vec<(usize, String)> {
    let parsed = |text: &str, before: usize| -> Vec<(usize, String)> {
        let Ok((value, lines)) = yaml::parse(text) else {
            return Vec::new();
        };
        let mut found = Vec::new();
        citations(&value, "", &mut found);
        found
            .into_iter()
            .filter_map(|(pointer, url)| Some((lines.line(&pointer)? + before, url)))
            .collect()
    };
    match Format::of(rel) {
        // JSON is read as the YAML it is too, for the line of each member.
        Some(Format::Yaml | Format::Json) => parsed(text, 0),
        Some(Format::Frontmatter) => markdown::split_frontmatter(text)
            .map(|split| parsed(split.frontmatter, split.frontmatter_line - 1))
            .unwrap_or_default(),
        Some(Format::JsonLines) => text
            .lines()
            .enumerate()
            .filter_map(|(i, line)| Some((i + 1, serde_json::from_str::<Value>(line).ok()?)))
            .flat_map(|(line, value)| {
                let mut found = Vec::new();
                citations(&value, "", &mut found);
                found.into_iter().map(move |(_, url)| (line, url))
            })
            .collect(),
        None => Vec::new(),
    }
}

/// Every address that stands where a citation stands, with its JSON pointer: the `url` of an entry
/// of `sources` or `derived_from`, and the value of `source_url` or `source` when it is one.
fn citations(v: &Value, pointer: &str, out: &mut Vec<(String, String)>) {
    match v {
        Value::Array(items) => {
            for (i, x) in items.iter().enumerate() {
                citations(x, &format!("{pointer}/{i}"), out);
            }
        }
        Value::Object(map) => {
            for (k, x) in map {
                let child = format!("{pointer}/{}", yaml::escape_segment(k));
                if CITATION_FIELDS.contains(&k.as_str())
                    && let Some(url) = x.as_str().filter(|url| url.starts_with("https://"))
                {
                    out.push((child.clone(), url.to_string()));
                }
                if CITATION_LISTS.contains(&k.as_str()) {
                    for (j, entry) in x.as_array().into_iter().flatten().enumerate() {
                        if let Some(url) = entry.get("url").and_then(Value::as_str) {
                            out.push((format!("{child}/{j}/url"), url.to_string()));
                        }
                    }
                }
                citations(x, &child, out);
            }
        }
        _ => {}
    }
}

/// `url: <address>` as a field of a mapping, block or flow; never `source_url:` or `url_prefix:`.
fn url_field() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?:^|[\s{,\[])url\s*:\s*["']?(https://[^\s"'{}\[\],]+)"#)
            .expect("a valid expression")
    })
}

/// A citation's field with its address, in YAML or in JSON: `url`, `source_url` or `source`.
fn citation_field() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r#"(?:^|[\s{,\[])"?(?:url|source_url|source)"?\s*:\s*["']?(https://[^\s"'{}\[\],]+)"#,
        )
        .expect("a valid expression")
    })
}

/// A line of the list that holds names: an item of a list, or the field `repositories` or `names`.
fn name_list_line() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^\s*(?:-\s+[^:]+$|(?:repositories|names)\s*:)").expect("a valid expression")
    })
}

/// `url_prefix: <address>`, in the list itself.
fn prefix_field() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?:^|[\s{,\[])url_prefix\s*:\s*["']?(https://[^\s"'{}\[\],]+)"#)
            .expect("a valid expression")
    })
}

/// Whether `rel` is the file `listed`. Not `exact`: `rel` is a path as typed or as a diff names
/// it, and may carry folders before the repository's own.
fn is_file(listed: &str, rel: &str, exact: bool) -> bool {
    rel == listed
        || (!exact
            && rel
                .strip_suffix(listed)
                .is_some_and(|before| before.ends_with('/')))
}

/// One line of a hunk: its mark (`+`, `-` or a space) and the line itself. A line some tool
/// stripped to nothing is an empty line of context.
fn hunk_line(raw: &str) -> Option<(char, &str)> {
    if raw.is_empty() {
        return Some((' ', raw));
    }
    let mark = raw.chars().next()?;
    matches!(mark, '+' | '-' | ' ').then(|| (mark, &raw[1..]))
}

/// How many lines of the old and of the new side a hunk holds, from `@@ -a,b +c,d @@`. A side
/// with no count holds one line.
fn hunk_header(raw: &str) -> Option<(usize, usize)> {
    let (ranges, _) = raw.strip_prefix("@@ -")?.split_once(" @@")?;
    let (old, new) = ranges.split_once(" +")?;
    let count = |range: &str| -> Option<usize> {
        match range.split_once(',') {
            Some((start, count)) => start.parse::<usize>().ok().and(count.parse().ok()),
            None => range.parse::<usize>().ok().map(|_| 1),
        }
    };
    Some((count(old)?, count(new)?))
}

/// The path a `+++` line of a diff names: `b/<path>`, without the prefix; none for a deleted file.
fn diff_path(rest: &str) -> Option<String> {
    let path = rest.split('\t').next().unwrap_or(rest).trim();
    let path = path.trim_matches('"');
    if path == "/dev/null" {
        return None;
    }
    let path = path
        .strip_prefix("b/")
        .or_else(|| path.strip_prefix("a/"))
        .unwrap_or(path);
    Some(path.replace('\\', "/"))
}

/// The names a prefix spells: its path segments. None unless the prefix is an `https://` address
/// that ends in `/` and has a host and at least one path segment (the schema's own rule).
fn prefix_names(prefix: &str) -> Option<Vec<String>> {
    let rest = prefix.strip_prefix("https://")?.strip_suffix('/')?;
    let mut parts = rest.split('/');
    let host = parts.next()?;
    if host.is_empty() {
        return None;
    }
    let names: Vec<String> = parts.map(str::to_string).collect();
    if names.is_empty() || names.iter().any(String::is_empty) {
        return None;
    }
    Some(names)
}

/// What is forgiven in an address that starts with `prefix`: the prefix, with its last `/` and
/// without, and each name it spells.
fn forgiven_names(prefix: &str) -> Option<Vec<String>> {
    let mut names = prefix_names(prefix)?;
    names.insert(0, prefix.strip_suffix('/')?.to_string());
    names.insert(0, prefix.to_string());
    Some(names)
}

/// Whether the path of `url` holds a segment `.` or `..`, plain or percent-encoded: whoever opens
/// such an address is taken to another one.
pub(crate) fn climbs(url: &str) -> bool {
    let path = url.split(['?', '#']).next().unwrap_or(url);
    let plain = path
        .to_ascii_lowercase()
        .replace("%2e", ".")
        .replace("%2f", "/")
        .replace("%5c", "/")
        .replace('\\', "/");
    plain
        .split('/')
        .any(|segment| segment == "." || segment == "..")
}

/// The text around `span` as far as the next white space, without the full stop that ends a
/// sentence after a `/`.
fn word_around<'a>(text: &'a str, span: &Range<usize>) -> &'a str {
    let start = text[..span.start]
        .rfind(char::is_whitespace)
        .map_or(0, |at| {
            at + text[at..].chars().next().map_or(0, char::len_utf8)
        });
    let end = text[span.end..]
        .find(char::is_whitespace)
        .map_or(text.len(), |at| span.end + at);
    let word = &text[start..end];
    word.strip_suffix("/.").unwrap_or(word)
}

/// Every `sources[].url` of a list item that states `basis: derived`, with its JSON pointer.
fn derived_row_sources(v: &Value, pointer: &str, item: bool, out: &mut Vec<(String, String)>) {
    match v {
        Value::Array(items) => {
            for (i, x) in items.iter().enumerate() {
                derived_row_sources(x, &format!("{pointer}/{i}"), true, out);
            }
        }
        Value::Object(map) => {
            if item && map.get("basis").and_then(Value::as_str) == Some("derived") {
                for (j, s) in map
                    .get("sources")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .enumerate()
                {
                    if let Some(url) = s.get("url").and_then(Value::as_str) {
                        out.push((format!("{pointer}/sources/{j}/url"), url.to_string()));
                    }
                }
            }
            for (k, x) in map {
                let child = format!("{pointer}/{}", yaml::escape_segment(k));
                derived_row_sources(x, &child, false, out);
            }
        }
        _ => {}
    }
}

/// Take the first `value` out of `line` when it holds no deny-listed term beside `names`.
/// Otherwise the line stays as it is, and its term is found by the scan that follows.
fn forgive(deny: &DenyList, line: &mut String, value: &str, names: &[String]) {
    if let Some(at) = line.find(value)
        && !refused_beside(deny, value, names)
    {
        line.replace_range(at..at + value.len(), " ");
    }
}

/// Whether `value` holds a deny-listed term that is not within one of `names`.
fn refused_beside(deny: &DenyList, value: &str, names: &[String]) -> bool {
    let accepted: Vec<Range<usize>> = names
        .iter()
        .flat_map(|name| occurrences(value, name))
        .collect();
    holds_refused(deny, value, &accepted)
}

/// Whether `text` holds a deny-listed term outside the `accepted` ranges. A term that only begins
/// or ends in one, or that holds one within it, is another name and counts. What is left around
/// the ranges is read once more on its own, for an entry whose first match hid another.
fn holds_refused(deny: &DenyList, text: &str, accepted: &[Range<usize>]) -> bool {
    let within = |hit: &Range<usize>| {
        accepted
            .iter()
            .any(|a| a.start <= hit.start && hit.end <= a.end)
    };
    if !deny.spans(text).iter().all(within) {
        return true;
    }
    let mut ordered = accepted.to_vec();
    ordered.sort_by_key(|a| a.start);
    let mut left = String::with_capacity(text.len());
    let mut read = 0;
    for range in ordered {
        if range.start > read {
            left.push_str(&text[read..range.start]);
        }
        left.push(' ');
        read = read.max(range.end);
    }
    left.push_str(&text[read..]);
    deny.hits(&left)
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Every whole-word occurrence of `name` in `text`, whatever its case. Whole word as the deny-list
/// reads it: where the name itself begins or ends in a letter, a digit or `_`, its neighbour is
/// none.
fn occurrences(text: &str, name: &str) -> Vec<Range<usize>> {
    let Ok(re) = Regex::new(&format!("(?i){}", regex::escape(name))) else {
        return Vec::new();
    };
    re.find_iter(text)
        .map(|m| m.range())
        .filter(|m| {
            let before = text[..m.start].chars().next_back();
            let after = text[m.end..].chars().next();
            let goes_on_before = name.starts_with(is_word_char) && before.is_some_and(is_word_char);
            let goes_on_after = name.ends_with(is_word_char) && after.is_some_and(is_word_char);
            !goes_on_before && !goes_on_after
        })
        .collect()
}

/// The occurrences of `name` in `text` that are the whole of a name: not a part of a longer one
/// joined by `-` or `.`, and not the start of a path that climbs.
fn name_spans(text: &str, name: &str) -> Vec<Range<usize>> {
    occurrences(text, name)
        .into_iter()
        .filter(|m| {
            let after = &text[m.end..];
            let path = after.split_whitespace().next().unwrap_or_default();
            let is_part = joined(text[..m.start].chars().rev()) || joined(after.chars());
            let climbing = path.starts_with('/') && climbs(path);
            !is_part && !climbing
        })
        .collect()
}

/// Whether the text beside a name joins it to another word: a `-` or a `.`, then a letter or digit.
fn joined(mut beside: impl Iterator<Item = char>) -> bool {
    matches!(beside.next(), Some('-' | '.')) && beside.next().is_some_and(is_word_char)
}

/// Where a YAML comment starts on `line` (its length when it has none): a `#` at the start or
/// after white space, outside quotes.
fn comment_start(line: &str) -> usize {
    let (mut double, mut single, mut escaped) = (false, false, false);
    let mut after_space = true;
    for (i, c) in line.char_indices() {
        match c {
            '"' if !single && !escaped => double = !double,
            '\'' if !double => single = !single,
            '#' if !double && !single && after_space => return i,
            _ => {}
        }
        escaped = double && c == '\\' && !escaped;
        after_space = c.is_whitespace();
    }
    line.len()
}

/// A built-in self-test with a throw-away list and a throw-away term, proving both readers.
pub fn self_test() -> Result<(), String> {
    let deny = DenyList::parse("plainterm\notherterm\n").map_err(|e| e.to_string())?;
    let list = "citable_version: 1\nsources:\n  - id: example-rows\n    kind: open-community-data\n    url_prefix: \"https://example.org/someone/plainterm/\"\n    licence: MIT\n    what: Invented rows.\n    cited_in: [results/priors.yaml]\n    decided: 2026-11-01\n    by: nobody\nreviewed: 2026-11-01\n";
    let citable = Citable::parse(list)?;
    let table = "priors:\n  - id: prior.a\n    basis: derived\n    sources: [{ url: \"https://example.org/someone/plainterm/rows\", read: 2026-11-01 }]\n  - id: prior.b\n    basis: proposal\n    sources: [{ url: \"https://example.org/someone/plainterm/rows\", read: 2026-11-01 }]\n    note: about plainterm\n";
    let want = vec![7, 8];
    let got = citable.scan_file(&deny, "results/priors.yaml", table, true);
    if got != want {
        return Err(format!(
            "self-test: the structure reader gave {got:?}, not {want:?}"
        ));
    }
    if citable.scan_file(&deny, FILE, list, true) != Vec::<usize>::new() {
        return Err("self-test: the list's own prefix was refused".into());
    }
    if citable.scan_file(&deny, "guides/other.yaml", table, true) != vec![4, 7, 8] {
        return Err("self-test: a file the list does not name was excepted".into());
    }
    let diff = "mentions plainterm\ndiff --git a/results/priors.yaml b/results/priors.yaml\n--- a/results/priors.yaml\n+++ b/results/priors.yaml\n@@ -1,0 +1,3 @@\n+    sources: [{ url: \"https://example.org/someone/plainterm/rows\", read: 2026-11-01 }]\n+    note: about plainterm\n+    # url: \"https://example.org/someone/plainterm/rows\"\n";
    let got = citable.scan_text(&deny, diff);
    if got != vec![1, 7, 8] {
        return Err(format!(
            "self-test: the diff reader gave {got:?}, not [1, 7, 8]"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = "citable_version: 1\nsources:\n  - id: example-rows\n    kind: open-community-data\n    url_prefix: \"https://example.org/someone/zorblax/\"\n    licence: MIT\n    what: Invented rows that people shared.\n    cited_in: [results/priors.yaml]\n    decided: 2026-11-01\n    by: nobody\nreviewed: 2026-11-01\n";
    const URL: &str = "https://example.org/someone/zorblax/tree/0123/zorblax-core/rows";

    fn deny() -> DenyList {
        DenyList::parse("zorblax\nquuxly\n").unwrap()
    }

    fn citable() -> Citable {
        Citable::parse(LIST).unwrap()
    }

    fn row(basis: &str, url: &str) -> String {
        format!(
            "priors:\n  - id: prior.a\n    basis: {basis}\n    sources: [{{ url: \"{url}\", read: 2026-11-01 }}]\n"
        )
    }

    #[test]
    fn the_built_in_self_test_passes() {
        self_test().unwrap();
    }

    #[test]
    fn a_derived_row_may_cite_a_listed_source() {
        let text = row("derived", URL);
        assert!(deny().scan(&text) == vec![4], "the fixture holds the term");
        assert!(
            citable()
                .scan_file(&deny(), "results/priors.yaml", &text, true)
                .is_empty()
        );
        // Block style, and a second source on the row.
        let block = format!(
            "priors:\n  - id: prior.a\n    basis: derived\n    sources:\n      - url: {URL}\n        read: 2026-11-01\n      - {{ url: \"https://example.org/other\", read: 2026-11-01 }}\n"
        );
        assert!(
            citable()
                .scan_file(&deny(), "results/priors.yaml", &block, true)
                .is_empty()
        );
    }

    #[test]
    fn every_other_place_is_refused() {
        let c = citable();
        let d = deny();
        let scan = |rel: &str, text: &str| c.scan_file(&d, rel, text, true);
        // A row that is a proposal, or that states no basis.
        assert_eq!(scan("results/priors.yaml", &row("proposal", URL)), vec![4]);
        let no_basis = format!(
            "priors:\n  - id: prior.a\n    sources: [{{ url: \"{URL}\", read: 2026-11-01 }}]\n"
        );
        assert_eq!(scan("results/priors.yaml", &no_basis), vec![3]);
        // The file's own list of sources: no row, no basis.
        let file_level = format!(
            "priors: []\nbasis: derived\nsources:\n  - {{ url: \"{URL}\", read: 2026-11-01 }}\n"
        );
        assert_eq!(scan("results/priors.yaml", &file_level), vec![4]);
        // A comment, a note, a key, and the address under another key.
        let around = format!(
            "{}    note: from zorblax\n    # {URL}\n    zorblax: 1\n    source_url: \"{URL}\"\n",
            row("derived", URL)
        );
        assert_eq!(scan("results/priors.yaml", &around), vec![5, 6, 7, 8]);
        // The same line, with the name again in a trailing comment.
        let trailing = format!(
            "priors:\n  - id: prior.a\n    basis: derived\n    sources: [{{ url: \"{URL}\", read: 2026-11-01 }}]  # zorblax\n"
        );
        assert_eq!(scan("results/priors.yaml", &trailing), vec![4]);
        // An address of another prefix that holds the name.
        let elsewhere = row("derived", "https://example.org/a-blog/about-zorblax");
        assert_eq!(scan("results/priors.yaml", &elsewhere), vec![4]);
        // A second deny-listed term inside an accepted address.
        let second = row(
            "derived",
            "https://example.org/someone/zorblax/tree/quuxly/rows",
        );
        assert_eq!(scan("results/priors.yaml", &second), vec![4]);
        // A file the list does not name, and a fixture that only ends like one.
        assert_eq!(scan("guides/rows.yaml", &row("derived", URL)), vec![4]);
        assert_eq!(
            scan(
                "tools/tests/fixtures/results/priors.yaml",
                &row("derived", URL)
            ),
            vec![4]
        );
        // A file that does not parse gets no exception.
        let broken = format!("{}  bad: [unclosed\n", row("derived", URL));
        assert_eq!(scan("results/priors.yaml", &broken), vec![4]);
    }

    #[test]
    fn the_list_names_what_it_lists_and_nothing_more() {
        let c = citable();
        let d = deny();
        assert!(c.scan_file(&d, FILE, LIST, true).is_empty());
        let chatty = LIST.replace("Invented rows that", "Rows of zorblax that");
        assert_eq!(c.scan_file(&d, FILE, &chatty, true), vec![7]);
        let commented = format!("# the zorblax rows\n{LIST}");
        assert_eq!(c.scan_file(&d, FILE, &commented, true), vec![1]);
        // A prefix with no path segment, or over plain http, names nothing.
        assert!(prefix_names("https://zorblax.example/").is_none());
        assert!(prefix_names("http://example.org/zorblax/").is_none());
        assert!(prefix_names("https://example.org/zorblax").is_none());
        assert_eq!(
            prefix_names("https://example.org/someone/zorblax/").unwrap(),
            vec!["someone".to_string(), "zorblax".to_string()]
        );
    }

    #[test]
    fn a_compiled_value_carries_no_cited_address() {
        let c = citable();
        let mut index = serde_json::json!({
            "priors": [
                { "id": "prior.a", "basis": "derived",
                  "sources": [{ "url": URL, "read": "2026-11-01" }] },
                { "id": "prior.b", "basis": "derived",
                  "sources": [
                      { "url": "https://example.org/other", "read": "2026-11-02" },
                      { "url": URL, "read": "2026-11-03" }
                  ] },
                { "id": "prior.c", "basis": "derived",
                  "sources": [{ "url": "https://example.org/other", "read": "2026-11-02" }] }
            ]
        });
        assert_eq!(c.neutralise(&mut index), 2);
        assert_eq!(
            index,
            serde_json::json!({
                "priors": [
                    { "id": "prior.a", "basis": "derived",
                      "source_refs": [{ "kind": "open-community-data", "ref": "prior.a", "read": "2026-11-01" }] },
                    { "id": "prior.b", "basis": "derived",
                      "sources": [{ "url": "https://example.org/other", "read": "2026-11-02" }],
                      "source_refs": [{ "kind": "open-community-data", "ref": "prior.b", "read": "2026-11-03" }] },
                    { "id": "prior.c", "basis": "derived",
                      "sources": [{ "url": "https://example.org/other", "read": "2026-11-02" }] }
                ]
            })
        );
        assert!(deny().scan(&index.to_string()).is_empty());
        // Twice is once.
        assert_eq!(c.neutralise(&mut index), 0);
        // An empty list replaces nothing.
        let mut same = serde_json::json!({ "sources": [{ "url": URL, "read": "2026-11-01" }] });
        assert_eq!(Citable::default().neutralise(&mut same), 0);
        assert!(same.to_string().contains(URL));
    }

    #[test]
    fn an_empty_list_excepts_nothing() {
        let empty = Citable::parse("citable_version: 1\nsources: []\nreviewed: 2026-11-01\n")
            .expect("an empty list is valid");
        assert!(empty.is_empty());
        let text = row("derived", URL);
        assert_eq!(
            empty.scan_file(&deny(), "results/priors.yaml", &text, true),
            vec![4]
        );
        assert!(Citable::parse("sources: []\n").is_err());
    }

    /// The hunk of `lines`, with the counts a real diff states.
    fn hunk(lines: &[&str]) -> String {
        let old = lines.iter().filter(|l| !l.starts_with('+')).count();
        let new = lines.iter().filter(|l| !l.starts_with('-')).count();
        let mut s = format!("@@ -1,{old} +1,{new} @@ priors:\n");
        for l in lines {
            s.push_str(l);
            s.push('\n');
        }
        s
    }

    fn diff(file: &str, lines: &[&str]) -> String {
        format!(
            "diff --git a/{file} b/{file}\nindex 1111111..2222222 100644\n--- a/{file}\n+++ b/{file}\n{}",
            hunk(lines)
        )
    }

    #[test]
    fn a_hunk_is_as_long_as_its_header_says() {
        assert_eq!(hunk_header("@@ -1,3 +1,4 @@ priors:"), Some((3, 4)));
        assert_eq!(hunk_header("@@ -1 +0,0 @@"), Some((1, 0)));
        assert_eq!(hunk_header("@@ -0,0 +1 @@"), Some((0, 1)));
        assert_eq!(hunk_header("@@ nothing @@"), None);
        assert_eq!(hunk_header("@@ -a,b +c,d @@"), None);

        let c = citable();
        let d = deny();
        let cite = format!("+    sources: [{{ url: \"{URL}\", read: 2026-11-01 }}]");
        // A diff with no `diff` line between its files: the second file's lines are not the
        // first one's, although the first hunk came from a file the list names.
        let plain = format!(
            "--- a/results/priors.yaml\n+++ b/results/priors.yaml\n{}--- a/guides/rows.yaml\n+++ b/guides/rows.yaml\n{}",
            hunk(&[" context", cite.as_str()]),
            hunk(&[cite.as_str()]),
        );
        assert_eq!(c.scan_text(&d, &plain), vec![9], "{plain}");
        // Text after a hunk is text again.
        let after = format!(
            "{}    url: {URL}\n",
            diff("results/priors.yaml", &[cite.as_str()])
        );
        assert_eq!(c.scan_text(&d, &after), vec![7], "{after}");
        // A hunk header that states no counts starts no hunk.
        let headless =
            format!("--- a/results/priors.yaml\n+++ b/results/priors.yaml\n@@ here @@\n{cite}\n");
        assert_eq!(c.scan_text(&d, &headless), vec![4]);
        // A line some tool stripped to nothing is context, and the hunk goes on.
        let stripped = format!(
            "--- a/results/priors.yaml\n+++ b/results/priors.yaml\n@@ -1,2 +1,3 @@\n\n{cite}\n context\n"
        );
        assert!(c.scan_text(&d, &stripped).is_empty(), "{stripped}");
        // The marker of a missing last newline does not end the hunk.
        let no_newline = format!(
            "--- a/results/priors.yaml\n+++ b/results/priors.yaml\n@@ -1,1 +1,2 @@\n-old\n\\ No newline at end of file\n+new\n{cite}\n"
        );
        assert!(c.scan_text(&d, &no_newline).is_empty(), "{no_newline}");
    }

    #[test]
    fn a_diff_line_of_a_listed_file_may_cite() {
        let c = citable();
        let d = deny();
        let cite = format!("+    sources: [{{ url: \"{URL}\", read: 2026-11-01 }}]");
        let removed = format!("-      - url: {URL}");
        let text = diff(
            "results/priors.yaml",
            &[" context", cite.as_str(), removed.as_str()],
        );
        assert!(c.scan_text(&d, &text).is_empty(), "{text}");
        // The list's own section: its prefix.
        let own = diff(
            FILE,
            &["+    url_prefix: \"https://example.org/someone/zorblax/\""],
        );
        assert!(c.scan_text(&d, &own).is_empty());
    }

    #[test]
    fn a_diff_refuses_everything_else() {
        let c = citable();
        let d = deny();
        let cite = format!("+    sources: [{{ url: \"{URL}\", read: 2026-11-01 }}]");
        // The same line in another file's section.
        let other = diff("guides/rows.yaml", &[cite.as_str()]);
        assert_eq!(c.scan_text(&d, &other), vec![6]);
        // In a listed file: a comment, a note, a trailing comment, another key, another prefix,
        // a second term in the address.
        let commented = format!("+    # url: \"{URL}\"");
        let trailing = format!("{cite}  # zorblax");
        let other_key = format!("+    source_url: \"{URL}\"");
        let second = "+    url: https://example.org/someone/zorblax/quuxly";
        let text = diff(
            "results/priors.yaml",
            &[
                commented.as_str(),
                "+    note: from zorblax",
                trailing.as_str(),
                other_key.as_str(),
                "+    url: https://example.org/a-blog/about-zorblax",
                second,
            ],
        );
        assert_eq!(c.scan_text(&d, &text), vec![6, 7, 8, 9, 10, 11]);
        // A commit message is no diff: the same words get no exception.
        let message = format!("feat: rows\n\nurl: \"{URL}\"\n    url: {URL}\n");
        assert_eq!(c.scan_text(&d, &message), vec![3, 4]);
        // A file named for the term, in the header lines.
        let named = diff("results/zorblax.yaml", &["+a: 1"]);
        assert_eq!(c.scan_text(&d, &named), vec![1, 3, 4]);
        // A deleted listed file leaves no section to except in.
        let deleted = format!(
            "diff --git a/results/priors.yaml b/results/priors.yaml\n--- a/results/priors.yaml\n+++ /dev/null\n@@ -1 +0,0 @@\n-    url: {URL}\n"
        );
        assert_eq!(c.scan_text(&d, &deleted), vec![5]);
    }

    #[test]
    fn a_typed_path_names_a_listed_file_when_it_ends_in_one() {
        let c = citable();
        let d = deny();
        let text = row("derived", URL);
        assert!(
            c.scan_file(&d, "C:/work/kb/results/priors.yaml", &text, false)
                .is_empty()
        );
        assert_eq!(
            c.scan_file(&d, "C:/work/kb/other-results/priors.yaml", &text, false),
            vec![4]
        );
        assert_eq!(
            c.scan_file(&d, "xresults/priors.yaml", &text, false),
            vec![4]
        );
    }

    #[test]
    fn comments_start_outside_quotes() {
        assert_eq!(comment_start("a: 1 # b"), 5);
        assert_eq!(comment_start("# b"), 0);
        assert_eq!(comment_start("a: \"x # y\""), 10);
        assert_eq!(comment_start("a: 'x # y' # z"), 11);
        assert_eq!(comment_start("a: \"x \\\" # y\" # z"), 14);
        assert_eq!(comment_start("url: https://example.org/a#b"), 28);
    }

    #[test]
    fn only_whole_words_are_names() {
        let found = |text: &str| occurrences(text, "zorblax");
        assert_eq!(found("a/Zorblax/zorblax-core"), vec![2..9, 10..17]);
        assert_eq!(found("a/zorblaxy/xzorblax"), Vec::<Range<usize>>::new());
        // In a file that gives credit, a part of a longer name is no name.
        let whole = |text: &str| name_spans(text, "zorblax").len();
        assert_eq!(whole("Zorblax, (zorblax) zorblax's zorblax."), 4);
        assert_eq!(whole("zorblax-core zorblax.io not-zorblax"), 0);
        assert_eq!(whole("zorblax/../other zorblax/%2E%2e/other"), 0);
    }

    #[test]
    fn a_term_that_holds_a_name_is_another_term() {
        let deny = DenyList::parse("zorblax\nzorblax-studio\nold zorblax\n").unwrap();
        let names = vec!["zorblax".to_string()];
        assert!(!refused_beside(&deny, "a/zorblax/b", &names));
        assert!(refused_beside(&deny, "a/zorblax-studio/b", &names));
        assert!(refused_beside(&deny, "an old zorblax", &names));
    }

    #[test]
    fn an_address_that_climbs_is_no_address_of_the_source() {
        for url in [
            "https://example.org/a/../b",
            "https://example.org/a/%2e%2E/b",
            "https://example.org/a/.%2e",
            "https://example.org/a/./b",
            "https://example.org/a\\..\\b",
            "https://example.org/a/..%2Fb",
            "https://example.org/a%2f%2e%2e%5cb",
        ] {
            assert!(climbs(url), "{url}");
        }
        for url in [
            "https://example.org/a/b..c",
            "https://example.org/a/...",
            "https://example.org/a?from=/../b",
            "https://example.org/.github/b#..",
        ] {
            assert!(!climbs(url), "{url}");
        }
    }
}
