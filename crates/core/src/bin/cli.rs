//! Minimal CLI to try the core: init, status, oq.
use smartai_core::{create_project, open_project, Result};
use std::fs;

fn usage() -> ! {
    eprintln!("usage: smartai-cli init <dir> <name> | status <dir> | oq <dir> add <text> | oq <dir> list");
    std::process::exit(2);
}

fn run(a: &[String]) -> Result<()> {
    if a.len() < 2 {
        usage();
    }
    match a[0].as_str() {
        "init" => {
            let name = a[2..].join(" ");
            let name = if name.trim().is_empty() { "Untitled" } else { name.trim() };
            create_project(&a[1], name)?;
            println!("created {}", a[1]);
        }
        "status" => {
            let p = open_project(&a[1])?;
            let v = p.events.verify()?;
            let chain = if v.ok { "OK".to_string() } else { format!("BROKEN at {}", v.broken_at.unwrap_or(0)) };
            let ckpts = fs::read_dir(&p.checkpoints.dir)?.count();
            let open = p.open_questions()?.iter().filter(|q| q.status == "Open").count();
            println!("project: {}\nevents: {} (chain {chain})\ncheckpoint files: {ckpts}\nopen questions: {open}", p.name, v.count);
        }
        "oq" => {
            let p = open_project(&a[1])?;
            if a.get(2).map(String::as_str) == Some("add") {
                println!("{}", p.add_open_question(&a[3..].join(" "))?);
            } else {
                for q in p.open_questions()? {
                    println!("{}  {}  {}", q.id, q.status, q.text);
                }
            }
        }
        _ => usage(),
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = run(&args) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
