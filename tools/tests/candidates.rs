//! The unverified tier (spec K13): `kb candidates fetch` against recorded hub answers, `build`,
//! the checks of `kb validate`, the archive beside the bundle, and `coverage`.
//!
//! No test opens a connection or waits: the transport and the clock are recorded fakes.

mod common;

use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Command;

use common::*;
use kb::candidates::{self, BuildOptions, Built, Licences, Sources};
use kb::findings::{Findings, Severity};
use kb::hub::{self, Cache, Clock, FetchOptions, Fetched, Response, Transport};
use kb::verify::{self, Failure, Keys, Request, Role};
use serde_json::{Value, json};

const SOURCES: &str = r#"hub:
  api: "https://example.org/api/models"
  url: "https://example.org/hub/{repo}/resolve/{revision}/{file}"
  page: 5
listings:
  - { id: gguf-text, slot: text, filter: [gguf], task: text-generation, sort: downloads, take: 9 }
limits:
  candidates: 25000
sources:
  - { url: "https://example.org/api", read: 2026-11-01 }
reviewed: 2026-11-01
"#;

const LICENCES: &str = r#"claim: "Invented for the fixture: the uploader's claim, not checked."
strictness: [permissive, use-policy, non-commercial]
tags:
  - { tag: apache-2.0, spdx: Apache-2.0, class: permissive, commercial: yes, restricted: none }
  - { tag: mit, spdx: MIT, class: permissive, commercial: yes, restricted: none }
  - { tag: cc-by-nc-4.0, spdx: CC-BY-NC-4.0, class: non-commercial, commercial: no, restricted: non-commercial, says: "Invented for the fixture - no commercial use." }
sources:
  - { url: "https://example.org/licences", read: 2026-11-01 }
reviewed: 2026-11-01
"#;

const POLICY_LICENCES: &str = r#"classes:
  - { id: permissive, ui: none, describe: "Invented for the fixture: no condition." }
  - { id: use-policy, ui: accept, consent: [licence, restricted_licence], describe: "Invented for the fixture: a use policy." }
  - { id: non-commercial, ui: off-by-default, consent: [licence, restricted_licence], describe: "Invented for the fixture - no commercial use." }
restricted_spdx:
  - { spdx: CC-BY-NC-4.0, restricted: non-commercial }
sources:
  - { url: "https://example.org/licences", read: 2026-11-01 }
reviewed: 2026-11-01
"#;

/// The hub's file form on the fixture's host, as `policy/hosts.yaml` of the real tree has it.
const HUB_FORM: &str = "      - \"^/hub/[A-Za-z0-9][-A-Za-z0-9._]*/[A-Za-z0-9][-A-Za-z0-9._]*/resolve/[0-9a-f]{40}/[A-Za-z0-9][-A-Za-z0-9._/]*$\"\n";
const MODELS_FORM: &str = "      - \"^/models/[^/]+/resolve/[0-9a-f]{40}/[^/]+$\"\n";

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn text(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

/// Replaces `from` with `to` in the file at `path`, and fails the test when `from` is not there: an
/// edit that finds nothing to replace would leave the tree as it was and prove nothing.
fn edit(path: &Path, from: &str, to: &str) {
    let before = text(path);
    assert!(
        before.contains(from),
        "{}: `{from}` is not in the file, so the edit would change nothing",
        path.display()
    );
    put(path, &before.replace(from, to));
}

/// The valid base with the tier's two hand-written tables, a licence policy and the hub's form.
fn tree(name: &str) -> PathBuf {
    let t = base_copy(name);
    put(&t.join("candidates/sources.yaml"), SOURCES);
    put(&t.join("candidates/licences.yaml"), LICENCES);
    put(&t.join("policy/licences.yaml"), POLICY_LICENCES);
    let hosts = t.join("policy/hosts.yaml");
    let before = text(&hosts);
    assert!(before.contains(MODELS_FORM));
    put(
        &hosts,
        &before.replace(MODELS_FORM, &format!("{MODELS_FORM}{HUB_FORM}")),
    );
    t
}

fn loaded(tree: &Path) -> kb::repo::Kb {
    kb::repo::load(tree, &mut Findings::default()).unwrap()
}

fn fixture(name: &str) -> Value {
    serde_json::from_str(&text(&fixtures().join("hub").join(name))).unwrap()
}

/// A transport that answers from a table and records what it was asked. The last answer recorded
/// for a URL is given to every later request of it.
#[derive(Default)]
struct Recorded {
    answers: BTreeMap<String, VecDeque<Response>>,
    asked: Vec<String>,
}

impl Recorded {
    fn answer(&mut self, url: &str, status: u16, headers: &[(&str, &str)], body: &Value) {
        self.answers
            .entry(url.to_string())
            .or_default()
            .push_back(Response {
                status,
                headers: headers
                    .iter()
                    .map(|(n, v)| ((*n).to_string(), (*v).to_string()))
                    .collect(),
                body: body.to_string().into_bytes(),
            });
    }
}

impl Transport for Recorded {
    fn get(&mut self, url: &str) -> Result<Response, String> {
        self.asked.push(url.to_string());
        let queue = self
            .answers
            .get_mut(url)
            .ok_or_else(|| format!("no recorded answer for {url}"))?;
        if queue.len() > 1 {
            Ok(queue.pop_front().unwrap())
        } else {
            Ok(queue.front().cloned().unwrap())
        }
    }
}

/// A clock that does not move: it records what it was asked to wait.
#[derive(Default)]
struct Stopped {
    slept: Vec<u64>,
}

impl Clock for Stopped {
    fn sleep(&mut self, seconds: u64) {
        self.slept.push(seconds);
    }
    fn today(&self) -> String {
        TODAY.to_string()
    }
}

const ALPHA: &str = "Example-Org/Alpha-7B-GGUF";
const PAGE_2: &str = "https://example.org/api/models?cursor=page-2";

/// The hub as recorded: two listing pages, the first naming the second, and each record.
fn recorded(sources: &Sources) -> Recorded {
    let mut hub = Recorded::default();
    let (one, two) = (fixture("listing-1.json"), fixture("listing-2.json"));
    let link = format!("<{PAGE_2}>; rel=\"next\"");
    hub.answer(
        &sources.listing_url(&sources.listings[0]),
        200,
        &[("Link", &link), ("RateLimit", "\"api\";r=400;t=100")],
        &one,
    );
    hub.answer(PAGE_2, 200, &[("ratelimit", "\"api\";r=399;t=99")], &two);
    let records = fixture("records.json");
    for entry in one
        .as_array()
        .unwrap()
        .iter()
        .chain(two.as_array().unwrap())
    {
        let (repo, sha) = (
            entry["id"].as_str().unwrap(),
            entry["sha"].as_str().unwrap(),
        );
        if let Some(r) = records.get(repo) {
            let status = u16::try_from(r["status"].as_u64().unwrap()).unwrap();
            hub.answer(&sources.record_url(repo, sha), status, &[], &r["body"]);
        }
    }
    hub
}

fn run_fetch(
    tree: &Path,
    cache: &Cache,
    hub: &mut Recorded,
    clock: &mut Stopped,
    opts: FetchOptions,
) -> Result<Fetched, String> {
    let kb = loaded(tree);
    let sources = Sources::of(&kb)?;
    let licences = Licences::of(&kb)?;
    let mut chooser = candidates::Chooser::new(&kb, &sources, &licences, None)?;
    hub::fetch(&sources, &mut chooser, cache, hub, clock, opts)
}

/// A tree, and a cache filled from the recorded hub.
fn fetched(name: &str) -> (PathBuf, Cache) {
    let t = tree(name);
    let cache = Cache::open(&temp_dir(&format!("{name}-cache")), &t).unwrap();
    let mut hub = recorded(&Sources::of(&loaded(&t)).unwrap());
    let done = run_fetch(
        &t,
        &cache,
        &mut hub,
        &mut Stopped::default(),
        FetchOptions::default(),
    );
    assert!(done.unwrap().complete);
    (t, cache)
}

fn built(tree: &Path, cache: &Cache) -> Built {
    candidates::build(&loaded(tree), cache, &BuildOptions::default()).unwrap()
}

/// A tree with the tier generated into it.
fn generated(name: &str) -> PathBuf {
    let (t, cache) = fetched(name);
    candidates::write(&t, &built(&t, &cache)).unwrap();
    t
}

fn errors(tree: &Path) -> Vec<String> {
    let report = kb::checks::validate(tree, &options(None, None)).unwrap();
    report
        .findings
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| format!("{} {} {}", f.code, f.location(), f.message))
        .collect()
}

fn has(errors: &[String], code: &str) -> bool {
    errors.iter().any(|e| e.starts_with(code))
}

/// Every candidate line of a tree, with the shard file it is in.
fn lines(tree: &Path) -> Vec<(PathBuf, Value)> {
    let mut out = Vec::new();
    let mut files: Vec<PathBuf> = std::fs::read_dir(tree.join(candidates::HUB_DIR))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    files.sort();
    for f in files {
        for l in text(&f).lines() {
            out.push((f.clone(), serde_json::from_str(l).unwrap()));
        }
    }
    out
}

fn line_of(tree: &Path, repo: &str) -> (PathBuf, Value) {
    lines(tree)
        .into_iter()
        .find(|(_, v)| v["repo"] == repo)
        .unwrap_or_else(|| panic!("no candidate {repo}"))
}

/// Rewrites the one line of `repo` in its shard with `change` applied, canonically.
fn change_line(tree: &Path, repo: &str, change: impl Fn(&mut Value)) {
    let (file, mut v) = line_of(tree, repo);
    let old = kb::util::canonical_json(&v);
    change(&mut v);
    edit(&file, &old, &kb::util::canonical_json(&v));
}

// --- the hand-written tables ---------------------------------------------------------------------

#[test]
fn the_tables_alone_validate_and_change_nothing_that_is_compiled() {
    let t = tree("cand-tables");
    assert_eq!(errors(&t), Vec::<String>::new());
    // No candidate: no block in the manifest, no archive beside the bundle (D-K13-11).
    let out = temp_dir("cand-tables-out");
    let c = compile(&t, "edge", &out, 7);
    let manifest: Value = serde_json::from_str(&text(&c.manifest_path)).unwrap();
    assert!(manifest.get("candidates").is_none());
    assert!(c.candidates_path.is_none());
    assert!(!out.join("kb-1-edge-7-candidates.tar.zst").exists());
}

#[test]
fn a_table_that_contradicts_the_policy_is_refused() {
    let t = tree("cand-table-bad");
    let table = t.join("candidates/licences.yaml");
    // A restricted identifier left unflagged (and its row, now permissive, still saying what it
    // restricts); a class the policy lacks (with no word of what it restricts and no place in the
    // order); and a tag twice.
    put(
        &table,
        &text(&table)
            .replace(
                "class: non-commercial, commercial: no, restricted: non-commercial",
                "class: permissive, commercial: yes, restricted: none",
            )
            .replace(
                "  - { tag: mit, spdx: MIT, class: permissive, commercial: yes, restricted: none }\n",
                "  - { tag: mit, spdx: MIT, class: territorial, commercial: yes, restricted: territorial }\n  - { tag: mit, spdx: MIT, class: permissive, commercial: yes, restricted: none }\n",
            ),
    );
    let e = errors(&t);
    assert!(has(&e, "C11_CANDIDATE_LICENCE"), "{e:?}");
    assert_eq!(
        e.iter()
            .filter(|x| x.starts_with("C11_CANDIDATE_LICENCE"))
            .count(),
        6,
        "{e:?}"
    );

    // An API address on a host the policy does not list, and a URL form that names no file.
    let t = tree("cand-sources-bad");
    let sources = t.join("candidates/sources.yaml");
    put(
        &sources,
        &text(&sources)
            .replace(
                "https://example.org/api/models",
                "https://elsewhere.example/api/models",
            )
            .replace("/{file}", ""),
    );
    let e = errors(&t);
    assert_eq!(
        e.iter()
            .filter(|x| x.starts_with("C06_CANDIDATE_URL"))
            .count(),
        2,
        "{e:?}"
    );
}

