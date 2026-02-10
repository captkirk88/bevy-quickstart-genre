#![cfg(feature = "persistence")]

use std::path::{Path, PathBuf};
use std::fs::File;
use std::io::{Result, Error, ErrorKind};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use serde::{Serialize, Deserialize};
use bevy::prelude::*;

use crate::subgenre::idle::{LastSeen, IdleCurrencyStore, Prestige};

#[derive(Serialize, Deserialize)]
struct SaveData {
    last_seen: Option<LastSeen>,
    wallet: std::collections::HashMap<String, f64>,
    prestige: Prestige,
}

/// Save selected resources into a JSON file at `path`.
pub fn save_resources_to_file(path: &Path, last_seen: Option<&LastSeen>, wallet: &IdleCurrencyStore<String>, prestige: &Prestige) -> Result<()> {
    let data = SaveData {
        last_seen: last_seen.cloned(),
        wallet: wallet.balances.clone(),
        prestige: prestige.clone(),
    };
    let file = File::create(path)?;
    serde_json::to_writer(file, &data).map_err(|e| Error::new(ErrorKind::Other, e))
}

/// Load selected resources from `path`. Returns (last_seen_opt, IdleCurrencyStore, Prestige)
pub fn load_resources_from_file(path: &Path) -> Result<(Option<LastSeen>, IdleCurrencyStore<String>, Prestige)> {
    let file = File::open(path)?;
    let data: SaveData = serde_json::from_reader(file).map_err(|e| Error::new(ErrorKind::Other, e))?;
    let mut store = IdleCurrencyStore::default();
    for (k, v) in data.wallet.into_iter() {
        store.add(k, v);
    }
    Ok((data.last_seen, store, data.prestige))
}

/// Returns a platform-appropriate default save path for the application (e.g. "%APPDATA%\\bevy-genre\\save.json").
/// Creates the parent directory if it does not exist. Returns `None` if the OS does not provide a suitable base dir.
pub fn default_save_path() -> Option<std::path::PathBuf> {
    // Use `directories::BaseDirs` so we do not require application id strings and keep it simple across platforms.
    if let Some(base) = directories::BaseDirs::new() {
        let mut path = base.data_dir().to_path_buf();
        path.push("bevy-genre");
        if std::fs::create_dir_all(&path).is_err() {
            return None;
        }
        path.push("save.json");
        Some(path)
    } else {
        None
    }
}

/// Save into the default platform location determined by `default_save_path`.
pub fn save_resources_to_default_location(last_seen: Option<&LastSeen>, wallet: &IdleCurrencyStore<String>, prestige: &Prestige) -> Result<()> {
    if let Some(path) = default_save_path() {
        save_resources_to_file(&path, last_seen, wallet, prestige)
    } else {
        Err(Error::new(ErrorKind::Other, "Could not determine default save directory"))
    }
}

/// Load resources from the default platform location determined by `default_save_path`.
pub fn load_resources_from_default_location() -> Result<(Option<LastSeen>, IdleCurrencyStore<String>, Prestige)> {
    if let Some(path) = default_save_path() {
        load_resources_from_file(&path)
    } else {
        Err(Error::new(ErrorKind::Other, "Could not determine default save directory"))
    }
}

/// A small runtime-backed key/value store backed by a JSON file. This serves as a simple
/// persistent key-value store (runtime-backed) behind the `persistence` feature.
#[derive(Resource, Clone)]
pub struct PkvStore {
    inner: Arc<Mutex<HashMap<String, String>>>,
    path: PathBuf,
}

impl PkvStore {
    /// Open or create the underlying JSON file and load its contents (if present).
    pub fn new(path: PathBuf) -> Result<Self> {
        let map = if path.exists() {
            let file = File::open(&path)?;
            serde_json::from_reader(file).map_err(|e| Error::new(ErrorKind::Other, e))?
        } else {
            HashMap::new()
        };
        Ok(Self { inner: Arc::new(Mutex::new(map)), path })
    }

    /// Insert a key/value and persist to disk immediately.
    pub fn put(&self, key: &str, value: &str) -> Result<()> {
        {
            let mut m = self.inner.lock().unwrap();
            m.insert(key.to_string(), value.to_string());
        }
        self.save()
    }

    /// Retrieve a value by key.
    pub fn get(&self, key: &str) -> Option<String> {
        let m = self.inner.lock().unwrap();
        m.get(key).cloned()
    }

    /// Persist the current map to disk (atomic write to a temporary file + rename).
    pub fn save(&self) -> Result<()> {
        let tmp_path = self.path.with_extension("tmp");
        let f = File::create(&tmp_path)?;
        let m = self.inner.lock().unwrap();
        serde_json::to_writer(f, &*m).map_err(|e| Error::new(ErrorKind::Other, e))?;
        std::fs::rename(tmp_path, &self.path)?;
        Ok(())
    }

    /// Reload from disk (no-op if file missing).
    pub fn load(&self) -> Result<()> {
        if self.path.exists() {
            let f = File::open(&self.path)?;
            let map: HashMap<String, String> = serde_json::from_reader(f).map_err(|e| Error::new(ErrorKind::Other, e))?;
            let mut m = self.inner.lock().unwrap();
            *m = map;
        }
        Ok(())
    }
}

/// Convenience helper: returns a suitable default location for the runtime key/value store.
pub fn default_pkv_path() -> Option<std::path::PathBuf> {
    default_save_path().map(|mut p| {
        p.set_file_name("kv.json");
        p
    })
}

/// Create a `PkvStore` at the default location.
pub fn open_default_pkv() -> Result<PkvStore> {
    if let Some(path) = default_pkv_path() {
        PkvStore::new(path)
    } else {
        Err(Error::new(ErrorKind::Other, "Could not determine default save directory"))
    }
}

/// Unified persistence plugin.
///
/// When the `bevy_pkv` feature is enabled, `PersistencePlugin` will create and insert a
/// `bevy_pkv::PkvStore` using the provided `(company, game)` identifiers (or sensible defaults).
/// When `bevy_pkv` is not enabled, it will fall back to creating/inserting the file-backed
/// `PkvStore` at the platform default location (if available).
#[derive(Default)]
pub struct PersistencePlugin {
    company: Option<String>,
    game: Option<String>,
}

impl PersistencePlugin {
    /// Create a new plugin configured to use the given company/game identifiers.
    /// These identifiers are used only when the `bevy_pkv` feature is enabled; otherwise
    /// they are ignored and the plugin will use the file-backed store.
    pub fn new(company: impl Into<String>, game: impl Into<String>) -> Self {
        Self { company: Some(company.into()), game: Some(game.into()) }
    }

    /// Create an instance that uses default identifiers (or file-backed store when `bevy_pkv` is off).
    pub fn default_plugin() -> Self { Self::default() }
}

impl Plugin for PersistencePlugin {
    fn build(&self, app: &mut App) {
        #[cfg(feature = "bevy_pkv")]
        {
            // When bevy_pkv is available, instantiate its store with provided identifiers or defaults.
            let company = self.company.as_deref().unwrap_or("bevy-genre");
            let game = self.game.as_deref().unwrap_or("persistence");
            let store = bevy_pkv::PkvStore::new(company, game);
            app.insert_resource(store);
        }

        #[cfg(not(feature = "bevy_pkv"))]
        {
            // Fall back to the in-repo file-backed store if a default path is available.
            if let Ok(store) = open_default_pkv() {
                app.insert_resource(store);
            }
        }
    }
}


