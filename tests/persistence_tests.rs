#![cfg(feature = "persistence")]

use tempfile::NamedTempFile;

#[test]
fn save_and_load_resources_roundtrip() {
    use bevy_quickstart_genre::persistence::{load_resources_from_file, save_resources_to_file};
    use bevy_quickstart_genre::subgenre::idle::{IdleCurrencyStore, LastSeen, Prestige};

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
    let (loaded_last_seen, loaded_wallet, loaded_prestige) =
        load_resources_from_file(path).unwrap();
    assert!(loaded_last_seen.is_some());
    assert_eq!(loaded_last_seen.unwrap().0, 42.0);
    assert_eq!(loaded_wallet.balance(&"gold".to_string()), 1234.5);
    assert_eq!(loaded_prestige.0, 3);
}
