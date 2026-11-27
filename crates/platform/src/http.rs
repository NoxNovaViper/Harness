use smartai_core::{Error, HttpClient, HttpRequest, HttpResponse, Result};
use std::time::Duration;

/// Blocking HTTPS GET client. Redirects are NOT followed: a redirect could carry the key header to
/// another host. Wrap it in `smartai_core::GuardedHttp` to enforce the approved-host list.
pub struct UreqClient {
    agent: ureq::Agent,
}

impl UreqClient {
    pub fn new() -> Self {
        Self { agent: ureq::AgentBuilder::new().redirects(0).timeout(Duration::from_secs(20)).user_agent("SmartAi/0.1").build() }
    }
}

impl Default for UreqClient {
    fn default() -> Self {
        Self::new()
    }
}

fn collect(resp: ureq::Response) -> Result<HttpResponse> {
    let status = resp.status();
    let headers = resp.headers_names().into_iter().filter_map(|n| resp.header(&n).map(|v| (n.clone(), v.to_string()))).collect();
    let mut body = String::new();
    use std::io::Read;
    resp.into_reader().take(256 * 1024).read_to_string(&mut body).map_err(|e| Error::msg(format!("could not read the answer: {e}")))?;
    Ok(HttpResponse { status, headers, body })
}

impl HttpClient for UreqClient {
    fn get(&self, req: &HttpRequest) -> Result<HttpResponse> {
        let mut r = self.agent.get(&req.url);
        for (k, v) in &req.headers {
            r = r.set(k, v);
        }
        match r.call() {
            Ok(resp) => collect(resp),
            // 4xx/5xx still carry a body and headers (Retry-After); hand them to the core.
            Err(ureq::Error::Status(_, resp)) => collect(resp),
            // Transport errors: the message never includes request headers.
            Err(ureq::Error::Transport(t)) => Err(Error::msg(format!("network problem: {}", t.kind()))),
        }
    }
}
