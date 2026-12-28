//! `kb`: validate, compile, sign and verify the Ever Fire knowledge base.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};

use kb::checks;
use kb::citable::{self, Citable};
use kb::naming::{self, DenyList};
use kb::verify::{self, Keys, Role};

/// The environment variable that names the naming deny-list file.
const DENYLIST_ENV: &str = "FIRE_KB_DENYLIST";
/// The environment variable that holds the signing key (the secret key file's contents).
const SIGNING_KEY_ENV: &str = "FIRE_KB_SIGNING_KEY";

#[derive(Parser)]
#[command(
    name = "kb",
    version,
    about = "Validate, compile, sign and verify the Ever Fire knowledge base (offline; only `candidates fetch` reads a network)"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Text,
    Json,
}

#[derive(Clone, Copy, ValueEnum)]
enum Channel {
    Edge,
    Beta,
    Stable,
}

impl Channel {
    fn as_str(self) -> &'static str {
        match self {
            Channel::Edge => "edge",
            Channel::Beta => "beta",
            Channel::Stable => "stable",
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum SignRole {
    Dev,
    Maintainer,
    Ci,
}

impl From<SignRole> for Role {
    fn from(r: SignRole) -> Role {
        match r {
            SignRole::Dev => Role::Dev,
            SignRole::Maintainer => Role::Maintainer,
            SignRole::Ci => Role::Ci,
        }
    }
}

#[derive(Subcommand)]
enum Command {
    /// Run CI checks 1-11 of the KB design over a checkout.
    Validate {
        /// The repository root.
        #[arg(default_value = ".")]
        path: PathBuf,
        /// A checkout of the base branch: report variants whose safety class rose (check 3).
        #[arg(long)]
        base: Option<PathBuf>,
        /// The pull request carries the "raises privilege" label: report a class rise as a notice.
        #[arg(long)]
        allow_class_rise: bool,
        /// The naming deny-list (default: the file named by FIRE_KB_DENYLIST). Without one, check 9 is skipped.
        #[arg(long)]
        denylist: Option<PathBuf>,
        /// Take this date (YYYY-MM-DD) as today, for review intervals and future dates.
        #[arg(long)]
        today: Option<String>,
        #[arg(long, value_enum, default_value = "text")]
        format: Format,
    },
    /// Validate, then compile the bundle, the manifest and latest.json for a channel.
    Compile {
        #[arg(long, value_enum)]
        channel: Channel,
        /// Output directory.
        #[arg(long)]
        out: PathBuf,
        /// The release number (default: committed release base plus commit count; required on a shallow clone).
        #[arg(long)]
        release: Option<u64>,
        /// The repository root.
        #[arg(long, default_value = ".")]
        root: PathBuf,
        /// The source commit (default: `git rev-parse HEAD`).
        #[arg(long)]
        commit: Option<String>,
        /// The creation time in seconds since the epoch (default: SOURCE_DATE_EPOCH, else the commit time).
        #[arg(long)]
        source_date_epoch: Option<i64>,
        /// The lowest Fire version that reads this bundle.
        #[arg(long)]
        min_fire_version: Option<String>,
        /// The naming deny-list (default: FIRE_KB_DENYLIST).
        #[arg(long)]
        denylist: Option<PathBuf>,
        /// Compile a test build: the catalogue with `test/` laid over it (spec K16). For the
        /// edge channel only, never published, and refused by `kb verify` without --allow-test.
        #[arg(long)]
        test: bool,
    },
    /// Sign manifest.json (adds or replaces this role's block in manifest.json.minisig).
    Sign {
        #[arg(long)]
        manifest: PathBuf,
        #[arg(long, value_enum)]
        role: SignRole,
        /// The secret key file (default: the key in FIRE_KB_SIGNING_KEY).
        #[arg(long)]
        key_file: Option<PathBuf>,
    },
    /// Verify signatures, policy, expiry, the release floor and every file hash.
    Verify {
        #[arg(long)]
        manifest: PathBuf,
        /// A trusted public key as ROLE=FILE (dev, maintainer, ci). Repeatable.
        #[arg(long = "key")]
        keys: Vec<String>,
        /// A directory of trusted keys named <role>-<name>.pub (e.g. keys/edge).
        #[arg(long)]
        keys_dir: Option<PathBuf>,
        /// The channel the caller expects.
        #[arg(long, value_enum)]
        channel: Option<Channel>,
        /// The last release accepted on this channel (anti-rollback floor).
        #[arg(long)]
        min_release: Option<u64>,
        /// Check expiry against this time (YYYY-MM-DDTHH:MM:SSZ) instead of now.
        #[arg(long)]
        now: Option<String>,
        /// The signature file (default: <manifest>.minisig).
        #[arg(long)]
        signature: Option<PathBuf>,
        /// The bundle archive (default: beside the manifest).
        #[arg(long)]
        bundle: Option<PathBuf>,
        /// Check an unpacked bundle directory instead of the archive.
        #[arg(long)]
        unpacked: Option<PathBuf>,
        /// After every check passes, write the bundle's files into this new directory.
        #[arg(long)]
        extract: Option<PathBuf>,
        /// Accept a test build (`kb compile --test`, spec K16). Never passed where a release is
        /// published.
        #[arg(long)]
        allow_test: bool,
        #[arg(long, value_enum, default_value = "text")]
        format: Format,
    },
    /// Generate a minisign key pair (outside any git work tree unless --force).
    Keygen {
        /// Directory for the key pair (default: ~/.fire-kb-keys).
        #[arg(long)]
        out_dir: Option<PathBuf>,
        /// File name without extension (default: fire-kb-<key id>).
        #[arg(long)]
        name: Option<String>,
        /// Allow a directory inside a git work tree (throw-away keys only).
        #[arg(long)]
        force: bool,
    },
    /// Pool the rows into results/measured.json: the measured priors (K09, D-K09-4, D-K09-5).
    Results {
        /// The repository root.
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    /// Whether a `stats-rows` pull request only appends rows (K09, D-K09-8). Exit 0: CI may merge
    /// it; 1: it waits for a reviewer, and the reasons are printed; 2: a checkout cannot be read.
    StatsRowsCheck {
        /// A checkout of the base branch.
        #[arg(long)]
        base: PathBuf,
        /// The pull request's checkout.
        #[arg(long, default_value = ".")]
        head: PathBuf,
    },
    /// Hold a release against the verification gate and the brain evaluation
    /// gate, and write the coverage table (spec K10). A report: exit 0 unless `--require`.
    Gate {
        /// The repository root.
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Write gate.json, gate.md, coverage.json and coverage.md into this directory.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Exit 1 when a gate is not met (the step that publishes a v1 release).
        #[arg(long)]
        require: bool,
        /// Print only the digest of the inputs a brain's record is made over (D-K10-11).
        #[arg(long)]
        print_inputs: bool,
        #[arg(long, value_enum, default_value = "text")]
        format: Format,
    },
    /// The unverified tier (spec K13): model candidates generated from the model hub.
    Candidates {
        #[command(subcommand)]
        action: CandidatesAction,
    },
    /// Check files, folders or stdin (`-`) against the naming deny-list; works on any directory.
    NamingCheck {
        /// Files or directories to scan; `-` reads stdin.
        paths: Vec<String>,
        /// The deny-list (default: FIRE_KB_DENYLIST).
        #[arg(long)]
        denylist: Option<PathBuf>,
        /// The list of citable sources (a knowledge base's policy/citable-sources.yaml): accept a
        /// listed name in the address of a source, in the files the list names, or, for a credited
        /// source, wherever a citation stands and in CREDITS.md and NOTICE. In a diff from stdin
        /// by the shape of a line; in a file by its structure. Without it: no exception.
        #[arg(long)]
        citable: Option<PathBuf>,
        /// Run the built-in self-tests with throw-away lists: the three entry kinds, and the
        /// citable sources' two readers.
        #[arg(long)]
        denylist_self_test: bool,
    },
}

#[derive(Subcommand)]
enum CandidatesAction {
    /// Read the listings and the repositories' records from the hub into a cache folder outside
    /// the checkout. Metadata only, paced by the hub's own limit, resumable, no token. The one
    /// verb of `kb` that opens a connection (it starts the system's `curl`).
    Fetch {
        /// The cache folder. It must lie outside the knowledge base's tree.
        #[arg(long)]
        cache: PathBuf,
        /// The repository root.
        #[arg(long, default_value = ".")]
        root: PathBuf,
        /// Read every listing again from its first page (the weekly refresh). Records are kept.
        #[arg(long)]
        relist: bool,
        /// Stop cleanly after this many requests; run again to go on.
        #[arg(long)]
        max_requests: Option<u64>,
        /// The naming deny-list (default: FIRE_KB_DENYLIST): a repository it refuses is not asked for.
        #[arg(long)]
        denylist: Option<PathBuf>,
    },
    /// Write candidates/hub/, candidates/parts.jsonl and candidates/summary.json from the cache. No
    /// network; the same cache and checkout give the same bytes.
    Build {
        #[arg(long)]
        cache: PathBuf,
        #[arg(long, default_value = ".")]
        root: PathBuf,
        /// The naming deny-list (default: FIRE_KB_DENYLIST): a repository it refuses is left out.
        #[arg(long)]
        denylist: Option<PathBuf>,
        /// Build although records are missing from the cache. For looking at, never for
        /// committing: `kb validate` refuses the summary.
        #[arg(long)]
        partial: bool,
    },
    /// Count how many hub repository names of a list (one per line) the curated entries and the
    /// candidates hold; with the cache, also why the others are not held. Prints counts, never a
    /// name.
    Coverage {
        /// The list: one `owner/name` per line; blank lines and lines starting with `#` are skipped.
        #[arg(long)]
        list: PathBuf,
        #[arg(long, default_value = ".")]
        root: PathBuf,
        /// The cache `fetch` filled: the names in neither tier are then counted by what became of
        /// the listed repositories that stand for them, and those no listed repository stands
        /// for are counted apart.
        #[arg(long)]
        cache: Option<PathBuf>,
        /// The naming deny-list (default: FIRE_KB_DENYLIST), as `build` was given it.
        #[arg(long)]
        denylist: Option<PathBuf>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli.command) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("kb: {e}");
            ExitCode::from(2)
        }
    }
}

fn load_denylist(arg: Option<&Path>) -> Result<Option<DenyList>, String> {
    let path = match arg {
        Some(p) => Some(p.to_path_buf()),
        None => std::env::var_os(DENYLIST_ENV)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from),
    };
    let Some(path) = path else { return Ok(None) };
    let text =
        std::fs::read_to_string(&path).map_err(|e| format!("cannot read the deny-list: {e}"))?;
    DenyList::parse(&text).map(Some).map_err(|e| e.to_string())
}

