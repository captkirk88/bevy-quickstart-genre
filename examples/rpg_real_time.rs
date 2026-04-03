//! RPG Real-Time Example
//!
//! Demonstrates a real-time RPG combat system with cooldown-based abilities.
//!
//! Run with: `cargo run --example rpg_real_time --features "rpg real_time"`

use bevy::prelude::*;
use bevy_quickstart_genre::prelude::*;
use bevy_quickstart_genre::rpg::{
    Experience, Health, Level, Mana, MaxHealth, MaxMana, StatusEffects,
};
use bevy_quickstart_genre::subgenre::real_time::{Cooldown, GamePaused, RealTimeGenre, TimeScale};

#[derive(Component)]
struct Player;

#[derive(Component)]
struct Enemy;

#[derive(Component)]
struct DisplayName(String);

/// Ability component - represents a usable skill
#[derive(Component)]
struct Ability {
    name: String,
    damage: i32,
    mana_cost: i32,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(GenrePlugin::<RealTimeGenre>::default())
        .add_plugins(GenrePlugin::<bevy_quickstart_genre::rpg::RpgGenre>::default())
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                player_input_system,
                enemy_ai_system,
                display_status_system,
                // Process queued skills (entity-bound `Skills` component)
                bevy_quickstart_genre::core::process_skill_queue_system,
            ),
        )
        .run();
}

fn setup(mut commands: Commands) {
    info!("=== RPG Real-Time Combat ===");
    info!("Press 1: Quick Attack (1s cooldown, 5 damage, 0 mana)");
    info!("Press 2: Fireball (3s cooldown, 15 damage, 10 mana)");
    info!("Press P: Pause/Unpause");
    info!("Press +/-: Adjust time scale");
    info!("");

    // Spawn player (include empty `Skills` component)
    let player = commands
        .spawn((
            Player,
            DisplayName("Hero".to_string()),
            Team(1),
            Health(100),
            MaxHealth(100),
            Mana(50),
            MaxMana(50),
            Experience(0),
            Level(1),
            StatusEffects::default(),
            Skills::default(),
        ))
        .id();

    // Spawn player's abilities as child entities
    commands.spawn((
        Ability {
            name: "Quick Attack".to_string(),
            damage: 5,
            mana_cost: 0,
        },
        Cooldown::new(1.0),
        DisplayName("Quick Attack".to_string()),
    ));

    commands.spawn((
        Ability {
            name: "Fireball".to_string(),
            damage: 15,
            mana_cost: 10,
        },
        Cooldown::new(3.0),
        DisplayName("Fireball".to_string()),
    ));

    // Spawn enemy
    commands.spawn((
        Enemy,
        DisplayName("Goblin".to_string()),
        Team(2),
        Health(50),
        MaxHealth(50),
        Mana(0),
        MaxMana(0),
        Experience(0),
        Level(1),
        StatusEffects::default(),
        Cooldown::new(2.0), // Enemy attack cooldown
    ));

    commands.insert_resource(PlayerEntity(player));
}

#[derive(Resource)]
struct PlayerEntity(Entity);

