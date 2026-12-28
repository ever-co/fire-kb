//! `kb candidates fetch`: the one verb of the tools that reads a network (spec K13, D-K13-13,
//! D-K13-14).
//!
//! It reads the model hub's public API — the listings `candidates/sources.yaml` names, then one
//! record per listed repository at the commit the listing gave — and writes every answer into a
//! cache folder outside the knowledge base's tree. It asks for metadata only: a file's size and
//! SHA-256 are in its repository's record, and no file is ever requested.
//!
//! - **Resumable.** A listing interrupted between two pages goes on from the next page, and a
//!   record already in the cache is never asked for again: a record is keyed by repository and
//!   commit, and a commit does not change.
//! - **Paced.** The hub states what is left of its limit in every answer (`RateLimit`); the fetch
//!   waits for the window to reopen before it would run out, and after a 429.
//! - **Confined.** Every URL begins with the API address of the sources file, the link to a
//!   listing's next page included; no redirect is followed.
//!
//! No HTTP or TLS library is linked (`deny.toml` refuses them, so that validation, compilation
//! and verification cannot reach a network by any path). The transport is the system's `curl`,
//! started with a fixed argument list per request: once for a listing page, and once for a batch
//! of records, so that a batch shares one connection (opening one costs five times the request).
//! The network and the clock are traits, so the tests run against recorded answers and never open
//! a connection or wait.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::candidates::{Listing, Sources};
use crate::util::{civil_from_days, sha256_hex, today_days};

/// How the client names itself to the hub: a generic word, and nothing about who runs it.
const USER_AGENT: &str = "kb-candidates";
/// Requests kept back from the window, so another process on the same address is not starved.
const RESERVE: u64 = 2;
/// How often one request is tried before the fetch stops (it can be run again).
const ATTEMPTS: u64 = 5;
/// The most records asked over one connection. A request is some 700 characters of a command
/// line, and the shortest limit of one is 32,767.
const BATCH: usize = 20;

/// An HTTP answer: the status, the headers of the final response, the decoded body.
#[derive(Debug, Clone, Default)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Response {
    /// The first header of that name, case not regarded.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// The network, behind a trait: `Curl` in the program, a recorded fake in the tests.
pub trait Transport {
    fn get(&mut self, url: &str) -> Result<Response, String>;

    /// Several requests, over one connection where the transport can; the answers in the order
    /// asked, one per URL.
    fn get_many(&mut self, urls: &[String]) -> Vec<Result<Response, String>> {
        urls.iter().map(|url| self.get(url)).collect()
    }
}

/// The clock, behind a trait: a test never waits a length of time.
pub trait Clock {
    fn sleep(&mut self, seconds: u64);
    /// Today, UTC, as `YYYY-MM-DD`.
    fn today(&self) -> String;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn sleep(&mut self, seconds: u64) {
        std::thread::sleep(std::time::Duration::from_secs(seconds));
    }
    fn today(&self) -> String {
        let (y, m, d) = civil_from_days(today_days());
        format!("{y:04}-{m:02}-{d:02}")
    }
}

/// The system's `curl`: one process per call, and one connection for the requests of a call.
pub struct Curl {
    tmp: PathBuf,
}

/// The arguments of every request, the same whatever is asked (D-K13-14).
const CURL_REQUEST: &[&str] = &[
    "--silent",
    "--show-error",
    "--globoff",
    "--proto",
    "=https",
    "--tlsv1.2",
    "--max-redirs",
    "0",
    "--compressed",
    "--connect-timeout",
    "30",
    "--max-time",
    "120",
    // No answer of the API is near this; an endless one is cut.
    "--max-filesize",
    "67108864",
    "--user-agent",
    USER_AGENT,
    // One line per request: the status, and what curl itself made of the transfer.
    "--write-out",
    "%{http_code} %{exitcode}\n",
];

