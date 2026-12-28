//! The unverified tier: model candidates generated from the model hub (spec K13).
//!
//! A candidate is one hub repository at one commit, with the single-file GGUF builds found in it,
//! each with the size and the SHA-256 the hub publishes. Nobody here has run one; a plan shows it
//! as "not yet tested"; none is ever chosen by default. It is data, not an article: one line of
//! JSON in `candidates/hub/<xx>.jsonl`, in none of the bundle's indices.
//!
//! This module is offline. `build` reads the hub answers `kb candidates fetch` left in a cache
//! (module `hub`) and the checkout, and gives the shards and the summary; the same cache and
//! checkout give the same bytes. The checks of `kb validate` and the archive of `kb compile` use
//! the helpers here, so the generator and the validator cannot disagree about what a line is.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::OnceLock;

use regex::Regex;
use serde_json::{Map, Value, json};

use crate::hub::{Cache, Record};
use crate::naming::DenyList;
use crate::repo::{Kb, Row};
use crate::schemas;
use crate::util::{canonical_json, canonical_json_pretty, sha256_hex};

/// The schema word of the tier, in `summary.json` and in the manifest's block.
pub const SCHEMA: &str = "ever-fire/candidates@1";
/// Where the shards are, from the repository root.
pub const HUB_DIR: &str = "candidates/hub";
/// The parts of models found beside them or alone, from the repository root (D-K13-30).
pub const PARTS_REL: &str = "candidates/parts.jsonl";
/// The generated counts, from the repository root.
pub const SUMMARY_REL: &str = "candidates/summary.json";

/// What a listing is asked to state per repository: enough to decide, without another request,
/// whether the repository's record is worth asking for.
const LISTING_FIELDS: &[&str] = &[
    "sha",
    "gated",
    "tags",
    "downloads",
    "private",
    "disabled",
    "pipeline_tag",
];
/// What a repository's record is asked to state: its files (with `blobs=true`, their sizes and
/// digests) and its GGUF metadata.
const RECORD_FIELDS: &[&str] = &[
    "siblings",
    "gguf",
    "sha",
    "gated",
    "private",
    "disabled",
    "tags",
    "pipeline_tag",
];

/// `<xx>.jsonl` with two lower-case hexadecimal digits.
pub fn is_shard_file(file: &str) -> bool {
    file.len() == 8
        && file.ends_with(".jsonl")
        && file.as_bytes()[..2]
            .iter()
            .all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))
}

/// The shard of a repository: the first byte of the SHA-256 of its name in lower case (D-K13-3).
pub fn shard_of(repo: &str) -> String {
    sha256_hex(repo.to_ascii_lowercase().as_bytes())[..2].to_string()
}

pub fn shard_rel(shard: &str) -> String {
    format!("{HUB_DIR}/{shard}.jsonl")
}

fn repo_form() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^[A-Za-z0-9][-A-Za-z0-9._]*/[A-Za-z0-9][-A-Za-z0-9._]*$").expect("a constant")
    })
}

fn file_form() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[A-Za-z0-9][-A-Za-z0-9._/]*$").expect("a constant"))
}

fn split_form() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)-[0-9]{5}-of-[0-9]{5}\.gguf$").expect("a constant"))
}

fn is_commit(s: &str) -> bool {
    s.len() == 40
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn is_sha256(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// One listing of `candidates/sources.yaml`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Listing {
    pub id: String,
    pub slot: String,
    pub filter: Vec<String>,
    /// The one task the hub is asked for; `None`: every repository the filter gives.
    pub task: Option<String>,
    /// The tasks whose repositories are taken, of a listing asked without one (D-K13-17).
    pub tasks: Vec<String>,
    /// Whether a repository the hub lists under no task is taken, by what its file's own
    /// metadata says it is (D-K13-18).
    pub untagged: bool,
    /// Whether the listing asks for each repository's card, where the licence behind the tag
    /// `other` is named (D-K13-21).
    pub card: bool,
    pub take: usize,
}

impl Listing {
    /// Whether the listing chooses among the tasks of what the hub lists.
    fn chooses(&self) -> bool {
        !self.tasks.is_empty() || self.untagged
    }
}

/// `candidates/sources.yaml` as the tools use it (D-K13-9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sources {
    pub api: String,
    pub url: String,
    pub page: u64,
    pub listings: Vec<Listing>,
    pub limit: usize,
    /// The most candidates that say they were made from one model (D-K13-22); `None`: any number.
    pub per_base: Option<usize>,
    /// Per slot, the architecture names a file may declare to be taken for it without a task.
    pub architectures: BTreeMap<String, BTreeSet<String>>,
    /// The engine build the architecture names were read at, as `(engine id, build)`.
    pub architectures_read_at: Option<(String, String)>,
}

impl Sources {
    pub fn of(kb: &Kb) -> Result<Sources, String> {
        let doc = kb
            .candidate_sources
            .as_ref()
            .ok_or("candidates/sources.yaml is missing or does not parse")?;
        Self::from_value(&doc.value)
    }

    /// From the parsed file; refuses one that does not match its schema, so no value below can
    /// carry a character a URL would have to escape.
    pub fn from_value(v: &Value) -> Result<Sources, String> {
        if let Some(e) = schemas::get()
            .validate("candidates-sources.schema.json", v)
            .first()
        {
            return Err(format!(
                "candidates/sources.yaml: {} {}",
                e.pointer, e.message
            ));
        }
        let text = |v: &Value, key: &str| {
            v.get(key)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        let count = |v: &Value, key: &str| {
            v.get(key)
                .and_then(Value::as_u64)
                .and_then(|n| usize::try_from(n).ok())
                .unwrap_or(0)
        };
        let listings = v["listings"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|l| Listing {
                id: text(l, "id"),
                slot: text(l, "slot"),
                filter: l["filter"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|f| f.as_str().map(str::to_string))
                    .collect(),
                task: l.get("task").and_then(Value::as_str).map(str::to_string),
                tasks: l["tasks"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|t| t.as_str().map(str::to_string))
                    .collect(),
                untagged: l.get("untagged").and_then(Value::as_bool) == Some(true),
                card: l.get("card").and_then(Value::as_bool) == Some(true),
                take: count(l, "take"),
            })
            .collect::<Vec<Listing>>();
        let mut architectures: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let block = v.get("architectures");
        for (slot, names) in block
            .and_then(|a| a.get("slots"))
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            architectures.insert(
                slot.clone(),
                names
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|n| n.as_str().map(str::to_string))
                    .collect(),
            );
        }
        // A listing that takes repositories with no task has to say what tells their slot.
        if let Some(l) = listings
            .iter()
            .find(|l| l.untagged && architectures.get(&l.slot).is_none_or(BTreeSet::is_empty))
        {
            return Err(format!(
                "candidates/sources.yaml: listing `{}` takes repositories with no task, and `architectures.slots.{}` names no architecture to tell them by",
                l.id, l.slot
            ));
        }
        Ok(Sources {
            api: text(&v["hub"], "api"),
            url: text(&v["hub"], "url"),
            page: v["hub"]["page"].as_u64().unwrap_or(1),
            listings,
            limit: count(&v["limits"], "candidates"),
            per_base: v["limits"]
                .get("per_base")
                .and_then(Value::as_u64)
                .and_then(|n| usize::try_from(n).ok()),
            architectures,
            architectures_read_at: block.map(|a| (text(a, "engine"), text(a, "build"))),
        })
    }

    /// The first page of a listing.
    pub fn listing_url(&self, listing: &Listing) -> String {
        let mut url = format!("{}?", self.api);
        for f in &listing.filter {
            url.push_str(&format!("filter={f}&"));
        }
        if let Some(task) = &listing.task {
            url.push_str(&format!("pipeline_tag={task}&"));
        }
        url.push_str(&format!("sort=downloads&direction=-1&limit={}", self.page));
        for field in LISTING_FIELDS {
            url.push_str(&format!("&expand={field}"));
        }
        if listing.card {
            url.push_str("&expand=cardData");
        }
        url
    }

    /// A repository's record at a commit, with its files' sizes and digests.
    pub fn record_url(&self, repo: &str, revision: &str) -> String {
        let mut url = format!("{}/{repo}/revision/{revision}?blobs=true", self.api);
        for field in RECORD_FIELDS {
            url.push_str(&format!("&expand={field}"));
        }
        url
    }

    /// The download URL of a build (never stored; D-K13-2).
    pub fn build_url(&self, repo: &str, revision: &str, file: &str) -> String {
        self.url
            .replace("{repo}", repo)
            .replace("{revision}", revision)
            .replace("{file}", file)
    }

    /// Whether `url` is the API address or lies under it: the only addresses `fetch` may ask.
    pub fn owns(&self, url: &str) -> bool {
        url.strip_prefix(self.api.as_str())
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('?') || rest.starts_with('/'))
    }
}

/// `candidates/licences.yaml`: hub licence tag → the licence block a candidate carries (D-K13-6).
#[derive(Debug, Clone, Default)]
pub struct Licences {
    map: BTreeMap<String, Value>,
    /// The classes, from the least to the most restrictive.
    strictness: Vec<String>,
    /// The models whose licence holds whatever tag a conversion carries, in the table's order.
    families: Vec<Family>,
    /// What Fire says of every licence in the tier.
    pub claim: Option<String>,
}

/// A model family whose licence is known: a candidate that points to it is under that licence at
/// the least (D-K13-24).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Family {
    pub id: String,
    /// The key of the row that holds its licence; `None`: the name does not tell which.
    pub row: Option<String>,
    /// Architecture names a file's metadata declares.
    pub architectures: BTreeSet<String>,
    /// How the repository of such a model begins, in lower case.
    pub bases: Vec<String>,
}

/// The fields of a row that are its licence's terms, as a candidate's block carries them.
const TERMS: &[&str] = &["spdx", "class", "commercial", "restricted", "says"];

impl Licences {
    pub fn of(kb: &Kb) -> Result<Licences, String> {
        let doc = kb
            .candidate_licences
            .as_ref()
            .ok_or("candidates/licences.yaml is missing or does not parse")?;
        if let Some(e) = schemas::get()
            .validate("candidates-licences.schema.json", &doc.value)
            .first()
        {
            return Err(format!(
                "candidates/licences.yaml: {} {}",
                e.pointer, e.message
            ));
        }
        Ok(Self::from_value(&doc.value))
    }

    pub fn from_value(v: &Value) -> Licences {
        let mut map = BTreeMap::new();
        for t in v["tags"].as_array().into_iter().flatten() {
            if let Some(tag) = t.get("tag").and_then(Value::as_str) {
                let name = t.get("name").and_then(Value::as_str);
                map.entry(Self::key(tag, name)).or_insert_with(|| t.clone());
            }
        }
        let words = |v: &Value| -> Vec<String> {
            v.as_array()
                .into_iter()
                .flatten()
                .filter_map(|w| w.as_str().map(str::to_string))
                .collect()
        };
        let families = v["families"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|f| Family {
                id: f["id"].as_str().unwrap_or_default().to_string(),
                row: f.get("row").and_then(|r| {
                    let tag = r.get("tag").and_then(Value::as_str)?;
                    Some(Self::key(tag, r.get("name").and_then(Value::as_str)))
                }),
                architectures: words(&f["architectures"]).into_iter().collect(),
                bases: words(&f["bases"])
                    .iter()
                    .map(|b| b.to_ascii_lowercase())
                    .collect(),
            })
            .collect();
        Licences {
            map,
            strictness: words(&v["strictness"]),
            families,
            claim: v.get("claim").and_then(Value::as_str).map(str::to_string),
        }
    }

    /// A row's key: its tag, and for a row of a named licence the name too.
    pub fn key(tag: &str, name: Option<&str>) -> String {
        match name {
            Some(name) => format!("{tag}\u{1f}{}", licence_name(name)),
            None => tag.to_string(),
        }
    }

    /// A key as a person reads it: `tag`, or `tag+name`.
    fn label(key: &str) -> String {
        key.replace('\u{1f}', "+")
    }

    /// The row of a repository that carries `tag` — and, where the table has no row for the tag
    /// alone, names the licence `name` on its card — or `None`: not in the table.
    pub fn block(&self, tag: &str, name: Option<&str>) -> Option<&Value> {
        self.map
            .get(tag)
            .or_else(|| name.and_then(|name| self.map.get(&Self::key(tag, Some(name)))))
    }

    /// The families, in the table's order.
    pub fn families(&self) -> &[Family] {
        &self.families
    }

    /// The row a family's licence is, by the family's id; `None`: the family names none.
    pub fn family_row(&self, family: &Family) -> Option<&Value> {
        family.row.as_ref().and_then(|key| self.map.get(key))
    }

