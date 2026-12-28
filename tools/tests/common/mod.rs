//! Helpers shared by the integration tests: fixture trees in fresh temporary directories.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;

/// The day the fixtures and the repository itself are validated on: no date in either is after
/// it. It moves forward with the newest date the knowledge base carries.
pub const TODAY: &str = "2026-11-21";
/// 2026-11-12T09:00:00Z, the fixed creation time of test bundles.
pub const CREATED: i64 = 1_794_474_000;
pub const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

// A target directory can be shared by checkouts. Cargo sets the package directory
// for this test run even when a cached binary was compiled in a different checkout.
fn tools_dir() -> PathBuf {
    std::env::var_os("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")))
}

pub fn fixtures() -> PathBuf {
    tools_dir().join("tests").join("fixtures")
}

pub fn repo_root() -> PathBuf {
    tools_dir().parent().unwrap().to_path_buf()
}

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// A fresh, empty directory outside the repository.
pub fn temp_dir(name: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let d = std::env::temp_dir().join(format!("kb-test-{name}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

pub fn copy_dir(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for e in std::fs::read_dir(src).unwrap() {
        let e = e.unwrap();
        let to = dst.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &to);
        } else {
            std::fs::copy(e.path(), &to).unwrap();
        }
    }
}

/// A copy of the valid base tree.
pub fn base_copy(name: &str) -> PathBuf {
    let d = temp_dir(name).join("kb");
    copy_dir(&fixtures().join("valid").join("base"), &d);
    d
}

pub struct Case {
    pub name: String,
    pub tree: PathBuf,
    pub codes: Vec<String>,
    pub base: bool,
    pub denylist: Option<PathBuf>,
}

/// The base with the overlay of `invalid/<name>` applied.
pub fn invalid_case(name: &str) -> Case {
    let case_dir = fixtures().join("invalid").join(name);
    let text = std::fs::read_to_string(case_dir.join("expect.yaml")).unwrap();
    let (expect, _) = kb::yaml::parse(&kb::util::normalise_text(&text)).unwrap();
    let tree = base_copy(name);
    let denylist_name = expect
        .get("denylist")
        .and_then(Value::as_str)
        .map(str::to_string);
    overlay(&case_dir, &case_dir, &tree, denylist_name.as_deref());
    for r in expect
        .get("remove")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        std::fs::remove_file(tree.join(r.as_str().unwrap())).unwrap();
    }
    Case {
        name: name.to_string(),
        tree,
        codes: expect["codes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c.as_str().unwrap().to_string())
            .collect(),
        base: expect.get("base").and_then(Value::as_bool).unwrap_or(false),
        denylist: denylist_name.map(|n| case_dir.join(n)),
    }
}

fn overlay(case_root: &Path, dir: &Path, tree: &Path, denylist: Option<&str>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let e = e.unwrap();
        let rel = e.path().strip_prefix(case_root).unwrap().to_path_buf();
        let name = e.file_name().to_string_lossy().to_string();
        if dir == case_root && (name == "expect.yaml" || Some(name.as_str()) == denylist) {
            continue;
        }
        if e.file_type().unwrap().is_dir() {
            overlay(case_root, &e.path(), tree, denylist);
        } else {
            let to = tree.join(&rel);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::copy(e.path(), to).unwrap();
        }
    }
}

pub fn case_names() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(fixtures().join("invalid"))
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    v.sort();
    v
}

pub fn today() -> i64 {
    kb::util::parse_date(TODAY).unwrap()
}

/// Validation options for a fixture.
pub fn options(denylist: Option<&Path>, base: Option<PathBuf>) -> kb::checks::Options {
    kb::checks::Options {
        denylist: denylist
            .map(|p| kb::naming::DenyList::parse(&std::fs::read_to_string(p).unwrap()).unwrap()),
        base,
        allow_class_rise: false,
        today: Some(today()),
    }
}

/// Validation options for the real repository: the fixtures' options on the real day. Its sources
/// are read on real days, and the fixtures' fixed day falls behind them: held to that day, every
/// source read since would be refused as being in the future (`C07_FUTURE_DATE`).
pub fn real_options() -> kb::checks::Options {
    kb::checks::Options {
        today: Some(kb::util::today_days()),
        ..options(None, None)
    }
}

/// Compile `root` for `channel` into `out` with fixed source facts.
pub fn compile(root: &Path, channel: &str, out: &Path, release: u64) -> kb::compile::Compiled {
    compile_on(root, channel, out, release, today())
}

/// Compile the real repository as `compile` does, on the real day (see `real_options`).
pub fn compile_real(root: &Path, channel: &str, out: &Path, release: u64) -> kb::compile::Compiled {
    compile_on(root, channel, out, release, kb::util::today_days())
}

fn compile_on(
    root: &Path,
    channel: &str,
    out: &Path,
    release: u64,
    today: i64,
) -> kb::compile::Compiled {
    let opts = kb::compile::Options {
        root: root.to_path_buf(),
        channel: channel.to_string(),
        out: out.to_path_buf(),
        release: Some(release),
        commit: Some(COMMIT.to_string()),
        source_date_epoch: Some(CREATED),
        repo: None,
        min_fire_version: None,
        test: false,
        validate: kb::checks::Options {
            today: Some(today),
            ..Default::default()
        },
    };
    match kb::compile::compile(&opts) {
        Ok(c) => c,
        Err(kb::compile::Error::Invalid(r)) => {
            panic!("fixture does not validate:\n{}", r.to_text())
        }
        Err(kb::compile::Error::Other(e)) => panic!("compile failed: {e}"),
    }
}

/// A throw-away key pair written outside the repository; returns (secret, public).
pub fn throwaway_key(dir: &Path, name: &str) -> (kb::minisign::SecretKey, kb::minisign::PublicKey) {
    let g = kb::keygen::generate(dir, Some(name), false).unwrap();
    let sk =
        kb::minisign::SecretKey::parse(&std::fs::read_to_string(&g.secret_path).unwrap()).unwrap();
    let pk =
        kb::minisign::PublicKey::parse(&std::fs::read_to_string(&g.public_path).unwrap()).unwrap();
    (sk, pk)
}

pub fn kb_bin() -> &'static str {
    env!("CARGO_BIN_EXE_kb")
}
