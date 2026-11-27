//! Quota Guard, basic form (FR-21, ADR-009, AC-21-01).
//! Works only from (a) limits the owner entered and (b) usage SmartAi itself observed. It never
//! assumes a provider's limits. All time is passed in (unix seconds) so behaviour is testable.
//! Included: per-key rolling windows (requests and tokens), warn before a limit, wait when full,
//! exponential back-off on rate-limit replies (honouring Retry-After), per-run request cap, kill switch.
//! Not yet: loop detection and step-level stops (they need the runtime, slice H-04).
use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

/// One owner-entered limit: "up to N requests and/or M tokens per window_secs".
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Limit {
    pub label: String,
    pub window_secs: u64,
    pub requests: Option<u64>,
    pub tokens: Option<u64>,
}

impl Limit {
    pub fn validate(&self) -> Result<()> {
        if self.label.trim().is_empty() {
            return Err(Error::msg("a limit needs a label"));
        }
        if self.window_secs == 0 {
            return Err(Error::msg(format!("limit '{}': the window must be longer than 0 seconds", self.label)));
        }
        if self.requests.is_none() && self.tokens.is_none() {
            return Err(Error::msg(format!("limit '{}': enter a request count, a token count, or both", self.label)));
        }
        if self.requests == Some(0) || self.tokens == Some(0) {
            return Err(Error::msg(format!("limit '{}': a limit of 0 is not usable", self.label)));
        }
        Ok(())
    }
}

/// TODO(OQ-33): these defaults are engineering placeholders, not provider facts. The owner decides them.
#[derive(Debug, Clone)]
pub struct QuotaConfig {
    /// Warn once use reaches this fraction of any limit (0 < f <= 1).
    pub warn_fraction: f64,
    pub backoff_base_secs: u64,
    pub backoff_cap_secs: u64,
    /// Hard stop for runaway runs. `None` = no cap until the owner sets one.
    pub max_requests_per_run: Option<u64>,
}