    /// The classes from the least to the most restrictive, as the table orders them.
    pub fn strictness(&self) -> &[String] {
        &self.strictness
    }

    /// The family a candidate points to: by the model it stands for (the repository it says it
    /// was made from, or itself), then by the architecture its file declares. `Err`: the two
    /// point to different families, and which licence holds cannot be told.
    fn family(
        &self,
        architecture: Option<&str>,
        model: &str,
    ) -> Result<Option<(&Family, &'static str)>, Left> {
        let model = model.to_ascii_lowercase();
        let by_base = self
            .families
            .iter()
            .find(|f| f.bases.iter().any(|b| model.starts_with(b.as_str())));
        let by_architecture =
            architecture.and_then(|a| self.families.iter().find(|f| f.architectures.contains(a)));
        match (by_base, by_architecture) {
            (Some(b), Some(a)) if b.id != a.id => Err(left_for("licence-unclear", &b.id)),
            (Some(b), _) => Ok(Some((b, "base"))),
            (None, Some(a)) => Ok(Some((a, "architecture"))),
            (None, None) => Ok(None),
        }
    }

    /// How restrictive a row is: its class's place in `strictness`, then what it says of
    /// commercial use.
    fn rank(&self, row: &Value) -> (usize, usize) {
        let class = row.get("class").and_then(Value::as_str).unwrap_or("");
        let commercial = match row.get("commercial").and_then(Value::as_str) {
            Some("yes") => 0,
            Some("limited") => 1,
            _ => 2,
        };
        (
            self.strictness
                .iter()
                .position(|c| c == class)
                .unwrap_or(usize::MAX),
            commercial,
        )
    }

    /// The licence block of a candidate (D-K13-6, D-K13-24): what its uploader claims (`tag`, and
    /// `name` behind the tag `other`), and the terms it is offered under — the claimed licence's,
    /// or the licence of the model it points to where that one is stricter. `architecture`:
    /// what its file declares, once its record is read. `model`: the repository it says it was
    /// made from, or itself. `Err`: why it is left out.
    pub fn terms(
        &self,
        tag: &str,
        name: Option<&str>,
        architecture: Option<&str>,
        model: &str,
    ) -> Result<Value, Left> {
        let unmapped = || Left {
            name: name.map(licence_name),
            ..left_for("licence-unmapped", tag)
        };
        let own = self.block(tag, name).ok_or_else(unmapped)?;
        let held = |row: &Value| row.get("hold").is_some();
        let label = |row: &Value| {
            Self::label(&Self::key(
                row.get("tag").and_then(Value::as_str).unwrap_or(""),
                row.get("name").and_then(Value::as_str),
            ))
        };
        let terms = |row: &Value| -> Map<String, Value> {
            TERMS
                .iter()
                .filter_map(|k| row.get(*k).map(|v| ((*k).to_string(), v.clone())))
                .collect()
        };
        if held(own) {
            return Err(left_for("licence-held", &label(own)));
        }
        let mut block = Map::new();
        for k in ["tag", "name"] {
            if let Some(v) = own.get(k) {
                block.insert(k.to_string(), v.clone());
            }
        }
        let mut applied = own;
        if let Some((family, by)) = self.family(architecture, model)? {
            // A model of a publisher whose licences differ, and a name that does not say which.
            let theirs = self
                .family_row(family)
                .ok_or_else(|| left_for("licence-unclear", &family.id))?;
            if held(theirs) {
                return Err(left_for("licence-held", &label(theirs)));
            }
            if terms(own) != terms(theirs) {
                match self.rank(theirs).cmp(&self.rank(own)) {
                    std::cmp::Ordering::Greater => {
                        applied = theirs;
                        block.insert("by".into(), json!(by));
                    }
                    std::cmp::Ordering::Less => {}
                    // Two licences that ask nothing: the claimed one stands, the model's is named.
                    std::cmp::Ordering::Equal if self.rank(own) == (0, 0) => {}
                    // Two licences that stack, neither the stricter by any measure here.
                    std::cmp::Ordering::Equal => {
                        return Err(left_for("licence-unclear", &family.id));
                    }
                }
            }
            if let Some(spdx) = theirs.get("spdx") {
                block.insert("model_licence".into(), spdx.clone());
            }
        }
        block.extend(terms(applied));
        Ok(Value::Object(block))
    }
}

/// A licence name as the table writes it: what the card says, trimmed, in lower case.
pub fn licence_name(name: &str) -> String {
    name.trim().to_ascii_lowercase()
}

/// The licence a listing's entry names on its card, when its tag is the hub's `other`.
fn named_licence(entry: &Value, tag: &str) -> Option<String> {
    if tag != "other" {
        return None;
    }
    entry
        .pointer("/cardData/license_name")
        .and_then(Value::as_str)
        .map(licence_name)
        .filter(|name| !name.is_empty())
}

/// The quantisation ladder of `policy/intents.yaml`, best first.
pub fn ladder(kb: &Kb) -> Vec<String> {
    kb.policy
        .get("intents")
        .and_then(|d| d.value.get("quant_ladder"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|l| l.as_str().map(str::to_string))
        .collect()
}

/// The labels of the ladder that name no quantisation: the type a folder build's weights are stored
/// in (spec K17, D-K17-6). A GGUF file is never read as one of them, so the tier keeps offering
/// quantised GGUF builds only (D-K13-5): `…-F16.gguf` stays off the ladder.
pub const UNQUANTISED: [&str; 3] = ["F32", "BF16", "F16"];

/// The place on the ladder of the label a GGUF file's name ends in, the longest label that fits
/// (D-K13-5): `…-UD-Q4_K_M.gguf` is `UD-Q4_K_M`, not `Q4_K_M`. Case is not regarded. The
/// unquantised types are never a GGUF file's label ([`UNQUANTISED`]).
pub fn label_of(path: &str, ladder: &[String]) -> Option<usize> {
    let name = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
    let stem = name.strip_suffix(".gguf")?;
    let mut best: Option<(usize, usize)> = None;
    for (place, label) in ladder.iter().enumerate() {
        if UNQUANTISED.iter().any(|u| u.eq_ignore_ascii_case(label)) {
            continue;
        }
        let label = label.to_ascii_lowercase();
        let Some(head) = stem.strip_suffix(label.as_str()) else {
            continue;
        };
        let apart = head
            .chars()
            .next_back()
            .is_none_or(|c| matches!(c, '-' | '.' | '_'));
        if apart && best.is_none_or(|(len, _)| label.len() > len) {
            best = Some((label.len(), place));
        }
    }
    best.map(|(_, place)| place)
}

/// What a file of a repository is, for the tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    /// A build, with its label's place on the ladder.
    Build(usize),
    NotGguf,
    Split,
    Projector,
    NoDigest,
    OffLadder,
    Path,
    /// A file that only speeds up another model and cannot answer on its own (D-K13-27).
    DraftHead,
    /// A file that holds less than a model (D-K13-28).
    Fragment(Fragment),
}

/// What tells a fragment, which is also what is known of it (D-K13-28).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fragment {
    /// Made to be merged into a model.
    Adapter,
    /// One encoder of a model cut up by part.
    Encoder,
    /// The hub counts no parameter in it.
    NoWeights,
    /// The table of embeddings of a model cut in two, or the model without it.
    Piece,
    /// Too few bits for the model it is named after: an upload that stopped, or a vocabulary.
    TooSmall,
}

impl FileKind {
    /// The key under `files_left_out`; `None` for a build and for a file that is no GGUF at all.
    fn left_out(self) -> Option<&'static str> {
        match self {
            FileKind::Build(_) | FileKind::NotGguf => None,
            FileKind::Split => Some("split"),
            FileKind::Projector => Some("projector"),
            FileKind::NoDigest => Some("no-digest"),
            FileKind::OffLadder => Some("off-ladder"),
            FileKind::Path => Some("path"),
            FileKind::DraftHead => Some("draft-head"),
            FileKind::Fragment(_) => Some("fragment"),
        }
    }

    /// The word for a file that is a part of a model and none itself (D-K13-30).
    fn part(self) -> Option<&'static str> {
        match self {
            FileKind::DraftHead => Some("draft-head"),
            FileKind::Fragment(Fragment::Adapter) => Some("adapter"),
            FileKind::Fragment(Fragment::Encoder) => Some("encoder"),
            FileKind::Fragment(Fragment::NoWeights) => Some("no-weights"),
            FileKind::Fragment(Fragment::Piece) => Some("piece"),
            FileKind::Fragment(Fragment::TooSmall) => Some("too-small"),
            _ => None,
        }
    }
}

/// What a repository says of the model its files hold, beside the files themselves. The hub reads
/// all of it but the name from one file of the repository, which may be any of them.
#[derive(Debug, Clone, Copy, Default)]
pub struct Stated<'a> {
    /// The repository, `owner/name`.
    pub repo: &'a str,
    /// The architecture its record states.
    pub architecture: Option<&'a str>,
    /// The parameter count its record states; nought for a file that holds no weights.
    pub params: Option<u64>,
    /// The native context its record states.
    pub context: Option<u64>,
    /// The file the record was read from, and its size.
    pub file: Option<(&'a str, u64)>,
}

/// More bits than a file of a model has for each parameter. One that has more holds a vocabulary
/// and next to no weights.
const MOST_BITS: u64 = 100;
/// How many bits for each parameter a whole model has over those its label names, at most: some
/// weights stay in a larger type.
const BITS_OVER_LABEL: u64 = 4;
/// The bits of a large vocabulary, which weighs in the smallest models: 16 MB.
const VOCABULARY_BITS: u64 = 8 * 16_000_000;

impl<'a> Stated<'a> {
    /// What a record states. The hub names the file it read by its size alone.
    fn of(repo: &'a str, record: &'a Value) -> Stated<'a> {
        let number = |field: &str| record.pointer(field).and_then(Value::as_u64);
        let size = number("/gguf/totalFileSize");
        let file = record
            .get("siblings")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|file| Some((file.get("rfilename")?.as_str()?, bytes_of(file))))
            .filter(|(path, _)| path.to_ascii_lowercase().ends_with(".gguf"))
            .find(|(_, bytes)| Some(*bytes) == size);
        Stated {
            repo,
            architecture: record
                .pointer("/gguf/architecture")
                .and_then(Value::as_str)
                .filter(|name| !name.is_empty()),
            params: number("/gguf/total"),
            context: number("/gguf/context_length").filter(|tokens| *tokens > 0),
            file,
        }
    }

    /// Whether the record is of a part that says so: a projector or a draft head by its
    /// architecture, an encoder by its file's name.
    fn is_of_a_part(&self) -> bool {
        let is_projector = self.architecture == Some(PROJECTOR_ARCHITECTURE);
        let is_head = self
            .architecture
            .is_some_and(|name| HEAD_ARCHITECTURES.contains(&name));
        let is_encoder = self.file.is_some_and(|(path, _)| self.is_encoder(path));
        is_projector || is_head || is_encoder
    }

    /// Whether a file's name says nothing but the encoder it holds. In a repository with that word
    /// in its own name, it is the name of the model.
    fn is_encoder(&self, path: &str) -> bool {
        let repo = words_of(last_part(self.repo));
        ENCODER_NAMES
            .iter()
            .any(|name| is_named(path, name) && !repo.iter().any(|word| word == name))
    }

    /// Whether the record is of the table of a model cut in two. A whole model with the table
    /// inside may say the word in its name too, and it states a context.
    fn is_of_a_table(&self) -> bool {
        self.file.is_some_and(|(path, _)| {
            let says_table = words_of(last_part(path)).iter().any(|w| is_table_word(w));
            begins_as_a_table(path) || (says_table && self.context.is_none())
        })
    }

    /// Whether the record was read from a file of this size.
    fn is_of(&self, bytes: u64) -> bool {
        self.file.is_some_and(|(_, size)| size == bytes)
    }

    /// The size of the file the record was read from, where it has this one's name in another type.
    fn bytes_in_another_type(&self, path: &str, label: &str) -> Option<u64> {
        self.file
            .filter(|(read, _)| is_named(read, &stem_of(path, label)))
            .map(|(_, bytes)| bytes)
    }

    /// Whether the record was read from this file, or from the same weights in another type.
    fn is_of_these_weights(&self, path: &str, bytes: u64, label: &str) -> bool {
        self.is_of(bytes) || self.bytes_in_another_type(path, label).is_some()
    }

    /// The parameter count the record states, unless it is the one of a part.
    fn count(&self) -> Option<u64> {
        self.params
            .filter(|count| *count > 0 && !self.is_of_a_part() && !self.is_of_a_table())
    }

    /// Whether what the record states holds for a build: it was read from this very file, or the
    /// build has about the bits of its label for each parameter the record counts (D-K13-29).
    fn holds_for(&self, path: &str, bytes: u64, label: &str) -> bool {
        if self.is_of_a_part() || self.is_of_a_table() {
            return false;
        }
        if self.is_of(bytes) {
            return true;
        }
        let Some(count) = self.count() else {
            return false;
        };
        let bits = bytes.saturating_mul(8);
        let label_bits = label_bits(label);
        let most_bits = count
            .saturating_mul(label_bits + BITS_OVER_LABEL)
            .saturating_add(VOCABULARY_BITS);
        // The same model in another type says more than a label: some converters keep most weights
        // in a large type, or in one of two bits.
        let due = match self.bytes_in_another_type(path, label) {
            Some(other) => count..=most_bits.max(other.saturating_mul(8)),
            None => count.saturating_mul(label_bits) / 2..=most_bits,
        };
        due.contains(&bits)
    }

    /// The parameter count of a whole model, where the record is of one: an adapter states no
    /// context, and a vocabulary has next to no weights for its size.
    fn model_count(&self) -> Option<u64> {
        let count = self.count().filter(|_| self.context.is_some())?;
        let most = count.saturating_mul(MOST_BITS);
        let holds_weights = self
            .file
            .is_none_or(|(_, bytes)| bytes.saturating_mul(8) <= most);
        holds_weights.then_some(count)
    }
}

