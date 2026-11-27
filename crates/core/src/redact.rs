//! Defence in depth for BR-06: scrub obvious API-key shapes before anything is logged.
//! This is NOT the secret store (slice H-02); it only reduces accidental leaks.
use regex::Regex;
use serde_json::Value;
use std::sync::OnceLock;

fn patterns() -> &'static [Regex] {
    static P: OnceLock<Vec<Regex>> = OnceLock::new();
    P.get_or_init(|| {
        [
            r"AIza[0-9A-Za-z_-]{35}",           // Google API keys
            r"sk-or-v1-[0-9a-fA-F]{32,}",       // OpenRouter keys
            r"sk-[A-Za-z0-9_-]{20,}",           // generic sk- style keys
            r"Bearer\s+[A-Za-z0-9._~+/-]{20,}", // bearer tokens
        ]
        .iter()
        .map(|p| Regex::new(p).expect("valid pattern"))
        .collect()
    })
}

pub fn redact_string(s: &str) -> String {
    let mut out = s.to_string();
    for p in patterns() {
        out = p.replace_all(&out, "[REDACTED]").into_owned();
    }
    out
}

pub fn redact(v: &Value) -> Value {
    match v {
        Value::String(s) => Value::String(redact_string(s)),
        Value::Array(a) => Value::Array(a.iter().map(redact).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), redact(x))).collect()),
        other => other.clone(),
    }
}
