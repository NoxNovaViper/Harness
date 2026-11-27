//! Cloud Providers and API keys (FR-03, FR-06, FR-07; ADR-002, ADR-003).
//! Keys: validated with a live call first, then stored only in the SecretStore. The JSON file
//! beside it holds metadata only (id, provider, label, entered limits). It never holds a key,
//! a key fragment, or the provider's own "label" field (OpenRouter's contains a truncated key).
//! Limits and terms are never hard-coded as facts (OQ-26): they are either entered by the owner or
//! reported by the provider's API, and always shown with that source.
use crate::error::{Error, Result};
use crate::eventlog::EventLog;
use crate::fsutil::{atomic_write_file, sha256};
use crate::http::{HttpClient, HttpRequest};
use crate::quota::Limit;
use crate::secrets::{scrub, Secret, SecretStore};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderKind {
    Gemini,
    OpenRouter,
}

#[derive(Debug, Clone, Serialize)]
pub struct Link {
    pub label: &'static str,
    pub url: &'static str,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInfo {
    pub kind: ProviderKind,
    pub name: &'static str,
    /// Official pages, shown as links only. SmartAi does not claim what is on them.
    pub links: Vec<Link>,
    /// Whether this provider's API reports anything about limits at key-check time.
    pub reports_limits: bool,
}

impl ProviderKind {
    pub const ALL: [ProviderKind; 2] = [ProviderKind::Gemini, ProviderKind::OpenRouter];

    pub fn parse(s: &str) -> Result<Self> {
        match s {
            "gemini" => Ok(Self::Gemini),
            "openrouter" => Ok(Self::OpenRouter),
            other => Err(Error::msg(format!("unknown provider: {other}"))),
        }
    }

