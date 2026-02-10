use std::path::Path;
use tempfile::NamedTempFile;

#[cfg(feature = "persistence")]
#[test]
fn save_and_load_resources_roundtrip() {
    use bevy_genre::persistence::{save_resources_to_file, load_resources_from_file};
    use bevy_genre::subgenre::idle::{LastSeen, IdleCurrencyStore, Prestige};

    let tmp = NamedTempFile::new().unwrap();
    let path = tmp.path();

    // Prepare resources
    let last_seen = LastSeen(42.0);
    let mut wallet = IdleCurrencyStore::default();
    wallet.add("gold".to_string(), 1234.5);
    let prestige = Prestige(3);

    // Save
    save_resources_to_file(path, Some(&last_seen), &wallet, &prestige).unwrap();

    // Load
    let (loaded_last_seen, loaded_wallet, loaded_prestige) = load_resources_from_file(path).unwrap();
    assert!(loaded_last_seen.is_some());
    assert_eq!(loaded_last_seen.unwrap().0, 42.0);
    assert_eq!(loaded_wallet.balance(&"gold".to_string()), 1234.5);
    assert_eq!(loaded_prestige.0, 3);
}

#[cfg(not(feature = "persistence"))]
#[test]
fn persistence_feature_not_enabled() {
    // If persistence feature is not enabled, ensure tests don't run here; placeholder
    assert!(true);
}