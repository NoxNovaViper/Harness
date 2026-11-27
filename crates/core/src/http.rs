//! Minimal HTTP seam. Core logic never opens sockets itself; it talks to an `HttpClient`.
//! Only GET is needed in this slice. Every URL must pass `check_allowed` (NFR-02, AGENTS §6:
//! no network call except to an approved Provider).
use crate::error::{Error, Result};
use std::fmt;
use std::sync::Arc;

/// Hosts SmartAi may contact in v1 (OQ-05 resolved by the owner: Gemini and OpenRouter).
pub const ALLOWED_HOSTS: [&str; 2] = ["generativelanguage.googleapis.com", "openrouter.ai"];

pub struct HttpRequest {
    pub url: String,
    pub headers: Vec<(String, String)>,
}

/// Debug prints header names only, never values (they carry keys).
impl fmt::Debug for HttpRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<&str> = self.headers.iter().map(|(k, _)| k.as_str()).collect();
        f.debug_struct("HttpRequest").field("url", &self.url).field("header_names", &names).finish()
    }
}

#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl HttpResponse {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
}

pub trait HttpClient: Send + Sync {
    fn get(&self, req: &HttpRequest) -> Result<HttpResponse>;
}

/// https only, exact host match, no user-info, no port, so `https://openrouter.ai.evil.com` and
/// `https://openrouter.ai@evil.com` are refused.
pub fn check_allowed(url: &str) -> Result<()> {
    let rest = url.strip_prefix("https://").ok_or_else(|| Error::msg("only https:// addresses are allowed"))?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let host = &rest[..end];
    if host.contains('@') || host.contains(':') || host.contains('\\') {
        return Err(Error::msg("address not allowed"));
    }
    if ALLOWED_HOSTS.contains(&host.to_ascii_lowercase().as_str()) {
        Ok(())
    } else {
        Err(Error::msg(format!("host is not an approved provider: {host}")))
    }
}

/// Wraps any client so that the allow-list is enforced in one place.
pub struct GuardedHttp(pub Arc<dyn HttpClient>);

impl HttpClient for GuardedHttp {
    fn get(&self, req: &HttpRequest) -> Result<HttpResponse> {
        check_allowed(&req.url)?;
        self.0.get(req)
    }
}
