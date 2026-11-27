use smartai_core::{HttpClient, HttpRequest};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

/// One-shot local HTTP server returning `reply`; sends back the raw request it received.
fn serve(reply: &'static str) -> (String, thread::JoinHandle<String>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    let h = thread::spawn(move || {
        let (mut s, _) = l.accept().unwrap();
        let mut buf = [0u8; 4096];
        let n = s.read(&mut buf).unwrap();
        s.write_all(reply.as_bytes()).unwrap();
        String::from_utf8_lossy(&buf[..n]).into_owned()
    });
    (url, h)
}

#[test]
fn ureq_client_sends_headers_and_returns_status_headers_and_body_even_for_errors() {
    let (url, h) = serve("HTTP/1.1 429 Too Many Requests\r\nRetry-After: 17\r\nContent-Length: 4\r\nConnection: close\r\n\r\nslow");
    let r = smartai_platform::UreqClient::new()
        .get(&HttpRequest { url: format!("{url}/x"), headers: vec![("x-goog-api-key".into(), "K123".into())] })
        .unwrap();
    assert_eq!((r.status, r.body.as_str(), r.header("retry-after")), (429, "slow", Some("17")));
    assert!(h.join().unwrap().to_lowercase().contains("x-goog-api-key: k123"));
}

#[test]
fn ureq_client_does_not_follow_redirects_so_a_key_header_cannot_travel() {
    let (url, _h) = serve("HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:1/elsewhere\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    let r = smartai_platform::UreqClient::new().get(&HttpRequest { url, headers: vec![("Authorization".into(), "Bearer K".into())] }).unwrap();
    assert_eq!(r.status, 302);
}

#[test]
fn transport_errors_do_not_echo_request_headers() {
    let err = smartai_platform::UreqClient::new()
        .get(&HttpRequest { url: "http://127.0.0.1:1/".into(), headers: vec![("Authorization".into(), "Bearer SEKRIT".into())] })
        .unwrap_err()
        .to_string();
    assert!(err.starts_with("network problem") && !err.contains("SEKRIT"), "{err}");
}

#[cfg(windows)]
#[test]
fn windows_credential_manager_round_trip() {
    use smartai_core::{Secret, SecretStore};
    let s = smartai_platform::WindowsSecretStore::with_service("SmartAi-test-delete-me");
    let id = format!("t{}", std::process::id());
    assert!(s.get(&id).unwrap().is_none());
    s.set(&id, &Secret::new("value-123")).unwrap();
    assert_eq!(s.get(&id).unwrap().unwrap().expose(), "value-123");
    assert!(s.contains(&id).unwrap());
    s.set(&id, &Secret::new("value-456")).unwrap();
    assert_eq!(s.get(&id).unwrap().unwrap().expose(), "value-456", "set replaces");
    s.delete(&id).unwrap();
    assert!(s.get(&id).unwrap().is_none());
    s.delete(&id).unwrap(); // deleting a missing entry is fine
}
