//! A Session records steps to the Event Log and checkpoints after each one (FR-13).
//! One AI at a time (FR-08) is enforced in the runtime slice (H-04), not here.
use crate::error::Result;
use crate::eventlog::EventRecord;
use crate::project::Project;
use serde_json::{json, Value};

pub struct Session<'a> {
    pub project: &'a Project,
    pub id: String,
    step: u64,
    pub state: Value,
    /// Events logged after the checkpoint we resumed from (work that was not checkpointed).
    pub uncheckpointed: Vec<EventRecord>,
    pub resumed: bool,
}

fn base36(mut n: u128) -> String {
    const D: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if n == 0 {
        return "0".into();
    }
    let mut v = Vec::new();
    while n > 0 {
        v.push(D[(n % 36) as usize]);
        n /= 36;
    }
    v.reverse();
    String::from_utf8(v).expect("ascii")
}

impl<'a> Session<'a> {
    pub fn start(project: &'a Project, id: Option<&str>) -> Result<Self> {
        let id = match id {
            Some(i) => i.to_string(),
            None => {
                let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
                format!("s{}", base36(ms))
            }
        };
        project.events.append("session.start", &json!({}), &id)?;
        Ok(Session { project, id, step: 0, state: Value::Null, uncheckpointed: vec![], resumed: false })
    }

    /// Resume from the newest valid checkpoint. Returns `None` if the session has none.
    pub fn resume(project: &'a Project, id: &str) -> Result<Option<Self>> {
        let (Some(cp), _) = project.checkpoints.latest(id)? else { return Ok(None) };
        let lost: Vec<EventRecord> =
            project.events.read_all()?.into_iter().filter(|e| e.session == id && e.seq > cp.event_seq).collect();
        project.events.append("session.resume", &json!({ "fromStep": cp.step, "uncheckpointedEvents": lost.len() }), id)?;
        Ok(Some(Session { project, id: id.into(), step: cp.step, state: cp.state, uncheckpointed: lost, resumed: true }))
    }

    pub fn current_step(&self) -> u64 {
        self.step
    }

    /// Log the step, then checkpoint the state it produced.
    pub fn record(&mut self, kind: &str, data: &Value, state: Value) -> Result<u64> {
        let ev = self.project.events.append(kind, data, &self.id)?;
        let next = self.step + 1;
        self.project.checkpoints.write(&self.id, next, ev.seq, &state)?;
        self.step = next;
        self.state = state;
        Ok(next)
    }
}
