#![cfg(feature = "persistence")]

use tempfile::tempdir;

#[test]
fn fallback_init_loads_and_saves_on_change() {
    use bevy::prelude::*;
    use bevy_quickstart_genre::persistence::{
        init_fallback_persistent_resource_with_path, load_json_from_file,
    };
    use serde::{Deserialize, Serialize};

    #[derive(Resource, Serialize, Deserialize, Default, Debug, PartialEq)]
    struct TestRes {
        val: i32,
    }

    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    let key = "test_res";
    let path = dir.join(format!("{}.json", key));

    // 1) If file missing, resource should initialize with default
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    init_fallback_persistent_resource_with_path::<TestRes>(&mut app, key, dir);
    // Let the app run one update so the newly-inserted resource isn't considered "added" later.
    app.update();
    let r = app.world().get_resource::<TestRes>().unwrap();
    assert_eq!(r.val, 0);

    // 2) Change resource and drive an update; should persist to disk
    app.world_mut().resource_mut::<TestRes>().val = 7;
    app.update(); // system should run and save

    // Load file directly and check value
    let loaded: TestRes = load_json_from_file(&path).unwrap();
    assert_eq!(loaded.val, 7);

    // 3) Now create a new app and ensure we load the saved value
    let mut app2 = App::new();
    app2.add_plugins(MinimalPlugins);
    init_fallback_persistent_resource_with_path::<TestRes>(&mut app2, key, dir);
    let r2 = app2.world().get_resource::<TestRes>().unwrap();
    assert_eq!(r2.val, 7);
}
