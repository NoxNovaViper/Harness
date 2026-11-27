use smartai_core::api;

#[test]
fn window_api_create_open_list_read_and_events() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("p");
    let s = api::create(&root, "  Demo  ").unwrap();
    assert_eq!((s.name.as_str(), s.chain_ok, s.event_count), ("Demo", true, 1));
    assert_eq!(api::create(&root, "x").unwrap_err().to_string().contains("already"), true);
    assert_eq!(api::open(&root).unwrap().name, "Demo");

    let files = api::list_files(&root).unwrap();
    assert!(files.contains(&"PRD.md".to_string()) && files.contains(&"docs/open-questions.md".to_string()));
    assert!(files.iter().all(|f| !f.starts_with(".harness") && !f.starts_with("docs/history")), "{files:?}");

    // edit twice through the core, then view old and new versions through the window API
    let p = smartai_core::open_project(&root).unwrap();
    let v1 = p.memory.read("plan.md").unwrap();
    p.memory.save("plan.md", "two").unwrap();
    p.memory.save("plan.md", "three").unwrap();
    let cur = api::read_file(&root, "plan.md", None).unwrap();
    assert_eq!((cur.content.as_str(), cur.version, cur.current_version, cur.versions.len()), ("three", 3, 3, 3));
    assert_eq!(api::read_file(&root, "plan.md", Some(1)).unwrap().content, v1);
    assert_eq!(api::read_file(&root, "plan.md", Some(2)).unwrap().content, "two");
    assert!(api::read_file(&root, "plan.md", Some(9)).is_err());
    assert!(api::read_file(&root, "../x", None).is_err());
    assert!(api::read_file(&root, ".harness/events/log.jsonl", None).is_err());
    // history files are not listed as memory files
    assert!(!api::list_files(&root).unwrap().iter().any(|f| f.contains("-v0")));

    p.add_open_question("Which shell?").unwrap();
    let q = api::list_questions(&root).unwrap();
    assert_eq!((q.len(), q[0].status.as_str()), (1, "Open"));
    assert_eq!(api::open(&root).unwrap().open_questions, 1);

    let ev = api::list_events(&root, 2).unwrap();
    assert_eq!(ev.events.len(), 2);
    assert!(ev.events[0].seq > ev.events[1].seq, "newest first");
    assert!(ev.chain_ok && ev.total == 2);
    // JSON shape the UI relies on
    let j = serde_json::to_value(&ev).unwrap();
    assert!(j["chainOk"].as_bool().unwrap() && j["events"][0]["type"].is_string());
}

#[test]
fn window_api_reports_a_broken_chain() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("p");
    api::create(&root, "Demo").unwrap();
    let p = smartai_core::open_project(&root).unwrap();
    p.events.append("a", &serde_json::json!({"n": 1}), "s").unwrap();
    let f = &p.events.file;
    std::fs::write(f, std::fs::read_to_string(f).unwrap().replace("\"n\":1", "\"n\":9")).unwrap();
    let s = api::open(&root).unwrap();
    assert!(!s.chain_ok);
    assert_eq!(s.broken_at, Some(2));
}

#[test]
fn window_api_refuses_to_create_in_a_non_empty_folder() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("notes.txt"), "mine").unwrap();
    let err = api::create(d.path(), "Demo").unwrap_err().to_string();
    assert!(err.contains("not empty"), "{err}");
    assert!(!d.path().join(".harness").exists(), "nothing was written");
    assert!(api::create(&tempfile::tempdir().unwrap().path().join("fresh"), "Demo").is_ok());
    let empty = tempfile::tempdir().unwrap();
    assert!(api::create(empty.path(), "Demo").is_ok(), "an empty existing folder is fine");
}
