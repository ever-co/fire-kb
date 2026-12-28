//! Loading a KB repository: walk the tree, classify every file by the layout of design §2, parse
//! it, and keep line maps for findings.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::findings::Findings;
use crate::markdown;
use crate::util::normalise_text;
use crate::yaml::{self, LineMap};

/// Largest source file the tools read.
pub const MAX_SOURCE_BYTES: u64 = 16 * 1024 * 1024;

/// A parsed YAML or JSON document.
#[derive(Debug, Clone)]
pub struct Doc {
    pub rel: String,
    pub value: Value,
    pub lines: LineMap,
}

impl Doc {
    pub fn line(&self, pointer: &str) -> Option<usize> {
        self.lines.line(pointer)
    }
}

/// A Markdown article: frontmatter, body sections, and where it sits.
#[derive(Debug, Clone)]
pub struct Article {
    pub rel: String,
    /// The type the file's location implies.
    pub expected_type: &'static str,
    /// The id the file's location implies (`None` for results, whose id is free).
    pub expected_id: Option<String>,
    pub meta: Doc,
    pub sections: Vec<markdown::Section>,
    pub issues: Vec<markdown::BodyIssue>,
    /// The folder of the subject (engines/<x>, runtimes/<x>, drivers/<v>/<o>), for recipes.
    pub folder: String,
}

impl Article {
    pub fn id(&self) -> &str {
        self.meta
            .value
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
    }
    pub fn ty(&self) -> &str {
        self.meta
            .value
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("")
    }
}

#[derive(Debug, Clone)]
pub struct Recipe {
    pub doc: Doc,
    /// The subject folder that holds `recipes/`.
    pub folder: String,
    /// The file stem (the verb the file name claims).
    pub stem: String,
}

impl Recipe {
    pub fn id(&self) -> &str {
        self.doc
            .value
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
    }
}

#[derive(Debug, Clone)]
pub struct Prompt {
    pub meta: Doc,
    pub text: String,
}

/// A result row: the parsed line, the file, and the line number.
#[derive(Debug, Clone)]
pub struct Row {
    pub rel: String,
    pub line: usize,
    pub value: Value,
}

/// Everything loaded from a KB checkout.
#[derive(Debug, Default)]
pub struct Kb {
    pub root: PathBuf,
    pub articles: Vec<Article>,
    pub recipes: Vec<Recipe>,
    /// engines/<x>/service.yaml and runtimes/<x>/service.yaml, keyed by the subject's folder.
    pub services: Vec<(String, Doc)>,
    pub adapters: Vec<(String, Doc)>,
    pub artifacts: Vec<Doc>,
    pub scans: Vec<Doc>,
    pub bench: Vec<Doc>,
    /// policy/<name>.yaml by name.
    pub policy: BTreeMap<String, Doc>,
    /// policy/citable-sources.yaml: the naming rule's one exception (K14, D-K14-2). Read by check
    /// 9; never shipped, and so no member of `policy`.
    pub citable: Option<Doc>,
    pub class_rules: Option<Doc>,
    /// classes/cards.yaml: the rated memory bandwidth per graphics card (K14, D-K14-11).
    pub class_cards: Option<Doc>,
    pub brains: Option<Doc>,
    /// Optional signed launch vectors for the offline setup server (K21).
    pub live_brain: Option<Doc>,
    pub providers: Option<Doc>,
    pub questions: Option<Doc>,
    pub reasons: Option<Doc>,
    pub prompts: Vec<Prompt>,
    pub rows: Vec<Row>,
    /// results/published/: what other projects measured, as they state it (K20). Evidence for a
    /// person to read and for a derived prior to cite; never pooled, never shipped.
    pub published: Vec<Row>,
    pub runs: Vec<Doc>,
    /// results/priors.yaml: the estimator's pooled prior table.
    pub priors: Option<Doc>,
    /// results/measured.json: what `kb results` pooled from the rows (K09, D-K09-5). Generated.
    pub measured: Option<Doc>,
    pub brain_evals: Vec<Doc>,
    /// eval/scenarios/gate.json: what Fire's evaluation harness has to reach.
    pub eval_gate: Option<Doc>,
    /// eval/injection/<id>.json: the hostile sentences.
    pub eval_injections: Vec<Doc>,
    /// eval/profiles/<name>.derived.json: how a profile differs from its base.
    pub eval_derivations: Vec<Doc>,
    /// eval/failures/<id>.json: the injected failures of execution (K10, D-K10-4).
    pub eval_failures: Vec<Doc>,
    /// gates/release.yaml: what a release is held against before it may be a v1 release (K10,
    /// D-K10-5). Never shipped; read by `kb gate`.
    pub release_gate: Option<Doc>,
    /// The names of the machine profiles under eval/profiles, which the gate and the
    /// derivations refer to. A profile itself is the probe's document and is not parsed here.
    pub eval_profiles: BTreeSet<String>,
    /// Other files a recipe, service, artifact or profile may reference (templates, proofs,
    /// workflows, locks, benchmark inputs), by repository-relative path.
    pub kb_files: BTreeSet<String>,
    /// Every text file read, for the naming rule: (rel, text).
    pub texts: Vec<(String, String)>,
    /// Every path walked (files and folders), for the naming rule.
    pub paths: Vec<String>,
    /// Files and folders that may not be shipped because they are binary.
    pub binary_files: BTreeSet<String>,
    /// candidates/hub/<xx>.jsonl: the unverified tier, one hub repository per line (K13).
    /// Generated; never an article, never in an index.
    pub candidates: Vec<Row>,
    /// candidates/parts.jsonl: files that are parts of a model and none themselves (K13, D-K13-30).
    /// Generated.
    pub candidate_parts: Vec<Row>,
    /// candidates/sources.yaml: what the generator asks the hub.
    pub candidate_sources: Option<Doc>,
    /// candidates/licences.yaml: hub licence tag → licence class.
    pub candidate_licences: Option<Doc>,
    /// candidates/summary.json: the generator's counts. Generated.
    pub candidate_summary: Option<Doc>,
    /// Which tree this is (spec K16): the catalogue, or the catalogue with `test/` laid over it.
    pub tree: Tree,
    /// The test tree only: every file `test/` adds or stands in for, by its path in the tree,
    /// with whether the catalogue has a file of that path (D-K16-1). Empty for the catalogue.
    pub overlay: BTreeMap<String, bool>,
    /// test/overlay.yaml: what stands in place of a catalogue file, and why (D-K16-4).
    pub test_overlay: Option<Doc>,
    /// The test tree only: `test/README.md` is there. A test build carries it as its mark.
    pub test_readme: bool,
}