/// The size of a file of a record: its large-file record's, or the one git has.
fn bytes_of(file: &Value) -> u64 {
    file.pointer("/lfs/size")
        .and_then(Value::as_u64)
        .or_else(|| file.get("size").and_then(Value::as_u64))
        .unwrap_or(0)
}

/// The architecture a projector declares.
const PROJECTOR_ARCHITECTURE: &str = "clip";

/// The architectures a draft head declares when it is a format of its own. Each tool that writes
/// such files has its names; a `sidecar` holds the heads of a model and its image encoder.
const HEAD_ARCHITECTURES: [&str; 19] = [
    "deepseek4-dspark",
    "deepseek41-sidecar",
    "deepseek_v4_flash_dspark_draft",
    "dflash",
    "dflash-dense",
    "dflash-draft",
    "dflash2",
    "dfly2",
    "dspark",
    "eagle3",
    "gemma4-assistant",
    "gemma4-dflash-draft",
    "gemma4_assistant",
    "gemma4_mtp",
    "inkling2_dflash2",
    "mtp",
    "qwen35-dflash-draft",
    "qwen3_dflash2",
    "qwen4exp-mtp",
];
/// How a word begins that names a kind of draft head.
const HEAD_WORDS: [&str; 3] = ["dflash", "dspark", "eagle3"];
/// What a word holds that names an adapter, or a model an adapter was merged into.
const ADAPTER_WORDS: [&str; 2] = ["lora", "adapter"];
/// What a file is named that holds one encoder of a model cut up by part.
const ENCODER_NAMES: [&str; 2] = ["audio", "vision"];

/// How a model cut in two names the table of its embeddings for each layer.
const TABLE_WORDS: [&str; 2] = ["ple", "ngram"];
/// How the word begins that names the layers of such a model, without the table.
const LAYERS_WORD: &str = "trunk";

fn is_table_word(word: &str) -> bool {
    TABLE_WORDS.contains(&word)
}

/// Whether the name of a file, or of a folder it is in, says first of all that it is the table of
/// a model cut in two.
fn begins_as_a_table(path: &str) -> bool {
    path.split('/').any(|part| {
        words_of(part)
            .first()
            .is_some_and(|word| is_table_word(word))
    })
}

/// The last part of a path, or of a repository's name.
fn last_part(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// The words of a name in lower case; a decimal number stays whole (`1.2b`).
fn words_of(name: &str) -> Vec<String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[0-9]+\.[0-9]+[a-z]*|[a-z0-9]+").expect("a constant"))
        .find_iter(&name.to_ascii_lowercase())
        .map(|word| word.as_str().to_string())
        .collect()
}

/// The parameter count a name states (`27B`, `E4B`), the smallest of several. The active part of a
/// mixture of experts (`A3B`) is none.
fn count_in(words: &[String]) -> Option<u64> {
    words
        .iter()
        .filter_map(|word| {
            let number = word.strip_prefix('e').unwrap_or(word).strip_suffix('b')?;
            let billions = number
                .bytes()
                .all(|c| c.is_ascii_digit() || c == b'.')
                .then(|| number.parse::<f64>().ok())??;
            Some((billions * 1e9) as u64)
        })
        .filter(|count| *count > 0)
        .min()
}

/// Whether a file is a draft head and not a model (D-K13-27). `mtp` in a name says either, so the
/// name, the architecture and the size are read together, and a file that could be a whole model
/// is taken for one.
fn is_draft_head(path: &str, bytes: u64, label: &str, stated: &Stated) -> bool {
    let file = words_of(last_part(path));
    let repo = words_of(last_part(stated.repo));
    let declared = stated
        .architecture
        .is_some_and(|name| HEAD_ARCHITECTURES.contains(&name));
    if declared && stated.is_of_these_weights(path, bytes, label) {
        return true;
    }
    let named_count = count_in(&file).or_else(|| count_in(&repo));
    let model_count = stated.count();
    let bits = bytes.saturating_mul(8);

    let says_only_mtp =
        |words: &[String]| words.windows(2).any(|w| w[0] == "mtp" && w[1] == "only");
    let mtp_alone = file.first().is_some_and(|word| word.starts_with("mtp"))
        || says_only_mtp(&file)
        || says_only_mtp(&repo);
    let head_word = file
        .iter()
        .any(|word| HEAD_WORDS.iter().any(|head| word.starts_with(head)));
    if mtp_alone || head_word {
        // An `mtp` head cut out of a model declares the model's architecture and its own count.
        let whole = if mtp_alone {
            named_count
        } else {
            named_count.or(model_count)
        };
        let label_bits = label_bits(label);
        // A whole model has the bits of its label for each parameter; the head of the smallest
        // model has a third of them.
        return whole.is_none_or(|count| bits.saturating_mul(2) < count.saturating_mul(label_bits));
    }
    // No whole model has less than one bit for each parameter.
    let may_be_head = declared || file.iter().any(|word| word == "mtp");
    may_be_head
        && named_count
            .into_iter()
            .chain(model_count)
            .min()
            .is_some_and(|count| bits < count)
}

/// The bits for each parameter a label names: `Q4_K_M` has four.
fn label_bits(label: &str) -> u64 {
    label
        .chars()
        .find_map(|c| c.to_digit(10))
        .map_or(0, u64::from)
}

/// A file's name in lower case, without its folder and its ending, with `-` between its words.
fn plain_name(path: &str) -> String {
    let name = last_part(path).to_ascii_lowercase();
    let name = name.strip_suffix(".gguf").unwrap_or(&name);
    name.replace(['_', '.'], "-")
}

/// What a file's name says besides its label.
fn stem_of(path: &str, label: &str) -> String {
    let name = plain_name(path);
    name.strip_suffix(&plain_name(label))
        .unwrap_or(&name)
        .trim_end_matches('-')
        .to_string()
}

/// Whether a file's name is `stem` and the name of a type of weights, on the ladder or off it.
fn is_named(path: &str, stem: &str) -> bool {
    static RE: OnceLock<Regex> = OnceLock::new();
    let a_type = RE.get_or_init(|| {
        Regex::new(r"^(ud-)?(bf16|fp16|f16|f32|mxfp4|i?q[0-9][0-9a-z-]*)$").expect("a constant")
    });
    plain_name(path)
        .strip_prefix(stem)
        .is_some_and(|rest| a_type.is_match(rest.trim_start_matches('-')))
}

/// What shows that a file holds less than a model, so that no engine answers with it (D-K13-28).
/// A file that could be a whole model is taken for one.
fn fragment_of(path: &str, bytes: u64, label: &str, stated: &Stated) -> Option<Fragment> {
    let is_of_this_file = stated.is_of(bytes);
    let holds_no_weights = is_of_this_file && stated.params == Some(0);
    if holds_no_weights {
        return Some(Fragment::NoWeights);
    }
    if stated.is_encoder(path) {
        return Some(Fragment::Encoder);
    }
    let file = words_of(last_part(path));
    let says_layers = file.iter().any(|word| word.starts_with(LAYERS_WORD));
    let is_read_or_layers = stated.is_of_these_weights(path, bytes, label) || says_layers;
    let goes_with_the_table = is_read_or_layers && stated.is_of_a_table();
    if begins_as_a_table(path) || goes_with_the_table {
        return Some(Fragment::Piece);
    }
    let repo = words_of(last_part(stated.repo));
    let named_count = count_in(&file).or_else(|| count_in(&repo));
    let model_count = stated.model_count();
    let bits = bytes.saturating_mul(8);

    let says_adapter = words_of(path)
        .iter()
        .chain(&repo)
        .any(|word| ADAPTER_WORDS.iter().any(|adapter| word.contains(adapter)));
    if says_adapter {
        let states_no_context = is_of_this_file && stated.context.is_none();
        let largest_count = named_count.max(model_count);
        // Whole models have these words too, and a count misread from a name is several times the
        // true one.
        let is_tiny = largest_count.is_some_and(|count| bits.saturating_mul(4) < count);
        if states_no_context || is_tiny {
            return Some(Fragment::Adapter);
        }
    }
    // A name may give the count of another model, or of the text it learned from, and the record's
    // count may be of a larger model beside this one: the smaller of the two holds, unless the
    // record is of the same model in another type.
    let least_count = match model_count {
        Some(count) if stated.bytes_in_another_type(path, label).is_some() => Some(count),
        Some(count) => named_count.map(|named| named.min(count)),
        None => named_count,
    };
    let is_too_small = least_count.is_some_and(|count| bits < count);
    is_too_small.then_some(Fragment::TooSmall)
}

/// The rules of D-K13-5, in their order. Draft heads and fragments are told last: the counts of
/// them are of files that would have been builds.
pub fn file_kind(
    path: &str,
    bytes: u64,
    sha256: Option<&str>,
    ladder: &[String],
    stated: &Stated,
) -> FileKind {
    let name = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
    if !name.ends_with(".gguf") {
        return FileKind::NotGguf;
    }
    if split_form().is_match(&name) {
        return FileKind::Split;
    }
    if name.contains("mmproj") {
        return FileKind::Projector;
    }
    if bytes == 0 || !sha256.is_some_and(is_sha256) {
        return FileKind::NoDigest;
    }
    let Some(place) = label_of(path, ladder) else {
        return FileKind::OffLadder;
    };
    if path.len() > 240
        || !file_form().is_match(path)
        || path
            .split('/')
            .any(|s| s.is_empty() || s == "." || s == "..")
    {
        return FileKind::Path;
    }
    if is_draft_head(path, bytes, &ladder[place], stated) {
        return FileKind::DraftHead;
    }
    if let Some(fragment) = fragment_of(path, bytes, &ladder[place], stated) {
        return FileKind::Fragment(fragment);
    }
    FileKind::Build(place)
}

/// A listed repository whose record is worth reading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wanted {
    pub repo: String,
    pub revision: String,
    pub tag: String,
    /// The licence its card names, where the tag is the hub's `other`.
    pub name: Option<String>,
    /// The hub lists it under no task: its record has to state an architecture of its slot.
    pub untagged: bool,
    /// The model it stands for, in lower case: the repository it says it was made from, or
    /// itself. Of the repositories with one key the selection may hold only so many (D-K13-22).
    pub key: String,
}

/// Why a repository is left out (D-K13-8), with what the summary counts it under where the
/// reason has a count of its own: the licence tag the table does not hold, the task the listing
/// does not take, the architecture the list does not name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Left {
    pub reason: &'static str,
    pub tag: Option<String>,
    /// With an unmapped tag `other`: the licence the card names, which the summary counts too.
    pub name: Option<String>,
}

fn left(reason: &'static str) -> Left {
    Left {
        reason,
        tag: None,
        name: None,
    }
}

fn left_for(reason: &'static str, what: &str) -> Left {
    Left {
        reason,
        tag: Some(what.to_string()),
        name: None,
    }
}