// --- fetch ---------------------------------------------------------------------------------------

#[test]
fn fetch_follows_the_pages_and_asks_each_wanted_record_once() {
    let t = tree("cand-fetch");
    let sources = Sources::of(&loaded(&t)).unwrap();
    let cache = Cache::open(&temp_dir("cand-fetch-cache"), &t).unwrap();
    let mut hub = recorded(&sources);
    let mut clock = Stopped::default();
    let done = run_fetch(&t, &cache, &mut hub, &mut clock, FetchOptions::default()).unwrap();

    // Two pages, then the six repositories the listing does not already rule out; never the
    // tenth, which is beyond `take`, and never a file.
    assert_eq!(hub.asked[0], sources.listing_url(&sources.listings[0]));
    assert_eq!(hub.asked[1], PAGE_2);
    assert_eq!(hub.asked.len(), 8);
    assert!(hub.asked.iter().all(|u| sources.owns(u)));
    assert!(hub.asked.iter().all(|u| !u.contains("/resolve/")));
    assert!(!hub.asked.iter().any(|u| u.contains("tenth")));
    assert!(
        !hub.asked
            .iter()
            .any(|u| u.contains("/no-licence-GGUF/") || u.contains("/private-GGUF/"))
    );
    assert_eq!(
        done,
        Fetched {
            requests: 8,
            pages: 2,
            records: 5,
            cached: 0,
            skipped: 3,
            unreadable: 1,
            waited_s: 0,
            complete: true,
        }
    );
    assert_eq!(clock.slept, Vec::<u64>::new());
    assert_eq!(cache.state().listings["gguf-text"].read, TODAY);

    // The cache keeps the answer without its chat template, and the refusal as a refusal.
    let alpha = cache
        .record(
            "example-org/alpha-7b-gguf",
            "a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1",
        )
        .unwrap();
    assert_eq!(alpha.status, 200);
    assert_eq!(alpha.body["gguf"]["architecture"], "llama");
    assert!(alpha.body["gguf"].get("chat_template").is_none());
    let gone = cache
        .record(
            "example/gone-GGUF",
            "f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6",
        )
        .unwrap();
    assert_eq!(gone.status, 401);

    // A second run asks nothing: the listing is complete and every record is in the cache.
    let mut again = recorded(&sources);
    let done = run_fetch(&t, &cache, &mut again, &mut clock, FetchOptions::default()).unwrap();
    assert_eq!(again.asked, Vec::<String>::new());
    assert_eq!((done.requests, done.cached, done.complete), (0, 6, true));

    // The weekly refresh reads the listing again and still asks for no record it holds.
    let mut weekly = recorded(&sources);
    let opts = FetchOptions {
        relist: true,
        max_requests: None,
    };
    let done = run_fetch(&t, &cache, &mut weekly, &mut clock, opts).unwrap();
    assert_eq!(weekly.asked.len(), 2);
    assert_eq!((done.pages, done.records, done.cached), (2, 0, 6));
}

#[test]
fn an_interrupted_fetch_goes_on_where_it_stopped() {
    let t = tree("cand-resume");
    let sources = Sources::of(&loaded(&t)).unwrap();
    let cache = Cache::open(&temp_dir("cand-resume-cache"), &t).unwrap();
    let mut clock = Stopped::default();
    let budget = |n| FetchOptions {
        relist: false,
        max_requests: Some(n),
    };

    // One request: the first page, and the fetch says it is not complete.
    let mut hub = recorded(&sources);
    let done = run_fetch(&t, &cache, &mut hub, &mut clock, budget(1)).unwrap();
    assert_eq!((done.requests, done.pages, done.complete), (1, 1, false));
    let build = candidates::build(&loaded(&t), &cache, &BuildOptions::default());
    assert!(build.unwrap_err().contains("no complete listing"));

    // Three more: the second page (not the first again), then two records.
    let mut hub = recorded(&sources);
    let done = run_fetch(&t, &cache, &mut hub, &mut clock, budget(3)).unwrap();
    assert_eq!(hub.asked[0], PAGE_2);
    assert_eq!((done.pages, done.records, done.complete), (1, 2, false));
    // A build of a cache with records missing is refused, unless it is asked for as partial —
    // and a partial build's summary does not validate.
    let build = candidates::build(&loaded(&t), &cache, &BuildOptions::default());
    assert!(
        build
            .unwrap_err()
            .contains("4 listed repositories have no record")
    );
    let partial = BuildOptions {
        denylist: None,
        partial: true,
    };
    let b = candidates::build(&loaded(&t), &cache, &partial).unwrap();
    assert_eq!(b.summary["left_out"]["not-read"], 4);
    candidates::write(&t, &b).unwrap();
    let e = errors(&t);
    assert!(has(&e, "C05_CANDIDATES_STALE"), "{e:?}");

    // The rest: only the four records still missing.
    let mut hub = recorded(&sources);
    let done = run_fetch(&t, &cache, &mut hub, &mut clock, FetchOptions::default()).unwrap();
    assert_eq!((done.requests, done.cached, done.complete), (4, 2, true));
    assert_eq!(clock.slept, Vec::<u64>::new());
}

#[test]
fn fetch_waits_for_the_hubs_window_and_never_for_long() {
    let t = tree("cand-pace");
    let sources = Sources::of(&loaded(&t)).unwrap();
    let cache = Cache::open(&temp_dir("cand-pace-cache"), &t).unwrap();
    let first = sources.listing_url(&sources.listings[0]);
    let link = format!("<{PAGE_2}>; rel=\"next\"");
    let mut hub = recorded(&sources);
    // The first page says two requests are left of the window, which reopens in 30 s; the second
    // page is refused once with a 429 that says 12 s.
    hub.answers.remove(&first);
    hub.answers.remove(PAGE_2);
    hub.answer(
        &first,
        200,
        &[("Link", &link), ("RateLimit", "\"api\";r=2;t=30")],
        &fixture("listing-1.json"),
    );
    hub.answer(
        PAGE_2,
        429,
        &[("RateLimit", "\"api\";r=0;t=12")],
        &json!({}),
    );
    hub.answer(PAGE_2, 200, &[], &fixture("listing-2.json"));
    let mut clock = Stopped::default();
    let done = run_fetch(&t, &cache, &mut hub, &mut clock, FetchOptions::default()).unwrap();
    assert_eq!(clock.slept, vec![31, 13]);
    assert_eq!((done.waited_s, done.requests, done.complete), (44, 9, true));
}

#[test]
fn a_link_or_an_answer_that_leaves_the_api_stops_the_fetch() {
    let t = tree("cand-confined");
    let sources = Sources::of(&loaded(&t)).unwrap();
    let first = sources.listing_url(&sources.listings[0]);

    // The next page on another host, and on the same host outside the API address.
    for elsewhere in [
        "https://elsewhere.example/api/models?cursor=x",
        "https://example.org/api/modelsX?cursor=x",
        "https://example.org/other?cursor=x",
    ] {
        let cache = Cache::open(&temp_dir("cand-confined-cache"), &t).unwrap();
        let mut hub = recorded(&sources);
        hub.answers.remove(&first);
        let link = format!("<{elsewhere}>; rel=\"next\"");
        hub.answer(&first, 200, &[("Link", &link)], &fixture("listing-1.json"));
        let done = run_fetch(
            &t,
            &cache,
            &mut hub,
            &mut Stopped::default(),
            FetchOptions::default(),
        );
        assert!(
            done.unwrap_err().contains("leaves the API address"),
            "{elsewhere}"
        );
        assert_eq!(hub.asked, vec![first.clone()]);
    }

    // A listing that is not a list, and one the hub refuses, are errors and not an empty tier.
    for (status, body) in [(200, json!({"error": "x"})), (403, json!([]))] {
        let cache = Cache::open(&temp_dir("cand-confined-cache"), &t).unwrap();
        let mut hub = recorded(&sources);
        hub.answers.remove(&first);
        hub.answer(&first, status, &[], &body);
        let done = run_fetch(
            &t,
            &cache,
            &mut hub,
            &mut Stopped::default(),
            FetchOptions::default(),
        );
        assert!(done.is_err());
    }
}

#[test]
fn a_cache_inside_the_checkout_is_refused() {
    let t = tree("cand-cache-inside");
    for inside in [
        t.join("cache"),
        t.join("candidates").join("cache"),
        t.clone(),
    ] {
        let e = Cache::open(&inside, &t).unwrap_err();
        assert!(e.contains("inside the knowledge base"), "{e}");
    }
    assert!(!t.join("cache").exists());
    // And by the program, with exit code 2.
    let out = Command::new(kb_bin())
        .args(["candidates", "build", "--cache"])
        .arg(t.join("cache"))
        .arg("--root")
        .arg(&t)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("inside the knowledge base"));
}

// --- build ---------------------------------------------------------------------------------------

#[test]
fn build_writes_what_the_hub_states_and_counts_what_it_leaves_out() {
    let (t, cache) = fetched("cand-build");
    let b = built(&t, &cache);
    let s = &b.summary;
    assert_eq!(s["schema"], "ever-fire/candidates@1");
    assert_eq!(s["read"], TODAY);
    assert_eq!((&s["candidates"], &s["builds"]), (&json!(3), &json!(4)));
    assert_eq!(s["listed"], json!({ "gguf-text": 9 }));
    assert_eq!(
        s["left_out"],
        json!({ "curated": 1, "licence-unmapped": 1, "no-build": 1, "no-licence": 1, "private": 1, "unreadable": 1 })
    );
    assert_eq!(s["unmapped_tags"], json!({ "other": 1 }));
    assert_eq!(
        s["files_left_out"],
        json!({ "curated": 2, "duplicate-label": 1, "no-digest": 1, "off-ladder": 2, "path": 1, "projector": 1, "split": 2 })
    );
    assert_eq!(
        s["by_licence"],
        json!({ "apache-2.0": 1, "cc-by-nc-4.0": 1, "mit": 1 })
    );
    assert_eq!(
        s["by_quant"],
        json!({ "Q3_K_M": 1, "Q4_K_M": 1, "Q8_0": 2 })
    );

    candidates::write(&t, &b).unwrap();
    assert_eq!(errors(&t), Vec::<String>::new());

    // A conversion with a base: the two builds of the ladder, the shorter path for the label two
    // files carry, the hub's sizes and digests, and no `like` (its base is no curated model).
    let (file, alpha) = line_of(&t, "Example-Org/Alpha-7B-GGUF");
    assert_eq!(
        alpha,
        json!({
            "repo": "Example-Org/Alpha-7B-GGUF",
            "revision": "a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1",
            "slot": "text",
            "licence": { "tag": "apache-2.0", "spdx": "Apache-2.0", "class": "permissive", "commercial": "yes", "restricted": "none" },
            "gated": false,
            "popularity": 5,
            "base": "Example-Org/Alpha-7B",
            "architecture": "llama",
            "params": 7_241_732_096u64,
            "context": 32768,
            "builds": [
                { "format": "gguf", "quant": "Q8_0", "file": "Alpha-7B-Q8_0.gguf", "bytes": 7_700_000_000u64, "sha256": "aa00000000000000000000000000000000000000000000000000000000000008" },
                { "format": "gguf", "quant": "Q4_K_M", "file": "Alpha-7B-Q4_K_M.gguf", "bytes": 4_370_000_000u64, "sha256": "aa00000000000000000000000000000000000000000000000000000000000004" },
            ],
        })
    );
    let shard = candidates::shard_of("example-org/alpha-7b-gguf");
    assert_eq!(file, t.join(candidates::shard_rel(&shard)));

    // A conversion of a curated model is `like` it; its file that is a pin already is not repeated.
    let (_, small) = line_of(&t, "example/model-1b-GGUF");
    assert_eq!(small["like"], "model.example-model-1b");
    assert_eq!(small["base"], "example/model-1b");
    assert_eq!(small["gated"], "auto");
    assert_eq!(small["popularity"], 3);
    assert_eq!(small["builds"].as_array().unwrap().len(), 1);
    assert_eq!(small["builds"][0]["quant"], "Q8_0");

    // A gated, non-commercial one: flagged, not hidden. Two base tags are no base; an
    // architecture name outside the form and a context of nought are left unsaid.
    let (_, nc) = line_of(&t, "example/nc-GGUF");
    assert_eq!(nc["gated"], "manual");
    assert_eq!(nc["licence"]["restricted"], "non-commercial");
    assert_eq!(nc["popularity"], 1);
    for absent in ["base", "like", "architecture", "context"] {
        assert!(nc.get(absent).is_none(), "{absent}");
    }
    assert_eq!(nc["params"], 3_000_000_000u64);
}

