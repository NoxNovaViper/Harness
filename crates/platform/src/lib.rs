//! Adapters that touch the outside world. Kept out of smartai-core so the core stays testable
//! everywhere. Both implement traits defined in the core.
mod http;
pub use http::UreqClient;

#[cfg(windows)]
mod winstore;
#[cfg(windows)]
pub use winstore::WindowsSecretStore;
