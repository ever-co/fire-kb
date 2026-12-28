//! Signing and verifying a compiled release (design §7.3, architecture §16.1).
//!
//! Signature policy, explicit and per channel:
//! - `edge`: one `dev` signature, or both `maintainer` and `ci`. The development key is the
//!   bootstrap path while the two-key rule is not provisioned, and it is accepted on `edge` only.
//! - `beta` and `stable`: both `maintainer` and `ci`. A `dev` signature never counts there, and
//!   `kb sign` refuses to make one.
//!
//! A signer's role comes from the verifier's key configuration (which file the public key came
//! from), never from the signature itself.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;

use crate::bundle::{self, BundleError, Limits};
use crate::minisign::{self, PublicKey, SecretKey};
use crate::util::{parse_rfc3339, sha256_hex};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    Dev,
    Maintainer,
    Ci,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Dev => "dev",
            Role::Maintainer => "maintainer",
            Role::Ci => "ci",
        }
    }
    pub fn parse(s: &str) -> Option<Role> {
        match s {
            "dev" => Some(Role::Dev),
            "maintainer" => Some(Role::Maintainer),
            "ci" => Some(Role::Ci),
            _ => None,
        }
    }
}

/// The policy name recorded in the manifest for a channel.
pub fn policy_name(channel: &str) -> &'static str {
    if channel == "edge" {
        "dev-or-maintainer-and-ci"
    } else {
        "maintainer-and-ci"
    }
}

/// The sets of roles that satisfy a channel's policy (any one set suffices).
pub fn accepted_role_sets(channel: &str) -> Vec<Vec<Role>> {
    match channel {
        "edge" => vec![vec![Role::Dev], vec![Role::Maintainer, Role::Ci]],
        _ => vec![vec![Role::Maintainer, Role::Ci]],
    }
}

/// May a key of `role` sign a manifest of `channel`?
pub fn role_allowed(channel: &str, role: Role) -> bool {
    accepted_role_sets(channel)
        .iter()
        .any(|set| set.contains(&role))
}

/// Why a verification failed. Each variant has a stable code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    ManifestUnreadable(String),
    ManifestInvalid(String),
    UnsupportedSchema(String),
    ChannelMismatch {
        expected: String,
        found: String,
    },
    PolicyMismatch(String),
    SignatureMissing,
    SignatureMalformed(String),
    UnknownKey(String),
    BadSignature(String),
    TrustedCommentMismatch(String),
    RoleMismatch(String),
    PolicyNotMet {
        channel: String,
        have: Vec<String>,
    },
    Expired {
        expires: String,
        now: String,
    },
    NotYetValid {
        created: String,
        now: String,
    },
    Rollback {
        release: u64,
        floor: u64,
    },
    BundleMissing(String),
    BundleMismatch(String),
    Bundle(BundleError),
    FileMissing(String),
    FileMismatch(String),
    UnlistedFile(String),
    ArtifactsIndexMismatch,
    /// A candidates' archive beside the manifest is not the one the manifest names (K13).
    CandidatesMismatch(String),
    /// The release is a test build (spec K16, D-K16-6) and the caller did not ask for one.
    TestBuild,
}

