//! Action Turn-Based Example
//!
//! Demonstrates a turn-based action game, similar to tactical RPGs like
//! Final Fantasy Tactics or XCOM where positioning and action economy matter.
//!
//! Run with: `cargo run --example action_turn_based --features "action turn_based"`

use bevy::prelude::*;
use bevy_quickstart_genre::subgenre::turn_based::{TurnEndEvent, TurnManager, TurnStartEvent};
use bevy_quickstart_genre::{core::ActionQueue, prelude::*};

#[derive(Component)]
struct Player;

#[derive(Component)]
struct Enemy;

#[derive(Component)]
struct Health(i32);

#[derive(Component)]
struct Position {
    x: i32,
    y: i32,
}

#[derive(Component)]
struct ComboMeter(i32);

#[derive(Component)]
struct StaggerBar {
    current: i32,
    max: i32,
}

// Actions for the action game
#[derive(Debug)]
struct LightAttackAction {
    attacker: Entity,
    target: Entity,
}

#[derive(Debug)]
struct HeavyAttackAction {
    attacker: Entity,
    target: Entity,
}

#[derive(Debug)]
struct DodgeAction {
    entity: Entity,
    direction: (i32, i32),
}

#[derive(Debug)]
struct ComboFinisherAction {
    attacker: Entity,
    target: Entity,
}

impl ActionTrait for LightAttackAction {
    fn actor(&self) -> Entity {
        self.attacker
    }

    fn cost(&self) -> i32 {
        1 // Quick attack, low cost
    }

    fn description(&self) -> &str {
        "Light Attack"
    }

    fn system(self) -> ActionSystem {
        ActionSystem::new(
            move |mut query: Query<(&mut Health, &mut StaggerBar)>,
                  mut combo: Query<&mut ComboMeter>| {
                if let Ok((mut health, mut stagger)) = query.get_mut(self.target) {
                    let damage = 5;
                    health.0 -= damage;
                    stagger.current += 10;
                    info!("Light attack! {} damage, stagger +10", damage);

                    // Build combo
                    if let Ok(mut combo) = combo.get_mut(self.attacker) {
                        combo.0 = (combo.0 + 1).min(10);
                        info!("Combo: {}", combo.0);
                    }
                }
            },
        )
    }
}

impl ActionTrait for HeavyAttackAction {
    fn actor(&self) -> Entity {
        self.attacker
    }

    fn cost(&self) -> i32 {
        2 // Slower, costs more
    }

    fn description(&self) -> &str {
        "Heavy Attack"
    }

    fn system(self) -> ActionSystem {
        ActionSystem::new(
            move |mut query: Query<(&mut Health, &mut StaggerBar)>,
                  mut combo: Query<&mut ComboMeter>| {
                if let Ok((mut health, mut stagger)) = query.get_mut(self.target) {
                    let base_damage = 12;

                    // Bonus damage if enemy is staggered
                    let bonus = if stagger.current >= stagger.max { 8 } else { 0 };
                    let damage = base_damage + bonus;

                    health.0 -= damage;
                    stagger.current += 25;

                    if bonus > 0 {
                        info!(
                            "HEAVY ATTACK on staggered enemy! {} + {} damage!",
                            base_damage, bonus
                        );
                    } else {
                        info!("Heavy attack! {} damage, stagger +25", damage);
                    }

                    // Build combo
                    if let Ok(mut combo) = combo.get_mut(self.attacker) {
                        combo.0 = (combo.0 + 2).min(10);
                        info!("Combo: {}", combo.0);
                    }
                }
            },
        )
    }
}

impl ActionTrait for DodgeAction {
    fn actor(&self) -> Entity {
        self.entity
    }

    fn cost(&self) -> i32 {
        1
    }

    fn description(&self) -> &str {
        "Dodge"
    }

    fn system(self) -> ActionSystem {
        ActionSystem::new(move |mut query: Query<&mut Position>| {
            if let Ok(mut pos) = query.get_mut(self.entity) {
                pos.x += self.direction.0;
                pos.y += self.direction.1;
                info!("Dodged to ({}, {})", pos.x, pos.y);
            }
        })
    }
}

impl ActionTrait for ComboFinisherAction {
    fn actor(&self) -> Entity {
        self.attacker
    }

    fn cost(&self) -> i32 {
        3 // Expensive but powerful
    }

    fn description(&self) -> &str {
        "Combo Finisher"
    }