    pub fn info(self) -> ProviderInfo {
        match self {
            Self::Gemini => ProviderInfo {
                kind: self,
                name: "Google Gemini",
                links: vec![
                    Link { label: "Rate limits", url: "https://ai.google.dev/gemini-api/docs/rate-limits" },
                    Link { label: "Terms of service", url: "https://ai.google.dev/gemini-api/terms" },
                ],
                reports_limits: false,
            },
            Self::OpenRouter => ProviderInfo {
                kind: self,
                name: "OpenRouter",
                links: vec![
                    Link { label: "Limits", url: "https://openrouter.ai/docs/use-cases/limits" },
                    Link { label: "Data and privacy", url: "https://openrouter.ai/docs/guides/privacy" },
                    Link { label: "Terms of service", url: "https://openrouter.ai/terms" },
                    Link { label: "Privacy policy", url: "https://openrouter.ai/privacy" },
                ],
                reports_limits: true,
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Fact {
    pub name: String,
    pub value: String,
}

/// What the provider's own API said about this key at connect time.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Retrieved {
    pub as_of: String,
    pub source: String,
    pub facts: Vec<Fact>,
}

/// What the owner typed in from the provider's published pages.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entered {
    pub entered_at: String,
    pub limits: Vec<Limit>,
    pub terms_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyRecord {
    pub id: String,
    pub provider: ProviderKind,
    pub label: String,
    pub added: String,
    pub retrieved: Option<Retrieved>,
    pub entered: Option<Entered>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyView {
    #[serde(flatten)]
    pub record: KeyRecord,
    pub provider_name: &'static str,
    pub has_secret: bool,
    pub links: Vec<Link>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Registry {
    schema: u32,
    keys: Vec<KeyRecord>,
}

/// Why a connect attempt did not store anything.
#[derive(Debug)]
pub enum ConnectError {
    /// The provider rejected the key.
    Invalid(String),
    /// We could not tell (network, rate limit, provider error). Nothing was stored.
    Unverified(String),
    Other(Error),
}

impl std::fmt::Display for ConnectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConnectError::Invalid(m) => write!(f, "Key rejected: {m}. Nothing was saved."),
            ConnectError::Unverified(m) => write!(f, "Could not check the key: {m}. Nothing was saved. Try again later."),
            ConnectError::Other(e) => write!(f, "{e}"),
        }
    }
}
impl std::error::Error for ConnectError {}
impl From<Error> for ConnectError {
    fn from(e: Error) -> Self {
        ConnectError::Other(e)
    }
}

#[derive(Debug, Serialize)]
pub struct Connected {
    pub key: KeyView,
    pub notes: Vec<String>,
}

fn now_iso() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

fn new_id() -> String {
    static C: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let h = sha256(format!("{nanos}-{}-{}", std::process::id(), C.fetch_add(1, Ordering::Relaxed)));
    format!("k{}", &h[..12])
}

/// Short, scrubbed excerpt of a provider's error body.
fn excerpt(body: &str, key: &Secret) -> String {
    let msg = body.split_whitespace().collect::<Vec<_>>().join(" ");
    let msg: String = scrub(&msg, key).chars().take(160).collect();
    msg
}

fn fact_str(v: &Value) -> Option<String> {
    match v {
        Value::Null => None,
        Value::String(s) => Some(s.clone()),
        other => Some(other.to_string()),
    }
}

/// Live check of a key. Returns what the provider reported, if anything.
pub fn validate(kind: ProviderKind, key: &Secret, http: &dyn HttpClient) -> std::result::Result<Option<Retrieved>, ConnectError> {
    let (url, header, value, source) = match kind {
        ProviderKind::Gemini => (
            "https://generativelanguage.googleapis.com/v1beta/models?pageSize=1",
            "x-goog-api-key",
            key.expose().to_string(),
            "Gemini models.list",
        ),
        ProviderKind::OpenRouter => (
            "https://openrouter.ai/api/v1/key",
            "Authorization",
            format!("Bearer {}", key.expose()),
            "OpenRouter GET /api/v1/key",
        ),
    };
    let req = HttpRequest { url: url.into(), headers: vec![(header.into(), value), ("Accept".into(), "application/json".into())] };
    let resp = http.get(&req).map_err(|e| ConnectError::Unverified(scrub(&e.to_string(), key)))?;
    match resp.status {
        200 => {}
        400 | 401 | 403 => {
            return Err(ConnectError::Invalid(format!("{} said HTTP {} ({})", kind.info().name, resp.status, excerpt(&resp.body, key))))
        }
        429 => return Err(ConnectError::Unverified(format!("{} is rate limiting requests (HTTP 429)", kind.info().name))),
        s => return Err(ConnectError::Unverified(format!("{} answered HTTP {s}", kind.info().name))),
    }
    if kind != ProviderKind::OpenRouter {
        return Ok(None);
    }
    // Keep only a fixed list of fields. In particular never `label`: it holds a truncated key.
    let body: Value = serde_json::from_str(&resp.body).map_err(|_| ConnectError::Unverified("unreadable answer from OpenRouter".into()))?;
    let data = body.get("data").unwrap_or(&Value::Null);
    let mut facts = Vec::new();
    for name in ["is_free_tier", "limit", "limit_remaining", "limit_reset"] {
        if let Some(v) = data.get(name).and_then(fact_str) {
            facts.push(Fact { name: name.into(), value: v });
        }
    }
    if let Some(f) = data.get("free_model_daily_requests") {
        for name in ["limit", "remaining", "used"] {
            if let Some(v) = f.get(name).and_then(fact_str) {
                facts.push(Fact { name: format!("free_model_daily_requests.{name}"), value: v });
            }
        }
    }
    Ok(Some(Retrieved { as_of: now_iso(), source: source.into(), facts }))
}

pub struct Providers {
    file: PathBuf,
    store: Arc<dyn SecretStore>,
    http: Arc<dyn HttpClient>,
    pub events: EventLog,
}

impl Providers {
    /// `dir` is the app data folder (not a project folder).
    pub fn open(dir: &Path, store: Arc<dyn SecretStore>, http: Arc<dyn HttpClient>) -> Result<Self> {
        fs::create_dir_all(dir)?;
        Ok(Providers { file: dir.join("providers.json"), store, http, events: EventLog::new(dir)? })
    }

    fn load(&self) -> Result<Registry> {
        match fs::read_to_string(&self.file) {
            Ok(s) => Ok(serde_json::from_str(&s)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Registry { schema: 1, keys: vec![] }),
            Err(e) => Err(e.into()),
        }
    }

    fn save(&self, reg: &Registry) -> Result<()> {
        atomic_write_file(&self.file, &serde_json::to_string_pretty(reg)?)
    }

    fn view(&self, r: KeyRecord) -> Result<KeyView> {
        let info = r.provider.info();
        Ok(KeyView { has_secret: self.store.contains(&r.id)?, provider_name: info.name, links: info.links, record: r })
    }

    pub fn list(&self) -> Result<Vec<KeyView>> {
        self.load()?.keys.into_iter().map(|r| self.view(r)).collect()
    }

    pub fn get(&self, id: &str) -> Result<KeyView> {
        let rec = self.load()?.keys.into_iter().find(|k| k.id == id).ok_or_else(|| Error::msg(format!("no such key: {id}")))?;
        self.view(rec)
    }

    /// Test the key against the provider; only if that works, store it. On any failure nothing is stored (AC-03-02).
    pub fn connect(&self, kind: ProviderKind, label: &str, key: Secret) -> std::result::Result<Connected, ConnectError> {
        let key = Secret::new(key.expose().trim());
        if key.is_empty() {
            return Err(ConnectError::Invalid("the key is empty".into()));
        }
        let retrieved = validate(kind, &key, self.http.as_ref())?;
        let id = new_id();
        let label = match label.trim() {
            "" => format!("{} key", kind.info().name),
            l => l.chars().take(60).collect(),
        };
        self.store.set(&id, &key).map_err(ConnectError::Other)?;
        let mut notes = Vec::new();
        if let Some(r) = &retrieved {
            if r.facts.iter().any(|f| f.name == "is_free_tier" && f.value == "false") {
                notes.push("OpenRouter reports this key is not on its free tier. SmartAi is meant for free use only (NFR-09), so check what this key can spend.".to_string());
            }
        }
        let rec = KeyRecord { id: id.clone(), provider: kind, label, added: now_iso(), retrieved, entered: None };
        let saved = self.load().and_then(|mut reg| {
            reg.schema = 1;
            reg.keys.push(rec.clone());
            self.save(&reg)
        });
        if let Err(e) = saved {
            let _ = self.store.delete(&id); // roll back: never leave a key without its record
            return Err(ConnectError::Other(e));
        }
        self.events.append("provider.key_added", &json!({ "id": id, "provider": kind, "label": rec.label }), "providers").map_err(ConnectError::Other)?;
        Ok(Connected { key: self.view(rec)?, notes })
    }

    /// Remove the key from the secret store and the list. Usage history in the quota ledger stays.
    pub fn remove(&self, id: &str) -> Result<()> {
        let mut reg = self.load()?;
        let before = reg.keys.len();
        reg.keys.retain(|k| k.id != id);
        if reg.keys.len() == before {
            return Err(Error::msg(format!("no such key: {id}")));
        }
        self.store.delete(id)?;
        self.save(&reg)?;
        self.events.append("provider.key_removed", &json!({ "id": id }), "providers")?;
        Ok(())
    }

    /// Record limits the owner read from the provider's pages (FR-07). Replaces the previous entry; the
    /// earlier values stay in the event log.
    pub fn set_entered(&self, id: &str, limits: Vec<Limit>, terms_note: &str) -> Result<KeyView> {
        for l in &limits {
            l.validate()?;
        }
        let mut reg = self.load()?;
        let rec = reg.keys.iter_mut().find(|k| k.id == id).ok_or_else(|| Error::msg(format!("no such key: {id}")))?;
        let note: String = terms_note.chars().take(2000).collect();
        rec.entered = Some(Entered { entered_at: now_iso(), limits: limits.clone(), terms_note: note.clone() });
        let rec = rec.clone();
        self.save(&reg)?;
        self.events.append("provider.limits_entered", &json!({ "id": id, "limits": limits, "termsNote": note }), "providers")?;
        self.view(rec)
    }

    /// For provider adapters at call time (runtime slice). Never expose this to the agent or the UI.
    pub fn secret_for_call(&self, id: &str) -> Result<Secret> {
        self.store.get(id)?.ok_or_else(|| Error::msg(format!("the key for {id} is missing from the secret store; remove it and connect it again")))
    }
}
