//! Sign-ins and private calendar links live in the system's credential store:
//! Secret Service (GNOME Keyring, KWallet) on Linux, Credential Manager on
//! Windows.

use keyring::{Entry, Error};

use crate::config::KEYRING_SERVICE;

async fn run<T: Send + 'static>(
    name: &str,
    action: impl FnOnce(Entry) -> keyring::Result<T> + Send + 'static,
) -> Result<T, String> {
    let name = name.to_owned();
    // The keyring can block on an unlock prompt.
    tauri::async_runtime::spawn_blocking(move || {
        Entry::new(KEYRING_SERVICE, &name).and_then(action)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| format!("Could not use the system keyring: {e}"))
}

pub async fn load(name: &str) -> Result<Option<String>, String> {
    run(name, |entry| match entry.get_password() {
        Err(Error::NoEntry) => Ok(None),
        other => other.map(Some),
    })
    .await
}

pub async fn save(name: &str, value: String) -> Result<(), String> {
    run(name, move |entry| entry.set_password(&value)).await
}

pub async fn clear(name: &str) -> Result<(), String> {
    run(name, |entry| match entry.delete_credential() {
        Err(Error::NoEntry) => Ok(()),
        other => other,
    })
    .await
}
