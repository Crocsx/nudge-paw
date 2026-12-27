//! What the user chose, kept in a JSON file.

use std::{collections::HashMap, fs, path::PathBuf, sync::Mutex};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::config::{DEFAULT_LEAD_MINUTES, MAX_LEAD_MINUTES};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pet {
    #[default]
    Cat,
    Dog,
    Bunny,
    Panda,
    Dino,
    Lizard,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub pet: Pet,
    /// The cosmetics each pet wears. Only the frontend knows what they are.
    pub outfits: HashMap<Pet, Vec<String>>,
    /// How many reminders were shown, which unlocks cosmetics.
    pub walks: u32,
    /// How long before an event the pet shows up.
    pub lead_minutes: u32,
    /// No reminders until then.
    pub muted_until: Option<DateTime<Utc>>,
    pub feeds: Vec<FeedInfo>,
}

/// A calendar added by link. The link itself is a secret and kept elsewhere.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FeedInfo {
    pub id: String,
    pub name: String,
}

impl Settings {
    pub fn is_muted(&self, now: DateTime<Utc>) -> bool {
        self.muted_until.is_some_and(|until| now < until)
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            pet: Pet::default(),
            outfits: HashMap::new(),
            walks: 0,
            lead_minutes: DEFAULT_LEAD_MINUTES,
            muted_until: None,
            feeds: Vec::new(),
        }
    }
}

pub struct SettingsStore {
    path: PathBuf,
    current: Mutex<Settings>,
}

impl SettingsStore {
    /// Loads the settings. The flag is true when there was no file yet, i.e.
    /// on the first launch.
    pub fn load(path: PathBuf) -> (Self, bool) {
        let content = fs::read_to_string(&path).ok();
        let first_launch = content.is_none();
        let current = content
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default();
        let store = Self {
            path,
            current: Mutex::new(current),
        };
        (store, first_launch)
    }

    pub fn get(&self) -> Settings {
        self.current.lock().unwrap().clone()
    }

    pub fn update(&self, change: impl FnOnce(&mut Settings)) -> Result<(), String> {
        let mut current = self.current.lock().unwrap();
        let mut settings = current.clone();
        change(&mut settings);
        settings.lead_minutes = settings.lead_minutes.min(MAX_LEAD_MINUTES);
        self.write(&settings)
            .map_err(|e| format!("Could not save settings: {e}"))?;
        *current = settings;
        Ok(())
    }

    /// Writes to a temporary file first so a crash cannot leave half a file.
    fn write(&self, settings: &Settings) -> std::io::Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = self.path.with_extension("tmp");
        fs::write(&tmp, serde_json::to_string_pretty(settings)?)?;
        fs::rename(tmp, &self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_reloads() {
        let dir = std::env::temp_dir().join(format!("nudge-paw-test-{}", std::process::id()));
        let path = dir.join("settings.json");
        let (store, first) = SettingsStore::load(path.clone());
        assert!(first);
        store
            .update(|settings| {
                settings.pet = Pet::Dog;
                settings.lead_minutes = 999;
                settings.outfits.insert(Pet::Dog, vec!["scarf".into()]);
            })
            .unwrap();

        let (store, first) = SettingsStore::load(path);
        assert!(!first);
        assert_eq!(store.get().pet, Pet::Dog);
        assert_eq!(store.get().outfits[&Pet::Dog], ["scarf"]);
        assert_eq!(store.get().lead_minutes, MAX_LEAD_MINUTES);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn reads_settings_from_before_cosmetics() {
        let json = r#"{"pet":"dog","leadMinutes":10,"mutedUntil":null,"feeds":[]}"#;
        let settings: Settings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.pet, Pet::Dog);
        assert_eq!(settings.lead_minutes, 10);
        assert_eq!(settings.walks, 0);
        assert!(settings.outfits.is_empty());
    }
}
