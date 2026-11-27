//! Secret handling (FR-06, BR-06, NFR-03, ADR-003).
//! A `Secret` cannot be printed, serialised or cloned by accident: no Display, no Serialize,
//! Debug is masked. Code that must send it somewhere calls `expose()` explicitly, which is easy to grep for.
use crate::error::Result;
use std::collections::HashMap;
use std::fmt;
use std::sync::Mutex;

pub struct Secret(String);

impl Secret {
    pub fn new(s: impl Into<String>) -> Self {
        Secret(s.into())
    }
    /// The raw value. Only provider adapters and secret stores should call this.
    pub fn expose(&self) -> &str {
        &self.0
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(***)")
    }
}

/// Replace every occurrence of the secret in `text`, then also apply the generic key-shape redactor.
/// Used on anything that came back from a provider before it is shown or logged.
pub fn scrub(text: &str, secret: &Secret) -> String {
    let t = if secret.is_empty() { text.to_string() } else { text.replace(secret.expose(), "[REDACTED]") };
    crate::redact::redact_string(&t)
}

/// Where keys live. The real one is the Windows Credential Manager (crates/platform).
pub trait SecretStore: Send + Sync {
    fn set(&self, id: &str, secret: &Secret) -> Result<()>;
    fn get(&self, id: &str) -> Result<Option<Secret>>;
    fn delete(&self, id: &str) -> Result<()>;
    fn contains(&self, id: &str) -> Result<bool> {
        Ok(self.get(id)?.is_some())
    }
}

/// In-memory store for tests and for browser-less development. Never touches disk.
#[derive(Default)]
pub struct MemorySecretStore(Mutex<HashMap<String, String>>);

impl MemorySecretStore {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn len(&self) -> usize {
        self.0.lock().expect("lock").len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl SecretStore for MemorySecretStore {
    fn set(&self, id: &str, secret: &Secret) -> Result<()> {
        self.0.lock().expect("lock").insert(id.into(), secret.expose().into());
        Ok(())
    }
    fn get(&self, id: &str) -> Result<Option<Secret>> {
        Ok(self.0.lock().expect("lock").get(id).map(|s| Secret::new(s.clone())))
    }
    fn delete(&self, id: &str) -> Result<()> {
        self.0.lock().expect("lock").remove(id);
        Ok(())
    }
}
