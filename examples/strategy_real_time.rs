//! Strategy Real-Time Example
//!
//! Demonstrates a real-time strategy (RTS) game with resource gathering,
//! unit production, and continuous combat.
//!
//! Run with: `cargo run --example strategy_real_time --features "strategy real_time"`

use bevy::prelude::*;
use bevy_genre::GenrePlugin;
use bevy_genre::Team;
use bevy_genre::strategy::{StrategyGenre, StrategyResource, ResourceType};
use bevy_genre::subgenre::real_time::{RealTimeGenre, Cooldown, TimeScale, GamePaused};

#[derive(Component)]
struct Unit {
    name: String,
    speed: f32,
    attack_damage: i32,
    attack_range: f32,
}

#[derive(Component)]
struct Health(i32);

#[derive(Component)]
struct Worker {
    gathering_rate: i32,
    carrying: i32,
    max_carry: i32,
}

#[derive(Component)]
struct ProductionBuilding {
    unit_type: String,
    production_time: f32,
}

#[derive(Component)]
struct ResourceNode {
    resource_type: ResourceType,
    remaining: i64,
}

#[derive(Component)]
struct MoveTarget(Vec3);

#[derive(Component)]
struct AttackTarget(Entity);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(GenrePlugin(RealTimeGenre::default()))
        .add_plugins(GenrePlugin(StrategyGenre::default()))
        .add_systems(Startup, setup)
        .add_systems(Update, worker_gathering_system)
        .add_systems(Update, unit_movement_system)
        .add_systems(Update, combat_system)
        .add_systems(Update, production_system)
        .add_systems(Update, player_input_system)
        .add_systems(Update, status_display_system)
        .run();
}

fn setup(mut commands: Commands) {
    info!("=== Strategy Real-Time (RTS) ===");
    info!("Press W: Spawn Worker (50 gold)");
    info!("Press S: Spawn Soldier (100 gold)");
    info!("Press P: Pause/Unpause");
    info!("Press +/-: Adjust game speed");
    info!("");

    // Player resources
    commands.spawn((
        Team(1),
        StrategyResource::new(ResourceType::Gold, 200).with_capacity(1000),
    ));
    commands.spawn((
        Team(1),
        StrategyResource::new(ResourceType::Food, 100).with_capacity(500),
    ));

    // Starting worker
    commands.spawn((
        Worker {
            gathering_rate: 5,
            carrying: 0,
            max_carry: 20,
        },
        Team(1),
        Transform::from_translation(Vec3::new(0.0, 0.0, 0.0)),
        Health(30),
        Cooldown::new(1.0), // Gathering cooldown
    ));

    // Starting soldiers
    for i in 0..2 {
        commands.spawn((
            Unit {
                name: "Soldier".to_string(),
                speed: 5.0,
                attack_damage: 10,
                attack_range: 2.0,
            },
            Team(1),
            Transform::from_translation(Vec3::new(2.0 + i as f32, 0.0, 0.0)),
            Health(50),
            Cooldown::new(1.5), // Attack cooldown
        ));
    }

    // Resource nodes (gold mines)
    commands.spawn((
        ResourceNode {
            resource_type: ResourceType::Gold,
            remaining: 500,
        },
        Transform::from_translation(Vec3::new(10.0, 0.0, 0.0)),
    ));

    // Enemy units
    for i in 0..3 {
        commands.spawn((
            Unit {
                name: "Enemy".to_string(),
                speed: 3.0,
                attack_damage: 8,
                attack_range: 1.5,
            },
            Team(2),
            Transform::from_translation(Vec3::new(20.0, i as f32 * 2.0, 0.0)),
            Health(40),
            Cooldown::new(2.0),
        ));
    }

    // Barracks (production building)
    commands.spawn((
        ProductionBuilding {
            unit_type: "Soldier".to_string(),
            production_time: 5.0,
        },
        Team(1),
        Transform::from_translation(Vec3::new(-5.0, 0.0, 0.0)),
    ));

    info!("Base established! 1 worker, 2 soldiers ready.");
}

fn worker_gathering_system(
    time: Res<Time>,
    time_scale: Res<TimeScale>,
    paused: Res<GamePaused>,
    mut workers: Query<(&Worker, &mut Cooldown, &Transform, &Team)>,
    mut resources: Query<(&Team, &mut StrategyResource)>,
    resource_nodes: Query<(&ResourceNode, &Transform)>,
) {
    if paused.0 {
        return;
    }

    let _delta = time.delta_secs() * time_scale.0;

    for (worker, mut cooldown, worker_transform, worker_team) in workers.iter_mut() {
        // Check if near a resource node
        for (node, node_transform) in resource_nodes.iter() {
            let distance = worker_transform
                .translation
                .distance(node_transform.translation);

            if distance < 3.0 && cooldown.is_ready() && node.remaining > 0 {
                cooldown.trigger();

                // Add resources to team
                for (team, mut resource) in resources.iter_mut() {
                    if team.0 == worker_team.0
                        && std::mem::discriminant(&resource.resource_type)
                            == std::mem::discriminant(&node.resource_type)
                    {
                        resource.amount += worker.gathering_rate as i64;
                        info!(
                            "Worker gathered {} {:?}. Total: {}",
                            worker.gathering_rate, node.resource_type, resource.amount
                        );
                    }
                }
            }
        }
    }
}

