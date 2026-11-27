//! File helpers: atomic writes, write-once files, path containment.
//! Requirements: NFR-04 (no partial records), BR-05 (never overwrite history).
use crate::error::{Error, Result};
use sha2::{Digest, Sha256};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

pub fn sha256(data: impl AsRef<[u8]>) -> String {
    let mut h = Sha256::new();
    h.update(data.as_ref());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Test-only crash hook. Honoured only when SMARTAI_TEST=1. Kills the process without cleanup.
fn failpoint(label: &str) {
    if std::env::var("SMARTAI_TEST").as_deref() == Ok("1")
        && std::env::var("SMARTAI_TEST_FAILPOINT").as_deref() == Ok(label)
    {
        std::process::abort();
    }
}

fn base_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn write_temp(target: &Path, data: &str) -> Result<PathBuf> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    if let Some(dir) = target.parent() {
        fs::create_dir_all(dir)?;
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp = PathBuf::from(format!("{}.{}.{:08x}{:04x}.tmp", target.display(), std::process::id(), nanos, n));
    let mut f = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
    f.write_all(data.as_bytes())?;
    f.sync_all()?;
    Ok(tmp)
}

/// Best effort: make the rename itself durable (not possible on Windows).
fn sync_dir(target: &Path) {
    #[cfg(unix)]
    if let Some(dir) = target.parent() {
        if let Ok(d) = fs::File::open(dir) {
            let _ = d.sync_all();
        }
    }
    #[cfg(not(unix))]
    let _ = target;
}

/// Replace `target` atomically: readers see the old or the new content, never a mix.
pub fn atomic_write_file(target: &Path, data: &str) -> Result<()> {
    let tmp = write_temp(target, data)?;
    failpoint(&format!("before-rename:{}", base_name(target)));
    fs::rename(&tmp, target)?;
    sync_dir(target);
    Ok(())
}

/// Create `target` only if it does not exist. Returns `Error::Exists` otherwise. Never overwrites.
pub fn write_new_file(target: &Path, data: &str) -> Result<()> {
    let tmp = write_temp(target, data)?;
    failpoint(&format!("before-rename:{}", base_name(target)));
    match fs::hard_link(&tmp, target) {
        Ok(()) => {
            fs::remove_file(&tmp)?;
            sync_dir(target);
            Ok(())
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            let _ = fs::remove_file(&tmp);
            Err(Error::Exists(target.display().to_string()))
        }
        Err(_) => {
            // Filesystem without hard links: fall back to exists-check then rename.
            if target.exists() {
                let _ = fs::remove_file(&tmp);
                return Err(Error::Exists(target.display().to_string()));
            }
            fs::rename(&tmp, target)?;
            sync_dir(target);
            Ok(())
        }
    }
}

/// Normalise a project-relative path lexically ("/" separators, no "." or ".."), refusing
/// absolute paths, drive letters, NUL bytes and any escape above the root.
pub fn clean_rel(rel: &str) -> Result<String> {
    if rel.contains('\0') {
        return Err(Error::msg("invalid path"));
    }
    let norm = rel.replace('\\', "/");
    let b = norm.as_bytes();
    if norm.starts_with('/') || (b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':') {
        return Err(Error::msg(format!("absolute path not allowed: {rel}")));
    }
    let mut parts: Vec<&str> = Vec::new();
    for seg in norm.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err(Error::msg(format!("path escapes project: {rel}")));
                }
            }
            s => parts.push(s),
        }
    }
    if parts.is_empty() {
        return Err(Error::msg(format!("empty path: {rel}")));
    }
    Ok(parts.join("/"))
}

/// Resolve `rel` under `root`, refusing absolute paths and any escape from root.
pub fn resolve_inside(root: &Path, rel: &str) -> Result<PathBuf> {
    let clean = clean_rel(rel)?;
    let mut p = root.to_path_buf();
    for seg in clean.split('/') {
        p.push(seg);
    }
    Ok(p)
}