impl Curl {
    /// `tmp` holds the files of the requests in flight; it is a folder of the cache.
    pub fn new(tmp: &Path) -> Result<Curl, String> {
        std::fs::create_dir_all(tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
        Ok(Curl {
            tmp: tmp.to_path_buf(),
        })
    }

    /// Where the headers and the body of the request at `place` of a call are written.
    fn files(&self, place: usize) -> (PathBuf, PathBuf) {
        (
            self.tmp.join(format!("head-{place}")),
            self.tmp.join(format!("body-{place}")),
        )
    }
}

impl Transport for Curl {
    fn get(&mut self, url: &str) -> Result<Response, String> {
        self.get_many(&[url.to_string()])
            .pop()
            .unwrap_or_else(|| Err("curl gave no answer".to_string()))
    }

    fn get_many(&mut self, urls: &[String]) -> Vec<Result<Response, String>> {
        let all = |e: String| urls.iter().map(|_| Err(e.clone())).collect::<Vec<_>>();
        let mut curl = Command::new("curl");
        // First, so that no configuration file of the account that runs this can add a proxy, a
        // header or another option to a request.
        curl.arg("--disable");
        for (place, url) in urls.iter().enumerate() {
            let (head, body) = self.files(place);
            for f in [&head, &body] {
                let _ = std::fs::remove_file(f);
            }
            if place > 0 {
                // A request of its own with options of its own, on the connection of the last.
                curl.arg("--next");
            }
            curl.args(CURL_REQUEST)
                .arg("--dump-header")
                .arg(&head)
                .arg("--output")
                .arg(&body)
                .arg(url);
        }
        let out = match curl.output() {
            Ok(out) => out,
            Err(e) => return all(format!("cannot start curl: {e}")),
        };
        let said = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let printed = String::from_utf8_lossy(&out.stdout).to_string();
        let lines: Vec<&str> = printed.lines().collect();
        if lines.len() != urls.len() {
            return all(format!("curl: {said}"));
        }
        lines
            .iter()
            .enumerate()
            .map(|(place, line)| {
                let mut words = line.split_whitespace();
                let status = words.next().and_then(|w| w.parse::<u16>().ok());
                let exit = words.next().and_then(|w| w.parse::<i32>().ok());
                let (Some(status), Some(0)) = (status, exit) else {
                    return Err(format!("curl: {said}"));
                };
                let (head, body) = self.files(place);
                Ok(Response {
                    status,
                    headers: parse_headers(&String::from_utf8_lossy(
                        &std::fs::read(&head).unwrap_or_default(),
                    )),
                    body: std::fs::read(&body).unwrap_or_default(),
                })
            })
            .collect()
    }
}

/// The header lines of the last response in a header dump.
pub fn parse_headers(dump: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in dump.lines() {
        if line.starts_with("HTTP/") {
            out.clear();
        } else if let Some((name, value)) = line.split_once(':') {
            out.push((name.trim().to_string(), value.trim().to_string()));
        }
    }
    out
}

/// The URL a `Link` header names as the next page.
pub fn next_link(header: &str) -> Option<String> {
    header.split(',').find_map(|part| {
        let (target, params) = part.split_once(';')?;
        let is_next = params
            .split(';')
            .any(|p| p.trim().replace('"', "") == "rel=next");
        let url = target.trim().strip_prefix('<')?.strip_suffix('>')?;
        is_next.then(|| url.to_string())
    })
}

/// What is left of the hub's window and the seconds until it reopens, from a `RateLimit` header
/// (`"api";r=499;t=279`).
pub fn rate_limit(header: &str) -> Option<(u64, u64)> {
    let mut left = None;
    let mut reset = None;
    for part in header.split(';') {
        match part.trim().split_once('=') {
            Some(("r", n)) => left = n.trim().parse().ok(),
            Some(("t", n)) => reset = n.trim().parse().ok(),
            _ => {}
        }
    }
    Some((left?, reset?))
}

/// Where a listing stands in the cache.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListingState {
    /// The URL of its first page: a listing asked another way is another listing.
    pub query: String,
    /// The day its first page was read.
    pub read: String,
    pub pages: usize,
    pub listed: usize,
    /// The page to ask next; `None` once the hub named none.
    pub next: Option<String>,
    pub done: bool,
}