#[test]
fn build_is_the_same_bytes_twice_and_clears_a_shard_that_emptied() {
    let (t, cache) = fetched("cand-twice");
    let (a, b) = (built(&t, &cache), built(&t, &cache));
    assert_eq!(a, b);
    for text in a.shards.values() {
        assert!(text.ends_with('\n') && !text.contains("\n\n") && !text.contains(": "));
    }
    // A shard left from an earlier build, whose repository is gone, is removed by the write.
    let stale = (0..=255u8)
        .map(|n| format!("{n:02x}"))
        .find(|s| !a.shards.contains_key(s))
        .unwrap();
    put(&t.join(candidates::shard_rel(&stale)), "{}\n");
    let (written, removed) = candidates::write(&t, &a).unwrap();
    assert_eq!((written, removed), (a.shards.len(), 1));
    assert!(!t.join(candidates::shard_rel(&stale)).exists());
    let first: Vec<(PathBuf, Value)> = lines(&t);
    candidates::write(&t, &b).unwrap();
    assert_eq!(first, lines(&t));
    assert_eq!(
        text(&t.join(candidates::SUMMARY_REL)),
        kb::util::canonical_json_pretty(&a.summary)
    );
}

#[test]
fn past_the_limit_the_listings_order_decides() {
    let (t, cache) = fetched("cand-limit");
    let sources = t.join("candidates/sources.yaml");
    put(
        &sources,
        &text(&sources).replace("candidates: 25000", "candidates: 2"),
    );
    let b = built(&t, &cache);
    assert_eq!(b.summary["candidates"], 2);
    assert_eq!(b.summary["left_out"]["over-limit"], 1);
    candidates::write(&t, &b).unwrap();
    // The two most downloaded are in; the third is counted and not written.
    assert!(
        lines(&t)
            .iter()
            .all(|(_, v)| v["repo"] != "example/nc-GGUF")
    );
    assert_eq!(errors(&t), Vec::<String>::new());

    // A tier that holds more than its limit is refused by the validator too.
    put(
        &sources,
        &text(&sources).replace("candidates: 2", "candidates: 1"),
    );
    let e = errors(&t);
    assert!(has(&e, "C05_CANDIDATE_LIMIT"), "{e:?}");
}

#[test]
fn a_repository_the_naming_rule_refuses_is_left_out_and_counted() {
    let (t, cache) = fetched("cand-naming");
    let list = kb::naming::DenyList::parse("alpha-7b\n").unwrap();
    let opts = BuildOptions {
        denylist: Some(&list),
        partial: false,
    };
    let b = candidates::build(&loaded(&t), &cache, &opts).unwrap();
    assert_eq!(b.summary["candidates"], 2);
    assert_eq!(b.summary["left_out"]["name"], 1);
    assert!(
        !b.shards
            .values()
            .any(|s| s.to_ascii_lowercase().contains("alpha-7b"))
    );
}

// --- validate ------------------------------------------------------------------------------------

/// An edit of a generated tree that the validator has to refuse.
type Edit = Box<dyn Fn(&Path)>;

#[test]
fn a_line_that_is_not_what_the_generator_writes_is_refused() {
    let alpha = ALPHA;
    let cases: Vec<(&str, &str, Edit)> = vec![
        (
            "schema",
            "C01_CANDIDATE_SCHEMA",
            Box::new(|t| change_line(t, alpha, |v| v["revision"] = json!("main"))),
        ),
        (
            "licence",
            "C11_CANDIDATE_LICENCE",
            Box::new(|t| {
                change_line(t, "example/nc-GGUF", |v| {
                    v["licence"]["commercial"] = json!("yes")
                })
            }),
        ),
        (
            "licence-tag",
            "C11_CANDIDATE_LICENCE",
            Box::new(|t| change_line(t, alpha, |v| v["licence"]["tag"] = json!("unlicense"))),
        ),
        (
            "quant",
            "C05_CANDIDATE_QUANT",
            Box::new(|t| change_line(t, alpha, |v| v["builds"][0]["quant"] = json!("Q6_K"))),
        ),
        (
            // An unquantised type is on the ladder for folder builds only (K-61): with `F16` on the
            // tree's ladder, a GGUF build labelled `F16` is still refused.
            "quant-unquantised-gguf",
            "C05_CANDIDATE_QUANT",
            Box::new(|t| {
                edit(
                    &t.join("policy/intents.yaml"),
                    "quant_ladder: [Q8_0,",
                    "quant_ladder: [F16, Q8_0,",
                );
                change_line(t, alpha, |v| v["builds"][0]["quant"] = json!("F16"));
            }),
        ),
        (
            "quant-order",
            "C05_CANDIDATE_QUANT",
            Box::new(|t| {
                change_line(t, alpha, |v| v["builds"].as_array_mut().unwrap().reverse());
            }),
        ),
        (
            "like",
            "C05_CANDIDATE_LIKE",
            Box::new(|t| change_line(t, alpha, |v| v["like"] = json!("model.example-model-1b"))),
        ),
        (
            "like-unknown",
            "C05_CANDIDATE_LIKE",
            Box::new(|t| {
                change_line(t, "example/model-1b-GGUF", |v| {
                    v["like"] = json!("model.no-such")
                });
            }),
        ),
        (
            "curated",
            "C05_CANDIDATE_CURATED",
            Box::new(|t| {
                change_line(t, alpha, |v| {
                    v["builds"][0]["sha256"] = json!("1".repeat(64))
                });
            }),
        ),
        (
            "url",
            "C06_CANDIDATE_URL",
            Box::new(|t| {
                let hosts = t.join("policy/hosts.yaml");
                put(&hosts, &text(&hosts).replace(HUB_FORM, ""));
            }),
        ),
        (
            "form",
            "C05_CANDIDATE_FORM",
            Box::new(|t| {
                let (file, _) = line_of(t, alpha);
                put(
                    &file,
                    &text(&file).replace("\"slot\":\"text\"", "\"slot\": \"text\""),
                );
            }),
        ),
        (
            "twice",
            "C05_CANDIDATE_ORDER",
            Box::new(|t| {
                let (file, _) = line_of(t, alpha);
                let twice = format!("{0}{0}", text(&file));
                put(&file, &twice);
            }),
        ),
        (
            "shard",
            "C05_CANDIDATE_SHARD",
            Box::new(|t| {
                let (file, _) = line_of(t, alpha);
                let other = (0..=255u8)
                    .map(|n| t.join(candidates::shard_rel(&format!("{n:02x}"))))
                    .find(|p| !p.exists())
                    .unwrap();
                std::fs::rename(&file, &other).unwrap();
            }),
        ),
        (
            "summary",
            "C05_CANDIDATES_STALE",
            Box::new(|t| {
                let s = t.join(candidates::SUMMARY_REL);
                put(&s, &text(&s).replace("\"builds\": 4", "\"builds\": 5"));
            }),
        ),
        (
            "no-summary",
            "C05_CANDIDATES_STALE",
            Box::new(|t| std::fs::remove_file(t.join(candidates::SUMMARY_REL)).unwrap()),
        ),
        (
            "no-table",
            "C01_CANDIDATE_SCHEMA",
            Box::new(|t| std::fs::remove_file(t.join("candidates/licences.yaml")).unwrap()),
        ),
        (
            "stray-file",
            "C05_UNEXPECTED_FILE",
            Box::new(|t| put(&t.join("candidates/hub/notes.txt"), "by hand\n")),
        ),
    ];
    for (name, code, edit) in cases {
        let t = generated(&format!("cand-bad-{name}"));
        assert_eq!(errors(&t), Vec::<String>::new(), "{name}: before the edit");
        edit(&t);
        let e = errors(&t);
        assert!(has(&e, code), "{name}: expected {code}, got {e:?}");
    }
}

/// The validator holds the tier to what the generator does (K-61): an unquantised type on the ladder
/// is never a GGUF build's label, though the ladder itself is valid with it.
#[test]
fn a_gguf_candidate_labelled_with_an_unquantised_type_is_refused() {
    for label in ["F16", "BF16", "F32"] {
        let t = generated(&format!("cand-unquantised-{label}"));
        edit(
            &t.join("policy/intents.yaml"),
            "quant_ladder: [Q8_0,",
            &format!("quant_ladder: [{label}, Q8_0,"),
        );
        assert_eq!(
            errors(&t),
            Vec::<String>::new(),
            "{label}: the ladder alone"
        );
        change_line(&t, ALPHA, |v| v["builds"][0]["quant"] = json!(label));
        let e = errors(&t);
        assert!(
            e.iter()
                .any(|e| e.starts_with("C05_CANDIDATE_QUANT") && e.contains("never labelled")),
            "{label}: {e:?}"
        );
    }
}

#[test]
fn two_lines_of_one_shard_are_sorted_and_differ_by_more_than_case() {
    let t = generated("cand-order");
    let (file, alpha) = line_of(&t, "Example-Org/Alpha-7B-GGUF");
    // The same repository in another letter case is in the same shard, and is the same candidate.
    let mut other = alpha.clone();
    other["repo"] = json!("EXAMPLE-ORG/Alpha-7B-GGUF");
    let (a, b) = (
        kb::util::canonical_json(&alpha),
        kb::util::canonical_json(&other),
    );
    put(&file, &format!("{b}{a}"));
    let e = errors(&t);
    assert!(
        e.iter()
            .any(|x| x.starts_with("C05_CANDIDATE_ORDER") && x.contains("twice")),
        "{e:?}"
    );
    // In byte order the upper-case name stands first; the other way round is out of order.
    put(&file, &format!("{a}{b}"));
    let e = errors(&t);
    assert!(
        e.iter()
            .any(|x| x.starts_with("C05_CANDIDATE_ORDER") && x.contains("stands after")),
        "{e:?}"
    );
}

// --- compile, sign, verify -----------------------------------------------------------------------

fn request<'a>(manifest: &'a Path, keys: &'a Keys) -> Request<'a> {
    Request {
        manifest,
        signature: None,
        keys,
        channel: None,
        now: CREATED + 86_400,
        min_release: None,
        bundle: None,
        unpacked: None,
        limits: kb::bundle::Limits::default(),
        allow_test: false,
    }
}

