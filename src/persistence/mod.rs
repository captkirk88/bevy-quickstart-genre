#![cfg(feature = "persistence")]

use bevy::prelude::*;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::{Error, ErrorKind, Result};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::subgenre::idle::{IdleCurrencyStore, LastSeen, Prestige};

const DEFAULT_PERSISTENCE_COMPANY: &str = "bevy-quickstart-genre";
const DEFAULT_PERSISTENCE_GAME: &str = "default";

#[derive(Serialize, Deserialize)]
struct SaveData {
    last_seen: Option<LastSeen>,
    wallet: std::collections::HashMap<String, f64>,
    prestige: Prestige,
}

/// Save selected resources into a JSON file at `path`.
pub fn save_resources_to_file(
    path: &Path,
    last_seen: Option<&LastSeen>,
    wallet: &IdleCurrencyStore<String>,
    prestige: &Prestige,
) -> Result<()> {
    let data = SaveData {
        last_seen: last_seen.cloned(),
        wallet: wallet.balances.clone(),
        prestige: prestige.clone(),
    };
    let file = File::create(path)?;
    serde_json::to_writer(file, &data).map_err(|e| Error::new(ErrorKind::Other, e))
}

/// Load selected resources from `path`. Returns (last_seen_opt, IdleCurrencyStore, Prestige)
pub fn load_resources_from_file(
    path: &Path,
) -> Result<(Option<LastSeen>, IdleCurrencyStore<String>, Prestige)> {
    let file = File::open(path)?;
    let data: SaveData =
        serde_json::from_reader(file).map_err(|e| Error::new(ErrorKind::Other, e))?;
    let mut store = IdleCurrencyStore::default();
    for (k, v) in data.wallet.into_iter() {
        store.add(k, v);
    }
    Ok((data.last_seen, store, data.prestige))
}

/// Generic helper: save any `Serialize` value as JSON to `path`.
pub fn save_json_to_file<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let file = File::create(path)?;
    serde_json::to_writer(file, value).map_err(|e| Error::new(ErrorKind::Other, e))
}

/// Generic helper: load any JSON-serialized T from `path`.
pub fn load_json_from_file<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let file = File::open(path)?;
    serde_json::from_reader(file).map_err(|e| Error::new(ErrorKind::Other, e))
}

/// Resource that holds the persistence path for a type `T` when using the fallback file-backed store.
#[derive(Resource)]
pub struct FallbackPersistence<T>(pub PathBuf, std::marker::PhantomData<T>);

/// Initialize a persistent resource using the preferred backend.
///
/// When `bevy_pkv` is enabled, this uses `init_persistent_resource::<T>()` so saves are handled
/// by `bevy_pkv`. Otherwise, it falls back to a file-backed JSON store located in the default
/// platform data directory.
///
/// Uses a reasonable default company/game (`bevy-quickstart-genre/default`). For custom identifiers
/// (e.g., to avoid collisions between multiple apps), use
/// `init_fallback_persistent_resource_with_company_game`.
pub fn init_fallback_persistent_resource<T>(app: &mut App, key: &str)
where
    T: Resource + Default + Serialize + DeserializeOwned + Send + Sync + 'static,
{
    init_fallback_persistent_resource_with_company_game::<T>(
        app,
        DEFAULT_PERSISTENCE_COMPANY,
        DEFAULT_PERSISTENCE_GAME,
        key,
    );
}

/// Like [`init_fallback_persistent_resource`] but allows specifying the company/game identifiers
/// used to create the platform-specific save directory.
pub fn init_fallback_persistent_resource_with_company_game<T>(
    app: &mut App,
    _company: &str,
    _game: &str,
    _key: &str,
) where
    T: Resource + Default + Serialize + DeserializeOwned + Send + Sync + 'static,
{
    // If bevy_pkv is available, prefer its typed persistence API
    #[cfg(feature = "bevy_pkv")]
    {
        // `init_persistent_resource` is provided by bevy_pkv's AppExtensions when feature enabled
        use bevy_pkv::prelude::PersistentResourceAppExtensions;
        app.init_persistent_resource::<T>();
    }

    // Fallback: file-backed per-resource JSON in the platform data dir
    #[cfg(not(feature = "bevy_pkv"))]
    {
        // Determine base directory from default_save_path (which returns a file path), get its parent
        if let Some(mut base) = default_save_path(_company, _game) {
            // default_save_path returns a file path like .../save.json; use parent dir
            base.pop();
            let mut path = base.clone();
            path.push(format!("{}.json", _key));

            // Try to load existing value
            if let Ok(value) = load_json_from_file::<T>(&path) {
                app.insert_resource(value);
            } else {
                app.init_resource::<T>();
            }

            // Store persistence path for this type and register save-on-change system
            app.insert_resource(FallbackPersistence::<T>(path, std::marker::PhantomData));
            app.add_systems(Update, save_on_change_system::<T>);
        } else {
            // No suitable dir; just init resource so the app can keep running.
            app.init_resource::<T>();
        }
    }
}

