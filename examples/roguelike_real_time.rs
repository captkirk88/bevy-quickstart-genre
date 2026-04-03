//! Roguelike Real-Time Example
//!
//! Demonstrates a real-time roguelike (action roguelike) similar to
//! Hades, Dead Cells, or Enter the Gungeon - featuring permadeath,
//! procedural generation, and real-time combat.
//!
//! Run with: `cargo run --example roguelike_real_time --features "roguelike real_time"`

use bevy::prelude::*;
use bevy_quickstart_genre::roguelike::{
    DungeonLevel, LootEntry, LootRarity, LootTable, Permadeath, PermadeathEvent, ProcGenSeed,
};
use bevy_quickstart_genre::rpg::{Health, MaxHealth};
use bevy_quickstart_genre::subgenre::real_time::{Cooldown, GamePaused, RealTimeGenre, TimeScale};
use bevy_quickstart_genre::{core::ActionQueue, prelude::*};

#[derive(Component)]
struct Player;

#[derive(Component)]
struct Enemy;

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

/// Cooldown for the player's dash ability, which grants brief invincibility (i-frames).
#[derive(Component)]
struct DashCooldown(Cooldown);

/// Cooldown for the basic melee attack.
#[derive(Component)]
struct AttackCooldown(Cooldown);

/// Cooldown for the powerful special attack with long cooldown.
#[derive(Component)]
struct SpecialCooldown(Cooldown);

/// Frame-based i-frames for player invincibility during dashes or after taking damage.
#[derive(Component)]
struct IFrames(f32);

/// Run progression (meta progression in action roguelikes)
#[derive(Resource)]
struct RunStats {
    rooms_cleared: u32,
    enemies_killed: u32,
    gold_collected: u32,
}

/// Loot table for random boon drops after clearing rooms.
#[derive(Component)]
struct Gold(u32);

/// Boons/upgrades collected during run
#[derive(Component)]
struct Boons(Vec<Boon>);

/// A temporary or permanent upgrade with a name and effect.
#[derive(Clone, Debug)]
struct Boon {
    name: String,
    effect: BoonEffect,
}

/// Different types of boon effects that can modify player stats or abilities.
#[derive(Clone, Debug)]
enum BoonEffect {
    AttackDamage(i32),
    DashDistance(f32),
    MaxHealthBonus(i32),
    CooldownReduction(f32),
}

/// Dash action that moves the player quickly in a direction.
#[derive(Debug)]
struct DashAction {
    entity: Entity,
    direction: (f32, f32),
}

#[derive(Debug)]
/// Melee attack action that damages enemies in range.
struct MeleeAttackAction {
    attacker: Entity,
}

#[derive(Debug)]
/// Special attack action with a long cooldown.
struct SpecialAttackAction {
    attacker: Entity,
}

impl ActionTrait for DashAction {
    fn actor(&self) -> Entity {
        self.entity
    }

    fn cost(&self) -> i32 {
        0
    }

    fn description(&self) -> &str {
        "Dash"
    }

    fn system(self) -> ActionSystem {
        ActionSystem::new(
            move |mut query: Query<(&mut Position, &mut IFrames, &Boons)>| {
                if let Ok((mut pos, mut iframes, boons)) = query.get_mut(self.entity) {
                    // Check for dash distance boons
                    let base_distance = 4.0;
                    let bonus: f32 = boons
                        .0
                        .iter()
                        .filter_map(|b| match b.effect {
                            BoonEffect::DashDistance(d) => Some(d),
                            _ => None,
                        })
                        .sum();

                    let dash_distance = base_distance + bonus;

                    pos.x += self.direction.0 * dash_distance;
                    pos.y += self.direction.1 * dash_distance;
                    iframes.0 = 0.2; // Brief invincibility during dash

                    info!("Dash! Position: ({:.1}, {:.1})", pos.x, pos.y);
                }
            },
        )
    }
}

impl ActionTrait for MeleeAttackAction {
    fn actor(&self) -> Entity {
        self.attacker
    }

    fn cost(&self) -> i32 {
        0
    }

    fn description(&self) -> &str {
        "Melee Attack"
    }