fn tags_of(entry: &Value) -> Vec<&str> {
    entry
        .get("tags")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

/// The first tests of D-K13-8, from a listing's entry alone. `fetch` asks for a record only when
/// this says the repository is wanted, and `build` counts the rest by the same function.
pub fn listed(
    entry: &Value,
    listing: &Listing,
    licences: &Licences,
    denylist: Option<&DenyList>,
) -> Result<Wanted, Left> {
    if entry.get("private").and_then(Value::as_bool) == Some(true) {
        return Err(left("private"));
    }
    if entry.get("disabled").and_then(Value::as_bool) == Some(true) {
        return Err(left("disabled"));
    }
    // The task, of a listing asked without one: before the licence, so that the tags counted as
    // unmapped are those of repositories the tier could take.
    let task = entry.get("pipeline_tag").and_then(Value::as_str);
    if listing.chooses() {
        match task {
            Some(task) if !listing.tasks.iter().any(|t| t == task) => {
                return Err(left_for("task", task));
            }
            None if !listing.untagged => return Err(left("no-task")),
            _ => {}
        }
    }
    let tags = tags_of(entry);
    let mut licence_tags = tags.iter().filter_map(|t| t.strip_prefix("license:"));
    let Some(tag) = licence_tags.next() else {
        return Err(left("no-licence"));
    };
    let name = named_licence(entry, tag);
    // Two licence tags are two claims: neither is taken.
    if licence_tags.next().is_some() {
        return Err(Left {
            name,
            ..left_for("licence-unmapped", tag)
        });
    }
    let repo = entry.get("id").and_then(Value::as_str).unwrap_or("");
    let revision = entry.get("sha").and_then(Value::as_str).unwrap_or("");
    let key = base_of(&tags)
        .filter(|base| !base.eq_ignore_ascii_case(repo))
        .unwrap_or_else(|| repo.to_string())
        .to_ascii_lowercase();
    // The licence it claims, and the licence of the model it stands for where that is known:
    // a repository left out for either is never asked for.
    licences.terms(tag, name.as_deref(), None, &key)?;
    if repo.len() > 200
        || !repo_form().is_match(repo)
        || denylist.is_some_and(|list| list.hits(repo))
    {
        return Err(left("name"));
    }
    if !is_commit(revision) {
        return Err(left("unreadable"));
    }
    Ok(Wanted {
        repo: repo.to_string(),
        revision: revision.to_string(),
        tag: tag.to_string(),
        name,
        untagged: listing.chooses() && task.is_none(),
        key,
    })
}

/// The repository a listing entry says it was made from: the one name its base-model tags give.
fn base_of(tags: &[&str]) -> Option<String> {
    let mut found: BTreeMap<String, &str> = BTreeMap::new();
    for tag in tags {
        let Some(rest) = tag.strip_prefix("base_model:") else {
            continue;
        };
        let name = ["quantized:", "finetune:", "adapter:", "merge:"]
            .iter()
            .find_map(|relation| rest.strip_prefix(relation))
            .unwrap_or(rest);
        if name.len() <= 200 && repo_form().is_match(name) {
            found.entry(name.to_ascii_lowercase()).or_insert(name);
        }
    }
    if found.len() == 1 {
        found.into_values().next().map(str::to_string)
    } else {
        None
    }
}

/// The whole part of log10(downloads + 1), 0 to 9 (D-K13-2).
fn popularity(downloads: u64) -> u64 {
    let mut n = downloads.saturating_add(1);
    let mut digits = 0u64;
    while n >= 10 {
        n /= 10;
        digits += 1;
    }
    digits.min(9)
}

/// The SHA-256 of every curated pin: a file that is a pin is never also a candidate (D-K13-8).
pub fn curated_digests(kb: &Kb) -> BTreeSet<String> {
    kb.artifacts
        .iter()
        .flat_map(|doc| doc.value.as_array().into_iter().flatten())
        .filter_map(|pin| pin.get("sha256").and_then(Value::as_str))
        .map(str::to_string)
        .collect()
}

/// Curated model entries by their hub repository in lower case. `None`: two entries name the same
/// repository, so neither is what a candidate is `like` (D-K13-10: exact or absent).
pub fn curated_models(kb: &Kb) -> BTreeMap<String, Option<String>> {
    let mut out: BTreeMap<String, Option<String>> = BTreeMap::new();
    for a in kb.articles.iter().filter(|a| a.ty() == "model") {
        let Some(repo) = a.meta.value.pointer("/hub/repo").and_then(Value::as_str) else {
            continue;
        };
        out.entry(repo.to_ascii_lowercase())
            .and_modify(|id| *id = None)
            .or_insert_with(|| Some(a.id().to_string()));
    }
    out
}

/// What `kb candidates build` gives: the shards by their two digits, the parts, and the summary.
#[derive(Debug, Clone, PartialEq)]
pub struct Built {
    pub shards: BTreeMap<String, String>,
    pub parts: String,
    pub summary: Value,
}

#[derive(Debug, Default)]
pub struct BuildOptions<'a> {
    /// The naming deny-list: a repository it refuses is left out as `name`.
    pub denylist: Option<&'a DenyList>,
    /// Go on when a wanted record is not in the cache, counting it as `not-read`. Such a build is
    /// for looking at, never for committing: `kb validate` refuses its summary.
    pub partial: bool,
}

fn bump(counts: &mut BTreeMap<String, u64>, key: &str) {
    *counts.entry(key.to_string()).or_insert(0) += 1;
}

fn counts_json(counts: &BTreeMap<String, u64>) -> Value {
    Value::Object(counts.iter().map(|(k, n)| (k.clone(), json!(n))).collect())
}

/// A key the summary's schema accepts, whatever the hub wrote.
fn count_key(tag: &str) -> String {
    let fits = !tag.is_empty()
        && tag.len() <= 64
        && tag.as_bytes()[0].is_ascii_alphanumeric()
        && tag
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'+' | b'-'));
    if fits {
        tag.to_string()
    } else {
        "other-form".to_string()
    }
}

/// Whether an architecture name is one a line may carry.
fn architecture_form(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 64
        && n.as_bytes()[0].is_ascii_alphanumeric()
        && n.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// What a line says of its repository, whatever it lists of the files.
fn repository_line(
    entry: &Value,
    wanted: &Wanted,
    licence: Value,
    architecture: Option<&str>,
) -> Map<String, Value> {
    let gated = match entry.get("gated") {
        Some(Value::String(how)) if how == "manual" => json!("manual"),
        Some(Value::String(_)) | Some(Value::Bool(true)) => json!("auto"),
        _ => json!(false),
    };
    let downloads = entry.get("downloads").and_then(Value::as_u64).unwrap_or(0);
    let mut line = Map::new();
    line.insert("repo".into(), json!(wanted.repo));
    line.insert("revision".into(), json!(wanted.revision));
    line.insert("licence".into(), licence);
    line.insert("gated".into(), gated);
    line.insert("popularity".into(), json!(popularity(downloads)));
    if let Some(base) =
        base_of(&tags_of(entry)).filter(|base| !base.eq_ignore_ascii_case(&wanted.repo))
    {
        line.insert("base".into(), json!(base));
    }
    if let Some(name) = architecture {
        line.insert("architecture".into(), json!(name));
    }
    line
}

/// A file of a repository, as its record states it, and what it is.
struct HubFile<'a> {
    path: &'a str,
    bytes: u64,
    digest: Option<&'a str>,
    kind: FileKind,
}

/// The files of a record, each told once: a repository can hold thousands.
fn files_of<'a>(record: &'a Value, ladder: &[String], says: &Stated) -> Vec<HubFile<'a>> {
    record
        .get("siblings")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|file| {
            let path = file.get("rfilename").and_then(Value::as_str).unwrap_or("");
            let digest = file.pointer("/lfs/sha256").and_then(Value::as_str);
            let bytes = bytes_of(file);
            HubFile {
                path,
                bytes,
                digest,
                kind: file_kind(path, bytes, digest, ladder, says),
            }
        })
        .collect()
}

/// One candidate from a listing entry and its record, or why there is none.
#[allow(clippy::too_many_arguments)]
fn candidate(
    entry: &Value,
    wanted: &Wanted,
    says: &Stated,
    files: &[HubFile],
    slot: &str,
    licences: &Licences,
    architectures: Option<&BTreeSet<String>>,
    ladder: &[String],
    pins: &BTreeSet<String>,
    models: &BTreeMap<String, Option<String>>,
    files_left_out: &mut BTreeMap<String, u64>,
) -> Result<Value, Left> {
    // With no task, the file's own metadata has to say what the model is: the architecture the
    // hub reports from it is one the list names for the slot, or the repository is left out.
    let stated = says.architecture;
    if wanted.untagged {
        match stated {
            None => return Err(left("no-architecture")),
            Some(name) if !architectures.is_some_and(|list| list.contains(name)) => {
                return Err(left_for("architecture", name));
            }
            Some(_) => {}
        }
    }
    // A projector's architecture, or a draft head's, is not the model's.
    let architecture = stated.filter(|name| architecture_form(name) && !says.is_of_a_part());
    // The licence, with what the file itself says of the model: before any file is weighed.
    let block = licences.terms(
        &wanted.tag,
        wanted.name.as_deref(),
        architecture,
        &wanted.key,
    )?;
    // One build per label: the shorter path, then the first in byte order.
    let mut by_label: BTreeMap<usize, (String, u64, String)> = BTreeMap::new();
    let mut curated = 0usize;
    for file in files {
        if let Some(why) = file.kind.left_out() {
            bump(files_left_out, why);
        }
        let (FileKind::Build(place), Some(digest)) = (file.kind, file.digest) else {
            continue;
        };
        if pins.contains(digest) {
            curated += 1;
            bump(files_left_out, "curated");
            continue;
        }
        let new = (file.path.to_string(), file.bytes, digest.to_string());
        match by_label.get(&place) {
            Some(old) if (old.0.len(), &old.0) <= (new.0.len(), &new.0) => {
                bump(files_left_out, "duplicate-label");
            }
            Some(_) => {
                bump(files_left_out, "duplicate-label");
                by_label.insert(place, new);
            }
            None => {
                by_label.insert(place, new);
            }
        }
    }
    if by_label.is_empty() {
        return Err(left(if curated > 0 { "curated" } else { "no-build" }));
    }
    let is_of_a_build = by_label
        .iter()
        .any(|(place, (path, bytes, _))| says.holds_for(path, *bytes, &ladder[*place]));
    let builds: Vec<Value> = by_label
        .into_iter()
        .map(|(place, (file, bytes, sha256))| {
            json!({ "format": "gguf", "quant": ladder[place], "file": file, "bytes": bytes, "sha256": sha256 })
        })
        .collect();

    let mut line = repository_line(entry, wanted, block, architecture);
    line.insert("slot".into(), json!(slot));
    line.insert("builds".into(), json!(builds));
    let like = line
        .get("base")
        .and_then(Value::as_str)
        .and_then(|b| models.get(&b.to_ascii_lowercase()))
        .or_else(|| models.get(&wanted.repo.to_ascii_lowercase()))
        .and_then(Option::as_ref);
    if let Some(like) = like {
        line.insert("like".into(), json!(like));
    }
    if is_of_a_build {
        for (field, number) in [("params", says.count()), ("context", says.context)] {
            if let Some(n) = number {
                line.insert(field.into(), json!(n));
            }
        }
    }
    Ok(Value::Object(line))
}

/// The files of a repository that are parts of a model and none themselves, each with what it is
/// (D-K13-30). `None`: it holds none, it is not of the slot, or its licence is not taken.
fn parts_of(
    entry: &Value,
    wanted: &Wanted,
    says: &Stated,
    files: &[HubFile],
    licences: &Licences,
    architectures: Option<&BTreeSet<String>>,
    ladder: &[String],
) -> Option<Value> {
    // A draft head may state an architecture of its own, which is on no list of models.
    let is_of_the_slot = says.architecture.is_some_and(|name| {
        HEAD_ARCHITECTURES.contains(&name) || architectures.is_some_and(|list| list.contains(name))
    });
    if wanted.untagged && !is_of_the_slot {
        return None;
    }
    let mut parts: BTreeMap<&str, Value> = BTreeMap::new();
    for file in files {
        let Some(kind) = file.kind.part() else {
            continue;
        };
        let label = label_of(file.path, ladder).map(|place| &ladder[place]);
        parts.insert(
            file.path,
            json!({
                "kind": kind,
                "quant": label,
                "file": file.path,
                "bytes": file.bytes,
                "sha256": file.digest,
            }),
        );
    }
    if parts.is_empty() {
        return None;
    }
    let architecture = says.architecture.filter(|name| architecture_form(name));
    let licence = licences
        .terms(
            &wanted.tag,
            wanted.name.as_deref(),
            architecture,
            &wanted.key,
        )
        .ok()?;
    let mut line = repository_line(entry, wanted, licence, architecture);
    line.insert("files".into(), parts.into_values().collect());
    Some(Value::Object(line))
}

