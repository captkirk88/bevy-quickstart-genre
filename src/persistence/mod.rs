#![cfg(feature = "persistence")]

use std::path::Path;
use std::fs::File;
use std::io::{Result, Error, ErrorKind};
use serde::{Serialize, Deserialize};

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
