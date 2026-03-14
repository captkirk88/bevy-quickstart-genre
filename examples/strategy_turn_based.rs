//! Strategy Turn-Based Example
//!
//! Demonstrates a turn-based strategy game with resource management,
//! territory control, and unit movement.
//!
//! Run with: `cargo run --example strategy_turn_based --features "strategy turn_based"`

use bevy::prelude::*;
use bevy_quickstart_genre::prelude::*;
use bevy_quickstart_genre::GenrePlugin;
use bevy_quickstart_genre::Team;
use bevy_quickstart_genre::strategy::{
    StrategyGenre, StrategyResource, Territory,
};
use bevy_quickstart_genre::prelude::FogOfWar;
use bevy_quickstart_genre::subgenre::turn_based::{TurnManager, TurnStartEvent, TurnEndEvent, TurnCounter};

#[derive(Component)]
struct Unit {
    name: String,
    movement_range: i32,
    attack_power: i32,
}

#[derive(Component)]
struct Building {
    name: String,
    income: i64,
}

#[derive(Component)]
struct GridPosition {
    x: i32,
    y: i32,
}

#[derive(Resource)]
struct CurrentTeam(u32);

#[derive(Resource)]
struct SelectedUnit(Option<Entity>);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(GenrePlugin(TurnManager::default()))
        .add_plugins(GenrePlugin(StrategyGenre::default()))
        .insert_resource(CurrentTeam(1))
        .insert_resource(SelectedUnit(None))
        .add_systems(Startup, setup)
        .add_observer(on_turn_start)
        .add_observer(on_turn_end)
        .add_systems(Update, player_input_system)
        .add_systems(Update, display_status_system)
        .run();
}

fn setup(mut commands: Commands) {
    info!("=== Strategy Turn-Based ===");
    info!("Press 1-3: Select unit");
    info!("Press WASD: Move selected unit");
    info!("Press E: End turn");
    info!("Press R: Show resources");
    info!("");

    // Team 1 (Player) resources
    commands.spawn((
        Team(1),
        StrategyResource::new("Gold".to_string(), 100).with_income(10),
    ));
    commands.spawn((
        Team(1),
        StrategyResource::new("Food".to_string(), 50).with_income(5),
    ));

    // Team 2 (AI) resources
    commands.spawn((
        Team(2),
        StrategyResource::new("Gold".to_string(), 100).with_income(8),
    ));

    // Player units
    commands.spawn((
        Unit {
            name: "Knight".to_string(),
            movement_range: 3,
            attack_power: 10,
        },
        Team(1),
        GridPosition { x: 0, y: 0 },
        Initiative(10.0),
        ActionPoints(2),
    ));

    commands.spawn((
        Unit {
            name: "Archer".to_string(),
            movement_range: 2,
            attack_power: 8,
        },
        Team(1),
        GridPosition { x: 1, y: 0 },
        Initiative(8.0),
        ActionPoints(2),
    ));

    commands.spawn((
        Unit {
            name: "Mage".to_string(),
            movement_range: 2,
            attack_power: 15,
        },
        Team(1),
        GridPosition { x: 2, y: 0 },
        Initiative(6.0),
        ActionPoints(2),
    ));

    // Enemy units
    commands.spawn((
        Unit {
            name: "Enemy Soldier".to_string(),
            movement_range: 2,
            attack_power: 7,
        },
        Team(2),
        GridPosition { x: 5, y: 5 },
        Initiative(7.0),
        ActionPoints(2),
    ));

    // Territory tiles (sample)
    for x in 0..8 {
        for y in 0..8 {
            let controlling_team = if x < 3 {
                Some(1)
            } else if x > 5 {
                Some(2)
            } else {
                None
            };

            commands.spawn((
                Territory {
                    controlling_team,
                    contested: false,
                },
                GridPosition { x, y },
                FogOfWar::default(),
            ));
        }
    }

    // Building that generates income
    commands.spawn((
        Building {
            name: "Gold Mine".to_string(),
            income: 5,
        },
        Team(1),
        GridPosition { x: 1, y: 1 },
    ));

    info!("Setup complete! Player has 3 units: Knight, Archer, Mage");
}