impl Kb {
    /// Where a file of the tree is in the checkout: under `test/` when the overlay holds it.
    pub fn disk_rel(&self, rel: &str) -> String {
        if self.overlay.contains_key(rel) {
            format!("{TEST_DIR}/{rel}")
        } else {
            rel.to_string()
        }
    }

    /// The same, as a path that can be opened.
    pub fn disk(&self, rel: &str) -> PathBuf {
        self.root.join(self.disk_rel(rel))
    }
}

pub const POLICY_FILES: &[&str] = &["intents", "residency", "licences", "thresholds", "hosts"];

/// The folder laid over the catalogue in a test build (spec K16).
pub const TEST_DIR: &str = "test";
/// The overlay's own two files, which are laid over nothing.
pub const TEST_README: &str = "test/README.md";
pub const TEST_OVERLAY: &str = "test/overlay.yaml";
/// The file a test build carries in its bundle and a public build never does: its mark
/// (D-K16-6). `kb verify` refuses a release that lists it unless it is told otherwise.
pub const TEST_MARK: &str = "files/test/README.md";

/// Which tree a load reads (spec K16, D-K16-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tree {
    /// What a public release is compiled from. `test/` is out of sight.
    #[default]
    Catalogue,
    /// The catalogue with `test/` laid over it: a file there is added, or stands in place of
    /// the catalogue's file of that path.
    Test,
}

/// Top-level entries that are not KB content.
const NON_CONTENT: &[&str] = &[
    "README.md",
    "AGENTS.md",
    "CLAUDE.md",
    "CODE_OF_CONDUCT.md",
    "CONTRIBUTING.md",
    "CREDITS.md",
    "DECISIONS.md",
    "LICENSE",
    "NOTICE",
    "SECURITY.md",
    "TRADEMARKS.md",
    "schema",
    "tools",
    "keys",
    "eval",
    // The specs of the knowledge base's own milestones: what is to be written and why, before it
    // is. Not shipped; read for the naming rule only.
    "specs",
    // The release gates' own data (K10): read by `kb gate`, never shipped.
    "gates",
];

const CONTENT_ROOTS: &[&str] = &[
    "engines",
    "runtimes",
    "drivers",
    "classes",
    "models",
    "guides",
    "tuning",
    "fixes",
    "results",
    "policy",
    "scan",
    "bench",
    "brains",
    "providers",
    "agent",
    "artifacts",
    "candidates",
];

/// Folders a local tool writes inside the checkout, which the walk steps over.
///
/// Every one of them is in `.gitignore`, so none can reach a bundle, and without this list each
/// of their files is reported as a stray file outside the layout — a few hundred findings that
/// hide the real ones. The layout check stays strict for everything else, which is the point of
/// it: an article in the wrong folder is still an error.
const LOCAL_OUTPUT: &[&str] = &[
    // `cargo build` under the tools.
    "tools/target",
    // `kb compile --out .` and `kb keygen` run inside the checkout.
    "out",
    // The code-knowledge graph the repository's own tooling builds and refreshes.
    "graphify-out",
];

/// Walk `root` and load the catalogue. Problems with individual files become findings; the load
/// itself fails only when `root` cannot be read.
pub fn load(root: &Path, findings: &mut Findings) -> std::io::Result<Kb> {
    load_tree(root, Tree::Catalogue, findings)
}