impl ListingState {
    /// Whether the listing is read as deep as `take` asks, or to its end. A listing that was
    /// complete for a smaller `take` goes on from its next page when the number is raised.
    pub fn complete(&self, take: usize) -> bool {
        self.done && (self.next.is_none() || self.listed >= take)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub listings: BTreeMap<String, ListingState>,
}

/// A repository's record as the cache keeps it: the status the hub answered with, and the answer.
#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    pub status: u16,
    pub body: Value,
}

/// The cache folder: every hub answer, and where each listing stands.
#[derive(Debug, Clone)]
pub struct Cache {
    dir: PathBuf,
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

impl Cache {
    /// Opens (and makes) the cache folder. Refuses one inside the knowledge base's tree: hub
    /// answers are not content, and a checkout must never be able to ship or commit them.
    pub fn open(dir: &Path, root: &Path) -> Result<Cache, String> {
        let inside = |dir: &Path, root: &Path| dir.starts_with(root);
        let lexical =
            |p: &Path| std::path::absolute(p).map_err(|e| format!("{}: {e}", p.display()));
        if inside(&lexical(dir)?, &lexical(root)?) {
            return Err(format!(
                "the cache folder {} is inside the knowledge base at {}: name one outside it",
                dir.display(),
                root.display()
            ));
        }
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let real = |p: &Path| {
            p.canonicalize()
                .map_err(|e| format!("{}: {e}", p.display()))
        };
        if inside(&real(dir)?, &real(root)?) {
            return Err(format!(
                "the cache folder {} resolves to a place inside the knowledge base",
                dir.display()
            ));
        }
        Ok(Cache {
            dir: dir.to_path_buf(),
        })
    }

    /// The folder the cache is in.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Where the transport keeps the request in flight.
    pub fn tmp(&self) -> PathBuf {
        self.dir.join("tmp")
    }