#[test]
fn the_tier_ships_beside_the_bundle_and_never_in_it() {
    let t = generated("cand-release");
    let tmp = temp_dir("cand-release-out");
    let out = tmp.join("out");
    let c = compile(&t, "edge", &out, 7);
    let manifest: Value = serde_json::from_str(&text(&c.manifest_path)).unwrap();

    // The signed manifest names the archive, with its hash, and how a build's URL is made.
    let block = &manifest["candidates"];
    assert_eq!(block["schema"], "ever-fire/candidates@1");
    assert_eq!((&block["count"], &block["builds"]), (&json!(3), &json!(4)));
    assert_eq!(block["read"], TODAY);
    assert_eq!(
        block["url"],
        "https://example.org/hub/{repo}/resolve/{revision}/{file}"
    );
    let named = &block["archives"][0];
    assert_eq!(named["name"], "kb-1-edge-7-candidates.tar.zst");
    let archive = std::fs::read(c.candidates_path.as_ref().unwrap()).unwrap();
    assert_eq!(named["bytes"], archive.len());
    assert_eq!(named["sha256"], kb::util::sha256_hex(&archive));

    // The archive is the bundle's own format and holds the shards as the checkout has them.
    let files = kb::bundle::unpack(&archive, kb::bundle::Limits::default()).unwrap();
    let shards: Vec<PathBuf> = lines(&t).into_iter().map(|(f, _)| f).collect();
    assert_eq!(files.len(), {
        let mut distinct = shards.clone();
        distinct.dedup();
        distinct.len()
    });
    for (path, bytes) in &files {
        assert_eq!(bytes, &std::fs::read(t.join(path)).unwrap(), "{path}");
    }
    assert_eq!(
        named["unpacked_bytes"],
        files.values().map(Vec::len).sum::<usize>()
    );
    assert_eq!(named["from"], &files.keys().next().unwrap()[15..17]);
    assert_eq!(named["to"], &files.keys().next_back().unwrap()[15..17]);

    // Nothing of the tier is in the bundle: no file, and no candidate in any index.
    let bundle = kb::bundle::unpack(
        &std::fs::read(&c.bundle_path).unwrap(),
        kb::bundle::Limits::default(),
    )
    .unwrap();
    assert!(bundle.keys().all(|p| !p.contains("candidates")));
    for (path, bytes) in &bundle {
        let text = String::from_utf8_lossy(bytes);
        assert!(!text.contains("Alpha-7B-GGUF"), "{path} names a candidate");
    }
    // And the bundle is byte for byte the one a tree without the tier compiles to.
    let bare = temp_dir("cand-release-bare");
    let plain = compile(&tree("cand-release-plain"), "edge", &bare, 7);
    assert_eq!(
        std::fs::read(&plain.bundle_path).unwrap(),
        std::fs::read(&c.bundle_path).unwrap()
    );

    // Signed and verified, the archive beside the manifest is checked with it.
    let (sk, pk) = throwaway_key(&tmp.join("keys"), "dev-test");
    verify::sign_manifest(&c.manifest_path, &sk, Role::Dev).unwrap();
    let mut keys = Keys::default();
    keys.add(Role::Dev, pk);
    let v = verify::verify(&request(&c.manifest_path, &keys)).unwrap();
    assert_eq!(v.candidates_checked, 1);

    // Compiled twice, the same archive.
    let again = temp_dir("cand-release-again");
    let c2 = compile(&t, "edge", &again, 7);
    assert_eq!(archive, std::fs::read(c2.candidates_path.unwrap()).unwrap());

    // An archive that is not the one the manifest names fails; one that is absent does not (it is
    // fetched on demand, never with the bundle).
    let path = c.candidates_path.unwrap();
    let mut changed = archive.clone();
    *changed.last_mut().unwrap() ^= 1;
    std::fs::write(&path, &changed).unwrap();
    match verify::verify(&request(&c.manifest_path, &keys)) {
        Err(f @ Failure::CandidatesMismatch(_)) => assert_eq!(f.code(), "CANDIDATES_HASH_MISMATCH"),
        other => panic!("expected a mismatch, got {other:?}"),
    }
    std::fs::remove_file(&path).unwrap();
    let v = verify::verify(&request(&c.manifest_path, &keys)).unwrap();
    assert_eq!(v.candidates_checked, 0);
}

// --- coverage ------------------------------------------------------------------------------------

#[test]
fn coverage_counts_the_three_ways_a_name_is_held_and_prints_no_name() {
    let t = generated("cand-coverage");
    let names = [
        "example/model-1b", // a curated entry's repository (and a candidate's base: counted once)
        "Example-Org/Alpha-7B", // a candidate's base
        "EXAMPLE/NC-GGUF",  // a candidate itself, in another letter case
        "example/nc-gguf",  // the same name again
        "nobody/nothing",   // in neither tier
        "",
        "# a comment",
    ];
    let c = candidates::coverage(&loaded(&t), names.iter().copied());
    assert_eq!(
        c,
        candidates::Coverage {
            names: 4,
            curated: 1,
            candidate: 1,
            base: 1,
            missing: 1,
        }
    );

    let list = temp_dir("cand-coverage-list").join("list.txt");
    put(&list, &names.join("\n"));
    let out = Command::new(kb_bin())
        .args(["candidates", "coverage", "--list"])
        .arg(&list)
        .arg("--root")
        .arg(&t)
        .output()
        .unwrap();
    assert!(out.status.success());
    let printed = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(printed.contains("names:     4"), "{printed}");
    assert!(printed.contains("held:      3 (75.0 %)"), "{printed}");
    assert!(printed.contains("in neither tier: 1"), "{printed}");
    for name in ["model-1b", "Alpha", "NC-GGUF", "nobody"] {
        assert!(
            !printed
                .to_ascii_lowercase()
                .contains(&name.to_ascii_lowercase()),
            "{printed}"
        );
    }
}

#[test]
fn coverage_with_the_cache_says_why_a_name_is_not_held_and_which_no_listing_names() {
    let (t, cache) = fetched("cand-gap");
    candidates::write(&t, &built(&t, &cache)).unwrap();
    let kb = loaded(&t);
    let names = [
        "Example-Org/Alpha-7B",        // held, as a candidate's base
        "example/no-licence-gguf",     // listed, and left out for its licence
        "EXAMPLE/custom-licence-GGUF", // listed, under a tag the table lacks
        "example/only-f16-GGUF",       // read, and holding no build
        "example/gone-GGUF",           // the hub would not give its record
        "example/private-GGUF",        // private
        "example/one", // one of two bases a repository names: no repository stands for it
        "nobody/nothing", // named by no listing
    ];
    let outcomes = candidates::outcomes(&kb, &cache, None).unwrap();
    let gap = candidates::gap(&kb, names.iter().copied(), &outcomes);
    let left: BTreeMap<String, usize> = [
        ("licence-unmapped", 1),
        ("no-build", 1),
        ("no-licence", 1),
        ("private", 1),
        ("unreadable", 1),
    ]
    .into_iter()
    .map(|(k, n)| (k.to_string(), n))
    .collect();
    assert_eq!(
        gap,
        candidates::Gap {
            left_out: left,
            not_listed: 2,
        }
    );

    // The verb prints the same counts, and no name.
    let list = temp_dir("cand-gap-list").join("list.txt");
    put(&list, &names.join("\n"));
    let out = Command::new(kb_bin())
        .args(["candidates", "coverage", "--list"])
        .arg(&list)
        .arg("--root")
        .arg(&t)
        .arg("--cache")
        .arg(cache.dir())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let printed = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(printed.contains("in neither tier: 7"), "{printed}");
    assert!(printed.contains("is left out: 5"), "{printed}");
    assert!(printed.contains("    no-build: 1"), "{printed}");
    assert!(
        printed.contains("no listed repository is it or says it was made from it: 2"),
        "{printed}"
    );
    for name in ["alpha", "only-f16", "nobody", "gone-gguf"] {
        assert!(!printed.to_ascii_lowercase().contains(name), "{printed}");
    }
}

// --- a listing asked without a task (D-K13-17, D-K13-18) ----------------------------------------

/// One listing of every repository that holds GGUF files: two tasks are taken, and a repository
/// with no task is taken when its file's architecture is on the list.
const SOURCES_WIDE: &str = r#"hub:
  api: "https://example.org/api/models"
  url: "https://example.org/hub/{repo}/resolve/{revision}/{file}"
  page: 10
listings:
  - { id: gguf, slot: text, filter: [gguf], tasks: [text-generation, image-text-to-text], untagged: true, sort: downloads, take: 10 }
architectures:
  engine: engine.example
  build: b100
  slots:
    text: [llama, example-arch]
  not_taken:
    - { names: [example-encoder], why: "Invented for the fixture: an encoder." }
limits:
  candidates: 25000
sources:
  - { url: "https://example.org/api", read: 2026-11-01 }
reviewed: 2026-11-01
"#;

fn wide_tree(name: &str) -> PathBuf {
    let t = tree(name);
    put(&t.join("candidates/sources.yaml"), SOURCES_WIDE);
    t
}

/// The hub as recorded for the wide listing: one page, and each record.
fn recorded_wide(sources: &Sources) -> Recorded {
    let mut hub = Recorded::default();
    let page = fixture("listing-wide.json");
    hub.answer(&sources.listing_url(&sources.listings[0]), 200, &[], &page);
    let records = fixture("records-wide.json");
    for entry in page.as_array().unwrap() {
        let (repo, sha) = (
            entry["id"].as_str().unwrap(),
            entry["sha"].as_str().unwrap(),
        );
        if let Some(r) = records.get(repo) {
            hub.answer(&sources.record_url(repo, sha), 200, &[], &r["body"]);
        }
    }
    hub
}

#[test]
fn a_listing_without_a_task_takes_its_tasks_and_tells_the_untagged_by_their_architecture() {
    let t = wide_tree("cand-wide");
    assert_eq!(errors(&t), Vec::<String>::new());
    let sources = Sources::of(&loaded(&t)).unwrap();
    // The hub is asked for every repository of the filter: no task in the query.
    let first = sources.listing_url(&sources.listings[0]);
    assert!(!first.contains("pipeline_tag="), "{first}");
    assert!(first.contains("expand=pipeline_tag"), "{first}");

    let cache = Cache::open(&temp_dir("cand-wide-cache"), &t).unwrap();
    let mut hub = recorded_wide(&sources);
    let done = run_fetch(
        &t,
        &cache,
        &mut hub,
        &mut Stopped::default(),
        FetchOptions::default(),
    )
    .unwrap();
    // The page, then five records: never the one of another task, nor the one with no licence.
    assert_eq!((done.requests, done.records, done.skipped), (6, 5, 2));
    assert!(done.complete);
    assert!(!hub.asked.iter().any(|u| u.contains("/speech-GGUF/")));
    assert!(!hub.asked.iter().any(|u| u.contains("no-licence")));

    let b = built(&t, &cache);
    let s = &b.summary;
    assert_eq!(s["listed"], json!({ "gguf": 7 }));
    assert_eq!(s["candidates"], 3);
    assert_eq!(
        s["left_out"],
        json!({ "architecture": 1, "no-architecture": 1, "no-licence": 1, "task": 1 })
    );
    assert_eq!(s["tasks_left_out"], json!({ "text-to-speech": 1 }));
    assert_eq!(s["architectures_left_out"], json!({ "picture-arch": 1 }));
    // A projector is no build under any task; the files of a repository left out for its
    // architecture are not counted.
    assert_eq!(s["files_left_out"], json!({ "projector": 1 }));
    candidates::write(&t, &b).unwrap();
    assert_eq!(errors(&t), Vec::<String>::new());

    // Under a task the hub's word is taken: no architecture, or the projector's, changes nothing
    // but what the line says. The projector's own is not the model's (D-K13-29).
    let (_, text_model) = line_of(&t, "example/text-GGUF");
    assert_eq!(text_model["slot"], "text");
    assert!(text_model.get("architecture").is_none());
    let (_, vision) = line_of(&t, "example/vision-GGUF");
    assert_eq!(vision["slot"], "text");
    for absent in ["architecture", "params", "context"] {
        assert!(vision.get(absent).is_none(), "{absent}");
    }
    assert_eq!(vision["base"], "example/vision");
    assert_eq!(vision["builds"].as_array().unwrap().len(), 1);
    assert_eq!(vision["builds"][0]["file"], "vision-Q8_0.gguf");
    // Under none, the file's own metadata says it.
    let (_, untagged) = line_of(&t, "example/untagged-llama-GGUF");
    assert_eq!(untagged["architecture"], "llama");
    assert_eq!(untagged["base"], "example/untagged-llama");
}