impl Failure {
    pub fn code(&self) -> &'static str {
        match self {
            Failure::ManifestUnreadable(_) => "MANIFEST_UNREADABLE",
            Failure::ManifestInvalid(_) => "MANIFEST_INVALID",
            Failure::UnsupportedSchema(_) => "UNSUPPORTED_SCHEMA",
            Failure::ChannelMismatch { .. } => "CHANNEL_MISMATCH",
            Failure::PolicyMismatch(_) => "POLICY_MISMATCH",
            Failure::SignatureMissing => "SIGNATURE_MISSING",
            Failure::SignatureMalformed(_) => "SIGNATURE_MALFORMED",
            Failure::UnknownKey(_) => "UNKNOWN_KEY",
            Failure::BadSignature(_) => "BAD_SIGNATURE",
            Failure::TrustedCommentMismatch(_) => "TRUSTED_COMMENT_MISMATCH",
            Failure::RoleMismatch(_) => "ROLE_MISMATCH",
            Failure::PolicyNotMet { .. } => "SIGNATURE_POLICY_NOT_MET",
            Failure::Expired { .. } => "EXPIRED",
            Failure::NotYetValid { .. } => "NOT_YET_VALID",
            Failure::Rollback { .. } => "ROLLBACK",
            Failure::BundleMissing(_) => "BUNDLE_MISSING",
            Failure::BundleMismatch(_) => "BUNDLE_HASH_MISMATCH",
            Failure::Bundle(BundleError::UnsafePath(_)) => "UNSAFE_PATH",
            Failure::Bundle(BundleError::UnsafeEntry(_)) => "UNSAFE_ENTRY",
            Failure::Bundle(BundleError::Duplicate(_)) => "DUPLICATE_ENTRY",
            Failure::Bundle(BundleError::TooLarge(_)) => "TOO_LARGE",
            Failure::Bundle(BundleError::Corrupt(_)) => "ARCHIVE_CORRUPT",
            Failure::FileMissing(_) => "FILE_MISSING",
            Failure::FileMismatch(_) => "FILE_HASH_MISMATCH",
            Failure::UnlistedFile(_) => "UNLISTED_FILE",
            Failure::ArtifactsIndexMismatch => "ARTIFACTS_INDEX_MISMATCH",
            Failure::CandidatesMismatch(_) => "CANDIDATES_HASH_MISMATCH",
            Failure::TestBuild => "TEST_BUILD",
        }
    }
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let detail = match self {
            Failure::ManifestUnreadable(s) | Failure::ManifestInvalid(s) => s.clone(),
            Failure::UnsupportedSchema(s) => format!("schema `{s}` is not ever-fire/kb@1"),
            Failure::ChannelMismatch { expected, found } => {
                format!("expected channel `{expected}`, manifest says `{found}`")
            }
            Failure::PolicyMismatch(s) => {
                format!("manifest records signature policy `{s}`, which is not this channel's")
            }
            Failure::SignatureMissing => "no signature file".into(),
            Failure::SignatureMalformed(s) => s.clone(),
            Failure::UnknownKey(s) => format!("no trusted key for signature key id(s) {s}"),
            Failure::BadSignature(s) => format!("signature by key {s} does not verify"),
            Failure::TrustedCommentMismatch(s) => {
                format!("trusted comment does not name this release: {s}")
            }
            Failure::RoleMismatch(s) => s.clone(),
            Failure::PolicyNotMet { channel, have } => format!(
                "channel `{channel}` needs {}; verified roles: [{}]",
                accepted_role_sets(channel)
                    .iter()
                    .map(|s| s.iter().map(|r| r.as_str()).collect::<Vec<_>>().join("+"))
                    .collect::<Vec<_>>()
                    .join(" or "),
                have.join(", ")
            ),
            Failure::Expired { expires, now } => format!("expired at {expires} (now {now})"),
            Failure::NotYetValid { created, now } => {
                format!("created {created}, which is after now ({now})")
            }
            Failure::Rollback { release, floor } => {
                format!("release {release} is lower than the last accepted {floor}")
            }
            Failure::BundleMissing(s) => format!("bundle {s} not found"),
            Failure::BundleMismatch(s) => s.clone(),
            Failure::CandidatesMismatch(s) => s.clone(),
            Failure::TestBuild => format!(
                "this is a test build (it lists {}): it holds test entries, is never published, and is read only when asked for with --allow-test",
                crate::repo::TEST_MARK
            ),
            Failure::Bundle(e) => e.to_string(),
            Failure::FileMissing(s) => format!("{s} is listed but missing"),
            Failure::FileMismatch(s) => format!("{s} does not match its hash or size"),
            Failure::UnlistedFile(s) => format!("{s} is not listed in the manifest"),
            Failure::ArtifactsIndexMismatch => {
                "artifacts_index does not match the listed index/artifacts.json".into()
            }
        };
        write!(f, "{}: {detail}", self.code())
    }
}

/// Trusted keys by role.
#[derive(Debug, Default, Clone)]
pub struct Keys {
    pub keys: Vec<(Role, PublicKey)>,
}

impl Keys {
    pub fn add(&mut self, role: Role, key: PublicKey) {
        self.keys.push((role, key));
    }