fn parse_today(s: Option<&str>) -> Result<Option<i64>, String> {
    s.map(|d| kb::util::parse_date(d).ok_or_else(|| format!("`{d}` is not a YYYY-MM-DD date")))
        .transpose()
}

fn run(command: Command) -> Result<ExitCode, String> {
    match command {
        Command::Validate {
            path,
            base,
            allow_class_rise,
            denylist,
            today,
            format,
        } => {
            let opts = checks::Options {
                denylist: load_denylist(denylist.as_deref())?,
                base,
                allow_class_rise,
                today: parse_today(today.as_deref())?,
            };
            let report = checks::validate(&path, &opts)?;
            match format {
                Format::Text => print!("{}", report.to_text()),
                Format::Json => println!(
                    "{}",
                    serde_json::to_string_pretty(&report.to_json()).unwrap_or_default()
                ),
            }
            Ok(if report.errors() > 0 {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            })
        }
        Command::Compile {
            channel,
            out,
            release,
            root,
            commit,
            source_date_epoch,
            min_fire_version,
            denylist,
            test,
        } => {
            let opts = kb::compile::Options {
                root,
                channel: channel.as_str().to_string(),
                out,
                release,
                commit,
                source_date_epoch,
                repo: None,
                min_fire_version,
                test,
                validate: checks::Options {
                    denylist: load_denylist(denylist.as_deref())?,
                    ..Default::default()
                },
            };
            match kb::compile::compile(&opts) {
                Ok(c) => {
                    for n in &c.notes {
                        eprintln!("note: {n}");
                    }
                    let warnings = c.report.findings.warnings();
                    println!("validated: 0 errors, {warnings} warning(s)");
                    println!("release:   {} ({})", c.release, channel.as_str());
                    println!("bundle:    {} ({} files)", c.bundle_path.display(), c.files);
                    println!(
                        "manifest:  {} (sha256 {})",
                        c.manifest_path.display(),
                        c.manifest_sha256
                    );
                    println!("pointer:   {}", c.latest_path.display());
                    if let Some(p) = &c.candidates_path {
                        println!(
                            "candidates: {} (beside the bundle, never in it)",
                            p.display()
                        );
                    }
                    Ok(ExitCode::SUCCESS)
                }
                Err(kb::compile::Error::Invalid(report)) => {
                    print!("{}", report.to_text());
                    eprintln!("kb: the sources do not validate; nothing was compiled");
                    Ok(ExitCode::from(1))
                }
                Err(kb::compile::Error::Other(e)) => Err(e),
            }
        }
        Command::Results { path } => {
            let written = kb::results::write(&path)?;
            if written.policy {
                println!(
                    "{}: {} measured, {} pending",
                    written.path.display(),
                    written.measured,
                    written.pending
                );
            } else {
                println!(
                    "{}: policy/thresholds.yaml states no `stats`, so nothing is pooled",
                    written.path.display()
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::StatsRowsCheck { base, head } => match kb::stats_rows::check(&base, &head)? {
            kb::stats_rows::Verdict::Mergeable { rows, files } => {
                println!(
                    "mergeable: {rows} row(s) appended to {} file(s): {}",
                    files.len(),
                    files.join(", ")
                );
                Ok(ExitCode::SUCCESS)
            }
            kb::stats_rows::Verdict::NotMergeable(why) => {
                println!("not mergeable by the job; it waits for a reviewer:");
                for reason in why {
                    println!("  {reason}");
                }
                Ok(ExitCode::from(1))
            }
        },
        Command::Gate {
            path,
            out,
            require,
            print_inputs,
            format,
        } => {
            let report = kb::gate::run(&path)?;
            if print_inputs {
                println!("{}", report.inputs);
                return Ok(ExitCode::SUCCESS);
            }
            if let Some(dir) = &out {
                std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
                let files = [
                    (
                        "gate.json",
                        kb::util::canonical_json_pretty(&report.to_json()),
                    ),
                    ("gate.md", report.to_markdown()),
                    (
                        "coverage.json",
                        kb::util::canonical_json_pretty(&report.coverage_json()),
                    ),
                    ("coverage.md", report.coverage_markdown()),
                ];
                for (name, text) in files {
                    let p = dir.join(name);
                    std::fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))?;
                }
            }
            match format {
                Format::Text => print!("{}", report.to_markdown()),
                Format::Json => println!(
                    "{}",
                    serde_json::to_string_pretty(&report.to_json()).unwrap_or_default()
                ),
            }
            Ok(if require && !report.met() {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            })
        }
        Command::Sign {
            manifest,
            role,
            key_file,
        } => {
            let text = match key_file {
                Some(p) => {
                    std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?
                }
                None => std::env::var(SIGNING_KEY_ENV)
                    .ok()
                    .filter(|s| !s.trim().is_empty())
                    .ok_or_else(|| {
                        format!("no signing key: set {SIGNING_KEY_ENV} or pass --key-file")
                    })?,
            };
            let key = kb::minisign::SecretKey::parse(&text).map_err(|e| e.to_string())?;
            let path = verify::sign_manifest(&manifest, &key, role.into())?;
            println!(
                "signed as {} with key {}: {path}",
                Role::from(role).as_str(),
                key.public().id_hex()
            );
            Ok(ExitCode::SUCCESS)
        }
        Command::Verify {
            manifest,
            keys,
            keys_dir,
            channel,
            min_release,
            now,
            signature,
            bundle,
            unpacked,
            extract,
            allow_test,
            format,
        } => {
            let mut trusted = match &keys_dir {
                Some(d) => Keys::from_dir(d)?,
                None => Keys::default(),
            };
            for k in &keys {
                let (role, file) = k
                    .split_once('=')
                    .ok_or_else(|| format!("--key {k}: expected ROLE=FILE"))?;
                let role = Role::parse(role)
                    .ok_or_else(|| format!("--key {k}: role is dev, maintainer or ci"))?;
                let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
                trusted.add(
                    role,
                    kb::minisign::PublicKey::parse(&text).map_err(|e| format!("{file}: {e}"))?,
                );
            }
            if trusted.keys.is_empty() {
                return Err("no trusted keys: pass --key ROLE=FILE or --keys-dir".into());
            }
            let now = match now {
                Some(s) => kb::util::parse_rfc3339(&s)
                    .ok_or_else(|| format!("`{s}` is not YYYY-MM-DDTHH:MM:SSZ"))?,
                None => kb::util::now_epoch(),
            };
            let req = verify::Request {
                manifest: &manifest,
                signature: signature.as_deref(),
                keys: &trusted,
                channel: channel.map(Channel::as_str),
                now,
                min_release,
                bundle: bundle.as_deref(),
                unpacked: unpacked.as_deref(),
                limits: kb::bundle::Limits::default(),
                allow_test,
            };
            match verify::verify(&req) {
                Ok(v) => {
                    if let Some(dir) = &extract {
                        kb::bundle::extract(&v.files, dir).map_err(|e| format!("extract: {e}"))?;
                    }
                    let roles: Vec<&str> = v.roles.iter().map(|r| r.as_str()).collect();
                    match format {
                        Format::Text => println!(
                            "verified: {} release {} signed by [{}], {} files{}",
                            v.channel,
                            v.release,
                            roles.join(", "),
                            v.files.len(),
                            if v.candidates_checked > 0 {
                                format!(", {} candidates archive(s)", v.candidates_checked)
                            } else {
                                String::new()
                            }
                        ),
                        Format::Json => println!(
                            "{}",
                            serde_json::json!({"ok": true, "channel": v.channel, "release": v.release, "roles": roles, "files": v.files.len(), "candidates_archives": v.candidates_checked})
                        ),
                    }
                    Ok(ExitCode::SUCCESS)
                }
                Err(f) => {
                    match format {
                        Format::Text => eprintln!("verify failed: {f}"),
                        Format::Json => println!(
                            "{}",
                            serde_json::json!({"ok": false, "reason": f.code(), "message": f.to_string()})
                        ),
                    }
                    Ok(ExitCode::from(1))
                }
            }
        }
        Command::Keygen {
            out_dir,
            name,
            force,
        } => {
            let dir = out_dir
                .or_else(kb::keygen::default_dir)
                .ok_or("no home directory: pass --out-dir")?;
            let g = kb::keygen::generate(&dir, name.as_deref(), force)?;
            println!("key id:     {}", g.key_id);
            println!("secret key: {}", g.secret_path.display());
            println!("public key: {}", g.public_path.display());
            Ok(ExitCode::SUCCESS)
        }
        Command::Candidates { action } => candidates(action),
        Command::NamingCheck {
            paths,
            denylist,
            citable,
            denylist_self_test,
        } => {
            if denylist_self_test {
                naming::self_test()?;
                println!("naming self-test: ok (plain, cs: and re: entries)");
                citable::self_test()?;
                println!("citable self-test: ok (a file's structure, a diff's lines)");
                return Ok(ExitCode::SUCCESS);
            }
            // Read before the deny-list: a list that cannot be read is an error whatever follows.
            let citable = match citable {
                Some(p) => Some(Citable::parse(
                    &std::fs::read_to_string(&p)
                        .map_err(|e| format!("cannot read the citable list: {e}"))?,
                )?),
                None => None,
            };
            let Some(list) = load_denylist(denylist.as_deref())? else {
                println!(
                    "notice: no naming deny-list given ({DENYLIST_ENV} or --denylist); nothing checked"
                );
                return Ok(ExitCode::SUCCESS);
            };
            if paths.is_empty() {
                return Err("name at least one file, directory or `-`".into());
            }
            let mut hits = 0usize;
            for p in &paths {
                hits += naming_scan(p, &list, citable.as_ref())?;
            }
            if hits > 0 {
                eprintln!("{hits} naming finding(s)");
                Ok(ExitCode::from(1))
            } else {
                println!("naming check: no deny-listed term found");
                Ok(ExitCode::SUCCESS)
            }
        }
    }
}

/// The checkout, loaded; a file that does not parse is said and stops the verb.
fn load_kb(root: &Path) -> Result<kb::repo::Kb, String> {
    let mut findings = kb::findings::Findings::default();
    let loaded = kb::repo::load(root, &mut findings)
        .map_err(|e| format!("cannot read {}: {e}", root.display()))?;
    if let Some(f) = findings.iter().find(|f| f.code == "C00_PARSE_ERROR") {
        return Err(format!("{}: {}", f.location(), f.message));
    }
    Ok(loaded)
}

fn candidates(action: CandidatesAction) -> Result<ExitCode, String> {
    use kb::candidates::{self, Licences, Sources};
    match action {
        CandidatesAction::Fetch {
            cache,
            root,
            relist,
            max_requests,
            denylist,
        } => {
            let list = load_denylist(denylist.as_deref())?;
            let loaded = load_kb(&root)?;
            let sources = Sources::of(&loaded)?;
            let licences = Licences::of(&loaded)?;
            let cache = kb::hub::Cache::open(&cache, &root)?;
            let mut transport = kb::hub::Curl::new(&cache.tmp())?;
            let mut chooser =
                candidates::Chooser::new(&loaded, &sources, &licences, list.as_ref())?;
            let done = kb::hub::fetch(
                &sources,
                &mut chooser,
                &cache,
                &mut transport,
                &mut kb::hub::SystemClock,
                kb::hub::FetchOptions {
                    relist,
                    max_requests,
                },
            )?;
            println!(
                "requests: {} ({} listing page(s), {} record(s) read, {} the hub would not give); {} record(s) already in the cache; {} listed repositories left out by the listing alone; waited {} s",
                done.requests,
                done.pages,
                done.records,
                done.unreadable,
                done.cached,
                done.skipped,
                done.waited_s
            );
            if done.complete {
                println!("the cache is complete: run `kb candidates build`");
            } else {
                println!("the cache is NOT complete: run `kb candidates fetch` again to go on");
            }
            Ok(ExitCode::SUCCESS)
        }
        CandidatesAction::Build {
            cache,
            root,
            denylist,
            partial,
        } => {
            let list = load_denylist(denylist.as_deref())?;
            let loaded = load_kb(&root)?;
            let cache = kb::hub::Cache::open(&cache, &root)?;
            let built = candidates::build(
                &loaded,
                &cache,
                &candidates::BuildOptions {
                    denylist: list.as_ref(),
                    partial,
                },
            )?;
            let (written, removed) = candidates::write(&root, &built)?;
            let s = &built.summary;
            println!(
                "{}: {} candidates, {} builds, {written} shard(s) written, {removed} removed",
                candidates::HUB_DIR,
                s["candidates"],
                s["builds"]
            );
            println!("left out: {}", s["left_out"]);
            println!("unmapped licence tags: {}", s["unmapped_tags"]);
            println!("tasks not taken: {}", s["tasks_left_out"]);
            println!(
                "architectures not on the list: {}",
                s["architectures_left_out"]
            );
            println!("files that are no build: {}", s["files_left_out"]);
            println!("{}: {}", candidates::PARTS_REL, s["parts"]);
            Ok(ExitCode::SUCCESS)
        }
        CandidatesAction::Coverage {
            list,
            root,
            cache,
            denylist,
        } => {
            let text =
                std::fs::read_to_string(&list).map_err(|e| format!("cannot read the list: {e}"))?;
            let loaded = load_kb(&root)?;
            let c = candidates::coverage(&loaded, text.lines());
            let held = c.curated + c.candidate + c.base;
            let share = if c.names == 0 {
                0.0
            } else {
                100.0 * held as f64 / c.names as f64
            };
            println!("names:     {}", c.names);
            println!("held:      {held} ({share:.1} %)");
            println!("  curated:             {}", c.curated);
            println!("  a candidate itself:  {}", c.candidate);
            println!("  a candidate's base:  {}", c.base);
            println!("in neither tier: {}", c.missing);
            if let Some(cache) = cache {
                let deny = load_denylist(denylist.as_deref())?;
                let cache = kb::hub::Cache::open(&cache, &root)?;
                let outcomes = candidates::outcomes(&loaded, &cache, deny.as_ref())?;
                let gap = candidates::gap(&loaded, text.lines(), &outcomes);
                let left: usize = gap.left_out.values().sum();
                println!(
                    "  a listed repository is it, or was made from it, and is left out: {left}"
                );
                for (reason, n) in &gap.left_out {
                    println!("    {reason}: {n}");
                }
                println!(
                    "  no listed repository is it or says it was made from it: {}",
                    gap.not_listed
                );
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}

/// Scan a file, a directory (recursively; `.git` and `target` skipped) or stdin. Prints
/// `path:line: C09_NAMING` per hit, never the term. With a list of citable sources, a listed name
/// is accepted in the address of a source: in a diff by the shape of a line, in a file by its
/// structure (spec K14, D-K14-6).
fn naming_scan(p: &str, list: &DenyList, citable: Option<&Citable>) -> Result<usize, String> {
    if p == "-" {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|e| format!("stdin: {e}"))?;
        let lines = match citable {
            Some(c) => c.scan_text(list, &text),
            None => list.scan(&text),
        };
        for l in &lines {
            println!("-:{l}: {}", naming::CODE);
        }
        return Ok(lines.len());
    }
    let mut hits = 0;
    let path = Path::new(p);
    let mut stack = vec![path.to_path_buf()];
    while let Some(cur) = stack.pop() {
        let meta =
            std::fs::symlink_metadata(&cur).map_err(|e| format!("{}: {e}", cur.display()))?;
        let name = cur
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let shown = cur.display().to_string().replace('\\', "/");
        let shown = list.redact_path(Path::new(""), &shown);
        if list.hits(&name) {
            println!("{shown}: {} (name)", naming::CODE);
            hits += 1;
        }
        if meta.is_dir() {
            if cur != path && (name == ".git" || name == "target") {
                continue;
            }
            let mut entries: Vec<PathBuf> = std::fs::read_dir(&cur)
                .map_err(|e| format!("{}: {e}", cur.display()))?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .collect();
            entries.sort();
            entries.reverse();
            stack.extend(entries);
        } else if meta.is_file() && meta.len() <= kb::repo::MAX_SOURCE_BYTES {
            let bytes = std::fs::read(&cur).map_err(|e| format!("{}: {e}", cur.display()))?;
            if bytes.iter().take(8192).any(|b| *b == 0) {
                continue;
            }
            let text = String::from_utf8_lossy(&bytes);
            let lines = match citable {
                Some(c) => {
                    let rel = cur.display().to_string().replace('\\', "/");
                    c.scan_file(list, &rel, &kb::util::normalise_text(&text), false)
                }
                None => list.scan(&text),
            };
            for l in lines {
                println!("{shown}:{l}: {}", naming::CODE);
                hits += 1;
            }
        }
    }
    Ok(hits)
}