fn unit_movement_system(
    time: Res<Time>,
    time_scale: Res<TimeScale>,
    paused: Res<GamePaused>,
    mut units: Query<(&Unit, &mut Transform, Option<&MoveTarget>)>,
) {
    if paused.0 {
        return;
    }

    let delta = time.delta_secs() * time_scale.0;

    for (unit, mut transform, target) in units.iter_mut() {
        if let Some(target) = target {
            let direction = (target.0 - transform.translation).normalize_or_zero();
            transform.translation += direction * unit.speed * delta;
        }
    }
}

fn combat_system(
    time: Res<Time>,
    paused: Res<GamePaused>,
    mut commands: Commands,
    mut units: Query<(Entity, &Unit, &mut Cooldown, &Transform, &Team, Option<&AttackTarget>)>,
    mut healths: Query<&mut Health>,
) {
    if paused.0 {
        return;
    }

    let mut attacks = Vec::new();

    // Collect attacks to perform
    for (entity, unit, cooldown, transform, team, attack_target) in units.iter() {
        if let Some(target) = attack_target {
            if cooldown.is_ready() {
                attacks.push((entity, target.0, unit.attack_damage, team.0));
            }
        }
    }

    // Perform attacks
    for (attacker, target, damage, attacker_team) in attacks {
        if let Ok(mut health) = healths.get_mut(target) {
            health.0 -= damage;
            info!("Team {} unit attacks for {} damage!", attacker_team, damage);

            if health.0 <= 0 {
                commands.entity(target).despawn();
                info!("Enemy destroyed!");
            }
        }

        // Trigger cooldown
        if let Ok((_, _, mut cooldown, _, _, _)) = units.get_mut(attacker) {
            cooldown.trigger();
        }
    }
}

fn production_system(
    time: Res<Time>,
    time_scale: Res<TimeScale>,
    paused: Res<GamePaused>,
    buildings: Query<(&ProductionBuilding, &Transform, &Team)>,
    mut last_production: Local<f32>,
) {
    if paused.0 {
        return;
    }

    let elapsed = time.elapsed_secs() * time_scale.0;

    // Simple production timer (would be per-building in a real game)
    if elapsed - *last_production > 10.0 {
        *last_production = elapsed;

        for (building, _, team) in buildings.iter() {
            info!(
                "Team {} {} ready to produce a {}",
                team.0, building.unit_type, building.unit_type
            );
        }
    }
}

fn player_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    mut time_scale: ResMut<TimeScale>,
    mut paused: ResMut<GamePaused>,
    mut resources: Query<(&Team, &mut StrategyResource)>,
) {
    // Pause toggle
    if keys.just_pressed(KeyCode::KeyP) {
        paused.0 = !paused.0;
        info!("Game {}", if paused.0 { "PAUSED" } else { "RESUMED" });
    }

    // Time scale
    if keys.just_pressed(KeyCode::Equal) {
        time_scale.0 = (time_scale.0 + 0.5).min(3.0);
        info!("Game speed: {}x", time_scale.0);
    }
    if keys.just_pressed(KeyCode::Minus) {
        time_scale.0 = (time_scale.0 - 0.5).max(0.5);
        info!("Game speed: {}x", time_scale.0);
    }

    // Spawn worker
    if keys.just_pressed(KeyCode::KeyW) {
        let mut can_afford = false;
        for (team, mut resource) in resources.iter_mut() {
            if team.0 == 1
                && matches!(resource.resource_type, ResourceType::Gold)
                && resource.amount >= 50
            {
                resource.amount -= 50;
                can_afford = true;
            }
        }

        if can_afford {
            commands.spawn((
                Worker {
                    gathering_rate: 5,
                    carrying: 0,
                    max_carry: 20,
                },
                Team(1),
                Transform::from_translation(Vec3::new(-5.0, 1.0, 0.0)),
                Health(30),
                Cooldown::new(1.0),
            ));
            info!("Worker spawned!");
        } else {
            info!("Not enough gold for worker (need 50)!");
        }
    }

    // Spawn soldier
    if keys.just_pressed(KeyCode::KeyS) {
        let mut can_afford = false;
        for (team, mut resource) in resources.iter_mut() {
            if team.0 == 1
                && matches!(resource.resource_type, ResourceType::Gold)
                && resource.amount >= 100
            {
                resource.amount -= 100;
                can_afford = true;
            }
        }

        if can_afford {
            commands.spawn((
                Unit {
                    name: "Soldier".to_string(),
                    speed: 5.0,
                    attack_damage: 10,
                    attack_range: 2.0,
                },
                Team(1),
                Transform::from_translation(Vec3::new(-5.0, 2.0, 0.0)),
                Health(50),
                Cooldown::new(1.5),
            ));
            info!("Soldier spawned!");
        } else {
            info!("Not enough gold for soldier (need 100)!");
        }
    }
}

fn status_display_system(
    time: Res<Time>,
    resources: Query<(&Team, &StrategyResource)>,
    workers: Query<&Worker>,
    units: Query<&Unit, With<Team>>,
    mut last_display: Local<f32>,
) {
    let elapsed = time.elapsed_secs();
    if elapsed - *last_display < 5.0 {
        return;
    }
    *last_display = elapsed;

    let worker_count = workers.iter().count();
    let unit_count = units.iter().filter(|u| u.name != "Enemy").count();

    info!("--- Status ---");
    for (team, resource) in resources.iter() {
        if team.0 == 1 {
            info!("  {:?}: {}", resource.resource_type, resource.amount);
        }
    }
    info!("  Workers: {}, Combat Units: {}", worker_count, unit_count);
}