    /// Load `<role>-<anything>.pub` files from `dir` (not recursive; `next/` is ignored).
    pub fn from_dir(dir: &Path) -> Result<Keys, String> {
        let mut keys = Keys::default();
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .map_err(|e| format!("{}: {e}", dir.display()))?
            .filter_map(Result::ok)
            .collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let name = e.file_name().to_string_lossy().to_string();
            if !name.ends_with(".pub") || !e.path().is_file() {
                continue;
            }
            let role = name
                .split('-')
                .next()
                .and_then(Role::parse)
                .ok_or_else(|| {
                    format!("{name}: a key file is named <dev|maintainer|ci>-<name>.pub")
                })?;
            let text = std::fs::read_to_string(e.path()).map_err(|err| format!("{name}: {err}"))?;
            keys.add(
                role,
                PublicKey::parse(&text).map_err(|err| format!("{name}: {err}"))?,
            );
        }
        Ok(keys)
    }
}

/// The trusted comment `kb sign` writes.
pub fn trusted_comment(created_epoch: i64, channel: &str, release: u64, role: Role) -> String {
    format!(
        "timestamp:{created_epoch}\tfile:manifest.json\tchannel:{channel}\trelease:{release}\trole:{}",
        role.as_str()
    )
}

fn comment_field<'a>(tc: &'a str, key: &str) -> Option<&'a str> {
    tc.split('\t')
        .find_map(|kv| kv.strip_prefix(key).and_then(|r| r.strip_prefix(':')))
}

/// Sign `manifest.json` in place: add or replace this role's block in `manifest.json.minisig`.
pub fn sign_manifest(manifest_path: &Path, key: &SecretKey, role: Role) -> Result<String, String> {
    let bytes =
        std::fs::read(manifest_path).map_err(|e| format!("{}: {e}", manifest_path.display()))?;
    let m: Value = serde_json::from_slice(&bytes).map_err(|e| format!("manifest: {e}"))?;
    let channel = m
        .get("channel")
        .and_then(Value::as_str)
        .ok_or("manifest has no channel")?;
    let release = m
        .get("release")
        .and_then(Value::as_u64)
        .ok_or("manifest has no release")?;
    let created = m
        .get("created")
        .and_then(Value::as_str)
        .and_then(parse_rfc3339)
        .ok_or("manifest has no created time")?;
    if !role_allowed(channel, role) {
        return Err(format!(
            "a `{}` key may not sign a `{channel}` release: the {} policy needs maintainer + ci",
            role.as_str(),
            channel
        ));
    }
    let tc = trusted_comment(created, channel, release, role);
    let untrusted = |r: Role, id: &str| format!("fire-kb {} signature, key {id}", r.as_str());
    let block_text = key.sign(&bytes, &tc, &untrusted(role, &key.public().id_hex()));
    let new_block = minisign::parse_blocks(&block_text)
        .map_err(|e| e.to_string())?
        .remove(0);
    let sig_path = sig_path(manifest_path);
    let mut blocks: BTreeMap<Role, minisign::SignatureBlock> = BTreeMap::new();
    if let Ok(existing) = std::fs::read_to_string(&sig_path) {
        for b in
            minisign::parse_blocks(&existing).map_err(|e| format!("{}: {e}", sig_path.display()))?
        {
            // Keep other roles' blocks for this same release; drop stale ones.
            let r = comment_field(&b.trusted_comment, "role").and_then(Role::parse);
            let same_release = comment_field(&b.trusted_comment, "release")
                == Some(&release.to_string())
                && comment_field(&b.trusted_comment, "channel") == Some(channel);
            if let Some(r) = r
                && r != role
                && same_release
            {
                blocks.insert(r, b);
            }
        }
    }
    blocks.insert(role, new_block);
    let mut out = String::new();
    for (r, b) in &blocks {
        out.push_str(&minisign::render_block(
            b,
            &untrusted(*r, &minisign::key_id_hex(&b.key_id)),
        ));
    }
    std::fs::write(&sig_path, out).map_err(|e| format!("{}: {e}", sig_path.display()))?;
    Ok(sig_path.display().to_string())
}

pub fn sig_path(manifest_path: &Path) -> std::path::PathBuf {
    let mut p = manifest_path.as_os_str().to_owned();
    p.push(".minisig");
    p.into()
}

