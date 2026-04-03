#[cfg(feature = "bevy_pkv")]
#[test]
fn bevy_pkv_plugin_inserts_store_and_set_get() {
    use bevy::prelude::*;
    use bevy_pkv::PkvStore;
    use bevy_quickstart_genre::persistence::PersistencePlugin;

    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_plugins(PersistencePlugin::new(
        "bevy-quickstart-genre-test",
        "integration",
    ));
    app.update();

    // Ensure the PkvStore resource is present and functional
    let mut store = app.world_mut().resource_mut::<PkvStore>();
    store
        .set_string("integration_key", "ok")
        .expect("set_string failed");
    let got: Result<String, _> = store.get::<String>("integration_key");
    assert!(got.is_ok());
    assert_eq!(got.unwrap(), "ok".to_string());
}
