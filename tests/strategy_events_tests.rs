#![cfg(feature = "strategy")]
use bevy::prelude::*;
use bevy_quickstart_genre::prelude::*;

#[test]
fn unit_creation_emits_event() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_plugins(GenrePlugin(
        bevy_quickstart_genre::strategy::StrategyGenre::default(),
    ));

    #[derive(Resource, Default)]
    struct Cnt(pub usize);
    app.init_resource::<Cnt>();

    app.add_observer(
        move |_ev: bevy::prelude::On<bevy_quickstart_genre::strategy::UnitCreatedEvent>,
              mut cnt: ResMut<Cnt>| {
            cnt.0 += 1;
        },
    );

    // Spawn a production building and seed its ProductionState so it produces immediately
    let _b = app
        .world_mut()
        .spawn((
            bevy_quickstart_genre::strategy::ProductionBuilding {
                unit_type: "Soldier".to_string(),
                production_time: 0.01,
            },
            bevy_quickstart_genre::strategy::ProductionState { remaining: 0.0 },
        ))
        .id();

    for _ in 0..3 {
        app.update();
    }

    let cnt = app.world().get_resource::<Cnt>().unwrap();
    assert!(cnt.0 >= 1, "Expected at least one UnitCreatedEvent");
}

#[test]
fn unit_movement_emits_event() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_plugins(GenrePlugin(
        bevy_quickstart_genre::strategy::StrategyGenre::default(),
    ));

    #[derive(Resource, Default)]
    struct Cnt(pub usize);
    app.init_resource::<Cnt>();

    app.add_observer(
        move |_ev: bevy::prelude::On<bevy_quickstart_genre::strategy::UnitMovedEvent>,
              mut cnt: ResMut<Cnt>| {
            cnt.0 += 1;
        },
    );

    // Spawn a unit with a very close move target
    let _u = app
        .world_mut()
        .spawn((
            bevy_quickstart_genre::strategy::StrategyUnit {
                name: "Scout".to_string(),
                speed: 10.0,
                attack_damage: 0,
                attack_range: 0.0,
            },
            Transform::default(),
            bevy_quickstart_genre::strategy::MoveTo(Vec3::new(0.1, 0.0, 0.0)),
        ))
        .id();

    for _ in 0..3 {
        app.update();
    }

    let cnt = app.world().get_resource::<Cnt>().unwrap();
    assert!(cnt.0 >= 1, "Expected at least one UnitMovedEvent");
}

#[test]
fn combat_emits_attack_and_destroys() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_plugins(GenrePlugin(
        bevy_quickstart_genre::strategy::StrategyGenre::default(),
    ));

    #[derive(Resource, Default)]
    struct Cnt(pub usize);
    app.init_resource::<Cnt>();

    app.add_observer(
        move |_ev: bevy::prelude::On<bevy_quickstart_genre::strategy::UnitAttackedEvent>,
              mut cnt: ResMut<Cnt>| {
            cnt.0 += 1;
        },
    );

    // Spawn target with low health
    let target = app
        .world_mut()
        .spawn((bevy_quickstart_genre::strategy::Health(1),))
        .id();
    // Spawn attacker with AttackTarget pointing to target
    let _attacker = app
        .world_mut()
        .spawn((
            bevy_quickstart_genre::strategy::StrategyUnit {
                name: "A".to_string(),
                speed: 0.0,
                attack_damage: 1,
                attack_range: 1.0,
            },
            bevy_quickstart_genre::strategy::AttackTarget(target),
        ))
        .id();

    for _ in 0..3 {
        app.update();
    }

    let cnt = app.world().get_resource::<Cnt>().unwrap();
    assert!(cnt.0 >= 1, "Expected at least one UnitAttackedEvent");

    // Target should be despawned (attempting to get a component will yield None)
    assert!(
        app.world()
            .get::<bevy_quickstart_genre::strategy::Health>(target)
            .is_none()
    );
}