/// What to verify.
pub struct Request<'a> {
    pub manifest: &'a Path,
    pub signature: Option<&'a Path>,
    pub keys: &'a Keys,
    pub channel: Option<&'a str>,
    pub now: i64,
    /// The last release accepted on this channel (anti-rollback floor).
    pub min_release: Option<u64>,
    /// The bundle archive (default: beside the manifest, by the manifest's name). Ignored with `unpacked`.
    pub bundle: Option<&'a Path>,
    /// An already unpacked bundle directory to check instead of the archive.
    pub unpacked: Option<&'a Path>,
    pub limits: Limits,
    /// Accept a test build (spec K16, D-K16-6). Whoever publishes a release never sets it.
    pub allow_test: bool,
}

/// The outcome of a successful verification.
#[derive(Debug)]
pub struct Verified {
    pub channel: String,
    pub release: u64,
    pub roles: Vec<Role>,
    pub files: BTreeMap<String, Vec<u8>>,
    /// How many candidates' archives the manifest names were found beside it and checked (K13).
    /// One that is not there is not an error: it is fetched on demand, never with the bundle.
    pub candidates_checked: usize,
}

/// Verify a release, failing closed on the first problem.
/// Whether a manifest is a test build's: it lists the test catalogue's own README.
pub fn is_test_build(manifest: &Value) -> bool {
    manifest["files"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|f| f["path"].as_str() == Some(crate::repo::TEST_MARK))
}