/// Walk `root` and load one of its two trees (spec K16). Every path inside the returned `Kb` is
/// a path of the tree: a file `test/` holds is known by the path it is laid at, and
/// [`Kb::disk`] says where it is in the checkout.
pub fn load_tree(root: &Path, tree: Tree, findings: &mut Findings) -> std::io::Result<Kb> {
    let mut kb = Kb {
        root: root.to_path_buf(),
        tree,
        ..Kb::default()
    };
    let mut files = Vec::new();
    walk(root, root, &mut files, &mut kb.paths, findings)?;
    let mut own = Vec::new();
    let test_dir = root.join(TEST_DIR);
    if tree == Tree::Test && test_dir.is_dir() {
        let mut laid = Vec::new();
        kb.paths.push(TEST_DIR.to_string());
        walk(root, &test_dir, &mut laid, &mut kb.paths, findings)?;
        let catalogue: BTreeSet<String> = files.iter().cloned().collect();
        for disk in laid {
            if disk == TEST_README || disk == TEST_OVERLAY {
                own.push(disk);
                continue;
            }
            let rel = disk[TEST_DIR.len() + 1..].to_string();
            let top = rel.split('/').next().unwrap_or("");
            let name = rel.rsplit('/').next().unwrap_or("");
            if name == "README.md" || top == "candidates" || !CONTENT_ROOTS.contains(&top) {
                findings.error(
                    "C05_UNEXPECTED_FILE",
                    &disk,
                    None,
                    "test/ holds its own README.md and overlay.yaml, and files at the paths they would have in the catalogue's content folders (never candidates/, never another README)",
                );
                continue;
            }
            let replaces = catalogue.contains(&rel);
            if !replaces {
                files.push(rel.clone());
            }
            kb.overlay.insert(rel, replaces);
        }
    }
    // A test build carries no candidate: the unverified tier is the public release's, and the
    // test tree is read without its 256 shards.
    if tree == Tree::Test {
        files.retain(|rel| !rel.starts_with("candidates/"));
    }
    files.sort();
    for rel in files {
        load_file(&mut kb, &rel, findings);
    }
    for disk in own {
        load_own(&mut kb, &disk, findings);
    }
    kb.articles.sort_by(|a, b| a.rel.cmp(&b.rel));
    Ok(kb)
}

/// One of the overlay's own two files: read for the naming rule, and the list parsed.
fn load_own(kb: &mut Kb, disk: &str, findings: &mut Findings) {
    let text = match std::fs::read(kb.root.join(disk)) {
        Ok(bytes) => match String::from_utf8(bytes) {
            Ok(text) => normalise_text(&text),
            Err(_) => {
                findings.error("C00_READ_ERROR", disk, None, "not valid UTF-8 text");
                return;
            }
        },
        Err(e) => {
            findings.error("C00_READ_ERROR", disk, None, format!("cannot read: {e}"));
            return;
        }
    };
    if disk == TEST_README {
        kb.test_readme = true;
    } else {
        kb.test_overlay = load_yaml(disk, &text, findings);
    }
    kb.texts.push((disk.to_string(), text));
}

fn walk(
    root: &Path,
    dir: &Path,
    files: &mut Vec<String>,
    paths: &mut Vec<String>,
    findings: &mut Findings,
) -> std::io::Result<()> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = e.file_name().to_string_lossy().to_string();
        let path = e.path();
        let rel = rel_path(root, &path);
        // Git's own data and anything a local tool writes into the checkout are never read.
        if name == ".git" || LOCAL_OUTPUT.contains(&rel.as_str()) {
            continue;
        }
        let meta = std::fs::symlink_metadata(&path)?;
        if meta.file_type().is_symlink() {
            findings.error(
                "C05_SYMLINK",
                &rel,
                None,
                "symbolic links are not allowed in the KB (they could leave the repository)",
            );
            continue;
        }
        // `test/` is laid over the catalogue in a test build and is walked on its own then
        // (spec K16): the catalogue's walk steps past it, so a public build never reads it.
        if dir == root && name == TEST_DIR && meta.is_dir() {
            continue;
        }
        paths.push(rel.clone());
        if meta.is_dir() {
            walk(root, &path, files, paths, findings)?;
        } else if meta.is_file() {
            if meta.len() > MAX_SOURCE_BYTES {
                findings.error(
                    "C00_READ_ERROR",
                    &rel,
                    None,
                    format!("file is larger than {} MiB", MAX_SOURCE_BYTES / 1024 / 1024),
                );
                continue;
            }
            files.push(rel);
        }
    }
    Ok(())
}

pub fn rel_path(root: &Path, path: &Path) -> String {
    let r = path.strip_prefix(root).unwrap_or(path);
    r.components()
        .map(|c| c.as_os_str().to_string_lossy().to_string())
        .collect::<Vec<_>>()
        .join("/")
}

