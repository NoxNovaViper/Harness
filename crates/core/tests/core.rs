use serde_json::json;
use smartai_core::{create_project, open_project, redact_string, Session};
use std::fs;
use std::path::Path;
use std::process::{Command, ExitStatus};

fn child(root: &Path, mode: &str, failpoint: Option<&str>) -> ExitStatus {
    let mut c = Command::new(env!("CARGO_BIN_EXE_crash-child"));
    c.arg(root).arg(mode).env("SMARTAI_TEST", "1");
    if let Some(f) = failpoint {
        c.env("SMARTAI_TEST_FAILPOINT", f);
    }
    c.status().expect("spawn child")
}

fn killed(s: &ExitStatus) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        s.signal().is_some()
    }
    #[cfg(not(unix))]
    {
        !s.success()
    }
}

// AC-09-01
#[test]
fn ac_09_01_new_project_has_memory_files_as_plain_text() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("p");
    let p = create_project(&root, "Demo").unwrap();
    for f in [
        "PRD.md", "architecture.md", "AGENTS.md", "STATUS.txt", "plan.md",
        "docs/evidence/workflow-evidence-log.md", "docs/interview/interview-log.md", "docs/open-questions.md",
    ] {
        let bytes = fs::read(root.join(f)).unwrap_or_else(|_| panic!("missing {f}"));
        assert!(!bytes.contains(&0u8), "{f} is plain text");
    }
    for d in ["events", "checkpoints", "artifacts", "handoffs", "revisions", "sim", "trash"] {
        assert!(root.join(".harness").join(d).is_dir(), "{d}");
    }
    assert_eq!(p.name, "Demo");
    assert!(create_project(&root, "Again").unwrap_err().to_string().contains("already"));
    assert_eq!(open_project(&root).unwrap().name, "Demo");
}

// AC-10-01, BR-05
#[test]
fn ac_10_01_editing_keeps_every_prior_version_and_numbers_the_new_one() {
    let d = tempfile::tempdir().unwrap();
    let p = create_project(d.path().join("p"), "Demo").unwrap();
    assert_eq!(p.memory.current_version("plan.md").unwrap(), 1);
    let v1 = p.memory.read("plan.md").unwrap();
    let r2 = p.memory.save("plan.md", "plan two").unwrap();
    let r3 = p.memory.save("plan.md", "plan three").unwrap();
    assert_eq!((r2.version, r3.version), (2, 3));
    assert_eq!(p.memory.read_version("plan.md", 1).unwrap(), v1);
    assert_eq!(p.memory.read_version("plan.md", 2).unwrap(), "plan two");
    assert_eq!(p.memory.read("plan.md").unwrap(), "plan three");
    let versions: Vec<u32> = p.memory.list_versions("plan.md").unwrap().iter().map(|v| v.version).collect();
    assert_eq!(versions, vec![1, 2, 3]);
    assert!(!p.memory.save("plan.md", "plan three").unwrap().changed, "identical save makes no new version");
    assert_eq!(p.memory.current_version("plan.md").unwrap(), 3);
}

#[test]
fn history_is_never_overwritten_and_same_named_files_do_not_collide() {
    let d = tempfile::tempdir().unwrap();
    let p = create_project(d.path().join("p"), "Demo").unwrap();
    p.memory.save("a/x.md", "1").unwrap();
    p.memory.save("a/x.md", "2").unwrap();
    p.memory.save("b/x.md", "A").unwrap();
    p.memory.save("b/x.md", "B").unwrap();
    assert_eq!(p.memory.read_version("a/x.md", 1).unwrap(), "1");
    assert_eq!(p.memory.read_version("b/x.md", 1).unwrap(), "A");
}

#[test]
fn memory_api_refuses_path_escape_and_reserved_folders() {
    let d = tempfile::tempdir().unwrap();
    let p = create_project(d.path().join("p"), "Demo").unwrap();
    for bad in [
        "../evil.md", "/etc/passwd", "C:\\x.md", "a/../../evil.md",
        ".harness/events/log.jsonl", "docs/history/PRD-v01.md",
        "docs/../.harness/project.json", "./.harness/x", "",
    ] {
        assert!(p.memory.save(bad, "x").is_err(), "{bad:?} must be refused");
    }
    assert!(!d.path().join("evil.md").exists());
}

// FR-11
#[test]
fn fr_11_open_questions_are_registered_and_resolved_without_losing_old_text() {
    let d = tempfile::tempdir().unwrap();
    let p = create_project(d.path().join("p"), "Demo").unwrap();
    assert_eq!(p.add_open_question("Which licence?").unwrap(), "OQ-01");
    assert_eq!(p.add_open_question("Which shell?").unwrap(), "OQ-02");
    p.resolve_open_question("OQ-01", "private").unwrap();
    let q = p.open_questions().unwrap();
    assert!(q[0].status.contains("Resolved: private"));
    assert_eq!(q[1].status, "Open");
    assert!(p.memory.read_version("docs/open-questions.md", 2).unwrap().contains("| OQ-01 | Which licence? | Open"));
    assert!(p.resolve_open_question("OQ-01", "again").is_err());
}