pub fn verify(req: &Request) -> Result<Verified, Failure> {
    let bytes =
        std::fs::read(req.manifest).map_err(|e| Failure::ManifestUnreadable(e.to_string()))?;
    let m: Value =
        serde_json::from_slice(&bytes).map_err(|e| Failure::ManifestInvalid(e.to_string()))?;
    let schema = m.get("schema").and_then(Value::as_str).unwrap_or("");
    if schema != crate::schemas::KB_SCHEMA {
        return Err(Failure::UnsupportedSchema(schema.to_string()));
    }
    let errors = crate::schemas::get().validate("manifest.schema.json", &m);
    if let Some(e) = errors.first() {
        return Err(Failure::ManifestInvalid(format!(
            "{}: {}",
            e.pointer, e.message
        )));
    }
    let channel = m["channel"].as_str().unwrap_or("").to_string();
    let release = m["release"].as_u64().unwrap_or(0);
    if let Some(want) = req.channel
        && want != channel
    {
        return Err(Failure::ChannelMismatch {
            expected: want.to_string(),
            found: channel,
        });
    }
    // A test build carries its mark among its files (spec K16, D-K16-6).
    if !req.allow_test && is_test_build(&m) {
        return Err(Failure::TestBuild);
    }
    let recorded = m
        .pointer("/signatures/policy")
        .and_then(Value::as_str)
        .unwrap_or("");
    if recorded != policy_name(&channel) {
        return Err(Failure::PolicyMismatch(recorded.to_string()));
    }

    // Signatures.
    let sig_file = req
        .signature
        .map(Path::to_path_buf)
        .unwrap_or_else(|| sig_path(req.manifest));
    let sig_text = std::fs::read_to_string(&sig_file).map_err(|_| Failure::SignatureMissing)?;
    let blocks = minisign::parse_blocks(&sig_text)
        .map_err(|e| Failure::SignatureMalformed(e.to_string()))?;
    let mut roles = BTreeSet::new();
    let mut unknown = Vec::new();
    for b in &blocks {
        let matching: Vec<&(Role, PublicKey)> = req
            .keys
            .keys
            .iter()
            .filter(|(_, k)| k.key_id == b.key_id)
            .collect();
        if matching.is_empty() {
            unknown.push(minisign::key_id_hex(&b.key_id));
            continue;
        }
        for (role, key) in matching {
            minisign::verify_block(key, &bytes, b)
                .map_err(|_| Failure::BadSignature(key.id_hex()))?;
            if comment_field(&b.trusted_comment, "channel") != Some(channel.as_str())
                || comment_field(&b.trusted_comment, "release")
                    != Some(release.to_string().as_str())
            {
                return Err(Failure::TrustedCommentMismatch(b.trusted_comment.clone()));
            }
            if let Some(claimed) = comment_field(&b.trusted_comment, "role")
                && claimed != role.as_str()
            {
                return Err(Failure::RoleMismatch(format!(
                    "key {} is trusted as `{}` but signed as `{claimed}`",
                    key.id_hex(),
                    role.as_str()
                )));
            }
            roles.insert(*role);
        }
    }
    if roles.is_empty() && !unknown.is_empty() {
        return Err(Failure::UnknownKey(unknown.join(", ")));
    }
    let satisfied = accepted_role_sets(&channel)
        .iter()
        .any(|set| set.iter().all(|r| roles.contains(r)));
    if !satisfied {
        return Err(Failure::PolicyNotMet {
            channel,
            have: roles.iter().map(|r| r.as_str().to_string()).collect(),
        });
    }

    // Freshness and anti-rollback.
    let created = m["created"]
        .as_str()
        .and_then(parse_rfc3339)
        .unwrap_or(i64::MAX);
    let expires = m["expires"].as_str().and_then(parse_rfc3339).unwrap_or(0);
    let now_s = crate::util::rfc3339(req.now);
    if req.now >= expires {
        return Err(Failure::Expired {
            expires: m["expires"].as_str().unwrap_or("").to_string(),
            now: now_s,
        });
    }
    // A day of clock skew is tolerated.
    if created > req.now + 86_400 {
        return Err(Failure::NotYetValid {
            created: m["created"].as_str().unwrap_or("").to_string(),
            now: now_s,
        });
    }
    if let Some(floor) = req.min_release
        && release < floor
    {
        return Err(Failure::Rollback { release, floor });
    }

    // Content.
    let files = match req.unpacked {
        Some(dir) => read_dir_files(dir, req.limits)?,
        None => {
            let name = m
                .pointer("/bundle/name")
                .and_then(Value::as_str)
                .unwrap_or("");
            let path = req
                .bundle
                .map(Path::to_path_buf)
                .unwrap_or_else(|| req.manifest.parent().unwrap_or(Path::new(".")).join(name));
            let archive = std::fs::read(&path)
                .map_err(|_| Failure::BundleMissing(path.display().to_string()))?;
            let want_hash = m
                .pointer("/bundle/sha256")
                .and_then(Value::as_str)
                .unwrap_or("");
            let want_bytes = m
                .pointer("/bundle/bytes")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            if archive.len() as u64 != want_bytes || sha256_hex(&archive) != want_hash {
                return Err(Failure::BundleMismatch(format!(
                    "{} does not match the manifest's bundle hash and size",
                    path.display()
                )));
            }
            bundle::unpack(&archive, req.limits).map_err(Failure::Bundle)?
        }
    };
    let listed = m["files"].as_array().cloned().unwrap_or_default();
    let mut names = BTreeSet::new();
    for f in &listed {
        let path = f["path"].as_str().unwrap_or("");
        names.insert(path.to_string());
        let data = files
            .get(path)
            .ok_or_else(|| Failure::FileMissing(path.to_string()))?;
        if data.len() as u64 != f["bytes"].as_u64().unwrap_or(u64::MAX)
            || sha256_hex(data) != f["sha256"].as_str().unwrap_or("")
        {
            return Err(Failure::FileMismatch(path.to_string()));
        }
    }
    if let Some(extra) = files.keys().find(|k| !names.contains(*k)) {
        return Err(Failure::UnlistedFile(extra.clone()));
    }
    let idx_hash = m
        .pointer("/artifacts_index/sha256")
        .and_then(Value::as_str)
        .unwrap_or("");
    let listed_idx = listed
        .iter()
        .find(|f| f["path"] == "index/artifacts.json")
        .and_then(|f| f["sha256"].as_str());
    if listed_idx != Some(idx_hash) {
        return Err(Failure::ArtifactsIndexMismatch);
    }
    let candidates_checked = check_candidates(&m, req)?;
    Ok(Verified {
        channel,
        release,
        roles: roles.into_iter().collect(),
        files,
        candidates_checked,
    })
}

