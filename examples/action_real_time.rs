//! Action Real-Time Example
//!
//! Demonstrates a real-time action game with combo systems, dodging,
//! and cooldown-based abilities - like a hack-and-slash or character action game.
//!
//! Run with: `cargo run --example action_real_time --features "action real_time"`

use bevy::ecs::system::ParamSet;
use bevy::prelude::*;
use bevy_quickstart_genre::subgenre::real_time::{Cooldown, GamePaused, RealTimeGenre, TimeScale};
use bevy_quickstart_genre::{core::ActionQueue, prelude::*};

#[derive(Component)]
struct Player;

#[derive(Component)]
struct Enemy;

#[derive(Component)]
struct Health(i32);

#[derive(Component)]
struct MaxHealth(i32);

#[derive(Component)]
struct Position {
    x: f32,
    y: f32,
}

#[derive(Component)]
struct Velocity {
    x: f32,
    y: f32,
}

#[derive(Component)]
struct ComboCounter {
    hits: i32,
    timer: f32,
}

#[derive(Component)]
struct IFrames(f32); // Invincibility frames timer

// Cooldowns for each ability
#[derive(Component)]
struct LightAttackCooldown(Cooldown);

#[derive(Component)]
struct HeavyAttackCooldown(Cooldown);

#[derive(Component)]
struct DodgeCooldown(Cooldown);

#[derive(Component)]
struct SpecialCooldown(Cooldown);

// Actions
#[derive(Debug)]
struct LightAttackAction {
    attacker: Entity,
}

#[derive(Debug)]
struct HeavyAttackAction {
    attacker: Entity,
}

#[derive(Debug)]
struct DodgeAction {
    entity: Entity,
    direction: (f32, f32),
}

#[derive(Debug)]
struct SpecialAttackAction {
    attacker: Entity,
}

impl ActionTrait for LightAttackAction {
    fn actor(&self) -> Entity {
        self.attacker
    }

    fn cost(&self) -> i32 {
        0 // Real-time uses cooldowns not AP
    }

    fn description(&self) -> &str {
        "Light Attack"
    }