fn on_turn_start(
    ev: On<TurnStartEvent>,
    mut resources: Query<(&Team, &mut StrategyResource)>,
    units: Query<(&Team, &Unit, &GridPosition)>,
) {
    info!("=== Turn {} started for entity {:?} ===", ev.turn, ev.entity);

    // Apply income for Team 1 at start of their turn
    for (team, mut resource) in resources.iter_mut() {
        if team.0 == 1 {
            let old_amount = resource.amount;
            resource.tick_income();
            if resource.amount != old_amount {
                info!(
                    "Team 1 {:?} income: {} -> {}",
                    resource.resource_type, old_amount, resource.amount
                );
            }
        }
    }

    // Show unit positions
    for (team, unit, pos) in units.iter() {
        if team.0 == 1 {
            info!("{} at ({}, {})", unit.name, pos.x, pos.y);
        }
    }
}

fn on_turn_end(ev: On<TurnEndEvent>) {
    info!("=== Turn {} ended for entity {:?} ===", ev.turn, ev.entity);
}

fn player_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    mut selected: ResMut<SelectedUnit>,
    mut units: Query<(Entity, &Unit, &mut GridPosition, &mut ActionPoints, &Team)>,
    resources: Query<(&Team, &StrategyResource)>,
) {
    // Unit selection
    if keys.just_pressed(KeyCode::Digit1) {
        for (entity, unit, _, _, team) in units.iter() {
            if team.0 == 1 && unit.name == "Knight" {
                selected.0 = Some(entity);
                info!("Selected: Knight");
                break;
            }
        }
    }
    if keys.just_pressed(KeyCode::Digit2) {
        for (entity, unit, _, _, team) in units.iter() {
            if team.0 == 1 && unit.name == "Archer" {
                selected.0 = Some(entity);
                info!("Selected: Archer");
                break;
            }
        }
    }
    if keys.just_pressed(KeyCode::Digit3) {
        for (entity, unit, _, _, team) in units.iter() {
            if team.0 == 1 && unit.name == "Mage" {
                selected.0 = Some(entity);
                info!("Selected: Mage");
                break;
            }
        }
    }

    // Movement
    if let Some(selected_entity) = selected.0 {
        let mut dx = 0;
        let mut dy = 0;

        if keys.just_pressed(KeyCode::KeyW) {
            dy = 1;
        }
        if keys.just_pressed(KeyCode::KeyS) {
            dy = -1;
        }
        if keys.just_pressed(KeyCode::KeyA) {
            dx = -1;
        }
        if keys.just_pressed(KeyCode::KeyD) {
            dx = 1;
        }

        if dx != 0 || dy != 0 {
            if let Ok((_, unit, mut pos, mut ap, _)) = units.get_mut(selected_entity) {
                if ap.0 > 0 {
                    pos.x += dx;
                    pos.y += dy;
                    ap.0 -= 1;
                    info!(
                        "{} moved to ({}, {}). AP remaining: {}",
                        unit.name, pos.x, pos.y, ap.0
                    );
                } else {
                    info!("No action points remaining!");
                }
            }
        }
    }

    // Show resources
    if keys.just_pressed(KeyCode::KeyR) {
        info!("--- Team 1 Resources ---");
        for (team, resource) in resources.iter() {
            if team.0 == 1 {
                info!("{:?}: {} (+{}/turn)", 
                    resource.resource_type, 
                    resource.amount, 
                    resource.per_turn_income
                );
            }
        }
    }

    // End turn (consume remaining AP)
    if keys.just_pressed(KeyCode::KeyE) {
        for (_, _, _, mut ap, team) in units.iter_mut() {
            if team.0 == 1 {
                ap.0 = 0;
            }
        }
        info!("Ending turn...");
    }
}

fn display_status_system(
    time: Res<Time>,
    turn_counter: Res<TurnCounter>,
    mut last_display: Local<f32>,
) {
    let elapsed = time.elapsed_secs();
    if elapsed - *last_display < 5.0 {
        return;
    }
    *last_display = elapsed;

    info!("Current turn: {}", turn_counter.current());
}
