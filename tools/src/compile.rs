//! `kb compile`: validated sources → the compiled indices, the bundle, the manifest and the
//! channel pointer (design §7, §9).
//!
//! Deterministic: the same commit and release number give byte-identical output. Entries are
//! sorted, JSON keys are sorted, text is LF, timestamps come from the commit, and no host path
//! is recorded anywhere.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::bundle;
use crate::checks::{self, Report};
use crate::index::Index;
use crate::markdown::tokens;
use crate::minisign::PublicKey;
use crate::repo::{self, Kb};
use crate::safety::{self, Class};
use crate::schemas::{self, KB_SCHEMA, MAJOR};
use crate::util::{canonical_json, canonical_json_pretty, git, rfc3339, sha256_hex};
use crate::verify::policy_name;

pub const DEFAULT_REPO: &str = "ever-co/fire-kb";
pub const DEFAULT_MIN_FIRE_VERSION: &str = "0.1.0";

/// Expiry window per channel, in days (design §7.3 proposal).
pub fn expiry_days(channel: &str) -> Option<i64> {
    match channel {
        "edge" => Some(14),
        "beta" => Some(30),
        "stable" => Some(90),
        _ => None,
    }
}

#[derive(Debug, Default)]
pub struct Options {
    pub root: PathBuf,
    pub channel: String,
    pub out: PathBuf,
    pub release: Option<u64>,
    pub commit: Option<String>,
    pub source_date_epoch: Option<i64>,
    pub repo: Option<String>,
    pub min_fire_version: Option<String>,
    /// Compile the test tree: the catalogue with `test/` laid over it (spec K16, D-K16-6).
    pub test: bool,
    pub validate: checks::Options,
}

#[derive(Debug)]
pub struct Compiled {
    pub bundle_path: PathBuf,
    pub manifest_path: PathBuf,
    pub latest_path: PathBuf,
    /// The candidates' archive beside the bundle, when the checkout holds a candidate.
    pub candidates_path: Option<PathBuf>,
    pub release: u64,
    pub files: usize,
    pub manifest_sha256: String,
    pub notes: Vec<String>,
    pub report: Report,
}

#[derive(Debug)]
pub enum Error {
    /// The sources do not validate; the report says why.
    Invalid(Box<Report>),
    Other(String),
}

impl From<String> for Error {
    fn from(s: String) -> Self {
        Error::Other(s)
    }
}

/// Source facts of the commit being compiled.
struct Source {
    commit: String,
    created: i64,
    release: u64,
}

fn source(opts: &Options, notes: &mut Vec<String>) -> Result<Source, String> {
    let root = &opts.root;
    let shallow = git(root, &["rev-parse", "--is-shallow-repository"]);
    if shallow.as_deref() == Some("true") && opts.release.is_none() {
        return Err("this is a shallow clone, so the commit count is not the release number: fetch the full history or pass --release".into());
    }
    let release = match opts.release {
        Some(r) => r,
        None => {
            let count = git(root, &["rev-list", "--count", "HEAD"])
                .and_then(|s| s.parse::<u64>().ok())
                .ok_or("not a git work tree: pass --release (and --commit, --source-date-epoch)")?;
            // Match .github/release-number.sh. Older checkouts predate the base file.
            let entry = git(root, &["ls-tree", "HEAD", "--", ".github/release-base"])
                .ok_or("cannot inspect release base")?;
            let base = if entry.is_empty() {
                0
            } else {
                let raw = crate::util::git_stdout(root, &["show", "HEAD:.github/release-base"])
                    .ok_or("cannot read release base")?;
                // Bash command substitution removes trailing newlines only.
                let text = raw.trim_end_matches('\n');
                let n = text.parse::<u64>().map_err(|_| "invalid release base")?;
                if text != n.to_string() || n > 999_999_999 {
                    return Err("invalid release base".into());
                }
                n
            };
            if !(1..=999_999_999).contains(&count) {
                return Err("invalid commit count".into());
            }
            base + count
        }
    };
    let commit = match &opts.commit {
        Some(c) => c.clone(),
        None => git(root, &["rev-parse", "HEAD"]).ok_or("not a git work tree: pass --commit")?,
    };
    if !(commit.len() == 40 || commit.len() == 64)
        || !commit
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err(format!("`{commit}` is not a full lower-case commit id"));
    }
    let created = match opts.source_date_epoch {
        Some(t) => t,
        None => match std::env::var("SOURCE_DATE_EPOCH")
            .ok()
            .and_then(|s| s.parse().ok())
        {
            Some(t) => t,
            None => git(root, &["log", "-1", "--format=%ct", "HEAD"])
                .and_then(|s| s.parse().ok())
                .ok_or("cannot read the commit time: pass --source-date-epoch")?,
        },
    };
    if let Some(status) = git(root, &["status", "--porcelain", "--untracked-files=no"])
        && !status.is_empty()
    {
        notes.push("the work tree has uncommitted changes; the bundle is stamped with HEAD but holds the working files".into());
    }
    Ok(Source {
        commit,
        created,
        release,
    })
}

