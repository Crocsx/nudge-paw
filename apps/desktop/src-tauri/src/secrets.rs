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

/// Windows takes 1280 UTF-16 units per entry, and a Microsoft sign-in can be
/// longer. So a long value is spread over several entries: every one but the last
/// has exactly this many characters.
const PART_LENGTH: usize = 1200;

fn part_name(name: &str, index: usize) -> String {
    match index {
        0 => name.into(),
        _ => format!("{name}#{index}"),
    }
}

fn split(value: &str) -> Vec<String> {
    let chars: Vec<char> = value.chars().collect();
    chars.chunks(PART_LENGTH).map(String::from_iter).collect()
}

pub async fn load(name: &str) -> Result<Option<String>, String> {
    let mut value = String::new();
    for index in 0.. {
        let part = run(&part_name(name, index), |entry| {
            match entry.get_password() {
                Err(Error::NoEntry) => Ok(None),
                other => other.map(Some),
            }
        })
        .await?;
        match part {
            None if index == 0 => return Ok(None),
            None => break,
            Some(part) => {
                value.push_str(&part);
                if part.chars().count() != PART_LENGTH {
                    break;
                }
            }
        }
    }
    Ok(Some(value))
}

pub async fn save(name: &str, value: String) -> Result<(), String> {
    let parts = split(&value);
    let count = parts.len();
    for (index, part) in parts.into_iter().enumerate() {
        run(&part_name(name, index), move |entry| {
            entry.set_password(&part)
        })
        .await?;
    }
    clear_from(name, count).await
}

pub async fn clear(name: &str) -> Result<(), String> {
    clear_from(name, 0).await
}

/// Deletes the parts from this one on.
async fn clear_from(name: &str, first: usize) -> Result<(), String> {
    for index in first.. {
        let existed = run(&part_name(name, index), |entry| {
            match entry.delete_credential() {
                Err(Error::NoEntry) => Ok(false),
                other => other.map(|()| true),
            }
        })
        .await?;
        if !existed {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_long_values_are_split() {
        assert_eq!(split("short"), ["short"]);
        let long = "x".repeat(PART_LENGTH * 2 + 1);
        let parts = split(&long);
        assert_eq!(parts.len(), 3);
        assert_eq!(parts[2], "x");
        assert_eq!(parts.concat(), long);
    }
}
