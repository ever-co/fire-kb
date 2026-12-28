//! The bundle archive: a deterministic tar (ustar headers, sorted entries, fixed owner, mode and
//! time) compressed with zstd, and a safe reader for it.
//!
//! Path safety: an entry path is relative, uses `/`, has no empty, `.` or `..` segment, no drive
//! or backslash; only regular files are packed or accepted (no links, devices or directories);
//! sizes and entry counts are bounded before anything is allocated.

use std::collections::BTreeMap;
use std::io::Read;

use thiserror::Error;

/// Bounds on what a reader accepts.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub max_archive_bytes: u64,
    pub max_unpacked_bytes: u64,
    pub max_file_bytes: u64,
    pub max_entries: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_archive_bytes: 256 * 1024 * 1024,
            max_unpacked_bytes: 1024 * 1024 * 1024,
            max_file_bytes: 128 * 1024 * 1024,
            max_entries: 100_000,
        }
    }
}

#[derive(Debug, Clone, Error, PartialEq, Eq)]
pub enum BundleError {
    #[error("unsafe path in bundle: {0}")]
    UnsafePath(String),
    #[error("entry {0} is not a regular file")]
    UnsafeEntry(String),
    #[error("duplicate entry {0}")]
    Duplicate(String),
    #[error("bundle exceeds a size limit: {0}")]
    TooLarge(String),
    #[error("archive is corrupt: {0}")]
    Corrupt(String),
}

/// Is `p` a safe relative bundle path?
pub fn safe_path(p: &str) -> bool {
    !p.is_empty()
        && p.len() <= 240
        && !p.starts_with('/')
        && !p.contains('\\')
        && !p.contains(':')
        && !p.contains('\0')
        && p.split('/').all(|s| !s.is_empty() && s != "." && s != "..")
}

/// Pack `files` (path → bytes) into a deterministic `.tar.zst`. `mtime` is the commit time.
pub fn pack(files: &BTreeMap<String, Vec<u8>>, mtime: u64) -> Result<Vec<u8>, BundleError> {
    let mut tar_bytes = Vec::new();
    {
        let mut builder = tar::Builder::new(&mut tar_bytes);
        for (path, data) in files {
            if !safe_path(path) {
                return Err(BundleError::UnsafePath(path.clone()));
            }
            let mut h = tar::Header::new_ustar();
            h.set_entry_type(tar::EntryType::Regular);
            h.set_size(data.len() as u64);
            h.set_mode(0o644);
            h.set_mtime(mtime);
            h.set_uid(0);
            h.set_gid(0);
            h.set_username("")
                .map_err(|e| BundleError::Corrupt(e.to_string()))?;
            h.set_groupname("")
                .map_err(|e| BundleError::Corrupt(e.to_string()))?;
            builder
                .append_data(&mut h, path, data.as_slice())
                .map_err(|e| BundleError::Corrupt(format!("{path}: {e}")))?;
        }
        builder
            .finish()
            .map_err(|e| BundleError::Corrupt(e.to_string()))?;
    }
    Ok(ruzstd::encoding::compress_to_vec(
        tar_bytes.as_slice(),
        ruzstd::encoding::CompressionLevel::Fastest,
    ))
}

/// Read a `.tar.zst` into path → bytes, refusing anything unsafe or too large.
pub fn unpack(archive: &[u8], limits: Limits) -> Result<BTreeMap<String, Vec<u8>>, BundleError> {
    if archive.len() as u64 > limits.max_archive_bytes {
        return Err(BundleError::TooLarge(format!(
            "archive is {} bytes",
            archive.len()
        )));
    }
    let decoder = ruzstd::decoding::StreamingDecoder::new(archive)
        .map_err(|e| BundleError::Corrupt(e.to_string()))?;
    let mut tar_bytes = Vec::new();
    decoder
        .take(limits.max_unpacked_bytes + 64 * 1024 * 1024 + 1)
        .read_to_end(&mut tar_bytes)
        .map_err(|e| BundleError::Corrupt(e.to_string()))?;
    if tar_bytes.len() as u64 > limits.max_unpacked_bytes + 64 * 1024 * 1024 {
        return Err(BundleError::TooLarge("decompressed archive".into()));
    }
    let mut archive = tar::Archive::new(tar_bytes.as_slice());
    let mut out = BTreeMap::new();
    let mut total = 0u64;
    let entries = archive
        .entries()
        .map_err(|e| BundleError::Corrupt(e.to_string()))?;
    for entry in entries {
        let mut entry = entry.map_err(|e| BundleError::Corrupt(e.to_string()))?;
        let raw = entry.path_bytes();
        let path = String::from_utf8(raw.to_vec())
            .map_err(|_| BundleError::UnsafePath("<not UTF-8>".into()))?;
        if !safe_path(&path) {
            return Err(BundleError::UnsafePath(path));
        }
        if entry.header().entry_type() != tar::EntryType::Regular {
            return Err(BundleError::UnsafeEntry(path));
        }
        let size = entry
            .header()
            .size()
            .map_err(|e| BundleError::Corrupt(e.to_string()))?;
        if size > limits.max_file_bytes {
            return Err(BundleError::TooLarge(path));
        }
        total += size;
        if total > limits.max_unpacked_bytes {
            return Err(BundleError::TooLarge("unpacked total".into()));
        }
        if out.len() >= limits.max_entries {
            return Err(BundleError::TooLarge("entry count".into()));
        }
        let mut data = Vec::with_capacity(size as usize);
        (&mut entry)
            .take(size)
            .read_to_end(&mut data)
            .map_err(|e| BundleError::Corrupt(e.to_string()))?;
        if data.len() as u64 != size {
            return Err(BundleError::Corrupt(format!("{path} is truncated")));
        }
        if out.insert(path.clone(), data).is_some() {
            return Err(BundleError::Duplicate(path));
        }
    }
    Ok(out)
}