/// The oldest Fire the tree says its releases need (`min_fire_version` of gates/release.yaml).
fn stated_min_fire_version(kb: &repo::Kb) -> Option<String> {
    kb.release_gate
        .as_ref()?
        .value
        .get("min_fire_version")?
        .as_str()
        .map(str::to_string)
}

pub fn compile(opts: &Options) -> Result<Compiled, Error> {
    let days = expiry_days(&opts.channel)
        .ok_or_else(|| format!("unknown channel `{}` (edge, beta, stable)", opts.channel))?;
    if opts.test && opts.channel != "edge" {
        return Err(Error::Other(format!(
            "a test build is an edge build: `--test` does not go with `--channel {}` (spec K16, D-K16-6)",
            opts.channel
        )));
    }
    let mut notes = Vec::new();
    let src = source(opts, &mut notes)?;

    // A public build reads the catalogue alone, and is not stopped by a finding in `test/`; a
    // test build needs both trees to validate (spec K16, D-K16-2, D-K16-6).
    let report = if opts.test {
        checks::validate(&opts.root, &opts.validate)?
    } else {
        checks::validate_catalogue(&opts.root, &opts.validate)?
    };
    if report.errors() > 0 {
        return Err(Error::Invalid(Box::new(report)));
    }
    let mut load_findings = crate::findings::Findings::default();
    let tree = if opts.test {
        repo::Tree::Test
    } else {
        repo::Tree::Catalogue
    };
    let kb = repo::load_tree(&opts.root, tree, &mut load_findings).map_err(|e| e.to_string())?;
    if opts.test && !kb.test_readme {
        return Err(Error::Other(format!(
            "`--test` needs {}: a test build carries that file as its mark (spec K16, D-K16-6)",
            repo::TEST_README
        )));
    }
    let ix = Index::build(&kb);

    // The bundle's files: the indices, then every KB file a reference uses.
    let shipped = checks::used_files(&kb, &ix);
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    // No cited address leaves the repository (K14, D-K14-9): a source that the list of citable
    // sources names is written as a neutral reference, with no address and no name. The address
    // of a credited source stays in the data it is the credit of (K19, D-K19-3).
    let citable = kb
        .citable
        .as_ref()
        .map(|d| crate::citable::Citable::from_value(&d.value))
        .unwrap_or_default();
    let mut neutral = 0;
    for (name, value, target) in indices(&kb, &ix, &shipped) {
        let mut value = value;
        neutral += citable.neutralise(&mut value);
        let errs = schemas::get().validate(&target, &value);
        if let Some(e) = errs.first() {
            return Err(Error::Other(format!(
                "internal: index/{name}.json does not match {target}: {} {}",
                e.pointer, e.message
            )));
        }
        files.insert(
            format!("index/{name}.json"),
            canonical_json(&value).into_bytes(),
        );
    }
    for rel in &shipped {
        let raw = std::fs::read(kb.disk(rel)).map_err(|e| format!("{rel}: {e}"))?;
        let data = if kb.binary_files.contains(rel) {
            raw
        } else {
            crate::util::normalise_text(&String::from_utf8_lossy(&raw)).into_bytes()
        };
        files.insert(format!("files/{rel}"), data);
    }
    // K21: a typed, signed companion to the catalogue. It leaves all fourteen existing
    // indices unchanged and contains references to pins, never the downloads themselves.
    if let Some(live) = &kb.live_brain {
        files.insert(
            format!("files/{}", live.rel),
            canonical_json(&live.value).into_bytes(),
        );
    }
    // A test build says what it is: it carries the overlay's own README, which no entry names
    // (spec K16, D-K16-6). `kb verify` refuses a release that lists it unless told otherwise.
    if opts.test {
        let raw = std::fs::read(kb.root.join(repo::TEST_README))
            .map_err(|e| format!("{}: {e}", repo::TEST_README))?;
        files.insert(
            repo::TEST_MARK.to_string(),
            crate::util::normalise_text(&String::from_utf8_lossy(&raw)).into_bytes(),
        );
        notes.push(format!(
            "a test build: it holds the test catalogue ({} file(s) of test/ laid over the catalogue) and carries {} as its mark; `kb verify` refuses it without --allow-test, and it is never published",
            kb.overlay.len(),
            repo::TEST_MARK
        ));
    }

    if neutral > 0 {
        notes.push(format!(
            "{neutral} cited source(s) written as neutral references (`source_refs`): no bundle carries the address of one that is not credited"
        ));
    }
    let mtime = u64::try_from(src.created).unwrap_or(0);
    let archive = bundle::pack(&files, mtime).map_err(|e| e.to_string())?;
    let bundle_name = format!("kb-{MAJOR}-{}-{}.tar.zst", opts.channel, src.release);
    let created = rfc3339(src.created);
    let expires = rfc3339(src.created + days * 86_400);
    let hosts: BTreeSet<String> = kb
        .policy
        .get("hosts")
        .and_then(|d| d.value.get("hosts"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|h| {
            h.get("host")
                .and_then(Value::as_str)
                .map(str::to_ascii_lowercase)
        })
        .collect();
    let file_list: Vec<Value> = files
        .iter()
        .map(|(p, d)| json!({ "path": p, "sha256": sha256_hex(d), "bytes": d.len() }))
        .collect();
    let artifacts_hash = sha256_hex(&files["index/artifacts.json"]);
    // The unverified tier (K13, D-K13-11): never in the bundle. Its shards go into an archive of
    // their own beside it, and the signed manifest names that archive with its hash. A checkout
    // with no candidate compiles to the manifest it compiled to before the tier existed.
    let candidates = crate::candidates::archive(&kb, &opts.channel, src.release, mtime)?;
    let mut manifest = json!({
        "schema": KB_SCHEMA,
        "channel": opts.channel,
        "release": src.release,
        "created": created,
        "expires": expires,
        // The oldest Fire that reads the release: what the caller says, else what the tree
        // states in its release gate, else the first (DECISIONS.md K-52).
        "min_fire_version": opts
            .min_fire_version
            .clone()
            .or_else(|| stated_min_fire_version(&kb))
            .unwrap_or_else(|| DEFAULT_MIN_FIRE_VERSION.into()),
        "source": { "repo": opts.repo.clone().unwrap_or_else(|| DEFAULT_REPO.into()), "commit": src.commit },
        "hosts": hosts.into_iter().collect::<Vec<_>>(),
        "bundle": {
            "name": bundle_name,
            "sha256": sha256_hex(&archive),
            "bytes": archive.len(),
            "unpacked_bytes": files.values().map(Vec::len).sum::<usize>(),
        },
        "files": file_list,
        "artifacts_index": { "path": "index/artifacts.json", "sha256": artifacts_hash },
        "keys": { "next": next_keys(&kb.root, &opts.channel)? },
        "signatures": { "policy": policy_name(&opts.channel) },
    });
    if let Some((_, _, block)) = &candidates {
        manifest["candidates"] = block.clone();
    }
    if let Some(e) = schemas::get()
        .validate("manifest.schema.json", &manifest)
        .first()
    {
        return Err(Error::Other(format!(
            "internal: the manifest does not match its schema: {} {}",
            e.pointer, e.message
        )));
    }
    let manifest_text = canonical_json_pretty(&manifest);
    let manifest_sha256 = sha256_hex(manifest_text.as_bytes());
    let latest = json!({
        "schema": "ever-fire/latest@1",
        "major": MAJOR,
        "channel": opts.channel,
        "release": src.release,
        "tag": format!("kb-{MAJOR}-{}-{}", opts.channel, src.release),
        "bundle": bundle_name,
        "manifest": "manifest.json",
        "signature": "manifest.json.minisig",
        "manifest_sha256": manifest_sha256,
        "created": created,
        "expires": expires,
    });
    if let Some(e) = schemas::get()
        .validate("latest.schema.json", &latest)
        .first()
    {
        return Err(Error::Other(format!(
            "internal: latest.json does not match its schema: {} {}",
            e.pointer, e.message
        )));
    }

    // The naming rule over what is about to be written (K14, D-K14-10): whatever a later change to
    // the list or to this compiler does, no release carries a deny-listed term. The one exception is
    // the address of a credited source where a citation stands (K19, D-K19-3).
    let latest_text = canonical_json_pretty(&latest);
    if let Some(deny) = &opts.validate.denylist {
        let mut hits = scan_bundle(&files, deny, &citable.credited());
        for (name, text) in [
            ("manifest.json", &manifest_text),
            ("latest.json", &latest_text),
        ] {
            hits.extend(deny.scan(text).into_iter().map(|l| format!("{name}:{l}")));
        }
        if !hits.is_empty() {
            return Err(Error::Other(format!(
                "the bundle would hold a deny-listed term (naming rule; the list is confidential) at {}: nothing was written",
                hits.join(", ")
            )));
        }
    }

    std::fs::create_dir_all(&opts.out).map_err(|e| format!("{}: {e}", opts.out.display()))?;
    let bundle_path = opts.out.join(&bundle_name);
    let manifest_path = opts.out.join("manifest.json");
    let latest_path = opts.out.join("latest.json");
    let sig = crate::verify::sig_path(&manifest_path);
    if sig.exists() {
        std::fs::remove_file(&sig).map_err(|e| format!("{}: {e}", sig.display()))?;
        notes.push("removed an old manifest.json.minisig from the output directory".into());
    }
    std::fs::write(&bundle_path, &archive)
        .map_err(|e| format!("{}: {e}", bundle_path.display()))?;
    let candidates_path = match &candidates {
        Some((name, bytes, _)) => {
            let path = opts.out.join(name);
            std::fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
            Some(path)
        }
        None => None,
    };
    std::fs::write(&manifest_path, &manifest_text)
        .map_err(|e| format!("{}: {e}", manifest_path.display()))?;
    std::fs::write(&latest_path, &latest_text)
        .map_err(|e| format!("{}: {e}", latest_path.display()))?;
    Ok(Compiled {
        bundle_path,
        manifest_path,
        latest_path,
        candidates_path,
        release: src.release,
        files: files.len(),
        manifest_sha256,
        notes,
        report,
    })
}

/// Where the files of a bundle hold a deny-listed term, as `path:line`; never the term. Every
/// text file is read whole. `credited` is the list's credited sources and no other
/// ([`crate::citable::Citable::credited`]): their addresses are accepted where a citation stands.
pub fn scan_bundle(
    files: &BTreeMap<String, Vec<u8>>,
    deny: &crate::naming::DenyList,
    credited: &crate::citable::Citable,
) -> Vec<String> {
    let mut hits = Vec::new();
    for (path, data) in files {
        if deny.hits(path) {
            hits.push(format!("{} (name)", deny.redact_text(path)));
        }
        if data.iter().take(8192).any(|b| *b == 0) {
            continue;
        }
        let text = String::from_utf8_lossy(data);
        let shown = deny.redact_text(path);
        let lines = scan_bundle_file(path, &text, deny, credited);
        hits.extend(lines.into_iter().map(|l| format!("{shown}:{l}")));
    }
    hits
}

/// The lines of one text file of a bundle that hold a deny-listed term. An index is written on one
/// line, so its credited addresses are taken out of the parsed value and the rest is scanned.
fn scan_bundle_file(
    path: &str,
    text: &str,
    deny: &crate::naming::DenyList,
    credited: &crate::citable::Citable,
) -> Vec<usize> {
    let plain = deny.scan(text);
    if plain.is_empty() || credited.is_empty() {
        return plain;
    }
    if let Some(rel) = path.strip_prefix("files/") {
        return credited.scan_file(deny, rel, text, true);
    }
    let Ok(mut value) = serde_json::from_str::<Value>(text) else {
        return plain;
    };
    credited.without_credited(deny, &mut value);
    deny.scan(&canonical_json(&value))
}

/// Key ids announced for the next release: `keys/<channel>/next/*.pub`.
fn next_keys(root: &Path, channel: &str) -> Result<Vec<String>, String> {
    let dir = root.join("keys").join(channel).join("next");
    let Ok(rd) = std::fs::read_dir(&dir) else {
        return Ok(Vec::new());
    };
    let mut ids = BTreeSet::new();
    for e in rd.filter_map(Result::ok) {
        if e.file_name().to_string_lossy().ends_with(".pub") {
            let text = std::fs::read_to_string(e.path())
                .map_err(|err| format!("{}: {err}", e.path().display()))?;
            ids.insert(
                PublicKey::parse(&text)
                    .map_err(|err| format!("{}: {err}", e.path().display()))?
                    .id_hex(),
            );
        }
    }
    Ok(ids.into_iter().collect())
}

fn envelope(name: &str) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("schema".into(), json!(KB_SCHEMA));
    m.insert("index".into(), json!(name));
    m
}

