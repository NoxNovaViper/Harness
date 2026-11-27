use serde_json::json;
use smartai_core::quota::{Decision, Planned, QuotaConfig, QuotaGuard, StopReason, Why};
use smartai_core::*;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

type Handler = Box<dyn Fn(&HttpRequest) -> smartai_core::Result<HttpResponse> + Send + Sync>;
struct Fake {
    handler: Handler,
    seen: Mutex<Vec<(String, Vec<(String, String)>)>>,
}
impl Fake {
    fn new(h: impl Fn(&HttpRequest) -> smartai_core::Result<HttpResponse> + Send + Sync + 'static) -> Arc<Self> {
        Arc::new(Fake { handler: Box::new(h), seen: Mutex::new(vec![]) })
    }
}
impl HttpClient for Fake {
    fn get(&self, r: &HttpRequest) -> smartai_core::Result<HttpResponse> {
        self.seen.lock().unwrap().push((r.url.clone(), r.headers.clone()));
        (self.handler)(r)
    }
}
fn resp(status: u16, body: &str) -> smartai_core::Result<HttpResponse> {
    Ok(HttpResponse { status, headers: vec![], body: body.into() })
}

/// Every byte of every file under `dir` (recursive), as lossy text.
fn all_text(dir: &Path) -> String {
    let mut out = String::new();
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            out += &all_text(&p);
        } else {
            out += &String::from_utf8_lossy(&fs::read(&p).unwrap());
        }
    }
    out
}

const GEMINI_KEY: &str = "AIzaSyA-unit-test-key-0123456789abcdefg";
const OR_KEY: &str = "sk-or-v1-0123456789abcdef0123456789abcdef0123456789abcdef";

fn setup(h: impl Fn(&HttpRequest) -> smartai_core::Result<HttpResponse> + Send + Sync + 'static) -> (tempfile::TempDir, Arc<MemorySecretStore>, Arc<Fake>, Providers) {
    let d = tempfile::tempdir().unwrap();
    let store = Arc::new(MemorySecretStore::new());
    let http = Fake::new(h);
    let p = Providers::open(d.path(), store.clone(), http.clone()).unwrap();
    (d, store, http, p)
}

