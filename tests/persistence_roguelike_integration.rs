#![cfg(feature = "persistence")]

use tempfile::tempdir;

#[cfg(feature = "roguelike")]
#[test]
fn roguelike_persistence_init_and_roundtrip() {
    use bevy::prelude::*;
    use bevy_quickstart_genre::persistence::{
        init_fallback_persistent_resource_with_path, load_json_from_file,
    };
    use bevy_quickstart_genre::roguelike::{LootEntry, LootTable, ProcGenSeed};

    let tmp = tempdir().unwrap();
    let dir = tmp.path();

    // 1) Initialize app and resources (should create defaults when no file exists)
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    init_fallback_persistent_resource_with_path::<ProcGenSeed>(&mut app, "procgen_seed", dir);
    init_fallback_persistent_resource_with_path::<LootTable>(&mut app, "loot_table", dir);
    app.update(); // ensure resource is present and not flagged as newly added

    // 2) Mutate resources and save via update
    app.world_mut().resource_mut::<ProcGenSeed>().0 = 424242;
    app.world_mut()
        .resource_mut::<LootTable>()
        .entries
        .push(LootEntry::legendary("unique_sword"));
    app.update(); // save-on-change should persist

    // 3) Read files directly and assert values were persisted
    let loaded_seed: ProcGenSeed = load_json_from_file(&dir.join("procgen_seed.json")).unwrap();
    assert_eq!(loaded_seed.0, 424242);

    let loaded_table: LootTable = load_json_from_file(&dir.join("loot_table.json")).unwrap();
    assert!(
        loaded_table
            .entries
            .iter()
            .any(|e| e.item_id == "unique_sword")
    );

    // 4) New app should load persisted values on init
    let mut app2 = App::new();
    app2.add_plugins(MinimalPlugins);
    init_fallback_persistent_resource_with_path::<ProcGenSeed>(&mut app2, "procgen_seed", dir);
    init_fallback_persistent_resource_with_path::<LootTable>(&mut app2, "loot_table", dir);
    let seed2 = app2.world().get_resource::<ProcGenSeed>().unwrap().0;
    assert_eq!(seed2, 424242);
    let table2 = app2.world().get_resource::<LootTable>().unwrap();
    assert!(table2.entries.iter().any(|e| e.item_id == "unique_sword"));
}