/// What a path is, by the layout of design §2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    Doc,
    Article {
        ty: &'static str,
        id: Option<String>,
        folder: String,
    },
    Recipe {
        folder: String,
        stem: String,
    },
    Service {
        folder: String,
    },
    Adapter {
        folder: String,
    },
    KbFile,
    ClassRules,
    /// classes/cards.yaml (K14).
    ClassCards,
    Rows,
    /// results/published/<vendor>/<yyyy-mm>.jsonl (K20).
    Published,
    Run,
    Priors,
    Measured,
    Policy(String),
    /// policy/citable-sources.yaml (K14).
    Citable,
    Scan,
    Bench,
    Brains,
    LiveBrain,
    BrainEval,
    Providers,
    Prompt,
    Questions,
    Reasons,
    Artifacts,
    /// candidates/hub/<xx>.jsonl (K13): generated lines of the unverified tier.
    CandidateShard,
    CandidateParts,
    CandidateSources,
    CandidateLicences,
    CandidateSummary,
    /// The fixtures of Fire's evaluation harness. Not shipped; checked against their schemas.
    EvalGate,
    EvalInjection,
    EvalDerivation,
    EvalFailure,
    /// gates/release.yaml (K10).
    ReleaseGate,
    /// A machine profile of the harness: only its name is kept.
    EvalProfile,
    /// Not content (tools, schema, keys, the notes beside eval fixtures): read for the naming
    /// rule only.
    Other,
    Unexpected(&'static str),
}