/// A line of parts as it stands in the checkout, under the licence table of today. `None`: the
/// table no longer takes its licence.
fn kept_parts(line: &Value, licences: &Licences) -> Option<(String, Value)> {
    let text = |pointer: &str| line.pointer(pointer).and_then(Value::as_str);
    let repo = text("/repo")?;
    let licence = licences
        .terms(
            text("/licence/tag")?,
            text("/licence/name"),
            text("/architecture"),
            text("/base").unwrap_or(repo),
        )
        .ok()?;
    let mut line = line.clone();
    line["licence"] = licence;
    Some((repo.to_string(), line))
}

/// Chooses, entry by entry in the listings' order, which repositories become candidates
/// (D-K13-8, D-K13-22). `fetch` and `build` each walk the listings with one, so the first asks
/// for exactly the records the second reads.
pub struct Chooser<'a> {
    sources: &'a Sources,
    licences: &'a Licences,
    denylist: Option<&'a DenyList>,
    ladder: Vec<String>,
    pins: BTreeSet<String>,
    models: BTreeMap<String, Option<String>>,
    /// Repositories met, in lower case: one that two listings name is taken from the first.
    seen: BTreeSet<String>,
    /// Entries whose record `fetch` was told to ask for, until it answers.
    asked: BTreeMap<String, Wanted>,
    /// Per model, how many candidates stand for it.
    held: BTreeMap<String, usize>,
    /// The candidates, by repository.
    pub lines: BTreeMap<String, Value>,
    /// Files of the repositories read that are no build, by why.
    pub files_left_out: BTreeMap<String, u64>,
    /// Repositories whose record was read, in lower case.
    read: BTreeSet<String>,
    /// The parts of models, by repository.
    pub parts: BTreeMap<String, Value>,
}

impl<'a> Chooser<'a> {
    pub fn new(
        kb: &Kb,
        sources: &'a Sources,
        licences: &'a Licences,
        denylist: Option<&'a DenyList>,
    ) -> Result<Chooser<'a>, String> {
        let ladder = ladder(kb);
        if ladder.is_empty() {
            return Err(
                "policy/intents.yaml states no quant_ladder: no file can be told from a build"
                    .into(),
            );
        }
        Ok(Chooser {
            sources,
            licences,
            denylist,
            ladder,
            pins: curated_digests(kb),
            models: curated_models(kb),
            seen: BTreeSet::new(),
            asked: BTreeMap::new(),
            held: BTreeMap::new(),
            lines: BTreeMap::new(),
            files_left_out: BTreeMap::new(),
            read: BTreeSet::new(),
            parts: BTreeMap::new(),
        })
    }

    /// The naming rule reads a whole line: a file's name or a base it refuses leaves the
    /// repository out, as its own name would.
    fn refuses(&self, line: &Value) -> bool {
        self.denylist
            .is_some_and(|list| list.hits(&canonical_json(line)))
    }

    /// What a listing's entry says by itself. `Ok(None)`: an earlier listing named the
    /// repository, and it is not counted again. `Ok(Some(_))`: its record is worth reading.
    pub fn consider(&mut self, listing: &Listing, entry: &Value) -> Result<Option<Wanted>, Left> {
        let name = entry.get("id").and_then(Value::as_str).unwrap_or("");
        if !self.seen.insert(name.to_ascii_lowercase()) {
            return Ok(None);
        }
        let wanted = listed(entry, listing, self.licences, self.denylist)?;
        // One line for each base: a more downloaded conversion of the same model holds a build
        // already, so this one's record is not even asked for.
        if self
            .sources
            .per_base
            .is_some_and(|most| self.held.get(&wanted.key).copied().unwrap_or(0) >= most)
        {
            return Err(left("base-held"));
        }
        Ok(Some(wanted))
    }

    /// With the record of an entry `consider` wanted — `None`: the cache does not hold it — the
    /// candidate is kept, or the reason there is none is given.
    pub fn settle(
        &mut self,
        listing: &Listing,
        entry: &Value,
        wanted: &Wanted,
        record: Option<&Record>,
    ) -> Result<(), Left> {
        let Some(record) = record else {
            return Err(left("not-read"));
        };
        if record.status != 200 {
            return Err(left("unreadable"));
        }
        self.read.insert(wanted.repo.to_ascii_lowercase());
        let says = Stated::of(&wanted.repo, &record.body);
        let files = files_of(&record.body, &self.ladder, &says);
        let parts = parts_of(
            entry,
            wanted,
            &says,
            &files,
            self.licences,
            self.sources.architectures.get(&listing.slot),
            &self.ladder,
        );
        if let Some(parts) = parts.filter(|line| !self.refuses(line)) {
            self.parts.insert(wanted.repo.clone(), parts);
        }
        let line = candidate(
            entry,
            wanted,
            &says,
            &files,
            &listing.slot,
            self.licences,
            self.sources.architectures.get(&listing.slot),
            &self.ladder,
            &self.pins,
            &self.models,
            &mut self.files_left_out,
        )?;
        if self.refuses(&line) {
            return Err(left("name"));
        }
        // The model is held from here on, within the limit or past it: which records `fetch`
        // asks for must not hang on where the limit falls.
        *self.held.entry(wanted.key.clone()).or_insert(0) += 1;
        // Past the limit the listings' order decides: the most downloaded are in.
        if self.lines.len() >= self.sources.limit {
            return Err(left("over-limit"));
        }
        self.lines.insert(wanted.repo.clone(), line);
        Ok(())
    }

    /// Keeps what the checkout says of a repository this run did not read: the listings move, and
    /// what is known of a part is not lost with its place in them.
    fn keep_parts(&mut self, held: &[Row]) {
        for row in held {
            let Some((repo, line)) = kept_parts(&row.value, self.licences) else {
                continue;
            };
            if !self.read.contains(&repo.to_ascii_lowercase()) && !self.refuses(&line) {
                self.parts.insert(repo, line);
            }
        }
    }
}

impl crate::hub::Choice for Chooser<'_> {
    fn group(&self, listing: &Listing, entry: &Value) -> Option<String> {
        self.sources.per_base?;
        listed(entry, listing, self.licences, self.denylist)
            .ok()
            .map(|wanted| wanted.key)
    }

    fn wanted(&mut self, listing: &Listing, entry: &Value) -> Option<(String, String)> {
        let wanted = self.consider(listing, entry).ok().flatten()?;
        let ask = (wanted.repo.clone(), wanted.revision.clone());
        self.asked.insert(wanted.repo.to_ascii_lowercase(), wanted);
        Some(ask)
    }

    fn answered(&mut self, listing: &Listing, entry: &Value, record: &Record) {
        let name = entry.get("id").and_then(Value::as_str).unwrap_or("");
        if let Some(wanted) = self.asked.remove(&name.to_ascii_lowercase()) {
            // Why an entry is no candidate is `build`'s to count.
            let _ = self.settle(listing, entry, &wanted, Some(record));
        }
    }
}

/// The tier from the cache and the checkout (D-K13-13). Deterministic.
pub fn build(kb: &Kb, cache: &Cache, opts: &BuildOptions) -> Result<Built, String> {
    let sources = Sources::of(kb)?;
    let licences = Licences::of(kb)?;
    let mut chooser = Chooser::new(kb, &sources, &licences, opts.denylist)?;
    let state = cache.state();

    let mut listed_counts: BTreeMap<String, u64> = BTreeMap::new();
    let mut left_out: BTreeMap<String, u64> = BTreeMap::new();
    let mut unmapped: BTreeMap<String, u64> = BTreeMap::new();
    let mut unmapped_names: BTreeMap<String, u64> = BTreeMap::new();
    let mut other_tasks: BTreeMap<String, u64> = BTreeMap::new();
    let mut other_architectures: BTreeMap<String, u64> = BTreeMap::new();
    let mut held_rows: BTreeMap<String, u64> = BTreeMap::new();
    let mut unclear: BTreeMap<String, u64> = BTreeMap::new();
    let mut read = String::new();
    let mut cited = Vec::new();
    let mut not_read = 0u64;

    for listing in &sources.listings {
        let url = sources.listing_url(listing);
        let Some(st) = state
            .listings
            .get(&listing.id)
            .filter(|st| st.query == url && st.complete(listing.take))
        else {
            return Err(format!(
                "the cache holds no complete listing `{}` as candidates/sources.yaml asks it: run `kb candidates fetch`",
                listing.id
            ));
        };
        if st.read > read {
            read.clone_from(&st.read);
        }
        cited.push(json!({ "url": url, "read": st.read }));
        let entries: Vec<Value> = cache
            .pages(&listing.id)?
            .into_iter()
            .flatten()
            .take(listing.take)
            .collect();
        listed_counts.insert(listing.id.clone(), entries.len() as u64);
        for entry in &entries {
            let outcome = match chooser.consider(listing, entry) {
                // A repository two listings name is taken from the first.
                Ok(None) => continue,
                Ok(Some(wanted)) => {
                    let record = cache.record(&wanted.repo, &wanted.revision);
                    chooser.settle(listing, entry, &wanted, record.as_ref())
                }
                Err(l) => Err(l),
            };
            let Err(l) = outcome else { continue };
            if l.reason == "not-read" {
                not_read += 1;
            }
            bump(&mut left_out, l.reason);
            if let Some(name) = &l.name {
                bump(&mut unmapped_names, &count_key(name));
            }
            let counts = match l.reason {
                "licence-unmapped" => &mut unmapped,
                "licence-held" => &mut held_rows,
                "licence-unclear" => &mut unclear,
                "task" => &mut other_tasks,
                "architecture" => &mut other_architectures,
                _ => continue,
            };
            if let Some(what) = l.tag {
                bump(counts, &count_key(&what));
            }
        }
    }
    if not_read > 0 && !opts.partial {
        return Err(format!(
            "{not_read} listed repositories have no record in the cache: run `kb candidates fetch` again until it says the cache is complete"
        ));
    }

    let mut shards: BTreeMap<String, String> = BTreeMap::new();
    for (repo, line) in &chooser.lines {
        shards
            .entry(shard_of(repo))
            .or_default()
            .push_str(&canonical_json(line));
    }
    chooser.keep_parts(&kb.candidate_parts);
    let parts = chooser.parts.values().map(canonical_json).collect();
    let mut summary = tally(chooser.lines.values());
    summary["parts"] = tally_parts(chooser.parts.values());
    summary["schema"] = json!(SCHEMA);
    summary["read"] = json!(read);
    summary["listed"] = counts_json(&listed_counts);
    summary["left_out"] = counts_json(&left_out);
    summary["unmapped_tags"] = counts_json(&unmapped);
    summary["unmapped_names"] = counts_json(&unmapped_names);
    summary["licence_held"] = counts_json(&held_rows);
    summary["licence_unclear"] = counts_json(&unclear);
    // Candidates whose terms are not their tag's but the licence of the model they point to.
    let mut by_model: BTreeMap<String, u64> = BTreeMap::new();
    for line in chooser.lines.values() {
        let licence = &line["licence"];
        if let (Some(by), Some(spdx)) = (
            licence.get("by").and_then(Value::as_str),
            licence.get("model_licence").and_then(Value::as_str),
        ) {
            bump(&mut by_model, &count_key(&format!("{by}+{spdx}")));
        }
    }
    summary["by_model_licence"] = counts_json(&by_model);
    summary["tasks_left_out"] = counts_json(&other_tasks);
    summary["architectures_left_out"] = counts_json(&other_architectures);
    summary["files_left_out"] = counts_json(&chooser.files_left_out);
    summary["sources"] = json!(cited);
    Ok(Built {
        shards,
        parts,
        summary,
    })
}

/// What the lines of parts hold, which `kb validate` recomputes as it does `tally`.
pub fn tally_parts<'a>(lines: impl Iterator<Item = &'a Value>) -> Value {
    let mut repositories = 0u64;
    let mut files: BTreeMap<String, u64> = BTreeMap::new();
    for line in lines {
        repositories += 1;
        for kind in line
            .get("files")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|file| file.get("kind").and_then(Value::as_str))
        {
            bump(&mut files, &count_key(kind));
        }
    }
    json!({ "repositories": repositories, "files": counts_json(&files) })
}

/// What a set of candidate lines holds: the part of the summary `kb validate` recomputes
/// (`C05_CANDIDATES_STALE`).
pub fn tally<'a>(lines: impl Iterator<Item = &'a Value>) -> Value {
    let mut candidates = 0u64;
    let mut builds = 0u64;
    let mut shards: BTreeSet<String> = BTreeSet::new();
    let mut by_licence: BTreeMap<String, u64> = BTreeMap::new();
    let mut by_quant: BTreeMap<String, u64> = BTreeMap::new();
    for line in lines {
        candidates += 1;
        if let Some(repo) = line.get("repo").and_then(Value::as_str) {
            shards.insert(shard_of(repo));
        }
        if let Some(tag) = line.pointer("/licence/tag").and_then(Value::as_str) {
            // A licence named behind `other` is counted as `other+<name>`.
            match line.pointer("/licence/name").and_then(Value::as_str) {
                Some(name) => bump(&mut by_licence, &count_key(&format!("{tag}+{name}"))),
                None => bump(&mut by_licence, &count_key(tag)),
            }
        }
        for b in line
            .get("builds")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            builds += 1;
            if let Some(q) = b.get("quant").and_then(Value::as_str) {
                bump(&mut by_quant, &count_key(q));
            }
        }
    }
    json!({
        "candidates": candidates,
        "builds": builds,
        "shards": shards.len(),
        "by_licence": counts_json(&by_licence),
        "by_quant": counts_json(&by_quant),
    })
}

