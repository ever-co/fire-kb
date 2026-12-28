//! `kb keygen`: a new minisign key pair, written outside any git work tree unless forced.

use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use crate::minisign::{KEY_ID_LEN, SecretKey, key_id_hex};

/// Where keys go when the caller names no directory: `~/.fire-kb-keys`.
pub fn default_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(|h| PathBuf::from(h).join(".fire-kb-keys"))
}

fn work_tree_marker(dir: &Path) -> io::Result<Option<PathBuf>> {
    for parent in dir.ancestors() {
        match parent.join(".git").symlink_metadata() {
            Ok(_) => return Ok(Some(parent.to_path_buf())),
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    Ok(None)
}

/// Check both the requested path and the actual location of its nearest existing
/// ancestor. A dangling link or an inaccessible marker cannot establish a safe path.
pub fn enclosing_work_tree(dir: &Path) -> io::Result<Option<PathBuf>> {
    let abs = std::path::absolute(dir)?;
    if let Some(tree) = work_tree_marker(&abs)? {
        return Ok(Some(tree));
    }
    for parent in abs.ancestors() {
        match parent.symlink_metadata() {
            Ok(_) => return work_tree_marker(&parent.canonicalize()?),
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    Err(ErrorKind::NotFound.into())
}

fn check_destination(dir: &Path) -> Result<(), String> {
    let tree = enclosing_work_tree(dir)
        .map_err(|e| format!("cannot check {} for a git work tree: {e}", dir.display()))?;
    if let Some(tree) = tree {
        return Err(format!(
            "{} is inside the git work tree {}: a secret key must never be committed. Choose a directory outside it, or pass --force for a throw-away key",
            dir.display(),
            tree.display()
        ));
    }
    Ok(())
}

pub struct Generated {
    pub key_id: String,
    pub secret_path: PathBuf,
    pub public_path: PathBuf,
}

/// Generate a key pair named `name` in `dir`. Never overwrites a file; refuses a directory inside
/// a git work tree unless `force`.
pub fn generate(dir: &Path, name: Option<&str>, force: bool) -> Result<Generated, String> {
    if !force {
        check_destination(dir)?;
    }
    let mut seed = [0u8; 32];
    let mut id = [0u8; KEY_ID_LEN];
    getrandom::fill(&mut seed).map_err(|e| format!("no system randomness: {e}"))?;
    getrandom::fill(&mut id).map_err(|e| format!("no system randomness: {e}"))?;
    let key = SecretKey::from_seed(seed, id);
    let key_id = key_id_hex(&id);
    let name = name
        .map(str::to_string)
        .unwrap_or_else(|| format!("fire-kb-{key_id}"));
    if name.is_empty() || name.contains(['/', '\\']) || name.starts_with('.') {
        return Err(format!("`{name}` is not a plain file name"));
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    if !force {
        check_destination(dir)?;
    }
    let secret_path = dir.join(format!("{name}.key"));
    let public_path = dir.join(format!("{name}.pub"));
    for p in [&secret_path, &public_path] {
        if p.exists() {
            return Err(format!(
                "{} exists; keys are never overwritten",
                p.display()
            ));
        }
    }
    write_private(&secret_path, key.to_file().as_bytes())
        .map_err(|e| format!("{}: {e}", secret_path.display()))?;
    std::fs::write(&public_path, key.public().to_file())
        .map_err(|e| format!("{}: {e}", public_path.display()))?;
    Ok(Generated {
        key_id,
        secret_path,
        public_path,
    })
}

#[cfg(unix)]
fn write_private(path: &Path, data: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?;
    f.write_all(data)
}

#[cfg(not(unix))]
fn write_private(path: &Path, data: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    f.write_all(data)
}