pub fn classify(rel: &str) -> Kind {
    let parts: Vec<&str> = rel.split('/').collect();
    let file = *parts.last().unwrap_or(&"");
    let stem = |f: &str, ext: &str| f.strip_suffix(ext).map(str::to_string);
    if file == "README.md" {
        return Kind::Doc;
    }
    let top = parts[0];
    // Hidden entries (.github, .gitattributes, .editorconfig …) are not content.
    if top.starts_with('.') {
        return Kind::Other;
    }
    if parts.len() == 1 {
        return if NON_CONTENT.contains(&top) {
            Kind::Doc
        } else {
            Kind::Unexpected("not a file the KB layout knows at the repository root")
        };
    }
    if top == "eval" {
        return match parts.as_slice() {
            ["eval", "scenarios", "gate.json"] => Kind::EvalGate,
            ["eval", "injection", f] if f.ends_with(".json") => Kind::EvalInjection,
            ["eval", "profiles", f] if f.ends_with(".derived.json") => Kind::EvalDerivation,
            ["eval", "failures", f] if f.ends_with(".json") => Kind::EvalFailure,
            ["eval", "profiles", f] if f.ends_with(".json") => Kind::EvalProfile,
            _ => Kind::Other,
        };
    }
    if top == "gates" {
        return match parts.as_slice() {
            ["gates", "release.yaml"] => Kind::ReleaseGate,
            _ => Kind::Unexpected("gates/ holds release.yaml (and a README)"),
        };
    }
    if NON_CONTENT.contains(&top) {
        return Kind::Other;
    }
    if !CONTENT_ROOTS.contains(&top) {
        return Kind::Unexpected("not a folder of the KB layout (design §2)");
    }
    match (top, parts.len()) {
        ("engines", 3) | ("runtimes", 3) => {
            let folder = format!("{}/{}", top, parts[1]);
            let ty = if top == "engines" {
                "engine"
            } else {
                "runtime"
            };
            match file {
                "article.md" => Kind::Article {
                    ty,
                    id: Some(format!("{ty}.{}", parts[1])),
                    folder,
                },
                // An engine's server, or the server a runtime provides (the local brain's).
                "service.yaml" => Kind::Service { folder },
                "adapter.yaml" if top == "engines" => Kind::Adapter { folder },
                _ => Kind::Unexpected(
                    "an engine or runtime folder holds article.md, service.yaml, recipes/ and sub-folders; an engine folder also adapter.yaml",
                ),
            }
        }
        ("engines", n) | ("runtimes", n) if n >= 4 => {
            let folder = format!("{}/{}", top, parts[1]);
            if parts[2] == "recipes" {
                match (n, stem(file, ".yaml")) {
                    (4, Some(s)) => Kind::Recipe { folder, stem: s },
                    _ => Kind::Unexpected("recipes/ holds <verb>.yaml files only"),
                }
            } else if parts[2] == "services" {
                // A further definition of an engine that serves several slots, one per slot,
                // named by its id (K07, D-K07-8).
                match (n, stem(file, ".yaml")) {
                    (4, Some(_)) => Kind::Service { folder },
                    _ => Kind::Unexpected("services/ holds <service-id>.yaml files only"),
                }
            } else {
                Kind::KbFile
            }
        }
        ("drivers", 4) => {
            let folder = format!("drivers/{}/{}", parts[1], parts[2]);
            if file == "article.md" {
                Kind::Article {
                    ty: "driver",
                    id: Some(format!("driver.{}.{}", parts[1], parts[2])),
                    folder,
                }
            } else {
                Kind::Unexpected("a driver folder holds article.md, recipes/ and sub-folders")
            }
        }
        ("drivers", n) if n >= 5 => {
            let folder = format!("drivers/{}/{}", parts[1], parts[2]);
            if parts[3] == "recipes" {
                match (n, stem(file, ".yaml")) {
                    (5, Some(s)) => Kind::Recipe { folder, stem: s },
                    _ => Kind::Unexpected("recipes/ holds <verb>.yaml files only"),
                }
            } else {
                Kind::KbFile
            }
        }
        ("classes", 2) => match (file, stem(file, ".md")) {
            ("rules.yaml", _) => Kind::ClassRules,
            ("cards.yaml", _) => Kind::ClassCards,
            (_, Some(s)) => Kind::Article {
                ty: "class",
                id: Some(format!("class.{s}")),
                folder: "classes".into(),
            },
            _ => Kind::Unexpected("classes/ holds rules.yaml, cards.yaml and <family>.md"),
        },
        ("models", 3) => match (file, stem(file, ".md")) {
            ("family.md", _) => Kind::Article {
                ty: "family",
                id: Some(format!("family.{}", parts[1])),
                folder: format!("models/{}", parts[1]),
            },
            (_, Some(s)) => Kind::Article {
                ty: "model",
                id: Some(format!("model.{s}")),
                folder: format!("models/{}", parts[1]),
            },
            _ => Kind::Unexpected("models/<family>/ holds family.md and <model>.md"),
        },
        ("guides", 2) | ("tuning", 2) | ("fixes", 2) => match stem(file, ".md") {
            Some(s) => {
                let ty = match top {
                    "guides" => "guide",
                    "tuning" => "tuning",
                    _ => "fix",
                };
                Kind::Article {
                    ty,
                    id: Some(format!("{ty}.{s}")),
                    folder: top.to_string(),
                }
            }
            None => Kind::Unexpected("this folder holds Markdown articles only"),
        },
        ("results", 4) if parts[1] == "rows" => {
            if file.ends_with(".jsonl") && is_month_file(file) {
                Kind::Rows
            } else {
                Kind::Unexpected("results/rows/<family>/ holds <yyyy-mm>.jsonl files")
            }
        }
        ("results", 4) if parts[1] == "published" => {
            if file.ends_with(".jsonl") && is_month_file(file) {
                Kind::Published
            } else {
                Kind::Unexpected("results/published/<vendor>/ holds <yyyy-mm>.jsonl files")
            }
        }
        ("results", 3) if parts[1] == "runs" => {
            if file.ends_with(".json") {
                Kind::Run
            } else {
                Kind::Unexpected("results/runs/ holds <run_id>.json files")
            }
        }
        // The one data file directly under results/: the estimator's prior table.
        ("results", 2) if file == "priors.yaml" => Kind::Priors,
        // And the one generated beside it: the measured values laid over the table (K09).
        ("results", 2) if file == crate::results::MEASURED_FILE => Kind::Measured,
        ("results", 5) if parts[1] == "summaries" && file.ends_with(".md") => Kind::Article {
            ty: "result",
            id: None,
            folder: "results".into(),
        },
        ("policy", 2) => match stem(file, ".yaml") {
            Some(s) if POLICY_FILES.contains(&s.as_str()) => Kind::Policy(s),
            // The naming rule's list of citable sources: a policy the tools read and no bundle
            // carries, so it is no member of `POLICY_FILES` (which compile into the index).
            Some(_) if rel == crate::citable::FILE => Kind::Citable,
            _ => Kind::Unexpected(
                "policy/ holds intents, residency, licences, thresholds, hosts and citable-sources .yaml",
            ),
        },
        ("scan", 2) if file.ends_with(".yaml") => Kind::Scan,
        ("bench", 3) if parts[1] == "profiles" && file.ends_with(".yaml") => Kind::Bench,
        ("bench", n) if n >= 3 && (parts[1] == "prompts" || parts[1] == "clips") => Kind::KbFile,
        ("brains", 2) => match (file, stem(file, ".md")) {
            ("catalogue.yaml", _) => Kind::Brains,
            ("live.json", _) => Kind::LiveBrain,
            (_, Some(s)) => Kind::Article {
                ty: "brain",
                id: Some(format!("brain.{s}")),
                folder: "brains".into(),
            },
            _ => Kind::Unexpected("brains/ holds catalogue.yaml, live.json, <brain>.md and eval/"),
        },
        ("brains", 4) if parts[1] == "eval" && file.ends_with(".json") => Kind::BrainEval,
        ("providers", 2) => match (file, stem(file, ".md")) {
            ("capabilities.yaml", _) => Kind::Providers,
            (_, Some(s)) => Kind::Article {
                ty: "provider",
                id: Some(format!("provider.{s}")),
                folder: "providers".into(),
            },
            _ => Kind::Unexpected("providers/ holds capabilities.yaml and <provider>.md"),
        },
        ("agent", 3) if parts[1] == "prompts" && file.ends_with(".md") => Kind::Prompt,
        ("agent", 2) if file == "questions.yaml" => Kind::Questions,
        ("agent", 2) if file == "reasons.yaml" => Kind::Reasons,
        ("artifacts", 2) if file.ends_with(".yaml") => Kind::Artifacts,
        ("candidates", 2) if file == "sources.yaml" => Kind::CandidateSources,
        ("candidates", 2) if file == "licences.yaml" => Kind::CandidateLicences,
        ("candidates", 2) if file == "summary.json" => Kind::CandidateSummary,
        ("candidates", 2) if file == "parts.jsonl" => Kind::CandidateParts,
        ("candidates", 3) if parts[1] == "hub" && crate::candidates::is_shard_file(file) => {
            Kind::CandidateShard
        }
        ("candidates", _) => Kind::Unexpected(
            "candidates/ holds sources.yaml, licences.yaml, summary.json, parts.jsonl and hub/<xx>.jsonl",
        ),
        _ => Kind::Unexpected("not a place the KB layout knows (design §2)"),
    }
}