/// Writes the shards, the parts and the summary into the checkout, and removes a shard that holds
/// no line any more. Returns how many shard files were written and how many removed.
pub fn write(root: &Path, built: &Built) -> Result<(usize, usize), String> {
    let dir = root.join(HUB_DIR);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut removed = 0;
    let entries = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name().to_string_lossy().to_string();
        if is_shard_file(&name) && !built.shards.contains_key(&name[..2]) {
            std::fs::remove_file(entry.path())
                .map_err(|e| format!("{}: {e}", entry.path().display()))?;
            removed += 1;
        }
    }
    for (shard, text) in &built.shards {
        let path = root.join(shard_rel(shard));
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    let path = root.join(PARTS_REL);
    if !built.parts.is_empty() {
        std::fs::write(&path, &built.parts).map_err(|e| format!("{}: {e}", path.display()))?;
    } else if path.exists() {
        std::fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    let path = root.join(SUMMARY_REL);
    std::fs::write(&path, canonical_json_pretty(&built.summary))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok((built.shards.len(), removed))
}

/// The archive of a release's candidates and the manifest's block that names it (D-K13-11), or
/// `None`: the checkout holds no candidate, and the manifest says nothing.
pub fn archive(
    kb: &Kb,
    channel: &str,
    release: u64,
    mtime: u64,
) -> Result<Option<(String, Vec<u8>, Value)>, String> {
    if kb.candidates.is_empty() {
        return Ok(None);
    }
    let sources = Sources::of(kb)?;
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for row in &kb.candidates {
        files
            .entry(row.rel.clone())
            .or_default()
            .extend_from_slice(canonical_json(&row.value).as_bytes());
    }
    let unpacked: usize = files.values().map(Vec::len).sum();
    let shards: Vec<&str> = files
        .keys()
        .filter_map(|rel| rel.rsplit('/').next())
        .map(|name| &name[..2.min(name.len())])
        .collect();
    let (from, to) = (
        shards.first().copied().unwrap_or("00"),
        shards.last().copied().unwrap_or("ff"),
    );
    let bytes = crate::bundle::pack(&files, mtime).map_err(|e| e.to_string())?;
    let name = format!(
        "kb-{}-{channel}-{release}-candidates.tar.zst",
        schemas::MAJOR
    );
    let counts = tally(kb.candidates.iter().map(|r| &r.value));
    let read = kb
        .candidate_summary
        .as_ref()
        .and_then(|d| d.value.get("read"))
        .cloned()
        .unwrap_or(Value::Null);
    let block = json!({
        "schema": SCHEMA,
        "read": read,
        "count": counts["candidates"],
        "builds": counts["builds"],
        "url": sources.url,
        "archives": [{
            "name": name,
            "sha256": sha256_hex(&bytes),
            "bytes": bytes.len(),
            "unpacked_bytes": unpacked,
            "from": from,
            "to": to,
        }],
    });
    let mut block = block;
    if let Some(claim) = Licences::of(kb).ok().and_then(|l| l.claim) {
        block["claim"] = json!(claim);
    }
    Ok(Some((name, bytes, block)))
}

/// How many names of a list the two tiers hold (D-K13-13). Counts only: no name is returned.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Coverage {
    /// Distinct names asked about, case not regarded.
    pub names: usize,
    /// Held as a curated entry's hub repository, or the repository of a curated pin.
    pub curated: usize,
    /// Held as a candidate's own repository.
    pub candidate: usize,
    /// Held as the repository a candidate says it was made from.
    pub base: usize,
    /// In neither tier.
    pub missing: usize,
}

/// What became of a listed repository: `None`, a candidate; or the reason it is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// The repository, in lower case.
    pub repo: String,
    /// The repository it says it was made from, in lower case.
    pub base: Option<String>,
    pub reason: Option<&'static str>,
}

/// Walks the listings of the cache as `build` does, and says what became of every repository
/// they name. No network.
pub fn outcomes(
    kb: &Kb,
    cache: &Cache,
    denylist: Option<&DenyList>,
) -> Result<Vec<Outcome>, String> {
    let sources = Sources::of(kb)?;
    let licences = Licences::of(kb)?;
    let mut chooser = Chooser::new(kb, &sources, &licences, denylist)?;
    let state = cache.state();
    let mut out = Vec::new();
    for listing in &sources.listings {
        let url = sources.listing_url(listing);
        if !state
            .listings
            .get(&listing.id)
            .is_some_and(|st| st.query == url && st.complete(listing.take))
        {
            return Err(format!(
                "the cache holds no complete listing `{}` as candidates/sources.yaml asks it: run `kb candidates fetch`",
                listing.id
            ));
        }
        for entry in cache
            .pages(&listing.id)?
            .into_iter()
            .flatten()
            .take(listing.take)
        {
            let reason = match chooser.consider(listing, &entry) {
                Ok(None) => continue,
                Ok(Some(wanted)) => {
                    let record = cache.record(&wanted.repo, &wanted.revision);
                    chooser
                        .settle(listing, &entry, &wanted, record.as_ref())
                        .err()
                        .map(|l| l.reason)
                }
                Err(l) => Some(l.reason),
            };
            let repo = entry
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_ascii_lowercase();
            let base = base_of(&tags_of(&entry))
                .map(|b| b.to_ascii_lowercase())
                .filter(|b| *b != repo);
            out.push(Outcome { repo, base, reason });
        }
    }
    Ok(out)
}

/// Why the names in neither tier are not held (D-K13-26). Counts only: no name is returned.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Gap {
    /// Names that a listed repository is, or says it was made from, and that the tier leaves out:
    /// by the reason of the repository that came nearest to being a candidate.
    pub left_out: BTreeMap<String, usize>,
    /// Names that no listed repository is or says it was made from: no conversion of them is
    /// among what the listings name. They wait for another kind of build, or for the third tier.
    pub not_listed: usize,
}

/// The reasons from the nearest to a candidate to the farthest: of several repositories that
/// stand for one name, the nearest one's reason is the name's.
const NEAREST: &[&str] = &[
    "over-limit",
    "base-held",
    "curated",
    "no-build",
    "architecture",
    "no-architecture",
    "not-read",
    "unreadable",
    "licence-held",
    "licence-unclear",
    "licence-unmapped",
    "no-licence",
    "name",
    "task",
    "no-task",
    "private",
    "disabled",
];

/// Of the names of a list the two tiers do not hold: which the listings name and leave out, by
/// why, and which they do not name at all.
pub fn gap<'a>(kb: &Kb, names: impl Iterator<Item = &'a str>, outcomes: &[Outcome]) -> Gap {
    let (_, missing) = held(kb, names);
    let place = |reason: &str| {
        NEAREST
            .iter()
            .position(|r| *r == reason)
            .unwrap_or(NEAREST.len())
    };
    // Per name a listed repository is or was made from: the nearest reason met.
    let mut nearest: BTreeMap<&str, &'static str> = BTreeMap::new();
    for o in outcomes {
        let Some(reason) = o.reason else { continue };
        for name in [Some(o.repo.as_str()), o.base.as_deref()]
            .into_iter()
            .flatten()
        {
            nearest
                .entry(name)
                .and_modify(|old| {
                    if place(reason) < place(old) {
                        *old = reason;
                    }
                })
                .or_insert(reason);
        }
    }
    let mut out = Gap::default();
    for name in &missing {
        match nearest.get(name.as_str()) {
            Some(reason) => *out.left_out.entry((*reason).to_string()).or_insert(0) += 1,
            None => out.not_listed += 1,
        }
    }
    out
}

/// A name counts once, under the first of: curated, a candidate's repository, a candidate's base.
pub fn coverage<'a>(kb: &Kb, names: impl Iterator<Item = &'a str>) -> Coverage {
    held(kb, names).0
}