fn sorted_by_id(mut v: Vec<Value>) -> Vec<Value> {
    v.sort_by(|a, b| {
        let ka = a.get("id").and_then(Value::as_str).unwrap_or("");
        let kb = b.get("id").and_then(Value::as_str).unwrap_or("");
        ka.cmp(kb)
    });
    v
}

/// The article frontmatter as shipped: `status` defaults to `active`, and a tuning article's
/// knob checks name their files by their paths in the bundle.
fn meta(a: &repo::Article, ix: &Index) -> Value {
    let mut m = a.meta.value.clone();
    if let Some(o) = m.as_object_mut() {
        o.entry("status").or_insert(json!("active"));
    }
    if a.ty() == "tuning" {
        knob_checks_to_bundle(&mut m, ix);
    }
    m
}

/// A knob's `check` holds entries in the shape of a service definition's `proof` (Fire's F06
/// D-F06-109), and their files are read from the engine's folder as a proof's are: each
/// `body_ref`, and each `text_ref` of a form, ships as its path in the bundle, which is the
/// only path Fire looks a file up by (K-59).
fn knob_checks_to_bundle(m: &mut Value, ix: &Index) {
    let Some(folder) = m
        .get("engine")
        .and_then(Value::as_str)
        .and_then(|engine| ix.articles.get(engine))
        .map(|engine| engine.folder.clone())
    else {
        return;
    };
    for p in m
        .get_mut("knobs")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
        .filter_map(|knob| knob.get_mut("check").and_then(Value::as_array_mut))
        .flatten()
    {
        if let Some(b) = p
            .pointer("/http/body_ref")
            .and_then(Value::as_str)
            .map(str::to_string)
        {
            p["http"]["body_ref"] = json!(bundle_ref(&folder, &b));
        }
        if let Some(form) = p.pointer_mut("/http/multipart") {
            form_texts_to_bundle(form, &folder);
        }
    }
}

