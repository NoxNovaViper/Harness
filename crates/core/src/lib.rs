//! SmartAi core, slice H-01: projects, append-only memory, event log, checkpoints.
pub mod api;
pub mod checkpoint;
pub mod error;
pub mod eventlog;
pub mod fsutil;
pub mod http;
pub mod memory;
pub mod project;
pub mod providers;
pub mod quota;
pub mod redact;
pub mod secrets;
pub mod session;

pub use checkpoint::{Checkpoint, CheckpointStore};
pub use error::{Error, Result};
pub use eventlog::{EventLog, EventRecord, Verify};
pub use memory::{ProjectMemory, SaveResult, VersionInfo};
pub use project::{create_project, open_project, OpenQuestion, Project};
pub use redact::{redact, redact_string};
pub use session::Session;
pub use http::{check_allowed, GuardedHttp, HttpClient, HttpRequest, HttpResponse, ALLOWED_HOSTS};
pub use providers::{ConnectError, Connected, KeyRecord, KeyView, ProviderKind, Providers};
pub use quota::{Decision, Limit, Planned, QuotaConfig, QuotaGuard};
pub use secrets::{MemorySecretStore, Secret, SecretStore};