fn player_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    mut abilities: Query<(&Ability, &mut Cooldown, &DisplayName)>,
    mut player_query: Query<&mut Mana, With<Player>>,
    mut enemy_query: Query<(Entity, &mut Health), With<Enemy>>,
    mut player_skills: Query<&mut Skills, With<Player>>,
    player_entity: Res<PlayerEntity>,
    mut time_scale: ResMut<TimeScale>,
    mut paused: ResMut<GamePaused>,
) {
    // Pause toggle
    if keys.just_pressed(KeyCode::KeyP) {
        paused.0 = !paused.0;
        info!("Game {}", if paused.0 { "PAUSED" } else { "RESUMED" });
    }

    // Time scale adjustments
    if keys.just_pressed(KeyCode::Equal) {
        time_scale.0 = (time_scale.0 + 0.5).min(3.0);
        info!("Time scale: {}x", time_scale.0);
    }
    if keys.just_pressed(KeyCode::Minus) {
        time_scale.0 = (time_scale.0 - 0.5).max(0.5);
        info!("Time scale: {}x", time_scale.0);
    }

    if paused.0 {
        return;
    }

    let Ok(mut player_mana) = player_query.single_mut() else {
        return;
    };

    let Ok((enemy_entity, mut enemy_health)) = enemy_query.single_mut() else {
        return;
    };

    // Ability 1: Quick Attack
    if keys.just_pressed(KeyCode::Digit1) {
        for (ability, mut cooldown, name) in abilities.iter_mut() {
            if name.0 == "Quick Attack" {
                if cooldown.is_ready() && player_mana.0 >= ability.mana_cost {
                    cooldown.trigger();
                    player_mana.0 -= ability.mana_cost;
                    enemy_health.0 -= ability.damage;
                    info!(
                        "Player uses {}! Enemy takes {} damage. Enemy HP: {}",
                        ability.name, ability.damage, enemy_health.0
                    );
                } else if !cooldown.is_ready() {
                    info!(
                        "{} on cooldown ({:.1}s remaining)",
                        ability.name, cooldown.remaining
                    );
                } else {
                    info!("Not enough mana for {}!", ability.name);
                }
            }
        }
    }

    // Ability 2: Fireball -- enqueue as a Skill handled by the SkillQueue
    if keys.just_pressed(KeyCode::Digit2) {
        // Define Fireball skill (actor supplied by owning entity's `Skills` component)
        struct FireballSkill {
            target: Entity,
        }
        impl SkillTrait for FireballSkill {
            fn cost(&self) -> i32 {
                10
            }
            fn description(&self) -> &str {
                "Fireball"
            }
            fn system(&self, actor: Entity) -> SkillSystem {
                let target = self.target;
                SkillSystem::new(
                    move |mut mana_q: Query<&mut Mana>, mut health_q: Query<&mut Health>| {
                        if let Ok(mut man) = mana_q.get_mut(actor) {
                            if man.0 >= 10 {
                                man.0 -= 10;
                                if let Ok(mut h) = health_q.get_mut(target) {
                                    h.0 -= 15;
                                    info!("Player casts Fireball! Enemy HP: {}", h.0);
                                }
                            } else {
                                info!("Not enough mana for Fireball!");
                            }
                        }
                    },
                )
            }
        }

        // Push onto the player's Skills component
        if let Ok(mut skills) = player_skills.get_mut(player_entity.0) {
            // Enqueue a one-shot usage (won't remove the player's persistent abilities)
            skills.push_temp(FireballSkill {
                target: enemy_entity,
            });
        } else {
            warn!("Player entity missing `Skills` component");
        }
        // Trigger cooldown on the ability entity (handled by ability cooldown component)
        for (ability, mut cooldown, name) in abilities.iter_mut() {
            if name.0 == "Fireball" {
                cooldown.trigger();
            }
        }
    }
}

fn enemy_ai_system(
    paused: Res<GamePaused>,
    mut enemy_query: Query<(&mut Cooldown, &Health), With<Enemy>>,
    mut player_query: Query<&mut Health, (With<Player>, Without<Enemy>)>,
) {
    if paused.0 {
        return;
    }

    for (mut cooldown, enemy_health) in enemy_query.iter_mut() {
        if enemy_health.0 <= 0 {
            continue;
        }

        if cooldown.is_ready() {
            cooldown.trigger();
            if let Ok(mut player_health) = player_query.single_mut() {
                let damage = 3;
                player_health.0 -= damage;
                info!(
                    "Goblin attacks! Player takes {} damage. Player HP: {}",
                    damage, player_health.0
                );
            }
        }
    }
}

fn display_status_system(
    time: Res<Time>,
    player_query: Query<(&Health, &Mana), With<Player>>,
    enemy_query: Query<&Health, With<Enemy>>,
    mut last_display: Local<f32>,
) {
    // Display status every 3 seconds
    let elapsed = time.elapsed_secs();
    if elapsed - *last_display < 3.0 {
        return;
    }
    *last_display = elapsed;

    if let Ok((health, mana)) = player_query.single() {
        if let Ok(enemy_health) = enemy_query.single() {
            info!(
                "--- Status: Player HP: {}, Mana: {} | Enemy HP: {} ---",
                health.0, mana.0, enemy_health.0
            );
        }
    }
}