#[test]
fn a_listing_that_takes_tasks_alone_leaves_the_untagged_out() {
    let t = wide_tree("cand-wide-tasks");
    let sources = t.join("candidates/sources.yaml");
    put(&sources, &text(&sources).replace(" untagged: true,", ""));
    assert_eq!(errors(&t), Vec::<String>::new());
    let s = Sources::of(&loaded(&t)).unwrap();
    let cache = Cache::open(&temp_dir("cand-wide-tasks-cache"), &t).unwrap();
    let mut hub = recorded_wide(&s);
    let done = run_fetch(
        &t,
        &cache,
        &mut hub,
        &mut Stopped::default(),
        FetchOptions::default(),
    )
    .unwrap();
    // The page and the two repositories under a task that is taken.
    assert_eq!((done.requests, done.records, done.skipped), (3, 2, 5));
    let b = built(&t, &cache);
    assert_eq!(b.summary["candidates"], 2);
    assert_eq!(b.summary["left_out"], json!({ "no-task": 4, "task": 1 }));
    assert_eq!(b.summary["architectures_left_out"], json!({}));
}

#[test]
fn the_architecture_list_is_held_to_its_listing_and_to_the_engines_pin() {
    // A listing that takes the untagged with no architecture to tell them by.
    let t = wide_tree("cand-wide-no-list");
    let sources = t.join("candidates/sources.yaml");
    let whole = text(&sources);
    let block = whole
        .find("architectures:")
        .zip(whole.find("limits:"))
        .unwrap();
    put(
        &sources,
        &format!("{}{}", &whole[..block.0], &whole[block.1..]),
    );
    let e = errors(&t);
    assert!(
        e.iter()
            .any(|x| x.starts_with("C01_CANDIDATE_SCHEMA") && x.contains("no task")),
        "{e:?}"
    );

    // An engine that is no article.
    let t = wide_tree("cand-wide-no-engine");
    let sources = t.join("candidates/sources.yaml");
    put(
        &sources,
        &text(&sources).replace("engine.example", "engine.nowhere"),
    );
    let e = errors(&t);
    assert!(has(&e, "C05_UNRESOLVED_REF"), "{e:?}");

    // A list read at another build than the engine's pin: said, and no error, so that a pin can
    // move before the list is read again.
    let t = wide_tree("cand-wide-old-build");
    let sources = t.join("candidates/sources.yaml");
    put(
        &sources,
        &text(&sources).replace("build: b100", "build: b99"),
    );
    assert_eq!(errors(&t), Vec::<String>::new());
    let report = kb::checks::validate(&t, &options(None, None)).unwrap();
    let warned: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.code == "C05_CANDIDATE_ARCHITECTURES")
        .collect();
    assert_eq!(warned.len(), 1);
    assert_eq!(warned[0].severity, Severity::Warning);
    assert!(warned[0].message.contains("b100"), "{}", warned[0].message);
}

// --- the licence a card names behind the tag `other` (D-K13-21) -----------------------------------

/// Two listings: the repositories tagged `other`, asked with their cards, then every repository.
const SOURCES_NAMED: &str = r#"hub:
  api: "https://example.org/api/models"
  url: "https://example.org/hub/{repo}/resolve/{revision}/{file}"
  page: 10
listings:
  - { id: gguf-other, slot: text, filter: [gguf, "license:other"], task: text-generation, card: true, sort: downloads, take: 10 }
  - { id: gguf-text, slot: text, filter: [gguf], task: text-generation, sort: downloads, take: 10 }
limits:
  candidates: 25000
sources:
  - { url: "https://example.org/api", read: 2026-11-01 }
reviewed: 2026-11-01
"#;

const NAMED_ROW: &str = "  - { tag: other, name: example-research-1.0, spdx: LicenseRef-Example-Research-1.0, class: non-commercial, commercial: no, restricted: non-commercial, says: \"Invented for the fixture - research only.\" }\n";

fn named_tree(name: &str) -> PathBuf {
    let t = tree(name);
    put(&t.join("candidates/sources.yaml"), SOURCES_NAMED);
    let table = t.join("candidates/licences.yaml");
    put(
        &table,
        &text(&table).replace("sources:\n", &format!("{NAMED_ROW}sources:\n")),
    );
    t
}

/// A listing entry tagged `other`, with the licence its card names, if any.
fn other_entry(n: u8, repo: &str, name: Option<&str>) -> Value {
    let mut e = json!({
        "_id": format!("0000000000000000000002{n:02}"),
        "id": repo,
        "sha": n.to_string().repeat(40),
        "gated": false,
        "private": false,
        "disabled": false,
        "downloads": 5000 - u64::from(n),
        "pipeline_tag": "text-generation",
        "tags": ["gguf", "text-generation", "license:other"],
    });
    if let Some(name) = name {
        e["cardData"] =
            json!({ "license": "other", "license_name": name, "license_link": "LICENSE" });
    }
    e
}

fn other_record(entry: &Value, digit: &str) -> Value {
    json!({
        "id": entry["id"],
        "sha": entry["sha"],
        "tags": entry["tags"],
        "siblings": [{
            "rfilename": "model-Q4_K_M.gguf",
            "size": 1_000_000_000u64,
            "lfs": { "sha256": digit.repeat(64), "size": 1_000_000_000u64, "pointerSize": 135 },
        }],
    })
}

#[test]
fn a_licence_named_behind_the_tag_other_is_taken_by_its_name() {
    let t = named_tree("cand-named");
    assert_eq!(errors(&t), Vec::<String>::new());
    let sources = Sources::of(&loaded(&t)).unwrap();
    // Only the listing of the tag asks for the cards.
    let (other, all) = (
        sources.listing_url(&sources.listings[0]),
        sources.listing_url(&sources.listings[1]),
    );
    assert!(
        other.contains("filter=gguf&filter=license:other&"),
        "{other}"
    );
    assert!(other.ends_with("&expand=cardData"), "{other}");
    assert!(!all.contains("cardData"), "{all}");

    // The card's name is read whatever its case; another name, and no name, stay out.
    let named = other_entry(1, "example/named-GGUF", Some(" Example-Research-1.0 "));
    let foreign = other_entry(2, "example/foreign-GGUF", Some("someone-elses-terms"));
    let silent = other_entry(3, "example/silent-GGUF", None);
    let mut hub = Recorded::default();
    hub.answer(&other, 200, &[], &json!([named, foreign, silent]));
    // The second listing names the first one's repositories again, without their cards: a
    // repository two listings name is taken from the first, and counted once.
    let mut plain = other_entry(1, "example/named-GGUF", None);
    plain["downloads"] = json!(4999);
    hub.answer(&all, 200, &[], &json!([plain]));
    hub.answer(
        &sources.record_url("example/named-GGUF", &"1".repeat(40)),
        200,
        &[],
        &other_record(&named, "a"),
    );
    let cache = Cache::open(&temp_dir("cand-named-cache"), &t).unwrap();
    let done = run_fetch(
        &t,
        &cache,
        &mut hub,
        &mut Stopped::default(),
        FetchOptions::default(),
    )
    .unwrap();
    // Two pages and the one record: the same repository is not asked for twice.
    assert_eq!((done.requests, done.records, done.complete), (3, 1, true));

    let b = built(&t, &cache);
    let s = &b.summary;
    assert_eq!(s["candidates"], 1);
    assert_eq!(s["left_out"], json!({ "licence-unmapped": 2 }));
    assert_eq!(s["unmapped_tags"], json!({ "other": 2 }));
    assert_eq!(s["unmapped_names"], json!({ "someone-elses-terms": 1 }));
    assert_eq!(s["by_licence"], json!({ "other+example-research-1.0": 1 }));
    candidates::write(&t, &b).unwrap();
    assert_eq!(errors(&t), Vec::<String>::new());
    let (_, line) = line_of(&t, "example/named-GGUF");
    assert_eq!(
        line["licence"],
        json!({ "tag": "other", "name": "example-research-1.0", "spdx": "LicenseRef-Example-Research-1.0", "class": "non-commercial", "commercial": "no", "restricted": "non-commercial", "says": "Invented for the fixture - research only." })
    );

    // A line that says another name than the table's row is not the generator's.
    change_line(&t, "example/named-GGUF", |v| {
        v["licence"]["name"] = json!("someone-elses-terms");
    });
    let e = errors(&t);
    assert!(has(&e, "C11_CANDIDATE_LICENCE"), "{e:?}");

    // A name on a tag that is a licence by itself, a name not in lower case, and a name twice.
    let t = named_tree("cand-named-bad");
    let table = t.join("candidates/licences.yaml");
    put(
        &table,
        &text(&table).replace(
            NAMED_ROW,
            &format!(
                "{NAMED_ROW}{NAMED_ROW}{}{}",
                "  - { tag: mit, name: example-mit, spdx: MIT, class: permissive, commercial: yes, restricted: none }\n",
                "  - { tag: other, name: Example-Upper, spdx: LicenseRef-Example-Upper, class: permissive, commercial: yes, restricted: none }\n",
            ),
        ),
    );
    let e = errors(&t);
    assert_eq!(
        e.iter()
            .filter(|x| x.starts_with("C11_CANDIDATE_LICENCE"))
            .count(),
        3,
        "{e:?}"
    );
    // The name in upper case does not match the schema's form of a name either.
    assert!(has(&e, "C01_CANDIDATE_SCHEMA"), "{e:?}");
}

// --- one line for each base (D-K13-22) -----------------------------------------------------------

/// A listing entry of a conversion: the repository it says it was made from, if it says one.
fn conversion(n: u8, repo: &str, base: Option<&str>) -> Value {
    let mut tags = vec![
        json!("gguf"),
        json!("text-generation"),
        json!("license:mit"),
    ];
    if let Some(base) = base {
        tags.push(json!(format!("base_model:quantized:{base}")));
    }
    json!({
        "_id": format!("0000000000000000000003{n:02}"),
        "id": repo,
        "sha": n.to_string().repeat(40),
        "gated": false,
        "private": false,
        "disabled": false,
        "downloads": 9000 - u64::from(n),
        "pipeline_tag": "text-generation",
        "tags": tags,
    })
}

/// Its record, holding one GGUF file with that label.
fn conversion_record(entry: &Value, label: &str, digit: &str) -> Value {
    json!({
        "id": entry["id"],
        "sha": entry["sha"],
        "tags": entry["tags"],
        "siblings": [{
            "rfilename": format!("model-{label}.gguf"),
            "size": 2_000_000_000u64,
            "lfs": { "sha256": digit.repeat(64), "size": 2_000_000_000u64, "pointerSize": 135 },
        }],
    })
}