/// Test helper: same as `init_fallback_persistent_resource` but uses an explicit directory
/// (useful for tests to avoid writing to platform dirs).
#[doc(hidden)]
pub fn init_fallback_persistent_resource_with_path<T>(app: &mut App, key: &str, dir: &Path)
where
    T: Resource + Default + Serialize + DeserializeOwned + Send + Sync + 'static,
{
    let mut path = dir.to_path_buf();
    path.push(format!("{}.json", key));

    if let Ok(value) = load_json_from_file::<T>(&path) {
        app.insert_resource(value);
    } else {
        app.init_resource::<T>();
    }

    app.insert_resource(FallbackPersistence::<T>(path, std::marker::PhantomData));
    app.add_systems(Update, save_on_change_system::<T>);
}

/// System: when a resource T changes (and is not newly added), save it to the configured file.
fn save_on_change_system<T>(res: Res<T>, cfg: Option<Res<FallbackPersistence<T>>>)
where
    T: Resource + Serialize + DeserializeOwned + Send + Sync + 'static,
{
    if cfg.is_none() {
        return;
    }
    let cfg = cfg.unwrap();

    // Skip saves for newly added resources (e.g., the startup load/insert).
    if res.is_added() {
        return;
    }

    if res.is_changed() {
        // Best-effort save; ignore errors (applications can add logging if desired)
        let _ = save_json_to_file(&cfg.0, &*res);
    }
}

/// Returns a platform-appropriate default save path for the application.
/// Creates the parent directory if it does not exist. Returns `None` if the OS does not provide a suitable base dir.
pub fn default_save_path(company: &str, game: &str) -> Option<std::path::PathBuf> {
    // Use `sysdirs::BaseDirs` so we do not require application id strings and keep it simple across platforms.
    if let Some(path) = sysdirs::data_dir() {
        let mut path = path.to_path_buf();
        path.push(company);
        path.push(game);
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
pub fn save_resources_to_default_location(
    company: &str,
    game: &str,
    last_seen: Option<&LastSeen>,
    wallet: &IdleCurrencyStore<String>,
    prestige: &Prestige,
) -> Result<()> {
    if let Some(path) = default_save_path(company, game) {
        save_resources_to_file(&path, last_seen, wallet, prestige)
    } else {
        Err(Error::new(
            ErrorKind::Other,
            "Could not determine default save directory",
        ))
    }
}

/// Load resources from the default platform location determined by `default_save_path`.
pub fn load_resources_from_default_location(
    company: &str,
    game: &str,
) -> Result<(Option<LastSeen>, IdleCurrencyStore<String>, Prestige)> {
    if let Some(path) = default_save_path(company, game) {
        load_resources_from_file(&path)
    } else {
        Err(Error::new(
            ErrorKind::Other,
            "Could not determine default save directory",
        ))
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
            // Treat an existing empty file as an empty store.
            // This can happen with `tempfile` or when the file is created but not written yet.
            let md = std::fs::metadata(&path)?;
            if md.len() == 0 {
                HashMap::new()
            } else {
                let file = File::open(&path)?;
                serde_json::from_reader(file).map_err(|e| Error::new(ErrorKind::Other, e))?
            }
        } else {
            HashMap::new()
        };
        Ok(Self {
            inner: Arc::new(Mutex::new(map)),
            path,
        })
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
            let map: HashMap<String, String> =
                serde_json::from_reader(f).map_err(|e| Error::new(ErrorKind::Other, e))?;
            let mut m = self.inner.lock().unwrap();
            *m = map;
        }
        Ok(())
    }
}

/// Convenience helper: returns a suitable default location for the runtime key/value store.
pub fn default_pkv_path(company: &str, game: &str) -> Option<std::path::PathBuf> {
    default_save_path(company, game).map(|mut p| {
        p.set_file_name("kv.json");
        p
    })
}

/// Create a `PkvStore` at the default location.
pub fn open_default_pkv(company: &str, game: &str) -> Result<PkvStore> {
    if let Some(path) = default_pkv_path(company, game) {
        PkvStore::new(path)
    } else {
        Err(Error::new(
            ErrorKind::Other,
            "Could not determine default save directory",
        ))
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
    company: String,
    game: String,
}

impl PersistencePlugin {
    /// Create a new plugin configured to use the given company/game identifiers.
    /// These identifiers are used only when the `bevy_pkv` feature is enabled; otherwise
    /// they are ignored and the plugin will use the file-backed store.
    pub fn new(company: impl Into<String>, game: impl Into<String>) -> Self {
        Self {
            company: company.into(),
            game: game.into(),
        }
    }

    /// Create an instance that uses default identifiers (or file-backed store when `bevy_pkv` is off).
    pub fn default_plugin() -> Self {
        Self::default()
    }
}

impl Plugin for PersistencePlugin {
    fn build(&self, app: &mut App) {
        #[cfg(feature = "bevy_pkv")]
        {
            // When bevy_pkv is available, instantiate its store with provided identifiers or defaults.
            let company = &self.company;
            let game = &self.game;
            let store = bevy_pkv::PkvStore::new(company, game);
            app.insert_resource(store);
        }

        #[cfg(not(feature = "bevy_pkv"))]
        {
            match open_default_pkv(&self.company, &self.game) {
                Ok(store) => {
                    app.insert_resource(store);
                }
                Err(e) => {
                    bevy::log::warn!(
                        "PersistencePlugin: Could not initialize file-backed PkvStore; persistence will be unavailable. Error: {}",
                        e
                    );
                }
            }
        }
    }
}