    fn system(self) -> ActionSystem {
        ActionSystem::new(
            move |mut target_query: Query<(&mut Health, &mut StaggerBar)>,
                  mut combo_query: Query<&mut ComboMeter>| {
                if let Ok(mut combo) = combo_query.get_mut(self.attacker) {
                    if combo.0 >= 5 {
                        if let Ok((mut health, mut stagger)) = target_query.get_mut(self.target) {
                            let damage = combo.0 * 5; // 5 damage per combo point
                            health.0 -= damage;
                            stagger.current = 0; // Reset stagger
                            info!("COMBO FINISHER! {} damage from {} combo!", damage, combo.0);
                            combo.0 = 0; // Reset combo
                        }
                    } else {
                        info!("Not enough combo! Need 5, have {}", combo.0);
                    }
                }
            },
        )
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(GenrePlugin(TurnManager::default()))
        .add_plugins(GenrePlugin(
            bevy_quickstart_genre::action::ActionGenre::default(),
        ))
        .add_systems(Startup, setup)
        .add_observer(on_turn_start)
        .add_observer(on_turn_end)
        .add_systems(Update, player_input_system)
        .add_systems(Update, check_victory_system)
        .run();
}

fn setup(mut commands: Commands) {
    info!("=== Action Turn-Based Combat ===");
    info!("Press 1: Light Attack (1 AP, 5 dmg, +1 combo)");
    info!("Press 2: Heavy Attack (2 AP, 12 dmg, +2 combo)");
    info!("Press 3: Combo Finisher (3 AP, 5 dmg per combo, requires 5+ combo)");
    info!("Press WASD: Dodge (1 AP)");
    info!("");

    // Spawn player
    let player = commands
        .spawn((
            Player,
            Team(1),
            Health(100),
            Position { x: 0, y: 0 },
            Initiative(10.0),
            ActionPoints(3),
            ComboMeter(0),
            StaggerBar {
                current: 0,
                max: 50,
            },
        ))
        .id();

    // Spawn enemy
    let enemy = commands
        .spawn((
            Enemy,
            Team(2),
            Health(80),
            Position { x: 3, y: 0 },
            Initiative(8.0),
            ActionPoints(2),
            ComboMeter(0),
            StaggerBar {
                current: 0,
                max: 50,
            },
        ))
        .id();

    commands.insert_resource(GameEntities { player, enemy });

    info!("Player HP: 100, Enemy HP: 80");
    info!("Build combos with Light/Heavy attacks, then unleash with Finisher!");
}

#[derive(Resource)]
struct GameEntities {
    player: Entity,
    enemy: Entity,
}

fn on_turn_start(ev: On<TurnStartEvent>, query: Query<&Team>) {
    if let Ok(team) = query.get(ev.entity) {
        let side = if team.0 == 1 { "Player" } else { "Enemy" };
        info!("=== {}'s Turn {} ===", side, ev.turn);
    }
}

fn on_turn_end(ev: On<TurnEndEvent>, mut ap_query: Query<&mut ActionPoints>) {
    // Restore AP for next turn
    if let Ok(mut ap) = ap_query.get_mut(ev.entity) {
        ap.0 = 3;
    }
}

fn player_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    entities: Res<GameEntities>,
    mut action_queue: ResMut<ActionQueue>,
    player_query: Query<(&ActionPoints, &ComboMeter), With<Player>>,
    enemy_query: Query<(&Health, &StaggerBar), With<Enemy>>,
) {
    let Ok((ap, combo)) = player_query.single() else {
        return;
    };

    // Light Attack
    if keys.just_pressed(KeyCode::Digit1) {
        if ap.0 >= 1 {
            action_queue.push(LightAttackAction {
                attacker: entities.player,
                target: entities.enemy,
            });
        } else {
            info!("Not enough AP!");
        }
    }

    // Heavy Attack
    if keys.just_pressed(KeyCode::Digit2) {
        if ap.0 >= 2 {
            action_queue.push(HeavyAttackAction {
                attacker: entities.player,
                target: entities.enemy,
            });
        } else {
            info!("Not enough AP for heavy attack!");
        }
    }

    // Combo Finisher
    if keys.just_pressed(KeyCode::Digit3) {
        if ap.0 >= 3 {
            if combo.0 >= 5 {
                action_queue.push(ComboFinisherAction {
                    attacker: entities.player,
                    target: entities.enemy,
                });
            } else {
                info!("Need 5 combo for finisher! Current: {}", combo.0);
            }
        } else {
            info!("Not enough AP for finisher!");
        }
    }

    // Dodge
    let mut dodge_dir = None;
    if keys.just_pressed(KeyCode::KeyW) {
        dodge_dir = Some((0, 1));
    }
    if keys.just_pressed(KeyCode::KeyS) {
        dodge_dir = Some((0, -1));
    }
    if keys.just_pressed(KeyCode::KeyA) {
        dodge_dir = Some((-1, 0));
    }
    if keys.just_pressed(KeyCode::KeyD) {
        dodge_dir = Some((1, 0));
    }

    if let Some(dir) = dodge_dir {
        if ap.0 >= 1 {
            action_queue.push(DodgeAction {
                entity: entities.player,
                direction: dir,
            });
        } else {
            info!("Not enough AP to dodge!");
        }
    }

    // Status display
    if keys.just_pressed(KeyCode::Space) {
        if let Ok((enemy_health, enemy_stagger)) = enemy_query.single() {
            info!(
                "--- Status: Player Combo: {} | Enemy HP: {}, Stagger: {}/{} ---",
                combo.0, enemy_health.0, enemy_stagger.current, enemy_stagger.max
            );
            if enemy_stagger.current >= enemy_stagger.max {
                info!("Enemy is STAGGERED! Heavy attacks deal bonus damage!");
            }
        }
    }
}

fn check_victory_system(
    enemy_query: Query<&Health, With<Enemy>>,
    player_query: Query<&Health, With<Player>>,
) {
    if let Ok(enemy_health) = enemy_query.single() {
        if enemy_health.0 <= 0 {
            info!("=== VICTORY! Enemy defeated! ===");
        }
    }

    if let Ok(player_health) = player_query.single() {
        if player_health.0 <= 0 {
            info!("=== DEFEAT! Player defeated! ===");
        }
    }
}