    fn system(self) -> ActionSystem {
        ActionSystem::new(
            move |mut params: ParamSet<(
                Query<&Position, With<Player>>,
                Query<(&Position, &mut Health), With<Enemy>>,
                Query<&mut ComboCounter>,
            )>| {
                // Get player position first (scope limits borrow)
                let (player_x, player_y) = {
                    let p0 = params.p0();
                    let Ok(pos) = p0.single() else {
                        return;
                    };
                    (pos.x, pos.y)
                };

                let attack_range = 2.0;

                // Damage enemies (new scope for p1 borrow)
                let hit = {
                    let mut hit = false;
                    for (enemy_pos, mut health) in params.p1().iter_mut() {
                        let dx = enemy_pos.x - player_x;
                        let dy = enemy_pos.y - player_y;
                        let distance = (dx * dx + dy * dy).sqrt();

                        if distance <= attack_range {
                            let damage = 5;
                            health.0 -= damage;
                            info!("Light attack hit! {} damage", damage);
                            hit = true;
                        }
                    }
                    hit
                };

                // Update combo (p2 access after p1 borrow dropped)
                if hit {
                    if let Ok(mut combo) = params.p2().get_mut(self.attacker) {
                        combo.hits += 1;
                        combo.timer = 2.0;
                        info!("Combo: {}!", combo.hits);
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
        0
    }

    fn description(&self) -> &str {
        "Heavy Attack"
    }

    fn system(self) -> ActionSystem {
        ActionSystem::new(
            move |mut params: ParamSet<(
                Query<&Position, With<Player>>,
                Query<(&Position, &mut Health), With<Enemy>>,
                Query<&mut ComboCounter>,
            )>| {
                // Get player position first (scope limits borrow)
                let (player_x, player_y) = {
                    let p0 = params.p0();
                    let Ok(pos) = p0.single() else {
                        return;
                    };
                    (pos.x, pos.y)
                };

                // Get combo multiplier (scope for p2 read)
                let combo_mult = {
                    let p2 = params.p2();
                    if let Ok(combo) = p2.get(self.attacker) {
                        1.0 + (combo.hits as f32 * 0.1)
                    } else {
                        1.0
                    }
                };

                let attack_range = 2.5;

                // Damage enemies (scope for p1 borrow)
                let hit = {
                    let mut hit = false;
                    for (enemy_pos, mut health) in params.p1().iter_mut() {
                        let dx = enemy_pos.x - player_x;
                        let dy = enemy_pos.y - player_y;
                        let distance = (dx * dx + dy * dy).sqrt();

                        if distance <= attack_range {
                            let damage = (15.0 * combo_mult) as i32;
                            health.0 -= damage;
                            info!(
                                "Heavy attack hit! {} damage ({}x combo)",
                                damage, combo_mult
                            );
                            hit = true;
                        }
                    }
                    hit
                };

                // Update combo (p2 access after p1 borrow dropped)
                if hit {
                    if let Ok(mut combo) = params.p2().get_mut(self.attacker) {
                        combo.hits += 2;
                        combo.timer = 2.0;
                        info!("Combo: {}!", combo.hits);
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
        0
    }

    fn description(&self) -> &str {
        "Dodge"
    }

    fn system(self) -> ActionSystem {
        ActionSystem::new(move |mut query: Query<(&mut Position, &mut IFrames)>| {
            if let Ok((mut pos, mut iframes)) = query.get_mut(self.entity) {
                let dodge_distance = 3.0;
                pos.x += self.direction.0 * dodge_distance;
                pos.y += self.direction.1 * dodge_distance;
                iframes.0 = 0.3; // 0.3s of invincibility
                info!(
                    "Dodge! Position: ({:.1}, {:.1}), I-frames active!",
                    pos.x, pos.y
                );
            }
        })
    }
}

impl ActionTrait for SpecialAttackAction {
    fn actor(&self) -> Entity {
        self.attacker
    }

    fn cost(&self) -> i32 {
        0
    }

    fn description(&self) -> &str {
        "Special Attack"
    }

    fn system(self) -> ActionSystem {
        ActionSystem::new(
            move |mut params: ParamSet<(
                Query<&Position, With<Player>>,
                Query<(&Position, &mut Health), With<Enemy>>,
                Query<&mut ComboCounter>,
            )>| {
                // Get player position first (scope limits borrow)
                let (player_x, player_y) = {
                    let p0 = params.p0();
                    let Ok(pos) = p0.single() else {
                        return;
                    };
                    (pos.x, pos.y)
                };

                let aoe_range = 4.0;

                // Damage enemies (scope for p1 borrow)
                let hit_count = {
                    let mut hit_count = 0i32;
                    for (enemy_pos, mut health) in params.p1().iter_mut() {
                        let dx = enemy_pos.x - player_x;
                        let dy = enemy_pos.y - player_y;
                        let distance = (dx * dx + dy * dy).sqrt();

                        if distance <= aoe_range {
                            let damage = 25;
                            health.0 -= damage;
                            hit_count += 1;
                        }
                    }
                    hit_count
                };

                // Update combo (p2 access after p1 borrow dropped)
                if hit_count > 0 {
                    info!(
                        "SPECIAL ATTACK! Hit {} enemies for 25 damage each!",
                        hit_count
                    );

                    if let Ok(mut combo) = params.p2().get_mut(self.attacker) {
                        combo.hits += hit_count * 3;
                        combo.timer = 3.0;
                        info!("Combo: {}!", combo.hits);
                    }
                }
            },
        )
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(GenrePlugin(RealTimeGenre::default()))
        .add_plugins(GenrePlugin(
            bevy_quickstart_genre::action::ActionGenre::default(),
        ))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                // Chain all systems that access player components (ComboCounter, IFrames, cooldowns)
                // to avoid query conflicts
                (
                    player_input_system,
                    tick_cooldowns_system,
                    combo_decay_system,
                    iframes_decay_system,
                    enemy_ai_system,
                )
                    .chain(),
                check_game_state_system,
            ),
        )
        .run();
}

fn setup(mut commands: Commands) {
    info!("=== Action Real-Time Combat ===");
    info!("Press J: Light Attack (0.2s cooldown)");
    info!("Press K: Heavy Attack (0.8s cooldown)");
    info!("Press L: Special Attack (3.0s cooldown)");
    info!("Press WASD + Space: Dodge (0.5s cooldown)");
    info!("Press P: Pause/Unpause");
    info!("");

    // Initialize pause state
    commands.insert_resource(GamePaused(false));
    commands.insert_resource(TimeScale(1.0));

    // Spawn player
    let player = commands
        .spawn((
            Player,
            Team(1),
            Health(100),
            MaxHealth(100),
            Position { x: 0.0, y: 0.0 },
            Velocity { x: 0.0, y: 0.0 },
            ComboCounter {
                hits: 0,
                timer: 0.0,
            },
            IFrames(0.0),
            LightAttackCooldown(Cooldown::ready()),
            HeavyAttackCooldown(Cooldown::ready()),
            DodgeCooldown(Cooldown::ready()),
            SpecialCooldown(Cooldown::ready()),
        ))
        .id();

    // Spawn enemies in a circle around player
    for i in 0..4 {
        let angle = (i as f32) * std::f32::consts::PI * 0.5;
        let x = angle.cos() * 5.0;
        let y = angle.sin() * 5.0;

        commands.spawn((
            Enemy,
            Team(2),
            Health(50),
            MaxHealth(50),
            Position { x, y },
            Velocity { x: 0.0, y: 0.0 },
        ));
    }

    commands.insert_resource(PlayerEntity(player));

    info!("Player HP: 100 | 4 Enemies at HP: 50 each");
    info!("Build combos for increased damage!");
}

#[derive(Resource)]
struct PlayerEntity(Entity);

fn tick_cooldowns_system(
    time: Res<Time>,
    paused: Res<GamePaused>,
    time_scale: Res<TimeScale>,
    mut query: Query<(
        &mut LightAttackCooldown,
        &mut HeavyAttackCooldown,
        &mut DodgeCooldown,
        &mut SpecialCooldown,
    )>,
) {
    if paused.0 {
        return;
    }

    let dt = time.delta_secs() * time_scale.0;

    for (mut light, mut heavy, mut dodge, mut special) in query.iter_mut() {
        light.0.tick(dt);
        heavy.0.tick(dt);
        dodge.0.tick(dt);
        special.0.tick(dt);
    }
}

fn combo_decay_system(
    time: Res<Time>,
    paused: Res<GamePaused>,
    mut query: Query<&mut ComboCounter>,
) {
    if paused.0 {
        return;
    }

    for mut combo in query.iter_mut() {
        if combo.hits > 0 {
            combo.timer -= time.delta_secs();
            if combo.timer <= 0.0 {
                info!("Combo dropped! Final: {} hits", combo.hits);
                combo.hits = 0;
            }
        }
    }
}

fn iframes_decay_system(time: Res<Time>, paused: Res<GamePaused>, mut query: Query<&mut IFrames>) {
    if paused.0 {
        return;
    }

    for mut iframes in query.iter_mut() {
        if iframes.0 > 0.0 {
            iframes.0 -= time.delta_secs();
        }
    }
}

fn player_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    player_entity: Res<PlayerEntity>,
    mut action_queue: ResMut<ActionQueue>,
    mut paused: ResMut<GamePaused>,
    mut query: Query<
        (
            &mut LightAttackCooldown,
            &mut HeavyAttackCooldown,
            &mut DodgeCooldown,
            &mut SpecialCooldown,
            &ComboCounter,
        ),
        With<Player>,
    >,
) {
    // Pause toggle
    if keys.just_pressed(KeyCode::KeyP) {
        paused.0 = !paused.0;
        info!("Game {}", if paused.0 { "PAUSED" } else { "RESUMED" });
        return;
    }

    if paused.0 {
        return;
    }

    let Ok((mut light_cd, mut heavy_cd, mut dodge_cd, mut special_cd, combo)) = query.single_mut()
    else {
        return;
    };

    // Light Attack - J
    if keys.just_pressed(KeyCode::KeyJ) {
        if light_cd.0.is_ready() {
            action_queue.push(LightAttackAction {
                attacker: player_entity.0,
            });
            light_cd.0 = Cooldown::new(0.2);
        } else {
            info!("Light attack on cooldown: {:.1}s", light_cd.0.remaining());
        }
    }

    // Heavy Attack - K
    if keys.just_pressed(KeyCode::KeyK) {
        if heavy_cd.0.is_ready() {
            action_queue.push(HeavyAttackAction {
                attacker: player_entity.0,
            });
            heavy_cd.0 = Cooldown::new(0.8);
        } else {
            info!("Heavy attack on cooldown: {:.1}s", heavy_cd.0.remaining());
        }
    }

    // Special Attack - L
    if keys.just_pressed(KeyCode::KeyL) {
        if special_cd.0.is_ready() {
            action_queue.push(SpecialAttackAction {
                attacker: player_entity.0,
            });
            special_cd.0 = Cooldown::new(3.0);
        } else {
            info!(
                "Special attack on cooldown: {:.1}s",
                special_cd.0.remaining()
            );
        }
    }

    // Dodge - WASD + Space
    if keys.just_pressed(KeyCode::Space) && dodge_cd.0.is_ready() {
        let mut dir: (f32, f32) = (0.0, 0.0);

        if keys.pressed(KeyCode::KeyW) {
            dir.1 += 1.0;
        }
        if keys.pressed(KeyCode::KeyS) {
            dir.1 -= 1.0;
        }
        if keys.pressed(KeyCode::KeyA) {
            dir.0 -= 1.0;
        }
        if keys.pressed(KeyCode::KeyD) {
            dir.0 += 1.0;
        }

        // Normalize
        let len = (dir.0 * dir.0 + dir.1 * dir.1).sqrt();
        if len > 0.0 {
            dir.0 /= len;
            dir.1 /= len;
        } else {
            // Default dodge backward
            dir = (0.0, -1.0);
        }

        action_queue.push(DodgeAction {
            entity: player_entity.0,
            direction: dir,
        });
        dodge_cd.0 = Cooldown::new(0.5);
    }

    // Status display
    if keys.just_pressed(KeyCode::Tab) {
        info!(
            "Combo: {} | Light: {:.1}s | Heavy: {:.1}s | Special: {:.1}s | Dodge: {:.1}s",
            combo.hits,
            light_cd.0.remaining(),
            heavy_cd.0.remaining(),
            special_cd.0.remaining(),
            dodge_cd.0.remaining(),
        );
    }
}

fn enemy_ai_system(
    time: Res<Time>,
    paused: Res<GamePaused>,
    player_query: Query<(&Position, &IFrames, &Health), (With<Player>, Without<Enemy>)>,
    mut enemy_query: Query<&mut Position, (With<Enemy>, Without<Player>)>,
) {
    if paused.0 {
        return;
    }

    let Ok((player_pos, iframes, _player_health)) = player_query.single() else {
        return;
    };

    let dt = time.delta_secs();
    let enemy_speed = 1.5;
    let attack_range = 1.0;

    for mut enemy_pos in enemy_query.iter_mut() {
        // Move toward player
        let dx = player_pos.x - enemy_pos.x;
        let dy = player_pos.y - enemy_pos.y;
        let distance = (dx * dx + dy * dy).sqrt();

        if distance > attack_range {
            let nx = dx / distance;
            let ny = dy / distance;
            enemy_pos.x += nx * enemy_speed * dt;
            enemy_pos.y += ny * enemy_speed * dt;
        }
        // Enemy damage to player handled separately to avoid query conflicts
    }
}

fn check_game_state_system(
    player_query: Query<&Health, With<Player>>,
    enemy_query: Query<&Health, With<Enemy>>,
) {
    if let Ok(player_health) = player_query.single() {
        if player_health.0 <= 0 {
            info!("=== GAME OVER ===");
        }
    }

    let enemies_alive = enemy_query.iter().filter(|h| h.0 > 0).count();
    if enemies_alive == 0 {
        info!("=== VICTORY! All enemies defeated! ===");
    }
}
