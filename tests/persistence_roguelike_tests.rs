#![cfg(feature = "persistence")]

use tempfile::NamedTempFile;

#[cfg(feature = "roguelike")]
#[test]
fn procgen_seed_and_loot_table_roundtrip() {
    use bevy_quickstart_genre::roguelike::{ProcGenSeed, LootTable, LootRarity};
    use bevy_quickstart_genre::persistence::{save_json_to_file, load_json_from_file};

    // Seed roundtrip
    let tmp_seed = NamedTempFile::new().unwrap();
    let seed_path = tmp_seed.path();
    let seed = ProcGenSeed(123456789);
    save_json_to_file(seed_path, &seed).unwrap();
    let loaded_seed: ProcGenSeed = load_json_from_file(seed_path).unwrap();
    assert_eq!(loaded_seed.0, 123456789);

    // LootTable roundtrip
    let tmp_table = NamedTempFile::new().unwrap();
    let table_path = tmp_table.path();

    let table: LootTable<String> = LootTable::new()
        .add_entry("potion", LootRarity::Common)
        .add_entry("rare_sword", LootRarity::Rare)
        .add_guaranteed("gold_coin");

    save_json_to_file(table_path, &table).unwrap();
    let loaded_table: LootTable<String> = load_json_from_file(table_path).unwrap();

    // equality is derived when `persistence` is enabled
    assert_eq!(loaded_table.entries.len(), table.entries.len());
    assert_eq!(loaded_table.guaranteed_drops, table.guaranteed_drops);
    for (a, b) in loaded_table.entries.iter().zip(table.entries.iter()) {
        assert_eq!(a.item_id, b.item_id);
        assert_eq!(a.rarity, b.rarity);
    }
}