/// Rewrite a KB file reference (relative to `base`) to its path inside the bundle.
fn bundle_ref(base: &str, rel: &str) -> String {
    if base.is_empty() {
        format!("files/{rel}")
    } else {
        format!("files/{base}/{rel}")
    }
}

/// Rewrites every `text_ref` of a form (a `multipart` object) to its path in the bundle, as a
/// `body_ref` is (K07, D-K07-41).
fn form_texts_to_bundle(form: &mut Value, base: &str) {
    for part in form
        .as_object_mut()
        .into_iter()
        .flat_map(|parts| parts.values_mut())
    {
        if let Some(t) = part
            .get("text_ref")
            .and_then(Value::as_str)
            .map(str::to_string)
        {
            part["text_ref"] = json!(bundle_ref(base, &t));
        }
    }
}

/// Every index: (name, value, schema target).
fn indices(kb: &Kb, ix: &Index, shipped: &BTreeSet<String>) -> Vec<(&'static str, Value, String)> {
    let mut out = Vec::new();
    let data = |d: &str| format!("index-data.schema.json#/$defs/{d}");

    // articles
    let mut items = Vec::new();
    let mut arts: Vec<&repo::Article> = kb.articles.iter().collect();
    arts.sort_by(|a, b| a.id().cmp(b.id()));
    for a in &arts {
        let sections: Vec<Value> = a
            .sections
            .iter()
            .map(|s| json!({ "heading": s.heading, "anchor": s.anchor, "text": s.text, "tokens": tokens(&s.text) }))
            .collect();
        let brief = a
            .meta
            .value
            .get("brief")
            .and_then(Value::as_str)
            .unwrap_or("");
        items.push(json!({
            "id": a.id(), "type": a.ty(), "path": a.rel, "meta": meta(a, ix),
            "brief_tokens": tokens(brief), "sections": sections,
        }));
    }
    let mut m = envelope("articles");
    m.insert("token_estimator".into(), json!("chars-div-4"));
    m.insert("items".into(), json!(items));
    out.push((
        "articles",
        Value::Object(m),
        "index-articles.schema.json".to_string(),
    ));

    // recipes
    let mut items = Vec::new();
    let mut recipes: Vec<&repo::Recipe> = kb.recipes.iter().collect();
    recipes.sort_by(|a, b| a.id().cmp(b.id()));
    for r in recipes {
        let s = safety::recipe_safety(r, ix);
        // An installer nothing can undo is said so in the index (K04, D-K04-8): (variant, step).
        let no_inverse: BTreeSet<(usize, usize)> = r
            .doc
            .value
            .get("variants")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
            .flat_map(|(vi, v)| {
                v.get("steps")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .enumerate()
                    .filter(move |(_, st)| safety::installer_has_no_inverse(r, v, st, ix))
                    .map(move |(si, _)| (vi, si))
            })
            .collect();
        let mut recipe = r.doc.value.clone();
        for (vi, v) in recipe
            .get_mut("variants")
            .and_then(Value::as_array_mut)
            .into_iter()
            .flatten()
            .enumerate()
        {
            for list in ["steps", "verify", "rollback"] {
                for (si, st) in v
                    .get_mut(list)
                    .and_then(Value::as_array_mut)
                    .into_iter()
                    .flatten()
                    .enumerate()
                {
                    if list == "steps" && no_inverse.contains(&(vi, si)) {
                        st["irreversible"] = json!(true);
                    }
                    if let Some(t) = st
                        .get("template")
                        .and_then(Value::as_str)
                        .map(str::to_string)
                    {
                        st["template"] = json!(bundle_ref(&r.folder, &t));
                    }
                    if let Some(b) = st
                        .pointer("/request/body_ref")
                        .and_then(Value::as_str)
                        .map(str::to_string)
                    {
                        st["request"]["body_ref"] = json!(bundle_ref(&r.folder, &b));
                    }
                    if let Some(form) = st.pointer_mut("/request/multipart") {
                        form_texts_to_bundle(form, &r.folder);
                    }
                }
            }
        }
        let variants: Vec<Value> = s
            .variants
            .iter()
            .map(|v| {
                json!({
                    "id": v.id,
                    "safety": v.class.as_str(),
                    "consent": v.consent.iter().collect::<Vec<_>>(),
                    "second_reviewer": v.class >= Class(3),
                    "downloads": v.downloads.iter().map(|(a, b)| json!({"artifact": a, "bytes": b})).collect::<Vec<_>>(),
                    "download_bytes": v.download_bytes,
                    "reboots": v.reboots,
                })
            })
            .collect();
        items.push(json!({
            "path": r.doc.rel, "recipe": recipe, "safety": s.class.as_str(),
            "consent": s.consent.iter().collect::<Vec<_>>(), "variants": variants,
        }));
    }
    let mut m = envelope("recipes");
    m.insert("items".into(), json!(items));
    out.push((
        "recipes",
        Value::Object(m),
        "index-recipes.schema.json".to_string(),
    ));

    // models
    let of_type = |t: &str| -> Vec<Value> {
        sorted_by_id(
            kb.articles
                .iter()
                .filter(|a| a.ty() == t)
                .map(|a| meta(a, ix))
                .collect(),
        )
    };
    let mut m = envelope("models");
    m.insert("families".into(), json!(of_type("family")));
    m.insert("models".into(), json!(of_type("model")));
    out.push(("models", Value::Object(m), data("models")));

    // artifacts
    let items: Vec<Value> = ix
        .pins
        .values()
        .map(|p| {
            let bp = p
                .str("kb_file")
                .filter(|f| shipped.contains(*f))
                .map(|f| bundle_ref("", f));
            json!({ "group": p.group(), "pin": p.value, "bundle_path": bp })
        })
        .collect();
    let mut m = envelope("artifacts");
    m.insert("items".into(), json!(items));
    out.push(("artifacts", Value::Object(m), data("artifacts")));

    // classes
    let mut m = envelope("classes");
    m.insert(
        "rules".into(),
        kb.class_rules
            .as_ref()
            .map(|d| d.value.clone())
            .unwrap_or(Value::Null),
    );
    m.insert("classes".into(), json!(of_type("class")));
    // The rated bandwidth per card (K14, D-K14-11): the rows as written, in their order.
    m.insert(
        "cards".into(),
        kb.class_cards
            .as_ref()
            .and_then(|d| d.value.get("cards").cloned())
            .unwrap_or_else(|| json!([])),
    );
    out.push(("classes", Value::Object(m), data("classes")));

    // policy
    let mut m = envelope("policy");
    for name in repo::POLICY_FILES {
        m.insert(
            (*name).into(),
            kb.policy
                .get(*name)
                .map(|d| d.value.clone())
                .unwrap_or(Value::Null),
        );
    }
    out.push(("policy", Value::Object(m), data("policy")));

    // services and adapters
    let engine_of = |folder: &str| {
        ix.by_folder
            .get(folder)
            .map(|a| a.id().to_string())
            .unwrap_or_default()
    };
    let mut services: Vec<Value> = Vec::new();
    for (folder, d) in &kb.services {
        let mut svc = d.value.get("service").cloned().unwrap_or(Value::Null);
        for key in ["ready", "proof"] {
            for p in svc
                .get_mut(key)
                .and_then(Value::as_array_mut)
                .into_iter()
                .flatten()
            {
                if let Some(b) = p
                    .pointer("/http/body_ref")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                {
                    p["http"]["body_ref"] = json!(bundle_ref(folder, &b));
                }
                if let Some(form) = p.pointer_mut("/http/multipart") {
                    form_texts_to_bundle(form, folder);
                }
            }
        }
        services.push(json!({ "engine": engine_of(folder), "service": svc }));
    }
    services.sort_by(|a, b| {
        a.pointer("/service/id")
            .and_then(Value::as_str)
            .cmp(&b.pointer("/service/id").and_then(Value::as_str))
    });
    let mut m = envelope("services");
    m.insert("items".into(), json!(services));
    out.push(("services", Value::Object(m), data("services")));

    let mut adapters: Vec<Value> = Vec::new();
    for (folder, d) in &kb.adapters {
        let mut ad = d.value.get("adapter").cloned().unwrap_or(Value::Null);
        if let Some(w) = ad
            .get("workflow")
            .and_then(Value::as_str)
            .map(str::to_string)
        {
            ad["workflow"] = json!(bundle_ref(folder, &w));
        }
        adapters.push(json!({ "engine": engine_of(folder), "adapter": ad }));
    }
    adapters.sort_by(|a, b| a["engine"].as_str().cmp(&b["engine"].as_str()));
    let mut m = envelope("adapters");
    m.insert("items".into(), json!(adapters));
    out.push(("adapters", Value::Object(m), data("adapters")));

    // bench, scan
    let bench: Vec<Value> = kb
        .bench
        .iter()
        .map(|d| {
            let mut v = d.value.clone();
            for p in v
                .pointer_mut("/inputs/prompts")
                .and_then(Value::as_array_mut)
                .into_iter()
                .flatten()
            {
                if let Some(s) = p.as_str().map(str::to_string) {
                    *p = json!(bundle_ref("", &s));
                }
            }
            v
        })
        .collect();
    let mut m = envelope("bench");
    m.insert("items".into(), json!(sorted_by_id(bench)));
    out.push(("bench", Value::Object(m), data("bench")));
    let mut m = envelope("scan");
    m.insert(
        "items".into(),
        json!(sorted_by_id(
            kb.scans.iter().map(|d| d.value.clone()).collect()
        )),
    );
    out.push(("scan", Value::Object(m), data("scan")));

    // providers, brains
    let list = |d: &Option<repo::Doc>, key: &str| -> Vec<Value> {
        sorted_by_id(
            d.as_ref()
                .and_then(|d| d.value.get(key))
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default(),
        )
    };
    let mut m = envelope("providers");
    m.insert("items".into(), json!(list(&kb.providers, "providers")));
    out.push(("providers", Value::Object(m), data("providers")));
    let mut m = envelope("brains");
    m.insert("items".into(), json!(list(&kb.brains, "brains")));
    out.push(("brains", Value::Object(m), data("brains")));

    // prompts, questions, reasons
    let mut prompts: Vec<Value> = kb
        .prompts
        .iter()
        .map(|p| json!({ "meta": p.meta.value, "text": p.text, "tokens": tokens(&p.text) }))
        .collect();
    prompts.sort_by(|a, b| {
        a.pointer("/meta/id")
            .and_then(Value::as_str)
            .cmp(&b.pointer("/meta/id").and_then(Value::as_str))
    });
    let mut m = envelope("prompts");
    m.insert("prompts".into(), json!(prompts));
    m.insert("questions".into(), json!(list(&kb.questions, "questions")));
    m.insert("reasons".into(), json!(list(&kb.reasons, "reasons")));
    out.push(("prompts", Value::Object(m), data("prompts")));

    // results
    let mut m = envelope("results");
    let (total, exact) = results(kb);
    m.insert("rows_total".into(), json!(total));
    // The prior table as written and in its own order: for one coefficient the first row that
    // applies is the prior, so sorting it by id would change which row an estimate rests on.
    let priors: Vec<Value> = kb
        .priors
        .as_ref()
        .and_then(|d| d.value.get("priors"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    // The measured values `kb results` pooled from the rows, each laid over its prior in place:
    // the id and the order stay, so an estimate's evidence never moves (K09, D-K09-5).
    let priors = crate::results::overlay(&priors, kb.measured.as_ref().map(|d| &d.value));
    m.insert("priors".into(), json!(priors));
    m.insert("exact".into(), json!(exact));
    out.push(("results", Value::Object(m), data("results")));
    out
}

/// Exact-hit medians over accepted rows: on AC and not throttled, each known to be so. A row
/// that says a condition is not known (`null`) is counted in `rows_total` and in no median:
/// not known is not "on mains" and is not "not throttled". So is a public row.
/// (device, engine, build, backend, artifact, test, depth bucket).
type ResultKey = (String, String, String, String, String, String, u64);

fn results(kb: &Kb) -> (usize, Vec<Value>) {
    let mut groups: BTreeMap<ResultKey, Vec<f64>> = BTreeMap::new();
    for row in &kb.rows {
        let v = &row.value;
        // A row read at another project's page is in no median, as in `kb results`: the index has
        // no member for its address, and a release that shipped the figure alone would use the work
        // without the credit (K19, D-K19-3).
        if !crate::results::is_own(v) {
            continue;
        }
        if v.pointer("/conditions/on_ac").and_then(Value::as_bool) != Some(true)
            || v.pointer("/conditions/thermal_throttle")
                .and_then(Value::as_bool)
                != Some(false)
            || v.pointer("/conditions/require_held")
                .and_then(Value::as_bool)
                == Some(false)
            || crate::results::measured_with_knobs(v)
        {
            continue;
        }
        let s = |p: &str| {
            v.pointer(p)
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string()
        };
        let device = v
            .pointer("/hardware/gpus/0/model")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| s("/hardware/cpu/model"));
        for meas in v
            .get("measurements")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let test = meas
                .get("test")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            // A figure over several streams is the total of `streams` of them, and the index has
            // no member for that count: pooled by test alone, two streams' total and four's would
            // be one median. It stays out until the index states the count and Fire reads it
            // first (K-52; Fire's F06 R-F06-8).
            if test == "tg_streams" {
                continue;
            }
            let Some(x) = ["tps", "ms", "value"]
                .iter()
                .find_map(|k| meas.get(*k).and_then(Value::as_f64))
            else {
                continue;
            };
            let depth = meas.get("depth").and_then(Value::as_u64).unwrap_or(0);
            let bucket = [131_072u64, 65_536, 32_768, 16_384, 4_096, 1_024, 0]
                .into_iter()
                .find(|b| depth >= *b)
                .unwrap_or(0);
            let key = (
                device.clone(),
                s("/engine/id"),
                s("/engine/build"),
                s("/engine/backend"),
                s("/model/artifact"),
                test,
                bucket,
            );
            groups.entry(key).or_default().push(x);
        }
    }
    let exact = groups
        .into_iter()
        .map(|((device, engine, build, backend, artifact, test, bucket), mut xs)| {
            xs.sort_by(f64::total_cmp);
            let n = xs.len();
            let median = if n % 2 == 1 { xs[n / 2] } else { (xs[n / 2 - 1] + xs[n / 2]) / 2.0 };
            json!({
                "device": device, "engine": engine, "build_family": build, "backend": backend,
                "artifact": artifact, "test": test, "depth_bucket": bucket, "median": median, "count": n,
            })
        })
        .collect();
    (kb.rows.len(), exact)
}