#[test]
fn one_line_stands_for_each_base_and_the_rest_are_never_asked_for() {
    let t = tree("cand-per-base");
    let sources_file = t.join("candidates/sources.yaml");
    let any_number = text(&sources_file);
    put(
        &sources_file,
        &any_number.replace(
            "  candidates: 25000\n",
            "  candidates: 25000\n  per_base: 1\n",
        ),
    );
    assert_eq!(errors(&t), Vec::<String>::new());
    let kb = loaded(&t);
    let sources = Sources::of(&kb).unwrap();
    let licences = Licences::of(&kb).unwrap();
    assert_eq!(sources.per_base, Some(1));

    // In the order of downloads: two conversions of one model; a conversion with no build and
    // then one with a build of a second model; a repository that names no base; and the first
    // model's own repository.
    let first = conversion(1, "example/a-first-GGUF", Some("example/a"));
    let second = conversion(2, "example/a-second-GGUF", Some("Example/A"));
    let empty = conversion(3, "example/b-empty-GGUF", Some("example/b"));
    let good = conversion(4, "example/b-good-GGUF", Some("example/b"));
    let alone = conversion(5, "example/c-GGUF", None);
    let itself = conversion(6, "example/a", None);
    let page = json!([first, second, empty, good, alone, itself]);
    let record_url =
        |e: &Value| sources.record_url(e["id"].as_str().unwrap(), e["sha"].as_str().unwrap());
    let hub_for = |sources: &Sources| {
        let mut hub = Batched::default();
        hub.inner.answer(
            &sources.listing_url(&sources.listings[0]),
            200,
            &[("RateLimit", "\"api\";r=400;t=100")],
            &page,
        );
        hub.inner.answer(
            &record_url(&first),
            200,
            &[],
            &conversion_record(&first, "Q4_K_M", "a"),
        );
        hub.inner.answer(
            &record_url(&second),
            200,
            &[],
            &conversion_record(&second, "Q4_K_M", "b"),
        );
        // No label of the ladder: no build. Its answer says the window is wide open.
        hub.inner.answer(
            &record_url(&empty),
            200,
            &[("RateLimit", "\"api\";r=300;t=90")],
            &conversion_record(&empty, "F16", "c"),
        );
        hub.inner.answer(
            &record_url(&good),
            200,
            &[],
            &conversion_record(&good, "Q8_0", "d"),
        );
        hub.inner.answer(
            &record_url(&alone),
            200,
            &[],
            &conversion_record(&alone, "Q4_K_M", "e"),
        );
        hub.inner.answer(
            &record_url(&itself),
            200,
            &[],
            &conversion_record(&itself, "Q4_K_M", "f"),
        );
        hub
    };

    let cache = Cache::open(&temp_dir("cand-per-base-cache"), &t).unwrap();
    let mut hub = hub_for(&sources);
    let mut chooser = candidates::Chooser::new(&kb, &sources, &licences, None).unwrap();
    let done = hub::fetch(
        &sources,
        &mut chooser,
        &cache,
        &mut hub,
        &mut Stopped::default(),
        FetchOptions::default(),
    )
    .unwrap();
    // The second conversion of the first model and that model's own repository are never asked
    // for. The second conversion of the second model is asked for only once the first has
    // answered that it holds no build, and then with the next repository on one connection.
    let asked: Vec<&str> = hub.inner.asked[1..]
        .iter()
        .map(|u| u.split('/').nth(6).unwrap())
        .collect();
    assert_eq!(
        asked,
        ["a-first-GGUF", "b-empty-GGUF", "b-good-GGUF", "c-GGUF"]
    );
    assert_eq!(hub.calls, vec![1, 1, 1, 2]);
    assert_eq!((done.requests, done.records, done.skipped), (5, 4, 2));
    assert!(done.complete);

    // The build reads exactly what the fetch asked for.
    let b = built(&t, &cache);
    assert_eq!(b.summary["candidates"], 3);
    assert_eq!(
        b.summary["left_out"],
        json!({ "base-held": 2, "no-build": 1 })
    );
    candidates::write(&t, &b).unwrap();
    assert_eq!(errors(&t), Vec::<String>::new());
    let held: Vec<String> = lines(&t)
        .into_iter()
        .map(|(_, v)| v["repo"].as_str().unwrap().to_string())
        .collect();
    for repo in [
        "example/a-first-GGUF",
        "example/b-good-GGUF",
        "example/c-GGUF",
    ] {
        assert!(held.iter().any(|r| r == repo), "{repo}: {held:?}");
    }

    // A second line for a model that has one is not the generator's.
    change_line(&t, "example/c-GGUF", |v| {
        v["base"] = json!("example/a");
    });
    let e = errors(&t);
    assert!(
        e.iter()
            .any(|x| x.starts_with("C05_CANDIDATE_LIMIT") && x.contains("example/a")),
        "{e:?}"
    );

    // The number is data: without it the same hub gives every repository that holds a build.
    let t = tree("cand-any-number");
    let kb = loaded(&t);
    let sources = Sources::of(&kb).unwrap();
    let licences = Licences::of(&kb).unwrap();
    let cache = Cache::open(&temp_dir("cand-any-number-cache"), &t).unwrap();
    let mut hub = hub_for(&sources);
    let mut chooser = candidates::Chooser::new(&kb, &sources, &licences, None).unwrap();
    hub::fetch(
        &sources,
        &mut chooser,
        &cache,
        &mut hub,
        &mut Stopped::default(),
        FetchOptions::default(),
    )
    .unwrap();
    let b = built(&t, &cache);
    assert_eq!(b.summary["candidates"], 5);
    assert_eq!(b.summary["left_out"], json!({ "no-build": 1 }));
}

/// A cache with one listing of these entries, and the record of each.
fn fetched_records(tree: &Path, name: &str, repositories: &[(Value, Value)]) -> Cache {
    let sources = Sources::of(&loaded(tree)).unwrap();
    let entries: Vec<&Value> = repositories.iter().map(|(entry, _)| entry).collect();
    let mut hub = Recorded::default();
    hub.answer(
        &sources.listing_url(&sources.listings[0]),
        200,
        &[],
        &json!(entries),
    );
    for (_, record) in repositories {
        let url = sources.record_url(
            record["id"].as_str().unwrap(),
            record["sha"].as_str().unwrap(),
        );
        hub.answer(&url, 200, &[], record);
    }
    let cache = Cache::open(&temp_dir(name), tree).unwrap();
    run_fetch(
        tree,
        &cache,
        &mut hub,
        &mut Stopped::default(),
        FetchOptions::default(),
    )
    .unwrap();
    cache
}

// --- a draft head is no build (D-K13-27) ---------------------------------------------------------

#[test]
fn a_draft_head_takes_neither_the_label_nor_the_place_of_a_model() {
    let t = tree("cand-draft-head");
    edit(
        &t.join("candidates/sources.yaml"),
        "  candidates: 25000\n",
        "  candidates: 25000\n  per_base: 1\n",
    );

    // One conversion holds its model and a head of the same label with a shorter path. Another
    // holds a head alone, and is more downloaded than the conversion that holds its model.
    let both = conversion(1, "example/a-GGUF", Some("example/a"));
    let head = conversion(2, "example/b-mtp-GGUF", Some("example/b"));
    let model = conversion(3, "example/b-GGUF", Some("example/b"));
    let head_file = |digit: &str| {
        json!({
            "rfilename": "mtp-Q4_K_M.gguf",
            "size": 100_000_000u64,
            "lfs": { "sha256": digit.repeat(64), "size": 100_000_000u64, "pointerSize": 135 },
        })
    };
    let mut both_record = conversion_record(&both, "Q4_K_M", "a");
    both_record["siblings"]
        .as_array_mut()
        .unwrap()
        .push(head_file("b"));
    let mut head_record = conversion_record(&head, "Q4_K_M", "c");
    head_record["siblings"] = json!([head_file("c")]);
    let model_record = conversion_record(&model, "Q4_K_M", "d");

    let cache = fetched_records(
        &t,
        "cand-draft-head-cache",
        &[
            (both, both_record),
            (head, head_record),
            (model, model_record),
        ],
    );

    let b = built(&t, &cache);
    assert_eq!(b.summary["files_left_out"], json!({ "draft-head": 2 }));
    assert_eq!(b.summary["left_out"], json!({ "no-build": 1 }));
    candidates::write(&t, &b).unwrap();
    assert_eq!(errors(&t), Vec::<String>::new());
    for repo in ["example/a-GGUF", "example/b-GGUF"] {
        let (_, line) = line_of(&t, repo);
        let files: Vec<&str> = line["builds"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b["file"].as_str().unwrap())
            .collect();
        assert_eq!(files, ["model-Q4_K_M.gguf"], "{repo}");
    }
}

// --- a fragment is no build, and no line speaks of one (D-K13-28, D-K13-29) ----------------------

#[test]
fn a_fragment_takes_no_label_and_a_line_says_only_what_holds_for_its_builds() {
    let t = tree("cand-fragment");
    let part = |name: &str, size: u64, digit: &str| {
        json!({
            "rfilename": name,
            "size": size,
            "lfs": { "sha256": digit.repeat(64), "size": size, "pointerSize": 135 },
        })
    };
    let repository = |n: u8, repo: &str, digit: &str, gguf: Value, other: Value| {
        let entry = conversion(n, repo, None);
        let mut record = conversion_record(&entry, "Q4_K_M", digit);
        record["gguf"] = gguf;
        record["siblings"].as_array_mut().unwrap().push(other);
        (entry, record)
    };
    // Each holds a whole model of four billion parameters, and the hub read another file.
    let read = |architecture: &str, total: u64, size: u64| json!({ "architecture": architecture, "total": total, "totalFileSize": size });
    let mut own = read("llama", 4_000_000_000, 8_000_000_000);
    own["context_length"] = json!(8192);
    let mut vocabulary = read("llama", 0, 700_000);
    vocabulary["context_length"] = json!(4096);
    let cache = fetched_records(
        &t,
        "cand-fragment-cache",
        &[
            repository(
                1,
                "example/own-GGUF",
                "a",
                own,
                part("model-F16.gguf", 8_000_000_000, "1"),
            ),
            repository(
                2,
                "example/adapter-GGUF",
                "b",
                read("llama", 9_000_000, 10_000_000),
                part("lora-Q4_K_M.gguf", 10_000_000, "2"),
            ),
            repository(
                3,
                "example/vocabulary-GGUF",
                "c",
                vocabulary,
                part("v-Q4_K_M.gguf", 700_000, "3"),
            ),
            repository(
                4,
                "example/projector-GGUF",
                "d",
                read("clip", 400_000_000, 800_000_000),
                part("mmproj-F16.gguf", 800_000_000, "4"),
            ),
        ],
    );

    let b = built(&t, &cache);
    assert_eq!(b.summary["candidates"], 4);
    assert_eq!(
        b.summary["files_left_out"],
        json!({ "fragment": 2, "off-ladder": 1, "projector": 1 })
    );
    candidates::write(&t, &b).unwrap();
    assert_eq!(errors(&t), Vec::<String>::new());

    // The fragments have the shorter paths, and take no label from the model beside them.
    let said = |repo: &str| {
        let (_, line) = line_of(&t, repo);
        assert_eq!(line["builds"].as_array().unwrap().len(), 1, "{repo}");
        assert_eq!(line["builds"][0]["file"], "model-Q4_K_M.gguf", "{repo}");
        ["architecture", "params", "context"].map(|field| line.get(field).cloned())
    };
    let llama = Some(json!("llama"));
    assert_eq!(
        said("example/own-GGUF"),
        [
            llama.clone(),
            Some(json!(4_000_000_000u64)),
            Some(json!(8192))
        ]
    );
    // The architecture of an adapter, or of a vocabulary, is the model's, and the licence is told
    // by it. A projector's is its own.
    assert_eq!(said("example/adapter-GGUF"), [llama.clone(), None, None]);
    assert_eq!(said("example/vocabulary-GGUF"), [llama, None, None]);
    assert_eq!(said("example/projector-GGUF"), [None, None, None]);
}

// --- the parts of models are kept, and are no models (D-K13-30) -----------------------------------

/// A file of a repository's record.
fn file_of(name: &str, size: u64, digit: &str) -> Value {
    json!({
        "rfilename": name,
        "size": size,
        "lfs": { "sha256": digit.repeat(64), "size": size, "pointerSize": 135 },
    })
}

/// A conversion of `example/<name>` whose repository holds these files.
fn holding(n: u8, name: &str, files: &[Value]) -> (Value, Value) {
    let entry = conversion(
        n,
        &format!("example/{name}-GGUF"),
        Some(&format!("example/{name}")),
    );
    let mut record = conversion_record(&entry, "Q4_K_M", "0");
    record["siblings"] = json!(files);
    (entry, record)
}