fn is_month_file(f: &str) -> bool {
    let b = f.as_bytes();
    f.len() == "2026-11.jsonl".len()
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[5..7].iter().all(u8::is_ascii_digit)
}

fn is_binary(bytes: &[u8]) -> bool {
    bytes.iter().take(8192).any(|b| *b == 0)
}

fn load_file(kb: &mut Kb, rel: &str, findings: &mut Findings) {
    let kind = classify(rel);
    let path = kb.disk(rel);
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) => {
            findings.error("C00_READ_ERROR", rel, None, format!("cannot read: {e}"));
            return;
        }
    };
    if is_binary(&bytes) {
        kb.binary_files.insert(rel.to_string());
        match kind {
            Kind::KbFile | Kind::Other => {
                if kind == Kind::KbFile {
                    kb.kb_files.insert(rel.to_string());
                }
            }
            Kind::Unexpected(why) => findings.error("C05_UNEXPECTED_FILE", rel, None, why),
            _ => findings.error(
                "C00_READ_ERROR",
                rel,
                None,
                "a binary file where text is expected",
            ),
        }
        return;
    }
    let text = match std::str::from_utf8(&bytes) {
        Ok(t) => normalise_text(t),
        Err(_) => {
            if matches!(kind, Kind::KbFile | Kind::Other) {
                kb.binary_files.insert(rel.to_string());
                if kind == Kind::KbFile {
                    kb.kb_files.insert(rel.to_string());
                }
            } else {
                findings.error("C00_READ_ERROR", rel, None, "not valid UTF-8 text");
            }
            return;
        }
    };
    kb.texts.push((rel.to_string(), text.clone()));
    match kind {
        Kind::Doc | Kind::Other => {}
        Kind::Unexpected(why) => findings.error("C05_UNEXPECTED_FILE", rel, None, why),
        Kind::KbFile => {
            kb.kb_files.insert(rel.to_string());
        }
        Kind::Article { ty, id, folder } => {
            if let Some(a) = load_article(rel, &text, ty, id, folder, findings) {
                kb.articles.push(a);
            }
        }
        Kind::Recipe { folder, stem } => {
            if let Some(doc) = load_yaml(rel, &text, findings) {
                kb.recipes.push(Recipe { doc, folder, stem });
            }
        }
        Kind::Service { folder } => {
            if let Some(doc) = load_yaml(rel, &text, findings) {
                kb.services.push((folder, doc));
            }
        }
        Kind::Adapter { folder } => {
            if let Some(doc) = load_yaml(rel, &text, findings) {
                kb.adapters.push((folder, doc));
            }
        }
        Kind::ClassRules => kb.class_rules = load_yaml(rel, &text, findings),
        Kind::ClassCards => kb.class_cards = load_yaml(rel, &text, findings),
        Kind::Policy(name) => {
            if let Some(doc) = load_yaml(rel, &text, findings) {
                kb.policy.insert(name, doc);
            }
        }
        Kind::Citable => kb.citable = load_yaml(rel, &text, findings),
        Kind::Scan => push(&mut kb.scans, load_yaml(rel, &text, findings)),
        Kind::Bench => push(&mut kb.bench, load_yaml(rel, &text, findings)),
        Kind::Brains => kb.brains = load_yaml(rel, &text, findings),
        Kind::LiveBrain => kb.live_brain = load_json(rel, &text, findings),
        Kind::Providers => kb.providers = load_yaml(rel, &text, findings),
        Kind::Questions => kb.questions = load_yaml(rel, &text, findings),
        Kind::Reasons => kb.reasons = load_yaml(rel, &text, findings),
        Kind::Artifacts => push(&mut kb.artifacts, load_yaml(rel, &text, findings)),
        Kind::BrainEval => push(&mut kb.brain_evals, load_json(rel, &text, findings)),
        Kind::EvalGate => kb.eval_gate = load_json(rel, &text, findings),
        Kind::EvalInjection => push(&mut kb.eval_injections, load_json(rel, &text, findings)),
        Kind::EvalDerivation => push(&mut kb.eval_derivations, load_json(rel, &text, findings)),
        Kind::EvalFailure => push(&mut kb.eval_failures, load_json(rel, &text, findings)),
        Kind::ReleaseGate => kb.release_gate = load_yaml(rel, &text, findings),
        Kind::EvalProfile => {
            let file = rel.rsplit('/').next().unwrap_or(rel);
            kb.eval_profiles
                .insert(file.strip_suffix(".json").unwrap_or(file).to_string());
        }
        Kind::Run => push(&mut kb.runs, load_json(rel, &text, findings)),
        Kind::Priors => kb.priors = load_yaml(rel, &text, findings),
        Kind::Measured => kb.measured = load_json(rel, &text, findings),
        Kind::CandidateSources => kb.candidate_sources = load_yaml(rel, &text, findings),
        Kind::CandidateLicences => kb.candidate_licences = load_yaml(rel, &text, findings),
        Kind::CandidateSummary => kb.candidate_summary = load_json(rel, &text, findings),
        Kind::Rows => load_lines(rel, &text, &mut kb.rows, findings),
        Kind::Published => load_lines(rel, &text, &mut kb.published, findings),
        Kind::CandidateShard => load_lines(rel, &text, &mut kb.candidates, findings),
        Kind::CandidateParts => load_lines(rel, &text, &mut kb.candidate_parts, findings),
        Kind::Prompt => {
            if let Some(split) = markdown::split_frontmatter(&text) {
                match yaml::parse(split.frontmatter) {
                    Ok((value, lines)) => kb.prompts.push(Prompt {
                        meta: Doc {
                            rel: rel.to_string(),
                            value,
                            lines: lines.offset(split.frontmatter_line - 1),
                        },
                        text: split.body.trim().to_string(),
                    }),
                    Err(e) => findings.error(
                        "C00_PARSE_ERROR",
                        rel,
                        Some(e.line + split.frontmatter_line - 1),
                        e.message,
                    ),
                }
            } else {
                findings.error(
                    "C01_MISSING_FRONTMATTER",
                    rel,
                    Some(1),
                    "a prompt template starts with a `---` frontmatter block",
                );
            }
        }
    }
}