/// The candidates' archives the manifest names (K13, D-K13-11), where one lies beside the
/// manifest: its size and hash are the manifest's, it unpacks under the bundle's own rules, and it
/// holds shards and nothing else. Returns how many were checked.
fn check_candidates(m: &Value, req: &Request) -> Result<usize, Failure> {
    let dir = req.manifest.parent().unwrap_or(Path::new("."));
    let mut checked = 0;
    for a in m
        .pointer("/candidates/archives")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let name = a["name"].as_str().unwrap_or("");
        let Ok(archive) = std::fs::read(dir.join(name)) else {
            continue;
        };
        if archive.len() as u64 != a["bytes"].as_u64().unwrap_or(u64::MAX)
            || sha256_hex(&archive) != a["sha256"].as_str().unwrap_or("")
        {
            return Err(Failure::CandidatesMismatch(format!(
                "{name} does not match the hash and size the manifest names for it"
            )));
        }
        let files = bundle::unpack(&archive, req.limits).map_err(Failure::Bundle)?;
        let shard = |path: &str| {
            path.strip_prefix("candidates/hub/")
                .is_some_and(crate::candidates::is_shard_file)
        };
        if let Some(extra) = files.keys().find(|path| !shard(path)) {
            return Err(Failure::UnlistedFile(extra.clone()));
        }
        let unpacked: usize = files.values().map(Vec::len).sum();
        if unpacked as u64 != a["unpacked_bytes"].as_u64().unwrap_or(u64::MAX) {
            return Err(Failure::CandidatesMismatch(format!(
                "{name} unpacks to another size than the manifest names"
            )));
        }
        checked += 1;
    }
    Ok(checked)
}

/// Read an unpacked bundle directory into path → bytes (regular files only, no links).
fn read_dir_files(dir: &Path, limits: Limits) -> Result<BTreeMap<String, Vec<u8>>, Failure> {
    let mut out = BTreeMap::new();
    let mut total = 0u64;
    fn walk(
        root: &Path,
        dir: &Path,
        out: &mut BTreeMap<String, Vec<u8>>,
        total: &mut u64,
        limits: Limits,
    ) -> Result<(), Failure> {
        let rd = std::fs::read_dir(dir)
            .map_err(|e| Failure::Bundle(BundleError::Corrupt(e.to_string())))?;
        for e in rd {
            let e = e.map_err(|e| Failure::Bundle(BundleError::Corrupt(e.to_string())))?;
            let p = e.path();
            let rel = crate::repo::rel_path(root, &p);
            let meta = std::fs::symlink_metadata(&p)
                .map_err(|e| Failure::Bundle(BundleError::Corrupt(e.to_string())))?;
            if meta.file_type().is_symlink() {
                return Err(Failure::Bundle(BundleError::UnsafeEntry(rel)));
            }
            if meta.is_dir() {
                walk(root, &p, out, total, limits)?;
            } else if meta.is_file() {
                if meta.len() > limits.max_file_bytes {
                    return Err(Failure::Bundle(BundleError::TooLarge(rel)));
                }
                *total += meta.len();
                if *total > limits.max_unpacked_bytes {
                    return Err(Failure::Bundle(BundleError::TooLarge(
                        "unpacked total".into(),
                    )));
                }
                let data = std::fs::read(&p)
                    .map_err(|e| Failure::Bundle(BundleError::Corrupt(e.to_string())))?;
                out.insert(rel, data);
            } else {
                return Err(Failure::Bundle(BundleError::UnsafeEntry(rel)));
            }
        }
        Ok(())
    }
    walk(dir, dir, &mut out, &mut total, limits)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_is_explicit() {
        assert!(role_allowed("edge", Role::Dev));
        assert!(!role_allowed("beta", Role::Dev));
        assert!(!role_allowed("stable", Role::Dev));
        assert!(role_allowed("stable", Role::Ci));
        assert_eq!(policy_name("edge"), "dev-or-maintainer-and-ci");
        assert_eq!(policy_name("stable"), "maintainer-and-ci");
    }

    #[test]
    fn trusted_comment_fields() {
        let tc = trusted_comment(5, "edge", 7, Role::Dev);
        assert_eq!(comment_field(&tc, "release"), Some("7"));
        assert_eq!(comment_field(&tc, "role"), Some("dev"));
        assert_eq!(comment_field(&tc, "channel"), Some("edge"));
    }
}
