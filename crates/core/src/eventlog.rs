//! Append-only, hash-chained Event Log (FR-13, ADR-007). One JSON object per line.
//! Single-writer: one process appends to a project's log at a time (no file locking yet).
use crate::error::Result;
use crate::fsutil::sha256;
use crate::redact::redact;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventRecord {
    pub seq: u64,
    pub ts: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub session: String,
    pub data: Value,
    pub prev: String,
    pub hash: String,
}

/// The hashed part of a record. Field order is part of the format.
#[derive(Serialize)]
struct Body<'a> {
    seq: u64,
    ts: &'a str,
    #[serde(rename = "type")]
    kind: &'a str,
    session: &'a str,
    data: &'a Value,
}

fn body(seq: u64, ts: &str, kind: &str, session: &str, data: &Value) -> String {
    serde_json::to_string(&Body { seq, ts, kind, session, data }).expect("serialisable")
}

fn genesis() -> String {
    "0".repeat(64)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Verify {
    pub ok: bool,
    pub count: usize,
    pub broken_at: Option<u64>,
}

#[derive(Debug)]
pub struct EventLog {
    pub file: PathBuf,
    seq: Cell<u64>,
    last_hash: RefCell<String>,
    pub corrupt_lines: Cell<usize>,
}

impl EventLog {
    pub fn new(root: &Path) -> Result<Self> {
        let file = root.join(".harness").join("events").join("log.jsonl");
        fs::create_dir_all(file.parent().expect("has parent"))?;
        let log = EventLog { file, seq: Cell::new(0), last_hash: RefCell::new(genesis()), corrupt_lines: Cell::new(0) };
        if log.file.exists() {
            let raw = fs::read(&log.file)?;
            // A crash can leave a torn last line. Mark it with a newline; never edit existing bytes.
            if !raw.is_empty() && !raw.ends_with(b"\n") {
                OpenOptions::new().append(true).open(&log.file)?.write_all(b"\n")?;
            }
            if let Some(last) = log.read_all()?.last() {
                log.seq.set(last.seq);
                *log.last_hash.borrow_mut() = last.hash.clone();
            }
        }
        Ok(log)
    }

    pub fn read_all(&self) -> Result<Vec<EventRecord>> {
        self.corrupt_lines.set(0);
        if !self.file.exists() {
            return Ok(vec![]);
        }
        let raw = fs::read(&self.file)?;
        let text = String::from_utf8_lossy(&raw);
        let mut out = Vec::new();
        for line in text.split('\n') {
            if line.trim().is_empty() {
                continue;
            }
            match serde_json::from_str::<EventRecord>(line) {
                Ok(e) => out.push(e),
                Err(_) => self.corrupt_lines.set(self.corrupt_lines.get() + 1),
            }
        }
        Ok(out)
    }

    pub fn append(&self, kind: &str, data: &Value, session: &str) -> Result<EventRecord> {
        let seq = self.seq.get() + 1;
        let ts = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
        let data = redact(data);
        let prev = self.last_hash.borrow().clone();
        let hash = sha256(format!("{prev}{}", body(seq, &ts, kind, session, &data)));
        let rec = EventRecord { seq, ts, kind: kind.into(), session: session.into(), data, prev, hash };
        let mut f = OpenOptions::new().create(true).append(true).open(&self.file)?;
        f.write_all(format!("{}\n", serde_json::to_string(&rec)?).as_bytes())?;
        f.sync_all()?;
        self.seq.set(rec.seq);
        *self.last_hash.borrow_mut() = rec.hash.clone();
        Ok(rec)
    }

    /// Check the hash chain. Reports the first broken seq, if any.
    pub fn verify(&self) -> Result<Verify> {
        let events = self.read_all()?;
        let mut prev = genesis();
        for e in &events {
            if e.prev != prev || e.hash != sha256(format!("{prev}{}", body(e.seq, &e.ts, &e.kind, &e.session, &e.data))) {
                return Ok(Verify { ok: false, count: events.len(), broken_at: Some(e.seq) });
            }
            prev = e.hash.clone();
        }
        Ok(Verify { ok: true, count: events.len(), broken_at: None })
    }
}
