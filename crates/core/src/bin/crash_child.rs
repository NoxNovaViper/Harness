//! Test helper: runs in a child process and is killed by the failpoint mid-write.
use serde_json::json;
use smartai_core::{open_project, Session};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let p = open_project(&a[0]).expect("open project");
    match a[1].as_str() {
        "steps" => {
            let mut s = Session::start(&p, Some("s1")).expect("start");
            for i in 1..=5 {
                s.record("step", &json!({ "i": i }), json!({ "done": i })).expect("record");
            }
        }
        "save" => {
            p.memory.save("PRD.md", "# PRD\n\nNEW CONTENT\n").expect("save");
        }
        other => panic!("unknown mode {other}"),
    }
}