// Event log
#[test]
fn event_log_sequence_hash_chain_and_tamper_detection() {
    let d = tempfile::tempdir().unwrap();
    let p = create_project(d.path().join("p"), "Demo").unwrap();
    p.events.append("a", &json!({ "n": 1 }), "s").unwrap();
    p.events.append("b", &json!({ "n": 2 }), "s").unwrap();
    let v = p.events.verify().unwrap();
    assert_eq!((v.ok, v.count), (true, 3));
    let f = &p.events.file;
    fs::write(f, fs::read_to_string(f).unwrap().replace("\"n\":1", "\"n\":9")).unwrap();
    assert!(!open_project(&p.root).unwrap().events.verify().unwrap().ok);
}

#[test]
fn event_log_torn_last_line_is_skipped_and_log_keeps_working() {
    use std::io::Write;
    let d = tempfile::tempdir().unwrap();
    let p = create_project(d.path().join("p"), "Demo").unwrap();
    p.events.append("a", &json!({}), "s").unwrap();
    fs::OpenOptions::new().append(true).open(&p.events.file).unwrap().write_all(br#"{"seq":99,"ts":"x","ty"#).unwrap();
    let again = open_project(&p.root).unwrap();
    let e = again.events.append("b", &json!({}), "s").unwrap();
    assert_eq!(e.seq, 3);
    assert!(again.events.verify().unwrap().ok);
    assert_eq!(again.events.corrupt_lines.get(), 1);
}

// BR-06 defence in depth
#[test]
fn event_log_redacts_obvious_api_keys() {
    let d = tempfile::tempdir().unwrap();
    let p = create_project(d.path().join("p"), "Demo").unwrap();
    let gemini = format!("AIza{}", "a".repeat(35));
    let router = format!("sk-or-v1-{}", "ab12".repeat(10));
    let bearer = "x".repeat(30);
    p.events.append("call", &json!({ "header": format!("Bearer {bearer}"), "k": [gemini, router] }), "s").unwrap();
    let raw = fs::read_to_string(&p.events.file).unwrap();
    assert!(!raw.contains(&gemini) && !raw.contains(&router) && !raw.contains(&bearer));
    assert!(raw.contains("[REDACTED]"));
    assert_eq!(redact_string("plain text"), "plain text");
}

// Checkpoints, resume
#[test]
fn checkpoints_resume_from_newest_valid_and_skip_a_corrupt_newest() {
    let d = tempfile::tempdir().unwrap();
    let p = create_project(d.path().join("p"), "Demo").unwrap();
    {
        let mut s = Session::start(&p, Some("s1")).unwrap();
        s.record("step", &json!({ "i": 1 }), json!({ "done": 1 })).unwrap();
        s.record("step", &json!({ "i": 2 }), json!({ "done": 2 })).unwrap();
    }
    let p2 = open_project(&p.root).unwrap();
    let r = Session::resume(&p2, "s1").unwrap().unwrap();
    assert_eq!((r.current_step(), r.state.clone()), (2, json!({ "done": 2 })));
    let f = p.checkpoints.dir.join("ckpt-s1-00000002.json");
    fs::write(&f, fs::read_to_string(&f).unwrap().replace("\"done\": 2", "\"done\": 7")).unwrap();
    let p3 = open_project(&p.root).unwrap();
    let r2 = Session::resume(&p3, "s1").unwrap().unwrap();
    assert_eq!(r2.current_step(), 1);
    assert!(Session::resume(&p, "nope").unwrap().is_none());
    assert!(Session::start(&p, Some("../bad")).unwrap().record("x", &json!({}), json!({})).is_err());
}

// AC-13-01, NFR-04: forced crash, failure injection
#[test]
fn ac_13_01_crash_before_checkpoint_commit_leaves_no_partial_file_and_resumes_from_last() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("p");
    create_project(&root, "Demo").unwrap();
    let st = child(&root, "steps", Some("before-rename:ckpt-s1-00000003.json"));
    assert!(killed(&st), "child was killed mid-write: {st:?}");
    let files: Vec<String> = fs::read_dir(root.join(".harness").join("checkpoints"))
        .unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert!(!files.contains(&"ckpt-s1-00000003.json".to_string()), "no step-3 checkpoint exists");
    assert!(files.contains(&"ckpt-s1-00000002.json".to_string()));
    let p = open_project(&root).unwrap();
    let mut s = Session::resume(&p, "s1").unwrap().unwrap();
    assert_eq!(s.current_step(), 2);
    assert_eq!(s.state, json!({ "done": 2 }));
    assert_eq!(s.uncheckpointed.len(), 1, "the step-3 event is reported as not checkpointed");
    assert!(p.events.verify().unwrap().ok);
    s.record("step", &json!({ "i": 3 }), json!({ "done": 3 })).unwrap();
    let p2 = open_project(&root).unwrap();
    assert_eq!(Session::resume(&p2, "s1").unwrap().unwrap().current_step(), 3);
}

#[test]
fn nfr_04_crash_while_saving_memory_keeps_old_content_and_retry_succeeds() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("p");
    let p = create_project(&root, "Demo").unwrap();
    let before = p.memory.read("PRD.md").unwrap();
    let st = child(&root, "save", Some("before-rename:PRD.md"));
    assert!(killed(&st));
    let q = open_project(&root).unwrap();
    assert_eq!(q.memory.read("PRD.md").unwrap(), before, "no half-written PRD");
    let r = q.memory.save("PRD.md", "# PRD\n\nNEW CONTENT\n").unwrap();
    assert_eq!(r.version, 2);
    assert_eq!(q.memory.read_version("PRD.md", 1).unwrap(), before);
    assert_eq!(q.memory.list_versions("PRD.md").unwrap().len(), 2, "no duplicate archive after crash recovery");
}
