//! Checkpoints: one new file per step, never overwritten (FR-13, NFR-04).
use crate::error::{Error, Result};
use crate::fsutil::{sha256, write_new_file};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Checkpoint {
    pub session: String,
    pub step: u64,
    pub event_seq: u64,
    pub ts: String,
    pub state: Value,
    pub state_hash: String,
}

#[derive(Debug)]
pub struct CheckpointStore {
    pub dir: PathBuf,
}

fn safe_id(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

impl CheckpointStore {
    pub fn new(root: &Path) -> Result<Self> {
        let dir = root.join(".harness").join("checkpoints");
        fs::create_dir_all(&dir)?;
        Ok(Self { dir })
    }

    fn name(session: &str, step: u64) -> Result<String> {
        if !safe_id(session) {
            return Err(Error::msg(format!("invalid session id: {session}")));
        }
        Ok(format!("ckpt-{session}-{step:08}.json"))
    }

    pub fn write(&self, session: &str, step: u64, event_seq: u64, state: &Value) -> Result<Checkpoint> {
        let file = self.dir.join(Self::name(session, step)?);
        let cp = Checkpoint {
            session: session.into(),
            step,
            event_seq,
            ts: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            state: state.clone(),
            state_hash: sha256(serde_json::to_string(state)?),
        };
        write_new_file(&file, &serde_json::to_string_pretty(&cp)?)?;
        Ok(cp)
    }

    /// Newest checkpoint whose content hash verifies. Corrupt or half-written files are skipped.
    pub fn latest(&self, session: &str) -> Result<(Option<Checkpoint>, usize)> {
        Self::name(session, 0)?;
        let prefix = format!("ckpt-{session}-");
        let mut files: Vec<String> = fs::read_dir(&self.dir)?
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|f| {
                f.strip_prefix(&prefix)
                    .and_then(|r| r.strip_suffix(".json"))
                    .map(|n| n.len() == 8 && n.bytes().all(|b| b.is_ascii_digit()))
                    .unwrap_or(false)
            })
            .collect();
        files.sort();
        files.reverse();
        let mut skipped = 0;
        for f in files {
            let parsed = fs::read_to_string(self.dir.join(&f))
                .ok()
                .and_then(|s| serde_json::from_str::<Checkpoint>(&s).ok());
            if let Some(cp) = parsed {
                if serde_json::to_string(&cp.state).map(|s| sha256(s) == cp.state_hash).unwrap_or(false) {
                    return Ok((Some(cp), skipped));
                }
            }
            skipped += 1;
        }
        Ok((None, skipped))
    }
}
