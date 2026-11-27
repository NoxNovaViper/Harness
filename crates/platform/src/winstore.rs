use smartai_core::{Error, Result, Secret, SecretStore};

const SERVICE: &str = "SmartAi";

/// Windows Credential Manager (DPAPI-backed), keyed by key id under the service name "SmartAi".
pub struct WindowsSecretStore {
    service: String,
}

impl WindowsSecretStore {
    pub fn new() -> Self {
        Self { service: SERVICE.into() }
    }
    /// For tests: use a throwaway service name so real keys are never touched.
    pub fn with_service(service: impl Into<String>) -> Self {
        Self { service: service.into() }
    }
    fn entry(&self, id: &str) -> Result<keyring::Entry> {
        keyring::Entry::new(&self.service, id).map_err(|e| Error::msg(format!("secret store: {e}")))
    }
}

impl Default for WindowsSecretStore {
    fn default() -> Self {
        Self::new()
    }
}

impl SecretStore for WindowsSecretStore {
    fn set(&self, id: &str, secret: &Secret) -> Result<()> {
        self.entry(id)?.set_password(secret.expose()).map_err(|e| Error::msg(format!("secret store: {e}")))
    }
    fn get(&self, id: &str) -> Result<Option<Secret>> {
        match self.entry(id)?.get_password() {
            Ok(p) => Ok(Some(Secret::new(p))),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(Error::msg(format!("secret store: {e}"))),
        }
    }
    fn delete(&self, id: &str) -> Result<()> {
        match self.entry(id)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(Error::msg(format!("secret store: {e}"))),
        }
    }
}