/// The lines of candidates/parts.jsonl.
fn parts_lines(tree: &Path) -> Vec<Value> {
    text(&tree.join(candidates::PARTS_REL))
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// A tree whose hub has a model with a head beside it, a head alone, and an adapter alone.
fn tree_with_parts(name: &str) -> PathBuf {
    let t = tree(name);
    let cache = fetched_records(
        &t,
        &format!("{name}-cache"),
        &[
            holding(
                1,
                "a-7B",
                &[
                    file_of("model-Q4_K_M.gguf", 4_000_000_000, "a"),
                    file_of("mtp-Q8_0.gguf", 100_000_000, "c"),
                    file_of("mtp-Q4_K_M.gguf", 50_000_000, "b"),
                ],
            ),
            holding(2, "b-7B", &[file_of("mtp-Q4_K_M.gguf", 60_000_000, "d")]),
            holding(3, "c-7B", &[file_of("c-lora-Q8_0.gguf", 70_000_000, "e")]),
        ],
    );
    candidates::write(&t, &built(&t, &cache)).unwrap();
    t
}

#[test]
fn a_part_is_kept_with_what_it_is_beside_its_model_or_alone() {
    let t = tree_with_parts("cand-parts");
    assert_eq!(errors(&t), Vec::<String>::new());

    let held = |line: &Value| -> Vec<(String, String)> {
        let files = line["files"].as_array().unwrap();
        files
            .iter()
            .map(|f| {
                (
                    f["kind"].as_str().unwrap().to_string(),
                    f["file"].as_str().unwrap().to_string(),
                )
            })
            .collect()
    };
    let said: Vec<(String, Vec<(String, String)>)> = parts_lines(&t)
        .iter()
        .map(|line| (line["base"].as_str().unwrap().to_string(), held(line)))
        .collect();
    let file = |kind: &str, path: &str| (kind.to_string(), path.to_string());
    assert_eq!(
        said,
        [
            (
                "example/a-7B".to_string(),
                vec![
                    file("draft-head", "mtp-Q4_K_M.gguf"),
                    file("draft-head", "mtp-Q8_0.gguf")
                ]
            ),
            (
                "example/b-7B".to_string(),
                vec![file("draft-head", "mtp-Q4_K_M.gguf")]
            ),
            (
                "example/c-7B".to_string(),
                vec![file("adapter", "c-lora-Q8_0.gguf")]
            ),
        ]
    );
    // None of them is offered as a model.
    let models: Vec<Value> = lines(&t).into_iter().map(|(_, line)| line).collect();
    assert_eq!(models.len(), 1);
    assert_eq!(models[0]["builds"].as_array().unwrap().len(), 1);
    assert_eq!(models[0]["builds"][0]["file"], "model-Q4_K_M.gguf");
    let summary: Value = serde_json::from_str(&text(&t.join(candidates::SUMMARY_REL))).unwrap();
    assert_eq!(
        summary["parts"],
        json!({ "repositories": 3, "files": { "adapter": 1, "draft-head": 3 } })
    );
}

#[test]
fn a_model_cut_in_two_leaves_its_place_to_a_whole_conversion() {
    let t = tree("cand-pieces");
    edit(
        &t.join("candidates/sources.yaml"),
        "  candidates: 25000\n",
        "  candidates: 25000\n  per_base: 1\n",
    );
    // The more downloaded conversion holds the layers and the table apart, and the hub read the
    // table.
    let pieces = [
        file_of("ple-a-Q8_0.gguf", 3_000_000_000, "a"),
        file_of("trunk40-a-Q4_K_M.gguf", 2_500_000_000, "b"),
    ];
    let (cut, mut cut_record) = holding(1, "a-7B", &pieces);
    cut_record["gguf"] = json!({
        "architecture": "llama",
        "total": 2_800_000_000u64,
        "totalFileSize": 3_000_000_000u64,
    });
    let next = conversion(2, "example/a-7B-whole-GGUF", Some("example/a-7B"));
    let next_record = conversion_record(&next, "Q4_K_M", "c");
    let cache = fetched_records(
        &t,
        "cand-pieces-cache",
        &[(cut, cut_record), (next, next_record)],
    );
    candidates::write(&t, &built(&t, &cache)).unwrap();
    assert_eq!(errors(&t), Vec::<String>::new());

    let models: Vec<Value> = lines(&t).into_iter().map(|(_, line)| line).collect();
    assert_eq!(models.len(), 1);
    assert_eq!(models[0]["repo"], "example/a-7B-whole-GGUF");
    let parts = parts_lines(&t);
    assert_eq!(parts.len(), 1);
    let kinds: Vec<&str> = parts[0]["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["piece", "piece"]);
}

#[test]
fn a_part_stays_until_its_repository_is_read_again() {
    let t = tree_with_parts("cand-parts-kept");
    let before = parts_lines(&t);
    // The next listing names the first repository, whose heads are gone, and not the others.
    let cache = fetched_records(
        &t,
        "cand-parts-kept-next",
        &[holding(
            1,
            "a-7B",
            &[file_of("model-Q4_K_M.gguf", 4_000_000_000, "a")],
        )],
    );
    let again = built(&t, &cache);
    candidates::write(&t, &again).unwrap();
    assert_eq!(parts_lines(&t), before[1..]);
    assert_eq!(errors(&t), Vec::<String>::new());
    assert_eq!(built(&t, &cache), again);

    // A licence the table no longer takes: its repositories leave, kept or not.
    edit(
        &t.join("candidates/licences.yaml"),
        "  - { tag: mit, spdx: MIT, class: permissive, commercial: yes, restricted: none }\n",
        "",
    );
    let b = built(&t, &cache);
    assert_eq!(b.parts, "");
    candidates::write(&t, &b).unwrap();
    assert!(!t.join(candidates::PARTS_REL).exists());
}

#[test]
fn a_line_of_parts_the_generator_does_not_write_is_refused() {
    let change = |name: &str, code: &str, change: &dyn Fn(&mut Vec<Value>)| {
        let t = tree_with_parts(name);
        let mut rows = parts_lines(&t);
        change(&mut rows);
        let text: String = rows.iter().map(kb::util::canonical_json).collect();
        put(&t.join(candidates::PARTS_REL), &text);
        let e = errors(&t);
        assert!(has(&e, code), "{name}: {e:?}");
    };
    change("parts-order", "C05_CANDIDATE_ORDER", &|rows| {
        rows.swap(0, 1);
    });
    change("parts-twice", "C05_CANDIDATE_ORDER", &|rows| {
        rows.insert(1, rows[0].clone());
    });
    change("parts-files", "C05_CANDIDATE_ORDER", &|rows| {
        rows[0]["files"].as_array_mut().unwrap().reverse();
    });
    change("parts-build", "C05_CANDIDATE_PART", &|rows| {
        rows[0]["files"][0]["file"] = json!("model-Q4_K_M.gguf");
    });
    change("parts-kind", "C01_CANDIDATE_SCHEMA", &|rows| {
        rows[0]["files"][0]["kind"] = json!("model");
    });
    change("parts-licence", "C11_CANDIDATE_LICENCE", &|rows| {
        rows[0]["licence"]["spdx"] = json!("Apache-2.0");
    });
    change("parts-stale", "C05_CANDIDATES_STALE", &|rows| {
        rows.pop();
    });
}

#[test]
fn a_release_holds_no_part_and_is_the_same_bytes_without_them() {
    let with = tree_with_parts("cand-parts-release");
    let without = tree_with_parts("cand-parts-none");
    std::fs::remove_file(without.join(candidates::PARTS_REL)).unwrap();
    let summary = without.join(candidates::SUMMARY_REL);
    let mut counts: Value = serde_json::from_str(&text(&summary)).unwrap();
    counts.as_object_mut().unwrap().remove("parts").unwrap();
    put(&summary, &counts.to_string());
    let release = |tree: &Path, out: &str| {
        let c = compile(tree, "edge", &temp_dir(out), 7);
        let bytes = |path: &Path| std::fs::read(path).unwrap();
        (
            bytes(&c.manifest_path),
            bytes(&c.bundle_path),
            bytes(c.candidates_path.as_deref().unwrap()),
        )
    };
    assert_eq!(
        release(&with, "cand-parts-release-out"),
        release(&without, "cand-parts-none-out")
    );
}

// --- the stricter licence holds (D-K13-23, D-K13-24, D-K13-25) ------------------------------------

/// Rows and families for the tests of the stricter licence: a publisher's terms, a second
/// publisher's terms of the same class, a licence that is held back, and three families.
const FAMILY_ROWS: &str = r#"  - { tag: example-terms, spdx: LicenseRef-Example-Terms, class: use-policy, commercial: limited, restricted: use-policy, says: "Invented for the fixture - no use for what a policy names." }
  - { tag: example-second-terms, spdx: LicenseRef-Example-Second-Terms, class: use-policy, commercial: limited, restricted: use-policy, says: "Invented for the fixture - a second policy." }
  - { tag: example-held, spdx: LicenseRef-Example-Held, class: non-commercial, commercial: no, restricted: non-commercial, hold: "Invented for the fixture: an open question.", says: "Invented for the fixture - held back." }
"#;

const FAMILIES: &str = r#"families:
  - { id: example-family, row: { tag: example-terms }, architectures: [example-arch], bases: ["Example-Owner/"] }
  - { id: example-closed, row: { tag: example-held }, bases: ["example-closed/"] }
  - { id: example-unnamed, bases: ["example-mixed/"] }
"#;

fn family_tree(name: &str) -> PathBuf {
    let t = tree(name);
    let table = t.join("candidates/licences.yaml");
    put(
        &table,
        &text(&table)
            .replace("tags:\n", &format!("{FAMILIES}tags:\n"))
            .replace("sources:\n", &format!("{FAMILY_ROWS}sources:\n")),
    );
    t
}

/// A listing entry under a licence tag, with the repository it says it was made from.
fn licensed(n: u8, repo: &str, tag: &str, base: Option<&str>) -> Value {
    let mut e = conversion(n, repo, base);
    let tags: Vec<Value> = e["tags"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| match t.as_str() {
            Some("license:mit") => json!(format!("license:{tag}")),
            _ => t.clone(),
        })
        .collect();
    e["tags"] = json!(tags);
    e
}

#[test]
fn the_stricter_of_the_claimed_licence_and_the_models_own_holds() {
    let t = family_tree("cand-stricter");
    assert_eq!(errors(&t), Vec::<String>::new());
    let kb = loaded(&t);
    let sources = Sources::of(&kb).unwrap();
    let licences = Licences::of(&kb).unwrap();

    // A permissive tag on a file that declares the family's architecture; a permissive tag on a
    // conversion of the family's model; the family's own tag on such a conversion; a tag stricter
    // than the family's licence; a publisher with several licences; a held licence as the tag,
    // and as the model's; and a second publisher's terms on a conversion of the family's model.
    let by_file = licensed(1, "example/by-file-GGUF", "mit", None);
    let by_base = licensed(
        2,
        "example/by-base-GGUF",
        "apache-2.0",
        Some("example-owner/Model"),
    );
    let agrees = licensed(
        3,
        "example/agrees-GGUF",
        "example-terms",
        Some("Example-Owner/Model-2"),
    );
    let stricter = licensed(4, "example/stricter-GGUF", "cc-by-nc-4.0", None);
    let unnamed = licensed(
        5,
        "example/unnamed-GGUF",
        "mit",
        Some("example-mixed/thing"),
    );
    let held = licensed(6, "example/held-GGUF", "example-held", None);
    let held_model = licensed(
        7,
        "example/held-model-GGUF",
        "mit",
        Some("example-closed/model"),
    );
    let stacked = licensed(
        8,
        "example/stacked-GGUF",
        "example-second-terms",
        Some("example-owner/Model-3"),
    );
    let page = json!([
        by_file, by_base, agrees, stricter, unnamed, held, held_model, stacked
    ]);

    let mut hub = Recorded::default();
    hub.answer(&sources.listing_url(&sources.listings[0]), 200, &[], &page);
    let with_architecture = |entry: &Value, digit: &str| {
        let mut r = conversion_record(entry, "Q4_K_M", digit);
        r["gguf"] = json!({ "architecture": "example-arch", "total": 1_000_000_000u64 });
        r
    };
    let url = |e: &Value| sources.record_url(e["id"].as_str().unwrap(), e["sha"].as_str().unwrap());
    hub.answer(&url(&by_file), 200, &[], &with_architecture(&by_file, "a"));
    hub.answer(
        &url(&by_base),
        200,
        &[],
        &conversion_record(&by_base, "Q4_K_M", "b"),
    );
    hub.answer(
        &url(&agrees),
        200,
        &[],
        &conversion_record(&agrees, "Q4_K_M", "c"),
    );
    hub.answer(
        &url(&stricter),
        200,
        &[],
        &with_architecture(&stricter, "d"),
    );

    let cache = Cache::open(&temp_dir("cand-stricter-cache"), &t).unwrap();
    let mut chooser = candidates::Chooser::new(&kb, &sources, &licences, None).unwrap();
    let done = hub::fetch(
        &sources,
        &mut chooser,
        &cache,
        &mut hub,
        &mut Stopped::default(),
        FetchOptions::default(),
    )
    .unwrap();
    // What the listing alone leaves out is never asked for: the four that are unclear or held.
    assert_eq!((done.requests, done.records, done.skipped), (5, 4, 4));

    let b = built(&t, &cache);
    let s = &b.summary;
    assert_eq!(s["candidates"], 4);
    assert_eq!(
        s["left_out"],
        json!({ "licence-held": 2, "licence-unclear": 2 })
    );
    assert_eq!(s["licence_held"], json!({ "example-held": 2 }));
    assert_eq!(
        s["licence_unclear"],
        json!({ "example-family": 1, "example-unnamed": 1 })
    );
    assert_eq!(
        s["by_model_licence"],
        json!({ "architecture+LicenseRef-Example-Terms": 1, "base+LicenseRef-Example-Terms": 1 })
    );
    candidates::write(&t, &b).unwrap();
    assert_eq!(errors(&t), Vec::<String>::new());

    // The tag stays the uploader's; the terms are the model's, and the line says what told so.
    let terms = json!({ "spdx": "LicenseRef-Example-Terms", "class": "use-policy", "commercial": "limited", "restricted": "use-policy", "says": "Invented for the fixture - no use for what a policy names." });
    let block = |tag: &str, extra: Value| {
        let mut b = terms.clone();
        b["tag"] = json!(tag);
        for (k, v) in extra.as_object().unwrap() {
            b[k] = v.clone();
        }
        b
    };
    let (_, line) = line_of(&t, "example/by-file-GGUF");
    assert_eq!(
        line["licence"],
        block(
            "mit",
            json!({ "by": "architecture", "model_licence": "LicenseRef-Example-Terms" })
        )
    );
    let (_, line) = line_of(&t, "example/by-base-GGUF");
    assert_eq!(
        line["licence"],
        block(
            "apache-2.0",
            json!({ "by": "base", "model_licence": "LicenseRef-Example-Terms" })
        )
    );
    // The same licence claimed and known: nothing was moved, and the model's licence is named.
    let (_, line) = line_of(&t, "example/agrees-GGUF");
    assert_eq!(
        line["licence"],
        block(
            "example-terms",
            json!({ "model_licence": "LicenseRef-Example-Terms" })
        )
    );
    // A claim stricter than the model's licence stands.
    let (_, line) = line_of(&t, "example/stricter-GGUF");
    assert_eq!(line["licence"]["class"], "non-commercial");
    assert_eq!(line["licence"]["model_licence"], "LicenseRef-Example-Terms");
    assert!(line["licence"].get("by").is_none());

    // The manifest carries what Fire says of every licence in the tier.
    let out = temp_dir("cand-stricter-out");
    let c = compile(&t, "edge", &out, 3);
    let manifest: Value = serde_json::from_str(&text(&c.manifest_path)).unwrap();
    assert_eq!(
        manifest["candidates"]["claim"],
        "Invented for the fixture: the uploader's claim, not checked."
    );

    // A line that keeps its tag's kinder terms against the model it points to is refused.
    change_line(&t, "example/by-file-GGUF", |v| {
        v["licence"] = json!({ "tag": "mit", "spdx": "MIT", "class": "permissive", "commercial": "yes", "restricted": "none" });
    });
    let e = errors(&t);
    assert!(has(&e, "C11_CANDIDATE_LICENCE"), "{e:?}");
}

#[test]
fn a_licence_table_says_what_it_restricts_and_orders_its_classes() {
    // A row that restricts and does not say what; a permissive row that says something.
    let t = family_tree("cand-says");
    let table = t.join("candidates/licences.yaml");
    put(
        &table,
        &text(&table)
            .replace(
                ", says: \"Invented for the fixture - no use for what a policy names.\"",
                "",
            )
            .replace(
                "  - { tag: mit, spdx: MIT, class: permissive, commercial: yes, restricted: none }\n",
                "  - { tag: mit, spdx: MIT, class: permissive, commercial: yes, restricted: none, says: \"Invented for the fixture - nothing to say.\" }\n",
            ),
    );
    let e = errors(&t);
    assert_eq!(
        e.iter()
            .filter(|x| x.starts_with("C11_CANDIDATE_LICENCE") && x.contains("says"))
            .count(),
        2,
        "{e:?}"
    );

    // A class with no place in the order; a family whose row is no row; a family nothing points to.
    let t = family_tree("cand-order");
    let table = t.join("candidates/licences.yaml");
    put(
        &table,
        &text(&table)
            .replace(
                "strictness: [permissive, use-policy, non-commercial]",
                "strictness: [permissive, non-commercial]",
            )
            .replace(
                "row: { tag: example-held }",
                "row: { tag: example-nowhere }",
            )
            .replace(
                "  - { id: example-unnamed, bases: [\"example-mixed/\"] }\n",
                "  - { id: example-unnamed }\n",
            ),
    );
    let e = errors(&t);
    for said in [
        "where the class `use-policy` stands",
        "is no row of this table",
        "nothing points to it",
    ] {
        assert!(
            e.iter()
                .any(|x| x.starts_with("C11_CANDIDATE_LICENCE") && x.contains(said)),
            "{said}: {e:?}"
        );
    }
}

// --- deeper, and faster -------------------------------------------------------------------------

#[test]
fn a_raised_take_goes_on_from_the_next_page() {
    let t = tree("cand-deeper");
    let sources = t.join("candidates/sources.yaml");
    put(&sources, &text(&sources).replace("take: 9", "take: 5"));
    let cache = Cache::open(&temp_dir("cand-deeper-cache"), &t).unwrap();
    let mut clock = Stopped::default();
    let s = Sources::of(&loaded(&t)).unwrap();
    let mut hub = recorded(&s);
    let done = run_fetch(&t, &cache, &mut hub, &mut clock, FetchOptions::default()).unwrap();
    // The first page is as deep as the listing is asked: the second is not read.
    assert_eq!((done.pages, done.complete), (1, true));
    assert_eq!(
        built(&t, &cache).summary["listed"],
        json!({ "gguf-text": 5 })
    );

    // The number is raised. A build of the old cache is refused: it would be the shallower set
    // under the deeper number.
    put(&sources, &text(&sources).replace("take: 5", "take: 9"));
    let build = candidates::build(&loaded(&t), &cache, &BuildOptions::default());
    assert!(build.unwrap_err().contains("no complete listing"));
    // The fetch goes on from the page the first one named, and asks the first page never again.
    let s = Sources::of(&loaded(&t)).unwrap();
    let mut hub = recorded(&s);
    let done = run_fetch(&t, &cache, &mut hub, &mut clock, FetchOptions::default()).unwrap();
    assert_eq!(hub.asked[0], PAGE_2);
    assert_eq!((done.pages, done.cached, done.complete), (1, 2, true));
    assert_eq!(
        built(&t, &cache).summary["listed"],
        json!({ "gguf-text": 9 })
    );
}

/// A transport that records how many requests each call carried, and answers from a table.
#[derive(Default)]
struct Batched {
    inner: Recorded,
    calls: Vec<usize>,
}

impl Transport for Batched {
    fn get(&mut self, url: &str) -> Result<Response, String> {
        self.calls.push(1);
        self.inner.get(url)
    }
    fn get_many(&mut self, urls: &[String]) -> Vec<Result<Response, String>> {
        self.calls.push(urls.len());
        urls.iter().map(|url| self.inner.get(url)).collect()
    }
}

#[test]
fn records_share_a_connection_as_far_as_the_window_has_room() {
    let t = wide_tree("cand-batch");
    let kb = loaded(&t);
    let sources = Sources::of(&kb).unwrap();
    let licences = Licences::of(&kb).unwrap();
    let cache = Cache::open(&temp_dir("cand-batch-cache"), &t).unwrap();
    let mut hub = Batched {
        inner: recorded_wide(&sources),
        calls: Vec::new(),
    };
    // The page says five requests are left of the window: three records may follow it, two
    // staying in reserve. The second of them is refused once (the window closed under it), and
    // the answer after the wait says the window is open again.
    let first = sources.listing_url(&sources.listings[0]);
    hub.inner.answers.remove(&first);
    hub.inner.answer(
        &first,
        200,
        &[("RateLimit", "\"api\";r=5;t=30")],
        &fixture("listing-wide.json"),
    );
    let records = fixture("records-wide.json");
    let vision = sources.record_url("example/vision-GGUF", &"2".repeat(40));
    hub.inner.answers.remove(&vision);
    hub.inner.answer(
        &vision,
        429,
        &[("RateLimit", "\"api\";r=0;t=7")],
        &json!({}),
    );
    hub.inner.answer(
        &vision,
        200,
        &[("RateLimit", "\"api\";r=400;t=290")],
        &records["example/vision-GGUF"]["body"],
    );
    let mut clock = Stopped::default();
    let mut chooser = candidates::Chooser::new(&kb, &sources, &licences, None).unwrap();
    let done = hub::fetch(
        &sources,
        &mut chooser,
        &cache,
        &mut hub,
        &mut clock,
        FetchOptions::default(),
    )
    .unwrap();
    // The page alone; three records; the refused one alone, the window not being known after a
    // refusal; then the last two together.
    assert_eq!(hub.calls, vec![1, 3, 1, 2]);
    assert_eq!(clock.slept, vec![8]);
    assert_eq!((done.requests, done.records, done.complete), (7, 5, true));
    // The same cache as one request at a time gives: the same build.
    let (plain_tree, plain) = {
        let t = wide_tree("cand-batch-plain");
        let cache = Cache::open(&temp_dir("cand-batch-plain-cache"), &t).unwrap();
        let mut hub = recorded_wide(&Sources::of(&loaded(&t)).unwrap());
        run_fetch(
            &t,
            &cache,
            &mut hub,
            &mut Stopped::default(),
            FetchOptions::default(),
        )
        .unwrap();
        (t, cache)
    };
    assert_eq!(built(&t, &cache), built(&plain_tree, &plain));
}

// --- the repository itself -----------------------------------------------------------------------

#[test]
fn the_real_sources_ask_only_the_hub_and_only_for_metadata() {
    let kb = loaded(&repo_root());
    let sources = Sources::of(&kb).unwrap();
    Licences::of(&kb).unwrap();
    assert!(!candidates::ladder(&kb).is_empty());
    let listing = sources.listing_url(&sources.listings[0]);
    let record = sources.record_url("owner/name", &"0".repeat(40));
    for url in [&listing, &record] {
        assert!(sources.owns(url), "{url}");
        assert!(
            url.starts_with("https://huggingface.co/api/models"),
            "{url}"
        );
        assert!(!url.contains("/resolve/"), "{url}");
    }
    assert!(record.contains("blobs=true"));
    assert!(!sources.owns("https://huggingface.co/api/modelsX"));
    assert!(!sources.owns("https://huggingface.co/owner/name/resolve/main/file.gguf"));
}