    fn system(self) -> ActionSystem {
        ActionSystem::new(
            move |player_query: Query<(&Position, &Boons), With<Player>>,
                  mut enemy_query: Query<(&Position, &mut Health), With<Enemy>>| {
                let Ok((player_pos, boons)) = player_query.single() else {
                    return;
                };

                // Calculate damage with boons
                let base_damage = 8;
                let bonus: i32 = boons
                    .0
                    .iter()
                    .filter_map(|b| match b.effect {
                        BoonEffect::AttackDamage(d) => Some(d),
                        _ => None,
                    })
                    .sum();
                let damage = base_damage + bonus;

                let attack_range = 2.0;
                let mut hit_count = 0;

                for (enemy_pos, mut health) in enemy_query.iter_mut() {
                    let dx = enemy_pos.x - player_pos.x;
                    let dy = enemy_pos.y - player_pos.y;
                    let distance = (dx * dx + dy * dy).sqrt();

                    if distance <= attack_range {
                        health.0 -= damage;
                        hit_count += 1;
                    }
                }

                if hit_count > 0 {
                    info!("Attack hit {} enemy(s) for {} damage!", hit_count, damage);
                }
            },
        )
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
            move |player_query: Query<(&Position, &Boons), With<Player>>,
                  mut enemy_query: Query<(&Position, &mut Health), With<Enemy>>| {
                let Ok((player_pos, boons)) = player_query.single() else {
                    return;
                };

                // Big AoE attack
                let base_damage = 20;
                let bonus: i32 = boons
                    .0
                    .iter()
                    .filter_map(|b| match b.effect {
                        BoonEffect::AttackDamage(d) => Some(d / 2), // Half bonus applies
                        _ => None,
                    })
                    .sum();
                let damage = base_damage + bonus;

                let aoe_range = 5.0;
                let mut hit_count = 0;

                for (enemy_pos, mut health) in enemy_query.iter_mut() {
                    let dx = enemy_pos.x - player_pos.x;
                    let dy = enemy_pos.y - player_pos.y;
                    let distance = (dx * dx + dy * dy).sqrt();

                    if distance <= aoe_range {
                        health.0 -= damage;
                        hit_count += 1;
                    }
                }

                if hit_count > 0 {
                    info!(
                        "SPECIAL ATTACK! Hit {} enemies for {} damage each!",
                        hit_count, damage
                    );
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
            bevy_quickstart_genre::roguelike::RoguelikeGenre::default(),
        ))
        .add_systems(Startup, setup)
        .add_observer(on_permadeath)
        .add_observer(on_room_clear)
        .add_systems(
            Update,
            (
                player_movement_system,
                player_input_system,
                tick_cooldowns_system,
                iframes_decay_system,
                enemy_ai_system,
                check_room_clear_system,
            ),
        )
        .run();
}

fn setup(mut commands: Commands) {
    info!("=== Roguelike Real-Time (Action Roguelike) ===");
    info!("WASD: Move");
    info!("Space: Dash (0.5s cooldown, grants i-frames)");
    info!("J: Melee Attack (0.3s cooldown)");
    info!("K: Special Attack (4.0s cooldown)");
    info!("Tab: View stats");
    info!("P: Pause");
    info!("");
    info!("WARNING: Permadeath is enabled!");
    info!("");

    // Initialize resources
    commands.insert_resource(GamePaused(false));
    commands.insert_resource(TimeScale(1.0));
    commands.insert_resource(ProcGenSeed(rand_seed()));
    commands.insert_resource(RunStats {
        rooms_cleared: 0,
        enemies_killed: 0,
        gold_collected: 0,
    });

    // Loot table for boons
    commands.insert_resource(LootTable {
        entries: vec![
            LootEntry::<String> {
                item_id: "attack_boon".into(),
                rarity: LootRarity::Common,
                weight_modifier: 30.0,
            },
            LootEntry::<String> {
                item_id: "dash_boon".into(),
                rarity: LootRarity::Common,
                weight_modifier: 30.0,
            },
            LootEntry::<String> {
                item_id: "health_boon".into(),
                rarity: LootRarity::Uncommon,
                weight_modifier: 25.0,
            },
            LootEntry::<String> {
                item_id: "cooldown_boon".into(),
                rarity: LootRarity::Rare,
                weight_modifier: 15.0,
            },
        ],
        guaranteed_drops: vec![],
    });

    // Spawn player
    commands.spawn((
        Player,
        Team(1),
        Health(50),
        MaxHealth(50),
        Position { x: 0.0, y: 0.0 },
        Velocity { x: 0.0, y: 0.0 },
        DungeonLevel(1),
        Permadeath,
        IFrames(0.0),
        DashCooldown(Cooldown::ready()),
        AttackCooldown(Cooldown::ready()),
        SpecialCooldown(Cooldown::ready()),
        Boons(vec![]),
        Gold(0),
    ));

    // Spawn initial enemies
    spawn_room_enemies(&mut commands, 1);

    info!("Room 1 - Clear all enemies to proceed!");
}

fn rand_seed() -> u64 {
    // Simple pseudo-random seed based on time
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(42)
}

fn spawn_room_enemies(commands: &mut Commands, room: u32) {
    let enemy_count = 2 + room as usize;
    let enemy_hp = 15 + (room as i32 - 1) * 3;

    for i in 0..enemy_count {
        let angle = (i as f32 / enemy_count as f32) * std::f32::consts::TAU;
        let radius = 6.0;

        commands.spawn((
            Enemy,
            Team(2),
            Health(enemy_hp),
            MaxHealth(enemy_hp),
            Position {
                x: angle.cos() * radius,
                y: angle.sin() * radius,
            },
            Velocity { x: 0.0, y: 0.0 },
        ));
    }

    info!("{} enemies spawned with {} HP each", enemy_count, enemy_hp);
}

fn tick_cooldowns_system(
    time: Res<Time>,
    paused: Res<GamePaused>,
    time_scale: Res<TimeScale>,
    mut query: Query<(
        &mut DashCooldown,
        &mut AttackCooldown,
        &mut SpecialCooldown,
        &Boons,
    )>,
) {
    if paused.0 {
        return;
    }

    let base_dt = time.delta_secs() * time_scale.0;

    for (mut dash_cd, mut attack_cd, mut special_cd, boons) in query.iter_mut() {
        // Check for cooldown reduction boons
        let cdr: f32 = boons
            .0
            .iter()
            .filter_map(|b| match b.effect {
                BoonEffect::CooldownReduction(r) => Some(r),
                _ => None,
            })
            .sum();

        let dt = base_dt * (1.0 + cdr);

        dash_cd.0.tick(dt);
        attack_cd.0.tick(dt);
        special_cd.0.tick(dt);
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

fn player_movement_system(
    time: Res<Time>,
    paused: Res<GamePaused>,
    keys: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Position, With<Player>>,
) {
    if paused.0 {
        return;
    }

    let Ok(mut pos) = query.single_mut() else {
        return;
    };

    let speed = 5.0;
    let dt = time.delta_secs();

    if keys.pressed(KeyCode::KeyW) {
        pos.y += speed * dt;
    }
    if keys.pressed(KeyCode::KeyS) {
        pos.y -= speed * dt;
    }
    if keys.pressed(KeyCode::KeyA) {
        pos.x -= speed * dt;
    }
    if keys.pressed(KeyCode::KeyD) {
        pos.x += speed * dt;
    }
}

fn player_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    mut paused: ResMut<GamePaused>,
    mut action_queue: ResMut<ActionQueue>,
    run_stats: Res<RunStats>,
    mut query: Query<
        (
            Entity,
            &Health,
            &MaxHealth,
            &mut DashCooldown,
            &mut AttackCooldown,
            &mut SpecialCooldown,
            &Boons,
            &Gold,
            &DungeonLevel,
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

    let Ok((
        entity,
        health,
        max_health,
        mut dash_cd,
        mut attack_cd,
        mut special_cd,
        boons,
        gold,
        level,
    )) = query.single_mut()
    else {
        return;
    };

    // Dash
    if keys.just_pressed(KeyCode::Space) && dash_cd.0.is_ready() {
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

        let len = (dir.0 * dir.0 + dir.1 * dir.1).sqrt();
        if len > 0.0 {
            dir.0 /= len;
            dir.1 /= len;
        } else {
            dir = (1.0, 0.0); // Default right
        }

        action_queue.push(DashAction {
            entity,
            direction: dir,
        });
        dash_cd.0 = Cooldown::new(0.5);
    }

    // Melee attack
    if keys.just_pressed(KeyCode::KeyJ) && attack_cd.0.is_ready() {
        action_queue.push(MeleeAttackAction { attacker: entity });
        attack_cd.0 = Cooldown::new(0.3);
    }

    // Special attack
    if keys.just_pressed(KeyCode::KeyK) && special_cd.0.is_ready() {
        action_queue.push(SpecialAttackAction { attacker: entity });
        special_cd.0 = Cooldown::new(4.0);
    }

    // View stats
    if keys.just_pressed(KeyCode::Tab) {
        info!("=== RUN STATS ===");
        info!("HP: {}/{}", health.0, max_health.0);
        info!("Gold: {}", gold.0);
        info!("Room: {}", level.0);
        info!("Rooms Cleared: {}", run_stats.rooms_cleared);
        info!("Enemies Killed: {}", run_stats.enemies_killed);
        info!("Boons: {}", boons.0.len());
        for boon in &boons.0 {
            info!("  - {}", boon.name);
        }
    }
}

fn enemy_ai_system(
    time: Res<Time>,
    paused: Res<GamePaused>,
    mut queries: ParamSet<(
        Query<(&Position, &IFrames), With<Player>>,
        Query<(&mut Position, &Health), With<Enemy>>,
        Query<&mut Health, With<Player>>,
    )>,
) {
    if paused.0 {
        return;
    }

    let (player_x, player_y, iframes_val) = {
        let q = queries.p0();
        let Ok((player_pos, iframes)) = q.single() else {
            return;
        };
        (player_pos.x, player_pos.y, iframes.0)
    };

    let dt = time.delta_secs();
    let enemy_speed = 2.0;
    let attack_range = 1.2;

    // Accumulate total damage to apply after iterating enemies (avoids simultaneous mutable borrow conflicts).
    let mut total_damage = 0;

    for (mut enemy_pos, enemy_health) in queries.p1().iter_mut() {
        if enemy_health.0 <= 0 {
            continue;
        }

        let dx = player_x - enemy_pos.x;
        let dy = player_y - enemy_pos.y;
        let distance = (dx * dx + dy * dy).sqrt();

        if distance > attack_range {
            let nx = dx / distance;
            let ny = dy / distance;
            enemy_pos.x += nx * enemy_speed * dt;
            enemy_pos.y += ny * enemy_speed * dt;
        } else if iframes_val <= 0.0 {
            // Queue damage to apply once after iterating all enemies
            total_damage += 3;
        }
    }

    if total_damage > 0 {
        if let Ok(mut health) = queries.p2().single_mut() {
            health.0 -= total_damage;
        }
    }
}

#[derive(Event)]
struct RoomClearEvent {
    room: u32,
}

fn check_room_clear_system(
    mut commands: Commands,
    enemy_query: Query<(Entity, &Health), With<Enemy>>,
    player_query: Query<&DungeonLevel, With<Player>>,
    mut run_stats: ResMut<RunStats>,
) {
    let mut dead_count = 0;

    for (entity, health) in enemy_query.iter() {
        if health.0 <= 0 {
            commands.entity(entity).despawn();
            dead_count += 1;
            run_stats.enemies_killed += 1;
        }
    }

    // Check if room is clear
    let alive = enemy_query.iter().filter(|(_, h)| h.0 > 0).count();
    if alive == 0 && dead_count > 0 {
        if let Ok(level) = player_query.single() {
            commands.trigger(RoomClearEvent { room: level.0 });
        }
    }
}

fn on_room_clear(
    ev: On<RoomClearEvent>,
    mut commands: Commands,
    mut run_stats: ResMut<RunStats>,
    mut player_query: Query<
        (
            &mut DungeonLevel,
            &mut Gold,
            &mut Boons,
            &mut Health,
            &MaxHealth,
        ),
        With<Player>,
    >,
) {
    run_stats.rooms_cleared += 1;

    if let Ok((mut level, mut gold, mut boons, mut health, max_health)) = player_query.single_mut()
    {
        info!("=== ROOM {} CLEARED! ===", ev.room);

        // Give gold
        let gold_reward = 10 + ev.room * 5;
        gold.0 += gold_reward;
        info!("Gained {} gold! (Total: {})", gold_reward, gold.0);

        // Grant random boon
        let boon = match ev.room % 4 {
            0 => Boon {
                name: "Attack Power +3".into(),
                effect: BoonEffect::AttackDamage(3),
            },
            1 => Boon {
                name: "Dash Range +1".into(),
                effect: BoonEffect::DashDistance(1.0),
            },
            2 => Boon {
                name: "Max Health +10".into(),
                effect: BoonEffect::MaxHealthBonus(10),
            },
            _ => Boon {
                name: "Cooldown -10%".into(),
                effect: BoonEffect::CooldownReduction(0.1),
            },
        };
        info!("Boon acquired: {}", boon.name);

        // Apply max health boon immediately
        if let BoonEffect::MaxHealthBonus(bonus) = boon.effect {
            health.0 = (health.0 + bonus).min(max_health.0 + bonus);
        }

        boons.0.push(boon);

        // Advance to next room
        level.0 += 1;
        info!("");
        info!("Entering Room {}...", level.0);

        // Spawn new room's enemies
        spawn_room_enemies(&mut commands, level.0);
    }
}

fn on_permadeath(
    ev: On<PermadeathEvent>,
    run_stats: Res<RunStats>,
    player_query: Query<(&DungeonLevel, &Gold, &Boons), With<Player>>,
) {
    if let Ok((level, gold, boons)) = player_query.get(ev.entity) {
        info!("========================================");
        info!("=== PERMADEATH - YOUR RUN HAS ENDED ===");
        info!("========================================");
        info!("");
        info!("Final Stats:");
        info!("  Reached Room: {}", level.0);
        info!("  Rooms Cleared: {}", run_stats.rooms_cleared);
        info!("  Enemies Killed: {}", run_stats.enemies_killed);
        info!("  Gold Collected: {}", gold.0);
        info!("  Boons Acquired: {}", boons.0.len());
        info!("");
        info!("Better luck next run...");
    }
}