// AC-03-01, AC-03: valid key is tested, stored in the secret store only, and leaves no trace
#[test]
fn ac_03_01_valid_gemini_key_is_tested_stored_in_secret_store_and_leaves_no_trace() {
    let (d, store, http, p) = setup(|_| resp(200, r#"{"models":[]}"#));
    let project = create_project(d.path().join("proj"), "Demo").unwrap();
    let c = p.connect(ProviderKind::Gemini, "personal", Secret::new(format!("  {GEMINI_KEY}\n"))).unwrap();
    // test call went to the approved host, key in a header, not in the address
    let seen = http.seen.lock().unwrap();
    assert_eq!(seen.len(), 1);
    assert!(seen[0].0.starts_with("https://generativelanguage.googleapis.com/") && !seen[0].0.contains(GEMINI_KEY));
    assert!(seen[0].1.iter().any(|(k, v)| k == "x-goog-api-key" && v == GEMINI_KEY), "pasted whitespace was trimmed");
    drop(seen);
    // stored in the secret store, retrievable only through the call-time accessor
    assert_eq!(store.len(), 1);
    assert_eq!(p.secret_for_call(&c.key.record.id).unwrap().expose(), GEMINI_KEY);
    assert!(c.key.has_secret);
    // no trace: files in app data, project folder, event log, JSON sent to the UI, Debug output
    p.events.append("some.step", &json!({ "note": format!("oops {GEMINI_KEY}") }), "t").unwrap();
    let files = all_text(d.path());
    assert!(!files.contains(GEMINI_KEY), "key found in a file");
    assert!(!files.contains(&GEMINI_KEY[..20]), "key fragment found in a file");
    assert!(!serde_json::to_string(&c).unwrap().contains(GEMINI_KEY));
    assert!(!format!("{c:?} {:?}", Secret::new(GEMINI_KEY)).contains(GEMINI_KEY));
    assert!(project.events.verify().unwrap().ok);
    assert!(!format!("{:?}", HttpRequest { url: "u".into(), headers: vec![("Authorization".into(), "Bearer sekrit".into())] }).contains("sekrit"));
}

#[test]
fn openrouter_key_info_is_kept_but_the_providers_label_field_is_not() {
    let truncated = &OR_KEY[..13]; // what OpenRouter's `label` field shows
    let body = json!({ "data": { "label": format!("{truncated}...cdef"), "is_free_tier": true, "limit": null, "limit_remaining": null,
        "free_model_daily_requests": { "limit": 50, "remaining": 38, "used": 12 }, "usage": 0.0 } }).to_string();
    let (d, _s, http, p) = setup(move |_| resp(200, &body));
    let c = p.connect(ProviderKind::OpenRouter, "", Secret::new(OR_KEY)).unwrap();
    assert_eq!(c.key.record.label, "OpenRouter key");
    assert!(http.seen.lock().unwrap()[0].1.iter().any(|(k, v)| k == "Authorization" && v == &format!("Bearer {OR_KEY}")));
    let r = c.key.record.retrieved.as_ref().unwrap();
    let get = |n: &str| r.facts.iter().find(|f| f.name == n).map(|f| f.value.clone());
    assert_eq!(get("is_free_tier").as_deref(), Some("true"));
    assert_eq!(get("free_model_daily_requests.limit").as_deref(), Some("50"));
    assert_eq!(get("limit"), None, "null is not shown as a value");
    assert!(c.notes.is_empty());
    let files = all_text(d.path());
    assert!(!files.contains(OR_KEY) && !files.contains(truncated), "no key or key fragment on disk");
}

#[test]
fn openrouter_non_free_key_gets_a_warning_note_but_is_still_connected() {
    let (_d, _s, _h, p) = setup(|_| resp(200, r#"{"data":{"is_free_tier":false}}"#));
    let c = p.connect(ProviderKind::OpenRouter, "x", Secret::new(OR_KEY)).unwrap();
    assert_eq!(c.notes.len(), 1);
    assert!(c.notes[0].contains("NFR-09"));
}

// AC-03-02
#[test]
fn ac_03_02_invalid_key_shows_the_error_and_stores_nothing() {
    // The provider echoes the key back in its error text: it must not reach the owner or any file.
    let (d, store, _h, p) = setup(|r| {
        let key = r.headers.iter().find(|(k, _)| k == "x-goog-api-key").unwrap().1.clone();
        resp(400, &format!(r#"{{"error":{{"message":"API key not valid: {key}"}}}}"#))
    });
    let err = p.connect(ProviderKind::Gemini, "bad", Secret::new(GEMINI_KEY)).unwrap_err();
    assert!(matches!(err, ConnectError::Invalid(_)));
    let msg = err.to_string();
    assert!(msg.contains("rejected") && msg.contains("Nothing was saved") && msg.contains("HTTP 400"), "{msg}");
    assert!(!msg.contains(GEMINI_KEY), "{msg}");
    assert!(store.is_empty());
    assert!(p.list().unwrap().is_empty());
    assert!(!d.path().join("providers.json").exists());
    assert!(!all_text(d.path()).contains("provider.key_added"));
    assert!(!all_text(d.path()).contains(GEMINI_KEY));
}

#[test]
fn unverifiable_attempts_store_nothing_and_say_so() {
    for (name, h) in [
        ("429", Box::new(|_: &HttpRequest| resp(429, "slow down")) as Handler),
        ("500", Box::new(|_: &HttpRequest| resp(500, "oops"))),
        ("network", Box::new(|_: &HttpRequest| Err(Error::msg("connection refused")))),
    ] {
        let d = tempfile::tempdir().unwrap();
        let store = Arc::new(MemorySecretStore::new());
        let p = Providers::open(d.path(), store.clone(), Fake::new(move |r| h(r))).unwrap();
        let err = p.connect(ProviderKind::OpenRouter, "x", Secret::new(OR_KEY)).unwrap_err();
        assert!(matches!(err, ConnectError::Unverified(_)), "{name}");
        assert!(err.to_string().contains("Try again later"), "{name}");
        assert!(store.is_empty() && p.list().unwrap().is_empty(), "{name}");
    }
    let (_d, store, http, p) = setup(|_| resp(200, "{}"));
    assert!(matches!(p.connect(ProviderKind::Gemini, "x", Secret::new("  \n ")).unwrap_err(), ConnectError::Invalid(_)));
    assert!(http.seen.lock().unwrap().is_empty(), "an empty key never reaches the network");
    assert!(store.is_empty());
}

#[test]
fn if_the_record_cannot_be_written_the_stored_key_is_rolled_back() {
    let (d, store, _h, p) = setup(|_| resp(200, "{}"));
    fs::create_dir(d.path().join("providers.json")).unwrap(); // make the metadata write fail
    assert!(p.connect(ProviderKind::Gemini, "x", Secret::new(GEMINI_KEY)).is_err());
    assert!(store.is_empty(), "no key left in the secret store without a record");
}

#[test]
fn only_approved_hosts_over_https_may_be_contacted() {
    for ok in ["https://openrouter.ai/api/v1/key", "https://OPENROUTER.ai/x", "https://generativelanguage.googleapis.com/v1beta/models?pageSize=1"] {
        assert!(check_allowed(ok).is_ok(), "{ok}");
    }
    for bad in ["http://openrouter.ai/x", "https://openrouter.ai.evil.com/x", "https://openrouter.ai@evil.com/", "https://evil.com/?u=https://openrouter.ai",
        "https://openrouter.ai:8443/x", "ftp://openrouter.ai", "openrouter.ai", "https://evil.com#openrouter.ai", ""] {
        assert!(check_allowed(bad).is_err(), "{bad}");
    }
    let inner = Fake::new(|_| resp(200, "{}"));
    let g = GuardedHttp(inner.clone());
    assert!(g.get(&HttpRequest { url: "https://evil.com/".into(), headers: vec![] }).is_err());
    assert!(inner.seen.lock().unwrap().is_empty(), "blocked before reaching the client");
}

// FR-07: entered limits, shown with their source; never hard-coded
#[test]
fn fr_07_entered_limits_are_validated_saved_and_shown_with_links_not_claims() {
    let (d, _s, _h, p) = setup(|_| resp(200, "{}"));
    let id = p.connect(ProviderKind::Gemini, "k", Secret::new(GEMINI_KEY)).unwrap().key.record.id;
    assert!(p.get(&id).unwrap().record.entered.is_none(), "nothing is assumed until the owner enters it");
    let bad = |l: Limit| p.set_entered(&id, vec![l], "").is_err();
    assert!(bad(Limit { label: "".into(), window_secs: 60, requests: Some(1), tokens: None }));
    assert!(bad(Limit { label: "a".into(), window_secs: 0, requests: Some(1), tokens: None }));
    assert!(bad(Limit { label: "a".into(), window_secs: 60, requests: None, tokens: None }));
    assert!(bad(Limit { label: "a".into(), window_secs: 60, requests: Some(0), tokens: None }));
    let lim = vec![Limit { label: "per minute".into(), window_secs: 60, requests: Some(10), tokens: Some(1000) }];
    let v = p.set_entered(&id, lim.clone(), "I read: prompts may be reviewed").unwrap();
    assert_eq!(v.record.entered.as_ref().unwrap().limits, lim);
    let again = Providers::open(d.path(), Arc::new(MemorySecretStore::new()), Fake::new(|_| resp(200, "{}"))).unwrap();
    let e = again.get(&id).unwrap();
    assert_eq!(e.record.entered.unwrap().terms_note, "I read: prompts may be reviewed");
    assert!(!e.has_secret, "a different secret store has no key: shown as missing, not crashed");
    assert!(e.links.iter().all(|l| l.url.starts_with("https://")) && !e.links.is_empty());
    assert!(ProviderKind::Gemini.info().links.iter().any(|l| l.url.contains("rate-limits")));
    // history of what was entered stays in the event log
    assert!(all_text(d.path()).contains("provider.limits_entered"));
}

#[test]
fn removing_a_key_deletes_the_secret_and_the_record_and_logs_it() {
    let (d, store, _h, p) = setup(|_| resp(200, "{}"));
    let id = p.connect(ProviderKind::Gemini, "k", Secret::new(GEMINI_KEY)).unwrap().key.record.id;
    p.remove(&id).unwrap();
    assert!(store.is_empty() && p.list().unwrap().is_empty());
    assert!(p.remove(&id).is_err());
    assert!(p.secret_for_call(&id).is_err());
    assert!(all_text(d.path()).contains("provider.key_removed"));
    assert!(p.events.verify().unwrap().ok);
}

// ---- Quota Guard ----
fn limits() -> Vec<Limit> {
    vec![Limit { label: "per minute".into(), window_secs: 60, requests: Some(10), tokens: Some(1000) }]
}
const ONE: Planned = Planned { requests: 1, tokens: 0 };

// AC-21-01
#[test]
fn ac_21_01_warns_before_exhaustion_then_waits_and_frees_the_slot_when_the_oldest_use_expires() {
    let d = tempfile::tempdir().unwrap();
    let mut g = QuotaGuard::open(d.path(), QuotaConfig::default()).unwrap();
    let l = limits();
    for i in 0..6 {
        g.record("k1", 1000 + i, 1, 0).unwrap();
    }
    assert_eq!(g.check("k1", &l, 1010, ONE, 0), Decision::Allow, "7 of 10 is below the warn point");
    g.record("k1", 1006, 1, 0).unwrap(); // 7 used
    match g.check("k1", &l, 1010, ONE, 0) {
        Decision::Warn { warnings } => assert_eq!((warnings[0].used, warnings[0].max), (8, 10)), // 8th call reaches 80%
        d => panic!("expected a warning before exhaustion, got {d:?}"),
    }
    for i in 0..3 {
        g.record("k1", 1007 + i, 1, 0).unwrap(); // 10 used
    }
    match g.check("k1", &l, 1010, ONE, 0) {
        Decision::Wait { until, why: Why::Exhausted { used, max, .. } } => assert_eq!((until, used, max), (1060, 10, 10)),
        d => panic!("{d:?}"),
    }
    assert_eq!(g.check("k1", &l, 1059, ONE, 0), Decision::Wait { until: 1060, why: Why::Exhausted { limit: "per minute".into(), metric: "requests", used: 10, max: 10 } });
    assert!(!matches!(g.check("k1", &l, 1060, ONE, 0), Decision::Wait { .. }), "the oldest use has left the window");
    assert_eq!(g.check("other-key", &l, 1010, ONE, 0), Decision::Allow, "counters are per key");
    let st = g.status("k1", &l, 1010);
    assert_eq!((st.windows[0].requests_used, st.windows[0].state, st.windows[0].frees_at), (10, "full", Some(1060)));
}

// AC-21-01 second half: back off, do not hammer
#[test]
fn ac_21_01_rate_limit_replies_cause_growing_back_off_and_retry_after_is_honoured() {
    let d = tempfile::tempdir().unwrap();
    let mut g = QuotaGuard::open(d.path(), QuotaConfig::default()).unwrap();
    let l = limits();
    assert_eq!(g.on_rate_limited("k", 100, None), 102);
    assert_eq!(g.check("k", &l, 101, ONE, 0), Decision::Wait { until: 102, why: Why::Backoff });
    assert_eq!(g.check("k", &l, 102, ONE, 0), Decision::Allow);
    assert_eq!(g.on_rate_limited("k", 102, None), 106, "second 429 doubles the wait");
    assert_eq!(g.on_rate_limited("k", 106, None), 114, "and again");
    assert_eq!(g.on_rate_limited("k", 114, Some(90)), 204, "Retry-After from the provider wins");
    assert_eq!(g.status("k", &l, 120).backoff_until, Some(204));
    for i in 0..20 {
        g.on_rate_limited("k", 300 + i, None);
    }
    let until = g.on_rate_limited("k", 400, None);
    assert!(until - 400 <= 300, "wait is capped");
    g.record("k", 500, 1, 0).unwrap(); // a success clears the back-off
    assert_eq!(g.check("k", &l, 500, ONE, 0), Decision::Allow);
    assert_eq!(g.status("k", &l, 500).consecutive_rate_limits, 0);
}

#[test]
fn token_windows_runs_caps_and_oversized_requests() {
    let d = tempfile::tempdir().unwrap();
    let cfg = QuotaConfig { max_requests_per_run: Some(3), ..QuotaConfig::default() };
    let mut g = QuotaGuard::open(d.path(), cfg).unwrap();
    let l = limits();
    g.record("k", 1000, 1, 600).unwrap();
    g.record("k", 1030, 1, 300).unwrap();
    // 900 used + 200 planned > 1000 tokens: must wait until the 600-token use expires, not the 300
    let p = Planned { requests: 1, tokens: 200 };
    assert!(matches!(g.check("k", &l, 1040, p, 0), Decision::Wait { until: 1060, why: Why::Exhausted { metric: "tokens", .. } }));
    assert!(matches!(g.check("k", &l, 1040, Planned { requests: 1, tokens: 5000 }, 0), Decision::Stop { reason: StopReason::ExceedsLimit { metric: "tokens", .. } }));
    assert_eq!(g.check("k", &[], 1040, ONE, 3), Decision::Stop { reason: StopReason::RunCap { cap: 3 } });
    assert_eq!(g.check("k", &[], 1040, ONE, 2), Decision::Allow, "no limits entered: nothing is assumed");
}

#[test]
fn kill_switch_stops_everything_and_survives_a_restart_and_a_torn_ledger_line() {
    let d = tempfile::tempdir().unwrap();
    let mut g = QuotaGuard::open(d.path(), QuotaConfig::default()).unwrap();
    g.record("k", 1000, 1, 0).unwrap();
    g.set_kill_switch(true).unwrap();
    assert_eq!(g.check("k", &limits(), 1001, ONE, 0), Decision::Stop { reason: StopReason::KillSwitch });
    drop(g);
    fs::OpenOptions::new().append(true).open(d.path().join("quota/usage.jsonl")).unwrap().write_all_torn();
    let mut g2 = QuotaGuard::open(d.path(), QuotaConfig::default()).unwrap();
    assert!(g2.kill_switch(), "still stopped after restart");
    assert_eq!(g2.status("k", &limits(), 1001).windows[0].requests_used, 1, "usage reloaded, torn line skipped");
    g2.set_kill_switch(false).unwrap();
    assert!(!g2.kill_switch() && !d.path().join("quota/kill-switch").exists());
    assert_eq!(g2.check("k", &limits(), 1001, ONE, 0), Decision::Allow);
}

trait Torn {
    fn write_all_torn(self);
}
impl Torn for fs::File {
    fn write_all_torn(mut self) {
        use std::io::Write;
        self.write_all(b"{\"t\":5,\"key\":\"k\",\"r\"").unwrap();
    }
}

// The UI's TypeScript types (src/types.ts) depend on these exact JSON shapes.
#[test]
fn json_shapes_match_what_the_ui_expects() {
    let (_d, _s, _h, p) = setup(|_| resp(200, r#"{"data":{"is_free_tier":true}}"#));
    let id = p.connect(ProviderKind::OpenRouter, "k", Secret::new(OR_KEY)).unwrap().key.record.id;
    let lim = vec![Limit { label: "m".into(), window_secs: 60, requests: Some(10), tokens: None }];
    let v = serde_json::to_value(p.set_entered(&id, lim.clone(), "n").unwrap()).unwrap();
    for k in ["id", "provider", "providerName", "label", "added", "retrieved", "entered", "hasSecret", "links"] {
        assert!(v.get(k).is_some(), "KeyView is missing `{k}`: {v}");
    }
    assert_eq!(v["provider"], "openrouter");
    assert_eq!(v["entered"]["limits"][0], json!({ "label": "m", "windowSecs": 60, "requests": 10, "tokens": null }));
    assert!(v["entered"]["termsNote"].is_string() && v["retrieved"]["asOf"].is_string() && v["retrieved"]["facts"][0]["name"].is_string());

    let d = tempfile::tempdir().unwrap();
    let mut g = QuotaGuard::open(d.path(), QuotaConfig::default()).unwrap();
    for i in 0..8 {
        g.record("k", 100 + i, 1, 0).unwrap();
    }
    let st = serde_json::to_value(g.status("k", &lim, 110)).unwrap();
    assert_eq!(st["windows"][0]["state"], "warn");
    for k in ["label", "windowSecs", "requestsUsed", "requestsLimit", "tokensUsed", "tokensLimit", "fraction", "state", "freesAt"] {
        assert!(st["windows"][0].get(k).is_some(), "WindowStatus missing `{k}`");
    }
    assert!(st.get("backoffUntil").is_some() && st.get("consecutiveRateLimits").is_some());
    let j = |dcn: Decision| serde_json::to_value(dcn).unwrap();
    assert_eq!(j(Decision::Allow), json!({ "decision": "allow" }));
    let warn = j(g.check("k", &lim, 110, ONE, 0));
    assert_eq!(warn["decision"], "warn");
    assert_eq!(warn["warnings"][0], json!({ "limit": "m", "metric": "requests", "used": 9, "max": 10 }));
    g.record("k", 109, 2, 0).unwrap();
    let wait = j(g.check("k", &lim, 110, ONE, 0));
    assert_eq!(wait, json!({ "decision": "wait", "until": 160, "why": { "kind": "exhausted", "limit": "m", "metric": "requests", "used": 10, "max": 10 } }));
    g.on_rate_limited("k2", 110, None);
    assert_eq!(j(g.check("k2", &lim, 110, ONE, 0)), json!({ "decision": "wait", "until": 112, "why": { "kind": "backoff" } }));
    g.set_kill_switch(true).unwrap();
    assert_eq!(j(g.check("k", &lim, 110, ONE, 0)), json!({ "decision": "stop", "reason": { "kind": "killSwitch" } }));
    let pi = serde_json::to_value(ProviderKind::Gemini.info()).unwrap();
    assert!(pi["kind"] == "gemini" && pi["name"].is_string() && pi["reportsLimits"] == false && pi["links"][0]["url"].is_string());
}
