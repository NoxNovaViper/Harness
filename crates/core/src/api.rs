//! Read-only view API for the desktop window (FR-01 shell). All logic lives here so it is tested
//! on every platform; the Tauri layer only forwards calls. Every function takes the project root,
//! so the window holds no hidden state. Nothing here deletes or overwrites anything.
use crate::error::Result;
use crate::eventlog::EventRecord;
use crate::memory::VersionInfo;
use crate::project::{create_project, open_project, Project};
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSummary {
    pub root: String,
    pub name: String,
    pub event_count: usize,
    pub chain_ok: bool,
    pub broken_at: Option<u64>,
    pub corrupt_lines: usize,
    pub open_questions: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileView {
    pub path: String,
    pub content: String,
    /// The version number shown in `content` (the current one unless an older one was asked for).
    pub version: u32,
    pub current_version: u32,
    pub versions: Vec<VersionInfo>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EventsView {
    pub total: usize,
    pub chain_ok: bool,
    pub broken_at: Option<u64>,
    pub corrupt_lines: usize,
    /// Newest first, at most `limit`.
    pub events: Vec<EventRecord>,
}

#[derive(Debug, Serialize)]
pub struct QuestionView {
    pub id: String,
    pub text: String,
    pub status: String,
}

fn summarize(p: &Project) -> Result<ProjectSummary> {
    let v = p.events.verify()?;
    Ok(ProjectSummary {
        root: p.root.display().to_string(),
        name: p.name.clone(),
        event_count: v.count,
        chain_ok: v.ok,
        broken_at: v.broken_at,
        corrupt_lines: p.events.corrupt_lines.get(),
        open_questions: p.open_questions()?.iter().filter(|q| q.status == "Open").count(),
    })
}

/// Create a project. Unlike the low-level `create_project`, this refuses a folder that already has
/// files in it, so a window user cannot scatter project files into e.g. their Documents folder.
pub fn create(root: &Path, name: &str) -> Result<ProjectSummary> {
    if root.is_dir() && !root.join(".harness").join("project.json").exists() && std::fs::read_dir(root)?.next().is_some() {
        return Err(crate::error::Error::msg(format!("folder is not empty: {}. Choose an empty folder.", root.display())));
    }
    let name = name.trim();
    summarize(&create_project(root, if name.is_empty() { "Untitled" } else { name })?)
}

pub fn open(root: &Path) -> Result<ProjectSummary> {
    summarize(&open_project(root)?)
}

pub fn list_files(root: &Path) -> Result<Vec<String>> {
    open_project(root)?.memory.list_files()
}

/// Read a memory file; `version = None` means the current one.
pub fn read_file(root: &Path, rel: &str, version: Option<u32>) -> Result<FileView> {
    let p = open_project(root)?;
    let current = p.memory.current_version(rel)?;
    let v = version.unwrap_or(current);
    let content = if v == current { p.memory.read(rel)? } else { p.memory.read_version(rel, v)? };
    Ok(FileView { path: rel.into(), content, version: v, current_version: current, versions: p.memory.list_versions(rel)? })
}

pub fn list_events(root: &Path, limit: usize) -> Result<EventsView> {
    let p = open_project(root)?;
    let v = p.events.verify()?;
    let mut events = p.events.read_all()?;
    events.reverse();
    events.truncate(limit);
    Ok(EventsView { total: v.count, chain_ok: v.ok, broken_at: v.broken_at, corrupt_lines: p.events.corrupt_lines.get(), events })
}

pub fn list_questions(root: &Path) -> Result<Vec<QuestionView>> {
    Ok(open_project(root)?
        .open_questions()?
        .into_iter()
        .map(|q| QuestionView { id: q.id, text: q.text, status: q.status })
        .collect())
}
