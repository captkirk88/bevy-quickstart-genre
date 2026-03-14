#![cfg(feature = "persistence")]

use tempfile::NamedTempFile;

#[test]
fn pkv_store_put_get_roundtrip() {
    use bevy_quickstart_genre::persistence::PkvStore;

    let tmp = NamedTempFile::new().unwrap();
    let path = tmp.path().to_path_buf();

    // Create the store and verify put/get
    let store = PkvStore::new(path.clone()).unwrap();
    assert!(store.get("key1").is_none());
    store.put("key1", "value1").unwrap();
    assert_eq!(store.get("key1").unwrap(), "value1".to_string());

    // Re-open a separate store backed by the same file to ensure persistence across instances
    let store2 = PkvStore::new(path).unwrap();
    assert_eq!(store2.get("key1").unwrap(), "value1".to_string());
}
