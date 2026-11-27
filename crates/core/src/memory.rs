//! Project Memory: readable files with append-only history (FR-09, FR-10, BR-05).
//! Saving new content archives the old content as a numbered version; nothing is ever
//! deleted or overwritten. There is deliberately no delete method.
use crate::error::{Error, Result};
use crate::fsutil::{atomic_write_file, clean_rel, resolve_inside, write_new_file};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

pub const HISTORY_DIR: &str = "docs/history";
const RESERVED: [&str; 2] = [".harness", HISTORY_DIR];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveResult {
    pub version: u32,
    pub changed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VersionInfo {
    pub version: u32,
    pub path: String,
    pub current: bool,
}

#[derive(Debug)]
pub struct ProjectMemory {
    pub root: PathBuf,
}

/// Split "dir/name.ext" into ("dir/name", ".ext"), POSIX-style (a leading dot is not an extension).
fn split_ext(norm: &str) -> (&str, &str) {
    let base_start = norm.rfind('/').map(|i| i + 1).unwrap_or(0);
    match norm[base_start..].rfind('.') {
        Some(i) if i > 0 => norm.split_at(base_start + i),
        _ => (norm, ""),
    }
}

impl ProjectMemory {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Returns the cleaned relative path and its absolute location, or an error if the path
    /// escapes the project or points into a reserved folder.
    fn guard(&self, rel: &str) -> Result<(String, PathBuf)> {
        let norm = clean_rel(rel)?;
        if RESERVED.iter().any(|r| norm == *r || norm.starts_with(&format!("{r}/"))) {
            return Err(Error::msg(format!("reserved path, not writable through memory API: {rel}")));
        }
        let abs = resolve_inside(&self.root, &norm)?;
        Ok((norm, abs))
    }

    /// `docs/history/<flattened-path>-vNN<ext>`
    pub fn history_rel(&self, rel: &str, version: u32) -> String {
        let norm = rel.replace('\\', "/");
        let (stem, ext) = split_ext(&norm);
        format!("{HISTORY_DIR}/{}-v{:02}{ext}", stem.replace('/', "__"), version)
    }

    fn archived_versions(&self, norm: &str) -> Vec<u32> {
        let dir = self.root.join(HISTORY_DIR);
        let Ok(rd) = fs::read_dir(&dir) else { return vec![] };
        let (stem, ext) = split_ext(norm);
        let prefix = format!("{}-v", stem.replace('/', "__"));
        let mut out: Vec<u32> = rd
            .filter_map(|e| e.ok())
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                let mid = name.strip_prefix(&prefix)?.strip_suffix(ext)?;
                if mid.is_empty() || !mid.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                mid.parse().ok()
            })
            .collect();
        out.sort_unstable();
        out
    }

    /// Project Memory files (relative, "/" separators, sorted). Skips `.harness`, `docs/history`,
    /// symlinks and stray `*.tmp` files left by a crash.
    pub fn list_files(&self) -> Result<Vec<String>> {
        fn walk(dir: &Path, prefix: &str, out: &mut Vec<String>) -> Result<()> {
            for e in fs::read_dir(dir)? {
                let e = e?;
                let name = e.file_name().to_string_lossy().into_owned();
                let rel = if prefix.is_empty() { name.clone() } else { format!("{prefix}/{name}") };
                if rel == ".harness" || rel == HISTORY_DIR {
                    continue;
                }
                let ft = e.file_type()?;
                if ft.is_symlink() {
                    continue;
                } else if ft.is_dir() {
                    walk(&e.path(), &rel, out)?;
                } else if !name.ends_with(".tmp") {
                    out.push(rel);
                }
            }
            Ok(())
        }
        let mut out = Vec::new();
        walk(&self.root, "", &mut out)?;
        out.sort();
        Ok(out)
    }

    pub fn exists(&self, rel: &str) -> Result<bool> {
        Ok(self.guard(rel)?.1.exists())
    }

    pub fn read(&self, rel: &str) -> Result<String> {
        Ok(fs::read_to_string(self.guard(rel)?.1)?)
    }

    /// Current version number; 0 if the file does not exist.
    pub fn current_version(&self, rel: &str) -> Result<u32> {
        let (norm, abs) = self.guard(rel)?;
        if !abs.exists() {
            return Ok(0);
        }
        Ok(self.archived_versions(&norm).last().copied().unwrap_or(0) + 1)
    }

    pub fn save(&self, rel: &str, content: &str) -> Result<SaveResult> {
        let (norm, abs) = self.guard(rel)?;
        if !abs.exists() {
            atomic_write_file(&abs, content)?;
            return Ok(SaveResult { version: 1, changed: true });
        }
        let old = fs::read_to_string(&abs)?;
        let last = self.archived_versions(&norm).last().copied().unwrap_or(0);
        if old == content {
            return Ok(SaveResult { version: last + 1, changed: false });
        }
        // Crash recovery: if the newest archive already equals the current file, don't archive twice.
        let last_same =
            last > 0 && fs::read_to_string(self.root.join(self.history_rel(&norm, last))).map(|s| s == old).unwrap_or(false);
        let mut next = last;
        if !last_same {
            next = last + 1;
            write_new_file(&self.root.join(self.history_rel(&norm, next)), &old)?;
        }
        atomic_write_file(&abs, content)?;
        Ok(SaveResult { version: next + 1, changed: true })
    }

    pub fn list_versions(&self, rel: &str) -> Result<Vec<VersionInfo>> {
        let (norm, abs) = self.guard(rel)?;
        let mut out: Vec<VersionInfo> = self
            .archived_versions(&norm)
            .into_iter()
            .map(|v| VersionInfo { version: v, path: self.history_rel(&norm, v), current: false })
            .collect();
        if abs.exists() {
            out.push(VersionInfo { version: self.current_version(&norm)?, path: norm, current: true });
        }
        Ok(out)
    }

    pub fn read_version(&self, rel: &str, version: u32) -> Result<String> {
        let info = self
            .list_versions(rel)?
            .into_iter()
            .find(|v| v.version == version)
            .ok_or_else(|| Error::msg(format!("no version {version} of {rel}")))?;
        Ok(fs::read_to_string(self.root.join(info.path))?)
    }
}