/// Write verified files under `dir`, which must not exist yet or be empty. Every directory is
/// created here, and no path component may be a link, so nothing lands outside `dir`.
pub fn extract(files: &BTreeMap<String, Vec<u8>>, dir: &std::path::Path) -> std::io::Result<()> {
    use std::io::{Error, ErrorKind};
    if dir.exists() {
        if std::fs::read_dir(dir)?.next().is_some() {
            return Err(Error::new(
                ErrorKind::AlreadyExists,
                "the extract directory is not empty",
            ));
        }
    } else {
        std::fs::create_dir_all(dir)?;
    }
    for (path, data) in files {
        if !safe_path(path) {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!("unsafe path {path}"),
            ));
        }
        let mut cur = dir.to_path_buf();
        let parts: Vec<&str> = path.split('/').collect();
        for seg in &parts[..parts.len() - 1] {
            cur.push(seg);
            match std::fs::symlink_metadata(&cur) {
                Ok(m) if m.file_type().is_symlink() || !m.is_dir() => {
                    return Err(Error::new(
                        ErrorKind::InvalidInput,
                        format!("{} is not a plain directory", cur.display()),
                    ));
                }
                Ok(_) => {}
                Err(_) => std::fs::create_dir(&cur)?,
            }
        }
        cur.push(parts[parts.len() - 1]);
        if std::fs::symlink_metadata(&cur).is_ok() {
            return Err(Error::new(
                ErrorKind::AlreadyExists,
                format!("{} exists", cur.display()),
            ));
        }
        std::fs::write(&cur, data)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> BTreeMap<String, Vec<u8>> {
        let mut m = BTreeMap::new();
        m.insert("index/a.json".to_string(), b"{}\n".to_vec());
        m.insert(
            "files/engines/x/proof/one.json".to_string(),
            b"[1]\n".to_vec(),
        );
        m
    }

    #[test]
    fn round_trip_and_determinism() {
        let a = pack(&sample(), 1_700_000_000).unwrap();
        let b = pack(&sample(), 1_700_000_000).unwrap();
        assert_eq!(a, b);
        assert_eq!(unpack(&a, Limits::default()).unwrap(), sample());
    }

    #[test]
    fn unsafe_paths_are_refused() {
        for p in ["../x", "/abs", "a/../b", "a//b", "C:/x", "a\\b", "./a", ""] {
            assert!(!safe_path(p), "{p}");
        }
        let mut m = BTreeMap::new();
        m.insert("../evil".to_string(), vec![1]);
        assert!(matches!(pack(&m, 0), Err(BundleError::UnsafePath(_))));
    }

    #[test]
    fn hostile_archives_are_refused() {
        // A tar with a symlink entry.
        let mut t = Vec::new();
        {
            let mut b = tar::Builder::new(&mut t);
            let mut h = tar::Header::new_ustar();
            h.set_entry_type(tar::EntryType::Symlink);
            h.set_size(0);
            h.set_link_name("/etc/passwd").unwrap();
            h.set_cksum();
            b.append_data(&mut h, "index/link", std::io::empty())
                .unwrap();
            b.finish().unwrap();
        }
        let z = ruzstd::encoding::compress_to_vec(
            t.as_slice(),
            ruzstd::encoding::CompressionLevel::Fastest,
        );
        assert!(matches!(
            unpack(&z, Limits::default()),
            Err(BundleError::UnsafeEntry(_))
        ));
        // Size limits.
        let a = pack(&sample(), 0).unwrap();
        let tight = Limits {
            max_file_bytes: 2,
            ..Limits::default()
        };
        assert!(matches!(unpack(&a, tight), Err(BundleError::TooLarge(_))));
        let tiny = Limits {
            max_archive_bytes: 10,
            ..Limits::default()
        };
        assert!(matches!(unpack(&a, tiny), Err(BundleError::TooLarge(_))));
        assert!(unpack(b"not zstd", Limits::default()).is_err());
    }

    #[test]
    fn extract_refuses_a_non_empty_dir() {
        let dir = std::env::temp_dir().join(format!("kb-extract-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        extract(&sample(), &dir).unwrap();
        assert!(dir.join("files/engines/x/proof/one.json").is_file());
        assert!(extract(&sample(), &dir).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
