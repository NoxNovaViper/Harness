//! Projects (FR-02) and the open-questions register (FR-11).
use crate::checkpoint::CheckpointStore;
use crate::error::{Error, Result};
use crate::eventlog::EventLog;
use crate::fsutil::atomic_write_file;
use crate::memory::ProjectMemory;
use regex::Regex;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

const HARNESS_DIRS: [&str; 7] = ["events", "checkpoints", "artifacts", "handoffs", "revisions", "sim", "trash"];
const OQ_FILE: &str = "docs/open-questions.md";
const OQ_HEAD: &str = "# Open questions\n\nNot decided. Never guess (BR-07). Mark code with TODO(OQ-xx).\n\n| ID | Question | Status |\n|---|---|---|\n";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenQuestion {
    pub id: String,
    pub text: String,
    pub status: String,
}

#[derive(Debug)]
pub struct Project {
    pub root: PathBuf,
    pub name: String,
    pub memory: ProjectMemory,
    pub events: EventLog,
    pub checkpoints: CheckpointStore,
}

impl Project {
    fn new(root: &Path, name: &str) -> Result<Self> {
        Ok(Project {
            root: root.to_path_buf(),
            name: name.to_string(),
            memory: ProjectMemory::new(root),
            events: EventLog::new(root)?,
            checkpoints: CheckpointStore::new(root)?,
        })
    }

    pub fn add_open_question(&self, text: &str) -> Result<String> {
        let cur = if self.memory.exists(OQ_FILE)? { self.memory.read(OQ_FILE)? } else { OQ_HEAD.to_string() };
        let re = Regex::new(r"\| OQ-(\d+) \|").expect("valid");
        let max = re.captures_iter(&cur).filter_map(|c| c[1].parse::<u32>().ok()).max().unwrap_or(0);
        let id = format!("OQ-{:02}", max + 1);
        self.memory.save(OQ_FILE, &format!("{cur}| {id} | {} | Open |\n", text.replace('|', "/")))?;
        self.events.append("oq.added", &json!({ "id": id, "text": text }), "project")?;
        Ok(id)
    }

    /// Marks resolved. The old text stays readable in history (BR-05).
    pub fn resolve_open_question(&self, id: &str, resolution: &str) -> Result<()> {
        let cur = self.memory.read(OQ_FILE)?;
        let re = Regex::new(&format!(r"(?m)^(\| {} \| .*? \| )Open( \|)$", regex::escape(id))).expect("valid");
        if !re.is_match(&cur) {
            return Err(Error::msg(format!("{id} not found or already resolved")));
        }
        let res = resolution.replace('|', "/");
        let updated = re.replace(&cur, |c: &regex::Captures| format!("{}Resolved: {res}{}", &c[1], &c[2]));
        self.memory.save(OQ_FILE, &updated)?;
        self.events.append("oq.resolved", &json!({ "id": id, "resolution": resolution }), "project")?;
        Ok(())
    }

    pub fn open_questions(&self) -> Result<Vec<OpenQuestion>> {
        if !self.memory.exists(OQ_FILE)? {
            return Ok(vec![]);
        }
        let re = Regex::new(r"(?m)^\| (OQ-\d+) \| (.*?) \| (.*) \|$").expect("valid");
        let text = self.memory.read(OQ_FILE)?;
        Ok(re
            .captures_iter(&text)
            .map(|c| OpenQuestion { id: c[1].into(), text: c[2].into(), status: c[3].into() })
            .collect())
    }
}

fn templates(name: &str) -> Vec<(&'static str, String)> {
    vec![
        ("PRD.md", format!("# PRD: {name}\n\nStatus: Proposed. Human decisions are Pending until a person records them.\n\n## Requirements\n\n(none yet)\n")),
        ("architecture.md", format!("# Architecture: {name}\n\nStatus: Proposed.\n")),
        ("AGENTS.md", format!("# AGENTS.md\n\nRules for AI agents on {name}.\n\n1. Never record a Human Decision. Leave it Pending.\n2. History is append-only. Supersede, never overwrite or delete.\n3. Never guess open questions. Mark TODO(OQ-xx).\n4. Secrets never go in files, logs or model context.\n")),
        ("STATUS.txt", format!("STATUS: {name} created. Nothing decided. Human decision: Pending.\n")),
        ("plan.md", format!("# plan.md: {name}\n\nPlan version: v1\n\n(no slices yet)\n")),
        ("docs/evidence/workflow-evidence-log.md", "# Evidence log\n\n| Slice | Requirements | Result | Human decision |\n|---|---|---|---|\n".into()),
        ("docs/interview/interview-log.md", "# Interview log\n\nOwner answers are kept verbatim.\n".into()),
        ("docs/adr/README.md", "# Decisions (ADRs)\n\nAll Proposed until a person accepts them.\n".into()),
        (OQ_FILE, OQ_HEAD.into()),
    ]
}

pub fn create_project(root: impl AsRef<Path>, name: &str) -> Result<Project> {
    let root = root.as_ref();
    let meta = root.join(".harness").join("project.json");
    if meta.exists() {
        return Err(Error::msg(format!("already a SmartAi project: {}", root.display())));
    }
    fs::create_dir_all(root)?;
    for d in HARNESS_DIRS {
        fs::create_dir_all(root.join(".harness").join(d))?;
    }
    let mem = ProjectMemory::new(root);
    for (rel, body) in templates(name) {
        if !mem.exists(rel)? {
            mem.save(rel, &body)?;
        }
    }
    let created = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
    atomic_write_file(&meta, &serde_json::to_string_pretty(&json!({ "name": name, "schema": 1, "created": created }))?)?;
    let p = Project::new(root, name)?;
    p.events.append("project.created", &json!({ "name": name }), "project")?;
    Ok(p)
}

pub fn open_project(root: impl AsRef<Path>) -> Result<Project> {
    let root = root.as_ref();
    let meta = root.join(".harness").join("project.json");
    if !meta.exists() {
        return Err(Error::msg(format!("not a SmartAi project (missing .harness/project.json): {}", root.display())));
    }
    let v: Value = serde_json::from_str(&fs::read_to_string(&meta)?)?;
    let name = v.get("name").and_then(Value::as_str).ok_or_else(|| Error::msg("project.json has no name"))?;
    Project::new(root, name)
}