/// The counts of `coverage`, and the names in neither tier (in lower case).
fn held<'a>(kb: &Kb, names: impl Iterator<Item = &'a str>) -> (Coverage, Vec<String>) {
    let mut curated: BTreeSet<String> = curated_models(kb).into_keys().collect();
    for pin in kb
        .artifacts
        .iter()
        .flat_map(|doc| doc.value.as_array().into_iter().flatten())
    {
        for url in pin
            .get("urls")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            // https://<hub>/<owner>/<name>/resolve/<commit>/<file>
            let mut parts = url.split('/').skip(3);
            if let (Some(owner), Some(name), Some("resolve")) =
                (parts.next(), parts.next(), parts.next())
            {
                curated.insert(format!("{owner}/{name}").to_ascii_lowercase());
            }
        }
    }
    let lower = |row: &crate::repo::Row, key: &str| {
        row.value
            .get(key)
            .and_then(Value::as_str)
            .map(str::to_ascii_lowercase)
    };
    let repos: BTreeSet<String> = kb
        .candidates
        .iter()
        .filter_map(|r| lower(r, "repo"))
        .collect();
    let bases: BTreeSet<String> = kb
        .candidates
        .iter()
        .filter_map(|r| lower(r, "base"))
        .collect();
    let asked: BTreeSet<String> = names
        .map(|n| n.trim().to_ascii_lowercase())
        .filter(|n| !n.is_empty() && !n.starts_with('#'))
        .collect();
    let mut out = Coverage {
        names: asked.len(),
        ..Coverage::default()
    };
    let mut missing = Vec::new();
    for name in &asked {
        if curated.contains(name) {
            out.curated += 1;
        } else if repos.contains(name) {
            out.candidate += 1;
        } else if bases.contains(name) {
            out.base += 1;
        } else {
            out.missing += 1;
            missing.push(name.clone());
        }
    }
    (out, missing)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ladder() -> Vec<String> {
        ["Q8_0", "UD-Q4_K_M", "Q4_K_M", "QAT-Q4_0", "IQ4_XS"]
            .iter()
            .map(|s| (*s).to_string())
            .collect()
    }

    #[test]
    fn a_shard_is_two_hex_digits_of_the_name_in_lower_case() {
        assert_eq!(
            shard_of("Example/Model-GGUF"),
            shard_of("example/model-gguf")
        );
        assert!(is_shard_file(&format!("{}.jsonl", shard_of("a/b"))));
        assert!(is_shard_file("0a.jsonl"));
        for bad in ["0A.jsonl", "0.jsonl", "000.jsonl", "0a.json", "zz.jsonl"] {
            assert!(!is_shard_file(bad), "{bad}");
        }
    }

    #[test]
    fn the_label_is_the_longest_the_name_ends_in() {
        let l = ladder();
        assert_eq!(label_of("M-Q4_K_M.gguf", &l), Some(2));
        assert_eq!(label_of("M-UD-Q4_K_M.gguf", &l), Some(1));
        assert_eq!(label_of("sub/m.q8_0.gguf", &l), Some(0));
        assert_eq!(label_of("m-it-qat-q4_0.gguf", &l), Some(3));
        assert_eq!(label_of("Q4_K_M.gguf", &l), Some(2));
        // No label, a label that is not the last word, and a longer word that only ends alike.
        assert_eq!(label_of("m-Q4_K_S.gguf", &l), None);
        assert_eq!(label_of("m-Q4_K_M-v2.gguf", &l), None);
        assert_eq!(label_of("mXQ4_K_M.gguf", &l), None);
        assert_eq!(label_of("m-q4_0.gguf", &l), None);
        assert_eq!(label_of("m-Q4_K_M.bin", &l), None);
    }

    /// The unquantised types are on the ladder for folder builds (D-K17-6), never as a GGUF
    /// file's label: an `F16` or `BF16` GGUF stays off the ladder, as it was before they were on it.
    #[test]
    fn a_gguf_file_is_never_read_as_an_unquantised_type() {
        let l: Vec<String> = ["F32", "BF16", "F16", "Q8_0", "Q4_K_M"]
            .iter()
            .map(|s| (*s).to_string())
            .collect();
        let d = "a".repeat(64);
        let kind = |p: &str| file_kind(p, 10, Some(&d), &l, &Stated::default());
        for name in ["m-F16.gguf", "m-BF16.gguf", "m-f32.gguf", "m.bf16.gguf"] {
            assert_eq!(kind(name), FileKind::OffLadder, "{name}");
        }
        assert_eq!(kind("m-Q8_0.gguf"), FileKind::Build(3));
        assert_eq!(label_of("m-UD-BF16.gguf", &l), None);
    }

    #[test]
    fn a_file_is_a_build_or_says_why_not() {
        let l = ladder();
        let d = "a".repeat(64);
        let kind = |p: &str| file_kind(p, 10, Some(&d), &l, &Stated::default());
        assert_eq!(kind("m-Q4_K_M.gguf"), FileKind::Build(2));
        assert_eq!(kind("README.md"), FileKind::NotGguf);
        assert_eq!(kind("pytorch_model.bin"), FileKind::NotGguf);
        assert_eq!(kind("m-Q4_K_M-00001-of-00003.gguf"), FileKind::Split);
        assert_eq!(kind("mmproj-m-Q8_0.gguf"), FileKind::Projector);
        assert_eq!(kind("m-F16.gguf"), FileKind::OffLadder);
        assert_eq!(kind("a b/m-Q4_K_M.gguf"), FileKind::Path);
        assert_eq!(kind("m (1)-Q4_K_M.gguf"), FileKind::Path);
        for (bytes, digest) in [(10, None), (0, Some(d.as_str())), (10, Some("ABC"))] {
            assert_eq!(
                file_kind("m-Q4_K_M.gguf", bytes, digest, &l, &Stated::default()),
                FileKind::NoDigest
            );
        }
    }

    /// Each row as the hub stated it on 2026-11-20 or 2026-12-13: the repository, the architecture
    /// and the parameter count of its record, the file and its bytes. Then, where the rule reads
    /// them, the context and the file the record is of, as in the tables below.
    const HEADS: &str = "\
# The name begins with it; the largest models have heads of many gigabytes.
vultr/GLM-5.2-GGUF glm-dsa 743377019904 mtp-GLM-5.2-Q8_0.gguf 12611837824
# Alone in its repository: the record states the head's own count.
grapeV-ai/Qwen3.5-27B-MTP-Only-GGUF qwen35 2967501312 mtp-Qwen3.5-27b-Q6_K.gguf 2445321472
# The repository's name says what the file's does not.
lym00/Qwen3.6-27B-MTP-ONLY-GGUF qwen35 2967501312 Qwen3.6-27B-MTP-q8_0.gguf 3164005664
# The largest head beside its model; the record is the projector's.
FadedRedStar/Qwen3.5-0.8B-heretic-imatrix-GGUF clip 100592896 mtp-Qwen3.5-0.8B-heretic-Q8_0.gguf 281119136
# A kind of head named, at the front or at the end.
huihui-ai/Huihui-DeepSeek-V4-Flash-0731-abliterated-GGUF deepseek4 284334567511 dspark/dspark-DeepSeek-V4-Flash-0731-Q8_0.gguf 10896057440
AtomicChat/Qwen3.5-27B-DFlash-GGUF dflash 2128682496 Qwen3.5-27B-DFlash.Q8_0.gguf 2272886944
ggml-org/gpt-oss-120b-GGUF gpt-oss 116829156672 eagle3-gpt-oss-120b-Q8_0.gguf 849103296
# The record is of another, smaller model of the repository.
hanzoai/zen6-nano qwen35 1881825088 zen6-nano-9b-DFlash2-Q8_0.gguf 1574234112
# `mtp` inside the name, and too few bits for the model.
stepfun-ai/Step-3.7-Flash-GGUF step35 196956130432 Step3.7-flash-mtp-Q8_0.gguf 3707276416
RemySkye/Huihui-gemma-4-31B-it-qat-abliterated-MTP-NVFP4-GGUF gemma4 30697346416 Huihui-gemma-4-31B-it-qat-abliterated-MTP-Q8_0.gguf 514704736
# Only the architecture says it.
AtomicChat/gemma-4-31B-it-assistant-GGUF gemma4-assistant 469518852 gemma-4-31B-it-assistant.Q8_0.gguf 514687200
aj9o9/Qwen3.8-27B-DSpine-b16-GGUF dflash 2025387776 Qwen3.8-27B-DSpine-b16-Q8_0.gguf 2201447456
Phil2Sat/gemma-4-31B-it-assistant-GGUF gemma4_assistant 469518852 gemma-4-31B-it-assistant.Q8_0.gguf 514687392 262144 gemma-4-31B-it-assistant.F16.gguf 954843552
# No name states a count, and the record is of the head in another type, or of this very file.
mxxm-t/GLM-5.3-Flash-DFly2-GGUF dflash 10339281506 GLM-5.3-Flash-DFly2-Q8_0.gguf 11003982560 1048576 GLM-5.3-Flash-DFly2-BF16.gguf 20692824800
# Three heads and the image encoder of a model, in one file.
kaushikvira/DeepSeek-V4.1-Flash-1017-GSQ-agentic-strata deepseek41-sidecar 14710631010 V41-MTP-Vision-1017.Q2_K.gguf 5661492320 - V41-MTP-Vision-1017.Q2_K.gguf 5661492320";

    const WHOLE_MODELS: &str = "\
# The head is inside the model.
hotdogs/Qwen3.8-27B-abliterated-MTP-GGUF qwen35 26895998464 Qwen3.8-27B-abliterated-mtp-Q6_K.gguf 22430999936
ProCreations/grug-27b-mtp-gguf qwen35 27320697856 grug-27b-mtp-Q8_0.gguf 29047083456
jakeatx/Qwen3.8-Perian-GGUF qwen4exp 77542807974 UD-IQ4_XS/Qwen3.8-Perian-MTP-UD-IQ4_XS.gguf 47500793152
# The record is the projector's.
Jackrong/Qwen3.8-27B-MTP-GGUF clip 460730096 Qwen3.8-27B-MTP-Q4_K_M.gguf 16810714432
# A kind of head named, on a file with the size of the model.
mradermacher/DFlash-Qwen3.5-27B-Uncensored-i1-GGUF qwen35 26895998464 DFlash-Qwen3.5-27B-Uncensored.i1-Q2_K.gguf 10711665312
# Two bits a parameter: the label is the head's.
Bestbug/Swift-Bonsai-2-PQ2_0-MTP-Q8_0 qwen35 27320697856 Swift-Bonsai-2-PQ2_0-MTP-Q8_0.gguf 7657489728
hanzoai/zen6-nano-4b dflash 782004736 zen6-nano-4b-PQ2_0-MTP-Q8_0.gguf 1274642432
# The record is of the head beside the model.
cvgro/Muse-Glimmer-30B-Uncensored-Heretic-GGUF dflash 2772159744 Muse-Glimmer-30B-Uncensored-Heretic-Q4_K_M.gguf 16935294560
satellitedown/SenseNova-Loop-9B-abliterated-GGUF dflash 1560405504 SenseNova-Loop-9B-abliterated-Q4_K_M.gguf 5637767264 262144 SenseNova-Loop-9B-abliterated-drafter-2-Q4_K_M.gguf 917479392
# A small model made to draft answers on its own.
mradermacher/DeepSeek-R1-DRAFT-0.5B-GGUF qwen2 589567872 DeepSeek-R1-DRAFT-0.5B.Q8_0.gguf 631879200
mazz92/mazz-models llama 70553706560 Mazz-Technos-Draft-0.8B.Q8_0.gguf 811844000
tensorblock/Bald-Eagle-7B-GGUF llama 7241732096 Bald-Eagle-7B-Q2_K.gguf 2719242368";

    /// Files as the hub stated them at the commits of the set D-K13-28 was made on. What each holds
    /// was read from its own header.
    const FRAGMENTS: &str = "\
# An upload that stopped: 14 billion parameters in 2.7 MB, 7 billion in 1 MB.
Zynerji/Ektome-Qwen2.5-Coder-14B-Instruct-PristinelyUncensored qwen2 14770033664 Ektome-Qwen2.5-Coder-14B-Instruct-Q6_K.gguf 2678784 32768 Ektome-Qwen2.5-Coder-14B-Instruct-IQ3_M.gguf 6916538080
tolgadev/Trendyol-LLM-7b-chat-v1.0-GGUF - - trendyol-llm-7b-chat-v1.0.Q2_K.gguf 1040257
# The file's name states no count: the record is of the same model in another type.
Muha-insignia/deepseek-r1-distill-qwen14B-vulanalyzer-v3 qwen2 14770033664 unsloth.Q8_0.gguf 1721769216 131072 unsloth.BF16.gguf 29547715840
# An adapter: its folder says so, or its repository, or its own name.
Void2377/Qwen qwen3 751632384 lora/medical-qa-Q8_0.gguf 765888 40960 Qwen_Qwen3-0.6B.gguf 1509347552
Jobobby04/Gemma-4-31B-Vore-Lora-GGUF gemma4 244858880 Gemma-4-31B-Vore-Lora-Q8_0.gguf 260219296 - Gemma-4-31B-Vore-Lora-BF16.gguf 489774496
Jobobby04/Mistral-Small-24B-Vore-Lora-GGUF llama 46202880 Mistral-Small-24B-Vore-Lora-Q8_0.gguf 73705088 - Mistral-Small-24B-Vore-Lora-BF16.gguf 92444288
KeinNiemand/Kuwutu-7B-CYOA-LoRA-GGUF qwen2 82870272 run0067-checkpoint-274-adapter-q8_0.gguf 94007296 32768 run0067-checkpoint-274-adapter-bf16.gguf 171698176
# An adapter with no count in any name: the record is its own, and states no context.
Sleem247/legal_llm_advanced_lora-lora-Q8_0-GGUF qwen2 36929536 legal_llm_advanced_lora-lora-q8_0.gguf 39265056 - legal_llm_advanced_lora-lora-q8_0.gguf 39265056
# A vocabulary: no weights, or 64 of them.
ilarramendi/srt-translate-Q4_K_M-GGUF llama 0 srt-translate-q4_k_m.gguf 7818240 8192 srt-translate-q4_k_m.gguf 7818240
tensorblock/tarun7r_Finance-Llama-8B-GGUF llama 64 Finance-Llama-8B-Q2_K.gguf 7819616 131072 Finance-Llama-8B-Q2_K.gguf 7819616
# One encoder of a model cut up by layer.
Baekpica/MiMo-V2.6-Flash-RL-UNCENSORED-VQ-GGUF mimo2_vq 573641728 audio-q8_0.gguf 653195008 - audio-q8_0.gguf 653195008
# The table of a model cut in two: the record is its own, in this type or another, or its name begins so.
Cold-ServeLabs/Qwen4-35B-A3B-Ungarbled-v2-JP-DE-FR-PL-GSQ-RCO-GGUF - 20480458752 ngram/Qwen4-35B-A3B-ngram-Q8_0.gguf 21760487616 - ngram/Qwen4-35B-A3B-ngram-Q8_0.gguf 21760487616
Delgon/Qwen3.8-Flash-Next-PLE-GGUF qwen4exp 51200245760 Qwen3.8-Flash-Next-PLE-Q8_0.gguf 54400262080 - Qwen3.8-Flash-Next-PLE-BF16.gguf 102400492480
Xylolabs/Pine-1-Preview-GGUF qwen4exp 56376690560 ple-Pine-1-Preview-Q8_0.gguf 21760487680 1048576 Pine-1-Preview-Q4_K_M.gguf 35734991776
# The same beside a record of another file: its folder begins so.
botnick/Srida-Mini-Qwen4-35B-TH-Uncensored-GGUF controlvector 79872 ngram/Qwen4-35B-A3B-ngram-Q8_0.gguf 21760487616 - qwen4-35b-a3b-cvec-nht.gguf 321376
# The layers of such a model, beside the table the record is of.
Jimesarrice/Qwen4-35B-A3B-Uncensored-AD-Strata-IQ4_XS-HF strata-ple 20480458752 strata/trunk40-Uncensored-AD-IQ4_XS.gguf 21714771264 - strata/ple-Uncensored-AD-Q5_1.gguf 15360344384";

    /// Whole models that a rule on the name, the size or the record alone would take for fragments.
    const NO_FRAGMENTS: &str = "\
# The count in the name is another's: a part of a number, the model its data came from, its data.
mradermacher/internlm2_5-1_8b-GGUF internlm2 1889110016 internlm2_5-1_8b.Q3_K_M.gguf 964412576 32768
mradermacher/Prosodia_T0.6B-GGUF qwen3 596049920 Prosodia_T0.6B.Q8_0.gguf 639447808 40960
mradermacher/AAPA-06B-GGUF qwen3 751632384 AAPA-06B.Q6_K.gguf 622733952 40960
mradermacher/oh-dcft-v3.1-llama-3.1-405b-GGUF llama 8030261312 oh-dcft-v3.1-llama-3.1-405b.Q8_0.gguf 8540776704 131072
mradermacher/gpt2-774M-fineweb-150B-GGUF gpt2 774030080 gpt2-774M-fineweb-150B.Q8_0.gguf 829816544 1024
mradermacher/XORTRON.CriminalComputing.2026.27B-GGUF qwen35 26895998464 XORTRON.CriminalComputing.2026.27B.Q8_0.gguf 28595769696 262144
# An adapter was merged into it, and the count in its name is four times its own.
mradermacher/grpo_saved_lora_anita_16b-GGUF qwen3 4022468096 grpo_saved_lora_anita_16b.Q2_K.gguf 1669496480 32768
# The record is of an adapter, of a larger model, or of a vocabulary.
paperscarecrow/Gemma-4-31B-it-coder-Q4_K_M gemma4 122429440 Gemma-4-31B-it-coder-Q4_K_M.gguf 18687057312 - coder_lora_f16.gguf 244915520
cortexso/aya command-r 34980831232 aya-23-8b-q8_0.gguf 8541064864 8192 aya-23-35b-q2_k.gguf 13817388480
segolilylabs/Lily-Cybersecurity-7B-v0.2-GGUF llama 0 Lily-7B-Instruct-v0.2.Q4_K_M.gguf 4368439552 4096 ggml-vocab-llama.gguf 723676
# Two files named alike in two types, the one of 8 billion parameters and the other of 3.
anime-sssh/model llama 8030261312 unsloth.Q8_0.gguf 3421898848 131072 unsloth.F16.gguf 16068895776
# Less than half the bits of its label: 2.5 and 3.7 for each parameter.
webmp3/Sakura-Nemotron-3.5-Bolt-74B-A9B-24GB-Uncensored-GGUF nemotron_h_moe 74042720848 Sakura-Nemotron-3.5-Bolt-74B-A9B-24GB-Uncensored-edited-Q8_0.gguf 23398187008 262144 Sakura-Nemotron-3.5-Bolt-74B-A9B-24GB-Uncensored-edited-F16.gguf 25765347328
PhillyLabs/Ternary-Bonsai-2-27B-ABLITERATED-UNCENSORED-PHILADELPHIA-CLASS-GGUF qwen35 26895998464 Bonsai-2-27B-Philadelphia-Class-MIXED-PTQ1-Q8_0.gguf 12356557536 262144 Bonsai-2-27B-Philadelphia-Class-MIXED-PTQ1-Q4_0.gguf 8558090976
# The words of a table in the name of a model, and a model whose table is inside.
mradermacher/DPWriter-Qwen3-4B-K32-ngram-lambda06-v2-GGUF qwen3 4411424256 DPWriter-Qwen3-4B-K32-ngram-lambda06-v2.Q8_0.gguf 4693671680 32768 DPWriter-Qwen3-4B-K32-ngram-lambda06-v2.f16.gguf 8829198080
Xylolabs/Pine-1-Preview-GGUF qwen4exp 56376690560 Pine-1-Preview-Q4_K_M.gguf 35734991776 1048576 Pine-1-Preview-Q4_K_M.gguf 35734991776
# A model with the name of an encoder.
example/vision-GGUF clip 400000000 vision-Q8_0.gguf 5000000000";

    /// Builds whose record is of the same model, whatever file it was read from.
    const OF_THE_BUILD: &str = "\
# The very file, though it has 11 bits for each parameter under a label of four.
rwiecekgmailcom/gemma4-e2b-claude-coder-GGUF gemma4 5123179235 gemma4-e2b-claude-coder.Q4_K_M.gguf 7162394016 131072 gemma4-e2b-claude-coder.Q4_K_M.gguf 7162394016
# The same model in another type, with less than half the bits of its label, or with four times.
webmp3/Sakura-Nemotron-3.5-Bolt-74B-A9B-24GB-Uncensored-GGUF nemotron_h_moe 74042720848 Sakura-Nemotron-3.5-Bolt-74B-A9B-24GB-Uncensored-edited-Q8_0.gguf 23398187008 262144 Sakura-Nemotron-3.5-Bolt-74B-A9B-24GB-Uncensored-edited-F16.gguf 25765347328
PhillyLabs/Ternary-Bonsai-2-27B-ABLITERATED-UNCENSORED-PHILADELPHIA-CLASS-GGUF qwen35 26895998464 Bonsai-2-27B-Philadelphia-Class-MIXED-PTQ1-Q8_0.gguf 12356557536 262144 Bonsai-2-27B-Philadelphia-Class-MIXED-PTQ1-Q4_0.gguf 8558090976
mradermacher/NeuralGuru-GGUF llama 3752071168 NeuralGuru.Q8_0.gguf 14238970656 32768 NeuralGuru.f16.gguf 14484730656
# Small models keep much in larger types, and the smallest weigh little more than a vocabulary.
Cyvyhvyyv/gemma-3-1b-it-abliterated-Q2_K-GGUF gemma3 999885952 gemma-3-1b-it-abliterated-q2_k.gguf 689814624
leeroy-jankins/buddy gemma3 268098176 gemma-3-270m-it-Q4_K_M.gguf 253115424
CubicLabs/AXL-Comment-5M llama 7231680 axl-comment-q4_k_m.gguf 14483552 512 axl_comment-q4_k_m_v2.gguf 4754400";

    /// Builds whose record is of another file of their repository.
    const OF_ANOTHER_FILE: &str = "\
# The projector, a draft head, an encoder.
Jackrong/Qwen3.8-27B-MTP-GGUF clip 460730096 Qwen3.8-27B-MTP-Q4_K_M.gguf 16810714432 - mmproj-F32.gguf 1842940128
cvgro/Muse-Glimmer-30B-Uncensored-Heretic-GGUF dflash 2772159744 Muse-Glimmer-30B-Uncensored-Heretic-Q4_K_M.gguf 16935294560 131072 Muse-Glimmer-30B-DFlash2-bf16.gguf 5558092736
EryriLabs/Ornith-1.5-35B-A3B-BigBang-MTP-GGUF qwen35moe 1861761536 Ornith-1.5-35B-A3B-BigBang-MTP-Q8_0.gguf 36903139136 262144 mtpdraft-Q8_0.gguf 1990649440
Baekpica/MiMo-V2.6-Flash-RL-UNCENSORED-VQ-GGUF mimo2_vq 573641728 vision-q8_0.gguf 776464384 - audio-q8_0.gguf 653195008
# An adapter, a training checkpoint, a vocabulary.
chappedjord/cranberry-12b gemma4 65568768 gemma-4-12b-it-Q4_K_M.gguf 7121861440 - cranberry_12b_adapter.gguf 262320512
juntaoyuan/elements-7b llama 31647939 llama-2-7b-q5_k_m.gguf 4783156800 128 checkpoint-10.gguf 126642016
segolilylabs/Lily-Cybersecurity-7B-v0.2-GGUF llama 0 Lily-7B-Instruct-v0.2.Q4_K_M.gguf 4368439552 4096 ggml-vocab-llama.gguf 723676
# Another model, smaller or larger; the last one under the same name.
Juicesyo/Mira-GGUF qwen3 4022468096 Mira-8B-Q4_K_M.gguf 5027781664 40960 Mira-4B_v2-Q4_K_M.gguf 2497280768
cortexso/aya command-r 34980831232 aya-23-8b-q8_0.gguf 8541064864 8192 aya-23-35b-q2_k.gguf 13817388480
chriscelaya/minecraft-ai-codellama-34b qwen2 7615616512 minecraft-ai-codellama-34b.Q8_0.gguf 35856088672 131072 minecraft-ai-codellama-34b.F16.gguf 15237851424";

    /// A row of these tables: what the repository states, the file, and, where the rule reads
    /// them, the context and the file the record is of. `-` is what a record does not state.
    fn stated_in(row: &str) -> (Stated<'_>, &str, u64) {
        let cells: Vec<&str> = row.split(' ').collect();
        let [repo, architecture, params, file, bytes, read @ ..] = &cells[..] else {
            panic!("{row}");
        };
        let mut stated = Stated {
            repo,
            architecture: Some(*architecture).filter(|name| *name != "-"),
            params: params.parse().ok(),
            ..Stated::default()
        };
        stated.context = read.first().and_then(|context| context.parse().ok());
        if let [_, read_file, read_bytes] = read {
            stated.file = Some((read_file, read_bytes.parse().unwrap()));
        }
        (stated, file, bytes.parse().unwrap())
    }

    fn rows_of(table: &str) -> impl Iterator<Item = &str> {
        table.lines().filter(|row| !row.starts_with('#'))
    }

    fn kinds_of(table: &str) -> Vec<(FileKind, &str)> {
        let labels = ["Q8_0", "Q6_K", "Q4_K_M", "IQ4_XS", "Q3_K_M", "Q2_K"].map(str::to_string);
        let digest = "a".repeat(64);
        rows_of(table)
            .map(|row| {
                let (stated, file, bytes) = stated_in(row);
                let kind = file_kind(file, bytes, Some(&digest), &labels, &stated);
                (kind, row)
            })
            .collect()
    }

    #[test]
    fn a_draft_head_is_no_build() {
        for (kind, row) in kinds_of(HEADS) {
            assert_eq!(kind, FileKind::DraftHead, "{row}");
        }
    }

    #[test]
    fn a_whole_model_with_a_name_like_a_heads_is_a_build() {
        for (kind, row) in kinds_of(WHOLE_MODELS) {
            assert!(matches!(kind, FileKind::Build(_)), "{kind:?} {row}");
        }
    }

    #[test]
    fn a_file_with_less_than_a_model_is_no_build() {
        use Fragment::{Adapter, Encoder, NoWeights, Piece, TooSmall};
        let expected = [
            TooSmall, TooSmall, TooSmall, Adapter, Adapter, Adapter, Adapter, Adapter, NoWeights,
            TooSmall, Encoder, Piece, Piece, Piece, Piece, Piece,
        ];
        let kinds = kinds_of(FRAGMENTS);
        assert_eq!(kinds.len(), expected.len());
        for ((kind, row), fragment) in kinds.into_iter().zip(expected) {
            assert_eq!(kind, FileKind::Fragment(fragment), "{row}");
        }
    }

    #[test]
    fn a_whole_model_that_looks_like_less_is_a_build() {
        for (kind, row) in kinds_of(NO_FRAGMENTS) {
            assert!(matches!(kind, FileKind::Build(_)), "{kind:?} {row}");
        }
    }

    #[test]
    fn a_record_holds_for_a_build_of_the_model_it_is_of() {
        let ladder = ["Q8_0", "Q5_K_M", "Q4_K_M", "Q2_K"].map(str::to_string);
        for (table, expected) in [(OF_THE_BUILD, true), (OF_ANOTHER_FILE, false)] {
            for row in rows_of(table) {
                let (stated, file, bytes) = stated_in(row);
                let label = &ladder[label_of(file, &ladder).unwrap()];
                assert_eq!(stated.holds_for(file, bytes, label), expected, "{row}");
            }
        }
    }

    #[test]
    fn a_name_states_the_smallest_count_and_never_the_active_part() {
        let count = |name: &str| count_in(&words_of(name));
        for (name, billions) in [
            ("Qwen3.6-35B-A3B-MTP-Q8_0", Some(35.0)),
            ("Qwen3.5-0.8B", Some(0.8)),
            ("gemma-4-E4B-it", Some(4.0)),
            ("X-70B-distill-8B", Some(8.0)),
            ("GLM-5.2", None),
            ("qwen314b-mtp", None),
        ] {
            assert_eq!(
                count(name),
                billions.map(|n: f64| (n * 1e9) as u64),
                "{name}"
            );
        }
    }

    #[test]
    fn popularity_is_the_order_of_magnitude() {
        for (downloads, band) in [(0, 0), (8, 0), (9, 1), (98, 1), (99, 2), (5_796_623, 6)] {
            assert_eq!(popularity(downloads), band, "{downloads}");
        }
        assert_eq!(popularity(u64::MAX), 9);
    }

    #[test]
    fn a_base_is_one_name_or_none() {
        assert_eq!(
            base_of(&["gguf", "base_model:Org/M", "base_model:quantized:Org/M"]),
            Some("Org/M".to_string())
        );
        assert_eq!(
            base_of(&["base_model:finetune:org/m"]),
            Some("org/m".to_string())
        );
        assert_eq!(base_of(&["base_model:Org/A", "base_model:Org/B"]), None);
        assert_eq!(base_of(&["base_model:not a repo"]), None);
        assert_eq!(base_of(&["gguf"]), None);
    }
}
