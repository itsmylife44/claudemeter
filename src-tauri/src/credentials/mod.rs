use keyring::Entry;

#[cfg(test)]
mod tests;

const SERVICE_NAME: &str = "usage4claude";
const ACCOUNT_NAME: &str = "session_key";

#[derive(Debug)]
pub enum CredentialError {
    KeyringError(keyring::Error),
    NotFound,
}

impl From<keyring::Error> for CredentialError {
    fn from(err: keyring::Error) -> Self {
        match err {
            keyring::Error::NoEntry => CredentialError::NotFound,
            other => CredentialError::KeyringError(other),
        }
    }
}

impl std::fmt::Display for CredentialError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CredentialError::KeyringError(e) => write!(f, "Keyring error: {}", e),
            CredentialError::NotFound => write!(f, "Credential not found"),
        }
    }
}

impl std::error::Error for CredentialError {}

pub fn store_session_key(key: &str) -> Result<(), CredentialError> {
    let entry = Entry::new(SERVICE_NAME, ACCOUNT_NAME)?;
    entry.set_password(key)?;
    Ok(())
}

pub fn get_session_key() -> Result<Option<String>, CredentialError> {
    let entry = Entry::new(SERVICE_NAME, ACCOUNT_NAME)?;
    match entry.get_password() {
        Ok(password) => Ok(Some(password)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(CredentialError::KeyringError(e)),
    }
}

pub fn delete_session_key() -> Result<(), CredentialError> {
    let entry = Entry::new(SERVICE_NAME, ACCOUNT_NAME)?;
    match entry.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(CredentialError::KeyringError(e)),
    }
}