    pub fn state(&self) -> State {
        std::fs::read_to_string(self.dir.join("state.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    fn save(&self, state: &State) -> Result<(), String> {
        let text = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
        write_atomic(&self.dir.join("state.json"), text.as_bytes())
    }

    fn listing_dir(&self, id: &str) -> PathBuf {
        self.dir.join("listing").join(id)
    }

    fn page_path(&self, id: &str, page: usize) -> PathBuf {
        self.listing_dir(id).join(format!("{page:05}.json"))
    }

    /// The pages of a listing, in order, each the repositories the hub listed on it.
    pub fn pages(&self, id: &str) -> Result<Vec<Vec<Value>>, String> {
        let pages = self.state().listings.get(id).map_or(0, |st| st.pages);
        let mut out = Vec::with_capacity(pages);
        for n in 1..=pages {
            let path = self.page_path(id, n);
            let text =
                std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            let page: Vec<Value> =
                serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
            out.push(page);
        }
        Ok(out)
    }

    fn record_path(&self, repo: &str, revision: &str) -> PathBuf {
        let key = sha256_hex(format!("{}@{revision}", repo.to_ascii_lowercase()).as_bytes());
        self.dir
            .join("record")
            .join(&key[..2])
            .join(format!("{key}.json"))
    }

    /// The record of a repository at a commit, if the cache holds it.
    pub fn record(&self, repo: &str, revision: &str) -> Option<Record> {
        let text = std::fs::read_to_string(self.record_path(repo, revision)).ok()?;
        let v: Value = serde_json::from_str(&text).ok()?;
        Some(Record {
            status: u16::try_from(v.get("status")?.as_u64()?).ok()?,
            body: v.get("body").cloned().unwrap_or(Value::Null),
        })
    }

    /// Keeps a record. The chat template is dropped from it: nothing here reads it, and it is
    /// most of the answer's bytes.
    pub fn put_record(
        &self,
        repo: &str,
        revision: &str,
        status: u16,
        mut body: Value,
    ) -> Result<(), String> {
        if let Some(gguf) = body.get_mut("gguf").and_then(Value::as_object_mut) {
            gguf.remove("chat_template");
        }
        let v = json!({ "repo": repo, "revision": revision, "status": status, "body": body });
        write_atomic(&self.record_path(repo, revision), v.to_string().as_bytes())
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct FetchOptions {
    /// Read every listing again from its first page (the weekly refresh). Records stay.
    pub relist: bool,
    /// Stop cleanly after this many requests; the next run goes on.
    pub max_requests: Option<u64>,
}

/// What a fetch did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fetched {
    pub requests: u64,
    pub pages: u64,
    pub records: u64,
    /// Records the cache already held.
    pub cached: u64,
    /// Listed repositories whose record is not worth asking for (left out by the listing alone).
    pub skipped: u64,
    /// Records the hub would not give.
    pub unreadable: u64,
    pub waited_s: u64,
    /// Nothing is left to ask: `kb candidates build` has all it needs.
    pub complete: bool,
}

struct Session<'a> {
    sources: &'a Sources,
    transport: &'a mut dyn Transport,
    clock: &'a mut dyn Clock,
    opts: FetchOptions,
    left: Option<(u64, u64)>,
    done: Fetched,
}

impl Session<'_> {
    fn wait(&mut self, seconds: u64) {
        self.clock.sleep(seconds);
        self.done.waited_s += seconds;
    }

    /// One paced request. `None`: the request budget is spent.
    fn get(&mut self, url: &str) -> Result<Option<Response>, String> {
        Ok(self.get_many(&[url.to_string()])?.pop().flatten())
    }

    /// Paced requests, as many over one connection as the hub's window has room for. Each URL's
    /// place holds its answer, or `None`: the request budget was spent before it was answered.
    fn get_many(&mut self, urls: &[String]) -> Result<Vec<Option<Response>>, String> {
        if let Some(url) = urls.iter().find(|url| !self.sources.owns(url)) {
            return Err(format!(
                "refusing a request outside the API address of candidates/sources.yaml: {url}"
            ));
        }
        let mut out: Vec<Option<Response>> = urls.iter().map(|_| None).collect();
        let mut tries = vec![0u64; urls.len()];
        loop {
            let mut todo: Vec<usize> = (0..urls.len()).filter(|i| out[*i].is_none()).collect();
            if todo.is_empty() {
                return Ok(out);
            }
            if let Some(max) = self.opts.max_requests {
                let room = usize::try_from(max.saturating_sub(self.done.requests)).unwrap_or(0);
                if room == 0 {
                    return Ok(out);
                }
                todo.truncate(room);
            }
            // The window: never more requests than it has left, a wait for it to reopen before
            // it would run out, and one request alone while what is left of it is not known.
            match self.left.take() {
                Some((left, reset)) if left <= RESERVE => {
                    self.wait(reset + 1);
                    todo.truncate(1);
                }
                Some((left, _)) => {
                    todo.truncate(usize::try_from(left - RESERVE).unwrap_or(1));
                }
                None => todo.truncate(1),
            }
            let batch: Vec<String> = todo.iter().map(|i| urls[*i].clone()).collect();
            self.done.requests += batch.len() as u64;
            let answers = self.transport.get_many(&batch);
            if answers.len() != batch.len() {
                return Err(format!(
                    "the transport answered {} of {} requests",
                    answers.len(),
                    batch.len()
                ));
            }
            let mut wait = 0u64;
            for (i, answer) in todo.into_iter().zip(answers) {
                tries[i] += 1;
                let last = tries[i] >= ATTEMPTS;
                match answer {
                    Err(e) if last => return Err(format!("{}: {e}", urls[i])),
                    Err(_) => wait = wait.max(5 * tries[i]),
                    Ok(resp) => {
                        if let Some(window) = resp.header("RateLimit").and_then(rate_limit) {
                            self.left = Some(window);
                        }
                        if resp.status == 429 {
                            let stated = resp
                                .header("Retry-After")
                                .and_then(|s| s.trim().parse::<u64>().ok());
                            let reset = self.left.take().map(|(_, reset)| reset);
                            wait = wait.max(stated.or(reset).unwrap_or(60) + 1);
                        } else if resp.status >= 500 {
                            wait = wait.max(5 * tries[i]);
                        } else {
                            out[i] = Some(resp);
                            continue;
                        }
                        if last {
                            return Err(format!(
                                "{}: no answer after {ATTEMPTS} attempts",
                                urls[i]
                            ));
                        }
                    }
                }
            }
            if wait > 0 {
                self.wait(wait);
            }
        }
    }
}

/// What chooses the records worth asking for, entry by entry in the listings' order.
pub trait Choice {
    /// A word shared by entries of which one may make the others needless — the conversions of
    /// one model, where the selection holds one. An entry is considered only once every entry of
    /// its group before it has its answer. `None`: it stands alone.
    fn group(&self, listing: &Listing, entry: &Value) -> Option<String>;
    /// The repository and commit whose record is worth asking for, or `None`.
    fn wanted(&mut self, listing: &Listing, entry: &Value) -> Option<(String, String)>;
    /// The record of an entry `wanted` named: the hub's answer, or what the cache held. Called in
    /// the listing's order.
    fn answered(&mut self, listing: &Listing, entry: &Value, record: &Record);
}

/// An entry whose record is asked for or held, waiting to be settled in the listing's order.
struct Item {
    entry: Value,
    repo: String,
    revision: String,
    held: Option<Record>,
}

/// Asks for the records the items lack, on one connection, and hands every record to the choice
/// in the items' order. `false`: the request budget was spent before all were answered.
fn settle(
    s: &mut Session<'_>,
    cache: &Cache,
    choice: &mut dyn Choice,
    listing: &Listing,
    items: &mut Vec<Item>,
) -> Result<bool, String> {
    let urls: Vec<String> = items
        .iter()
        .filter(|item| item.held.is_none())
        .map(|item| s.sources.record_url(&item.repo, &item.revision))
        .collect();
    let mut answers = if urls.is_empty() {
        Vec::new()
    } else {
        s.get_many(&urls)?
    }
    .into_iter();
    for item in items.drain(..) {
        let record = match item.held {
            Some(record) => record,
            None => {
                let Some(resp) = answers.next().flatten() else {
                    return Ok(false);
                };
                let body = if resp.status == 200 {
                    serde_json::from_slice(&resp.body).unwrap_or(Value::Null)
                } else {
                    Value::Null
                };
                // An answer that is no record (gone, renamed, closed without an account, or not
                // JSON) is kept as such, so the repository is counted and not asked for again at
                // this commit.
                let status = if resp.status == 200 && !body.is_object() {
                    0
                } else {
                    resp.status
                };
                if status == 200 {
                    s.done.records += 1;
                } else {
                    s.done.unreadable += 1;
                }
                cache.put_record(&item.repo, &item.revision, status, body)?;
                // As the cache gives it back: what `build` will read.
                cache
                    .record(&item.repo, &item.revision)
                    .ok_or_else(|| format!("the cache did not keep the record of {}", item.repo))?
            }
        };
        choice.answered(listing, &item.entry, &record);
    }
    Ok(true)
}

/// Reads the listings and the records into the cache.
pub fn fetch(
    sources: &Sources,
    choice: &mut dyn Choice,
    cache: &Cache,
    transport: &mut dyn Transport,
    clock: &mut dyn Clock,
    opts: FetchOptions,
) -> Result<Fetched, String> {
    let mut s = Session {
        sources,
        transport,
        clock,
        opts,
        left: None,
        done: Fetched::default(),
    };
    let mut state = cache.state();
    let mut complete = true;

    for listing in &sources.listings {
        let query = sources.listing_url(listing);
        let fresh = state
            .listings
            .get(&listing.id)
            .is_none_or(|st| st.query != query || (opts.relist && st.done));
        if fresh {
            let dir = cache.listing_dir(&listing.id);
            if dir.exists() {
                std::fs::remove_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            }
            state.listings.insert(
                listing.id.clone(),
                ListingState {
                    query: query.clone(),
                    read: s.clock.today(),
                    next: Some(query.clone()),
                    ..ListingState::default()
                },
            );
            cache.save(&state)?;
        }
        loop {
            let st = state.listings.get(&listing.id).cloned().unwrap_or_default();
            if st.complete(listing.take) {
                break;
            }
            let Some(url) = st.next.clone() else { break };
            let Some(resp) = s.get(&url)? else {
                complete = false;
                break;
            };
            if resp.status != 200 {
                return Err(format!(
                    "{url}: the hub answered {} to a listing",
                    resp.status
                ));
            }
            let page: Vec<Value> = serde_json::from_slice(&resp.body)
                .map_err(|e| format!("{url}: a listing page is not a JSON list: {e}"))?;
            // An empty page is the listing's end, whatever it links to.
            let next = resp
                .header("Link")
                .and_then(next_link)
                .filter(|_| !page.is_empty());
            if let Some(next) = &next
                && !sources.owns(next)
            {
                return Err(format!(
                    "the hub's link to the next page of `{}` leaves the API address: refused",
                    listing.id
                ));
            }
            let number = st.pages + 1;
            write_atomic(&cache.page_path(&listing.id, number), &resp.body)?;
            let listed = st.listed + page.len();
            let done = next.is_none() || listed >= listing.take;
            state.listings.insert(
                listing.id.clone(),
                ListingState {
                    pages: number,
                    listed,
                    next,
                    done,
                    ..st
                },
            );
            cache.save(&state)?;
            s.done.pages += 1;
        }
        if !state
            .listings
            .get(&listing.id)
            .is_some_and(|st| st.complete(listing.take))
        {
            complete = false;
            continue;
        }
        // The records, in the listing's order: the most downloaded first, so that a fetch cut
        // short has read the top of the listing. Up to a batch of requests is in flight at once;
        // an entry whose group has one in flight waits for the answer, which may make it needless.
        let mut items: Vec<Item> = Vec::new();
        let mut groups: BTreeSet<String> = BTreeSet::new();
        let mut spent = false;
        for entry in cache
            .pages(&listing.id)?
            .into_iter()
            .flatten()
            .take(listing.take)
        {
            let group = choice.group(listing, &entry);
            let asking = items.iter().filter(|item| item.held.is_none()).count();
            if group.as_ref().is_some_and(|g| groups.contains(g))
                || asking >= BATCH
                || items.len() >= 16 * BATCH
            {
                groups.clear();
                if !settle(&mut s, cache, choice, listing, &mut items)? {
                    spent = true;
                    break;
                }
            }
            let Some((repo, revision)) = choice.wanted(listing, &entry) else {
                s.done.skipped += 1;
                continue;
            };
            let held = cache.record(&repo, &revision);
            if held.is_some() {
                s.done.cached += 1;
            }
            groups.extend(group);
            items.push(Item {
                entry,
                repo,
                revision,
                held,
            });
        }
        if spent || !settle(&mut s, cache, choice, listing, &mut items)? {
            // What the choice knows is no longer what the cache holds: nothing more is asked.
            complete = false;
            break;
        }
    }
    s.done.complete = complete;
    Ok(s.done)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_page_is_the_link_marked_next() {
        assert_eq!(
            next_link("<https://h/api/models?cursor=abc>; rel=\"next\""),
            Some("https://h/api/models?cursor=abc".to_string())
        );
        assert_eq!(
            next_link("<https://h/a>; rel=\"prev\", <https://h/b>; rel=\"next\""),
            Some("https://h/b".to_string())
        );
        assert_eq!(next_link("<https://h/a>; rel=\"prev\""), None);
        assert_eq!(next_link(""), None);
    }

    #[test]
    fn the_window_is_read_from_the_header() {
        assert_eq!(rate_limit("\"api\";r=499;t=279"), Some((499, 279)));
        assert_eq!(rate_limit("\"api\"; r=0; t=12"), Some((0, 12)));
        assert_eq!(rate_limit("\"api\";r=499"), None);
        assert_eq!(rate_limit(""), None);
    }

    #[test]
    fn headers_are_those_of_the_last_response() {
        let dump = "HTTP/1.1 100 Continue\r\nX-A: 1\r\n\r\nHTTP/2 200\r\nlink: <u>; rel=\"next\"\r\nRateLimit: \"api\";r=1;t=2\r\n\r\n";
        let r = Response {
            status: 200,
            headers: parse_headers(dump),
            body: Vec::new(),
        };
        assert_eq!(r.header("X-A"), None);
        assert_eq!(r.header("Link"), Some("<u>; rel=\"next\""));
        assert_eq!(r.header("ratelimit"), Some("\"api\";r=1;t=2"));
    }
}