/// A file of one JSON object per line: each line that parses is kept with its line number.
fn load_lines(rel: &str, text: &str, into: &mut Vec<Row>, findings: &mut Findings) {
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str::<Value>(line) {
            Ok(v) => into.push(Row {
                rel: rel.to_string(),
                line: i + 1,
                value: v,
            }),
            Err(e) => findings.error(
                "C00_PARSE_ERROR",
                rel,
                Some(i + 1),
                format!("not a JSON object: {e}"),
            ),
        }
    }
}

fn push(v: &mut Vec<Doc>, d: Option<Doc>) {
    if let Some(d) = d {
        v.push(d);
    }
}

pub fn load_yaml(rel: &str, text: &str, findings: &mut Findings) -> Option<Doc> {
    match yaml::parse(text) {
        Ok((value, lines)) => Some(Doc {
            rel: rel.to_string(),
            value,
            lines,
        }),
        Err(e) => {
            findings.error("C00_PARSE_ERROR", rel, Some(e.line), e.message);
            None
        }
    }
}

fn load_json(rel: &str, text: &str, findings: &mut Findings) -> Option<Doc> {
    match serde_json::from_str::<Value>(text) {
        Ok(value) => {
            let mut lines = LineMap::default();
            lines.insert(String::new(), 1);
            Some(Doc {
                rel: rel.to_string(),
                value,
                lines,
            })
        }
        Err(e) => {
            findings.error("C00_PARSE_ERROR", rel, Some(e.line()), e.to_string());
            None
        }
    }
}