impl Default for QuotaConfig {
    fn default() -> Self {
        Self { warn_fraction: 0.8, backoff_base_secs: 2, backoff_cap_secs: 300, max_requests_per_run: None }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Planned {
    pub requests: u64,
    pub tokens: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Warning {
    pub limit: String,
    pub metric: &'static str,
    pub used: u64,
    pub max: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Why {
    Backoff,
    Exhausted { limit: String, metric: &'static str, used: u64, max: u64 },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum StopReason {
    KillSwitch,
    RunCap { cap: u64 },
    /// One request alone is larger than the limit, so waiting cannot help.
    ExceedsLimit { limit: String, metric: &'static str, max: u64 },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "decision", rename_all = "camelCase")]
pub enum Decision {
    Allow,
    /// Allowed, but the owner should be told (AC-21-01).
    Warn { warnings: Vec<Warning> },
    /// Do not call before `until` (unix seconds). The runtime may use the Fallback Chain instead (FR-22).
    Wait { until: u64, why: Why },
    Stop { reason: StopReason },
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowStatus {
    pub label: String,
    pub window_secs: u64,
    pub requests_used: u64,
    pub requests_limit: Option<u64>,
    pub tokens_used: u64,
    pub tokens_limit: Option<u64>,
    /// Highest used/limit ratio across requests and tokens.
    pub fraction: f64,
    /// "ok", "warn" or "full".
    pub state: &'static str,
    /// When the oldest counted use leaves the window.
    pub frees_at: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyStatus {
    pub windows: Vec<WindowStatus>,
    pub backoff_until: Option<u64>,
    pub consecutive_rate_limits: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Entry {
    t: u64,
    key: String,
    r: u64,
    k: u64,
}

pub struct QuotaGuard {
    ledger: PathBuf,
    kill_file: PathBuf,
    cfg: QuotaConfig,
    entries: Vec<Entry>,
    backoff: HashMap<String, (u32, u64)>,
    kill: bool,
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

impl QuotaGuard {
    /// `dir` is the app data folder. Usage is an append-only ledger; the kill switch is a marker file so it survives a restart.
    pub fn open(dir: &Path, cfg: QuotaConfig) -> Result<Self> {
        let qdir = dir.join("quota");
        fs::create_dir_all(&qdir)?;
        let ledger = qdir.join("usage.jsonl");
        let mut entries = Vec::new();
        if let Ok(text) = fs::read_to_string(&ledger) {
            for line in text.lines() {
                if let Ok(e) = serde_json::from_str::<Entry>(line) {
                    entries.push(e); // a torn or unreadable line is skipped, like the event log
                }
            }
        }
        let kill_file = qdir.join("kill-switch");
        let kill = kill_file.exists();
        Ok(Self { ledger, kill_file, cfg, entries, backoff: HashMap::new(), kill })
    }

    pub fn kill_switch(&self) -> bool {
        self.kill
    }

    pub fn set_kill_switch(&mut self, on: bool) -> Result<()> {
        if on {
            crate::fsutil::atomic_write_file(&self.kill_file, "stopped by owner\n")?;
        } else if self.kill_file.exists() {
            fs::remove_file(&self.kill_file)?;
        }
        self.kill = on;
        Ok(())
    }

    /// Record one finished call. Also clears the rate-limit back-off for that key.
    pub fn record(&mut self, key_id: &str, now: u64, requests: u64, tokens: u64) -> Result<()> {
        let e = Entry { t: now, key: key_id.into(), r: requests, k: tokens };
        let mut f = OpenOptions::new().create(true).append(true).open(&self.ledger)?;
        f.write_all(format!("{}\n", serde_json::to_string(&e)?).as_bytes())?;
        f.sync_all()?;
        self.entries.push(e);
        self.backoff.remove(key_id);
        Ok(())
    }

    /// The provider said "rate limited". Back off; never retry before the returned time.
    pub fn on_rate_limited(&mut self, key_id: &str, now: u64, retry_after_secs: Option<u64>) -> u64 {
        let n = self.backoff.get(key_id).map(|b| b.0).unwrap_or(0) + 1;
        let exp = self.cfg.backoff_base_secs.saturating_mul(1u64.checked_shl(n - 1).unwrap_or(u64::MAX)).min(self.cfg.backoff_cap_secs);
        let wait = retry_after_secs.unwrap_or(exp).max(1);
        let until = now.saturating_add(wait);
        let until = until.max(self.backoff.get(key_id).map(|b| b.1).unwrap_or(0));
        self.backoff.insert(key_id.into(), (n, until));
        until
    }

    fn used(&self, key_id: &str, window: u64, now: u64) -> (u64, u64) {
        self.entries
            .iter()
            .filter(|e| e.key == key_id && e.t.saturating_add(window) > now)
            .fold((0, 0), |a, e| (a.0 + e.r, a.1 + e.k))
    }

    /// May a call using `planned` go ahead now? `run_requests` = requests the current run has already made.
    pub fn check(&self, key_id: &str, limits: &[Limit], now: u64, planned: Planned, run_requests: u64) -> Decision {
        if self.kill {
            return Decision::Stop { reason: StopReason::KillSwitch };
        }
        if let Some(cap) = self.cfg.max_requests_per_run {
            if run_requests + planned.requests > cap {
                return Decision::Stop { reason: StopReason::RunCap { cap } };
            }
        }
        if let Some(&(_, until)) = self.backoff.get(key_id) {
            if until > now {
                return Decision::Wait { until, why: Why::Backoff };
            }
        }
        let mut wait: Option<(u64, Why)> = None;
        let mut warnings = Vec::new();
        for l in limits {
            let (ur, uk) = self.used(key_id, l.window_secs, now);
            for (metric, max, used, plan) in [("requests", l.requests, ur, planned.requests), ("tokens", l.tokens, uk, planned.tokens)] {
                let Some(max) = max else { continue };
                if plan > max {
                    return Decision::Stop { reason: StopReason::ExceedsLimit { limit: l.label.clone(), metric, max } };
                }
                if used + plan > max {
                    // Earliest moment enough old use has left the window.
                    let mut inside: Vec<&Entry> =
                        self.entries.iter().filter(|e| e.key == key_id && e.t.saturating_add(l.window_secs) > now).collect();
                    inside.sort_by_key(|e| e.t);
                    let mut running = used;
                    let mut until = now + l.window_secs;
                    for e in inside {
                        running -= if metric == "requests" { e.r } else { e.k };
                        if running + plan <= max {
                            until = e.t + l.window_secs;
                            break;
                        }
                    }
                    if wait.as_ref().map(|w| until > w.0).unwrap_or(true) {
                        wait = Some((until, Why::Exhausted { limit: l.label.clone(), metric, used, max }));
                    }
                } else if (used + plan) as f64 >= max as f64 * self.cfg.warn_fraction {
                    warnings.push(Warning { limit: l.label.clone(), metric, used: used + plan, max });
                }
            }
        }
        if let Some((until, why)) = wait {
            return Decision::Wait { until, why };
        }
        if warnings.is_empty() {
            Decision::Allow
        } else {
            Decision::Warn { warnings }
        }
    }

    pub fn status(&self, key_id: &str, limits: &[Limit], now: u64) -> KeyStatus {
        let windows = limits
            .iter()
            .map(|l| {
                let (ur, uk) = self.used(key_id, l.window_secs, now);
                let ratio = |u: u64, m: Option<u64>| m.map(|m| u as f64 / m as f64).unwrap_or(0.0);
                let fraction = ratio(ur, l.requests).max(ratio(uk, l.tokens));
                let frees_at = self
                    .entries
                    .iter()
                    .filter(|e| e.key == key_id && e.t.saturating_add(l.window_secs) > now)
                    .map(|e| e.t + l.window_secs)
                    .min();
                WindowStatus {
                    label: l.label.clone(),
                    window_secs: l.window_secs,
                    requests_used: ur,
                    requests_limit: l.requests,
                    tokens_used: uk,
                    tokens_limit: l.tokens,
                    fraction,
                    state: if fraction >= 1.0 { "full" } else if fraction >= self.cfg.warn_fraction { "warn" } else { "ok" },
                    frees_at,
                }
            })
            .collect();
        let b = self.backoff.get(key_id).copied();
        KeyStatus {
            windows,
            backoff_until: b.map(|b| b.1).filter(|u| *u > now),
            consecutive_rate_limits: b.map(|b| b.0).unwrap_or(0),
        }
    }
}