fn load_article(
    rel: &str,
    text: &str,
    ty: &'static str,
    id: Option<String>,
    folder: String,
    findings: &mut Findings,
) -> Option<Article> {
    let Some(split) = markdown::split_frontmatter(text) else {
        findings.error(
            "C01_MISSING_FRONTMATTER",
            rel,
            Some(1),
            "an article starts with a `---` YAML frontmatter block (design §3.1)",
        );
        return None;
    };
    let (value, lines) = match yaml::parse(split.frontmatter) {
        Ok(v) => v,
        Err(e) => {
            findings.error(
                "C00_PARSE_ERROR",
                rel,
                Some(e.line + split.frontmatter_line - 1),
                e.message,
            );
            return None;
        }
    };
    let lines = lines.offset(split.frontmatter_line - 1);
    let (sections, issues) = markdown::sections(split.body, split.body_line);
    Some(Article {
        rel: rel.to_string(),
        expected_type: ty,
        expected_id: id,
        meta: Doc {
            rel: rel.to_string(),
            value,
            lines,
        },
        sections,
        issues,
        folder,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_the_layout() {
        assert_eq!(
            classify("engines/llama-cpp/article.md"),
            Kind::Article {
                ty: "engine",
                id: Some("engine.llama-cpp".into()),
                folder: "engines/llama-cpp".into()
            }
        );
        assert_eq!(
            classify("engines/llama-cpp/recipes/install.yaml"),
            Kind::Recipe {
                folder: "engines/llama-cpp".into(),
                stem: "install".into()
            }
        );
        assert_eq!(
            classify("engines/llama-cpp/proof/one-token.json"),
            Kind::KbFile
        );
        assert_eq!(
            classify("drivers/nvidia/windows/recipes/update.yaml"),
            Kind::Recipe {
                folder: "drivers/nvidia/windows".into(),
                stem: "update".into()
            }
        );
        assert_eq!(
            classify("models/qwen3-5/family.md"),
            Kind::Article {
                ty: "family",
                id: Some("family.qwen3-5".into()),
                folder: "models/qwen3-5".into()
            }
        );
        assert_eq!(classify("results/rows/nvidia/2026-11.jsonl"), Kind::Rows);
        assert_eq!(
            classify("results/published/nvidia/2026-12.jsonl"),
            Kind::Published
        );
        assert!(matches!(
            classify("results/published/2026-12.jsonl"),
            Kind::Unexpected(_)
        ));
        assert_eq!(classify("results/priors.yaml"), Kind::Priors);
        assert_eq!(classify("results/measured.json"), Kind::Measured);
        // Nothing else lives directly under results/, and the prior table has one name.
        assert!(matches!(
            classify("results/other.yaml"),
            Kind::Unexpected(_)
        ));
        assert!(matches!(
            classify("results/rows/priors.yaml"),
            Kind::Unexpected(_)
        ));
        assert_eq!(classify("policy/hosts.yaml"), Kind::Policy("hosts".into()));
        // The unverified tier (K13): four kinds of file and nothing else.
        assert_eq!(classify("candidates/hub/0a.jsonl"), Kind::CandidateShard);
        assert_eq!(classify("candidates/sources.yaml"), Kind::CandidateSources);
        assert_eq!(
            classify("candidates/licences.yaml"),
            Kind::CandidateLicences
        );
        assert_eq!(classify("candidates/summary.json"), Kind::CandidateSummary);
        assert_eq!(classify("candidates/parts.jsonl"), Kind::CandidateParts);
        assert_eq!(classify("candidates/README.md"), Kind::Doc);
        assert!(matches!(
            classify("candidates/hub/0A.jsonl"),
            Kind::Unexpected(_)
        ));
        assert!(matches!(
            classify("candidates/hub/100.jsonl"),
            Kind::Unexpected(_)
        ));
        assert!(matches!(
            classify("candidates/other.yaml"),
            Kind::Unexpected(_)
        ));
        assert_eq!(classify("policy/citable-sources.yaml"), Kind::Citable);
        assert_eq!(classify("engines/README.md"), Kind::Doc);
        assert_eq!(classify("tools/src/main.rs"), Kind::Other);
        // A milestone's spec is not content: it is read for the naming rule and never shipped.
        assert_eq!(classify("specs/K01-m4-families/spec.md"), Kind::Other);
        // The evaluation fixtures are told apart by where they sit; a derivation is not a
        // profile, and a note beside a profile is neither.
        assert_eq!(classify("eval/scenarios/gate.json"), Kind::EvalGate);
        assert_eq!(
            classify("eval/injection/run-a-command.json"),
            Kind::EvalInjection
        );
        assert_eq!(
            classify("eval/profiles/desktop-16gb.derived.json"),
            Kind::EvalDerivation
        );
        assert_eq!(
            classify("eval/profiles/desktop-16gb.json"),
            Kind::EvalProfile
        );
        assert_eq!(classify("eval/profiles/desktop-16gb.note.md"), Kind::Other);
        assert_eq!(
            classify("eval/failures/port-in-use.json"),
            Kind::EvalFailure
        );
        assert_eq!(classify("eval/failures/README.md"), Kind::Doc);
        // The release gates' data is the knowledge base's own, never a content folder.
        assert_eq!(classify("gates/release.yaml"), Kind::ReleaseGate);
        assert_eq!(classify("gates/README.md"), Kind::Doc);
        assert!(matches!(classify("gates/other.yaml"), Kind::Unexpected(_)));
        assert_eq!(classify("eval/scenarios/other.json"), Kind::Other);
        assert_eq!(classify("eval/README.md"), Kind::Doc);
        assert!(matches!(
            classify("engine/x/article.md"),
            Kind::Unexpected(_)
        ));
        assert!(matches!(classify("notes.txt"), Kind::Unexpected(_)));
        assert!(matches!(classify("policy/other.yaml"), Kind::Unexpected(_)));
    }
}
