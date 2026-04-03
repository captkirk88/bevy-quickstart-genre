//! Roguelike Turn-Based Example
//!
//! Demonstrates a classic roguelike with permadeath, dungeon levels,
//! procedural generation seeds, and loot tables.
//!
//! Run with: `cargo run --example roguelike_turn_based --features "roguelike turn_based"`

use bevy::prelude::*;
use bevy_quickstart_genre::roguelike::{
    DungeonLevel, LootEntry, LootRarity, LootTable, Permadeath, PermadeathEvent, ProcGenSeed,
};
use bevy_quickstart_genre::subgenre::turn_based::{
    ActiveTurn, TurnEndEvent, TurnManager, TurnStartEvent,
};
use bevy_quickstart_genre::{core::ActionQueue, prelude::*};

#[derive(Component)]
struct Player;

#[derive(Component)]
struct Monster;

#[derive(Component)]
struct Attack(i32);

#[derive(Component)]
struct Defense(i32);

#[derive(Component)]
struct Position {
    x: i32,
    y: i32,
}

#[derive(Component)]
struct Inventory(Vec<Item>);

#[derive(Clone, Debug)]
struct Item {
    name: String,
    rarity: LootRarity,
    effect: ItemEffect,
}

#[derive(Clone, Debug)]
enum ItemEffect {
    Heal(i32),
    AttackBoost(i32),
    DefenseBoost(i32),
}

// Actions
#[derive(Debug)]
struct MoveAction {
    entity: Entity,
    direction: (i32, i32),
}

#[derive(Debug)]
struct AttackAction {
    attacker: Entity,
    target: Entity,
}

#[derive(Debug)]
struct UseItemAction {
    entity: Entity,
    item_index: usize,
}

#[derive(Debug)]
struct DescendStairsAction {
    entity: Entity,
}

impl ActionTrait for MoveAction {
    fn actor(&self) -> Entity {
        self.entity
    }

    fn cost(&self) -> i32 {
        1
    }

    fn description(&self) -> &str {
        "Move"
    }

    fn system(self) -> ActionSystem {
        ActionSystem::new(move |mut query: Query<&mut Position>| {
            if let Ok(mut pos) = query.get_mut(self.entity) {
                pos.x += self.direction.0;
                pos.y += self.direction.1;
                info!("Moved to ({}, {})", pos.x, pos.y);
            }
        })
    }
}

impl ActionTrait for AttackAction {
    fn actor(&self) -> Entity {
        self.attacker
    }

    fn cost(&self) -> i32 {
        1
    }

    fn description(&self) -> &str {
        "Attack"
    }

    fn system(self) -> ActionSystem {
        ActionSystem::new(
            move |attacker_query: Query<&Attack>,
                  mut target_query: Query<(&mut Health, &Defense)>| {
                if let Ok(atk) = attacker_query.get(self.attacker) {
                    if let Ok((mut health, def)) = target_query.get_mut(self.target) {
                        let damage = (atk.0 - def.0).max(1);
                        health.0 -= damage;
                        info!(
                            "Attack dealt {} damage! (ATK {} vs DEF {})",
                            damage, atk.0, def.0
                        );
                    }
                }
            },
        )
    }
}

impl ActionTrait for UseItemAction {
    fn actor(&self) -> Entity {
        self.entity
    }

    fn cost(&self) -> i32 {
        1
    }

    fn description(&self) -> &str {
        "Use Item"
    }

    fn system(self) -> ActionSystem {
        ActionSystem::new(
            move |mut query: Query<(
                &mut Health,
                &MaxHealth,
                &mut Attack,
                &mut Defense,
                &mut Inventory,
            )>| {
                if let Ok((mut health, max_health, mut attack, mut defense, mut inventory)) =
                    query.get_mut(self.entity)
                {
                    if self.item_index < inventory.0.len() {
                        let item = inventory.0.remove(self.item_index);
                        match item.effect {
                            ItemEffect::Heal(amount) => {
                                let old_health = health.0;
                                health.0 = (health.0 + amount).min(max_health.0);
                                info!(
                                    "Used {}! Healed {} HP ({} -> {})",
                                    item.name,
                                    health.0 - old_health,
                                    old_health,
                                    health.0
                                );
                            }
                            ItemEffect::AttackBoost(amount) => {
                                attack.0 += amount;
                                info!("Used {}! Attack +{} (now {})", item.name, amount, attack.0);
                            }
                            ItemEffect::DefenseBoost(amount) => {
                                defense.0 += amount;
                                info!(
                                    "Used {}! Defense +{} (now {})",
                                    item.name, amount, defense.0
                                );
                            }
                        }
                    }
                }
            },
        )
    }
}

impl ActionTrait for DescendStairsAction {
    fn actor(&self) -> Entity {
        self.entity
    }

    fn cost(&self) -> i32 {
        0
    }

    fn description(&self) -> &str {
        "Descend Stairs"
    }

    fn system(self) -> ActionSystem {
        ActionSystem::new(
            move |mut query: Query<&mut DungeonLevel>, mut commands: Commands| {
                if let Ok(mut level) = query.get_mut(self.entity) {
                    level.0 += 1;
                    info!("=== DESCENDED TO DUNGEON LEVEL {} ===", level.0);

                    // In a real game, regenerate the dungeon here
                    commands.trigger(DungeonRegenerateEvent { level: level.0 });
                }
            },
        )
    }
}

#[derive(Event)]
struct DungeonRegenerateEvent {
    level: u32,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(GenrePlugin(TurnManager::default()))
        .add_plugins(GenrePlugin(
            bevy_quickstart_genre::roguelike::RoguelikeGenre::default(),
        ))
        .add_systems(Startup, setup)
        .add_observer(on_turn_start)
        .add_observer(on_turn_end)
        .add_observer(on_permadeath)
        .add_observer(on_dungeon_regenerate)
        .add_observer(monster_ai_system)
        .add_systems(Update, player_input_system)
        .add_systems(Update, check_monsters_system)
        .run();
}

fn setup(mut commands: Commands) {
    info!("=== Roguelike Turn-Based ===");
    info!("WASD: Move");
    info!("1-4: Use inventory item");
    info!(">: Descend stairs");
    info!("I: View inventory");
    info!("T: View stats");
    info!("E: End turn");
    info!("");
    info!("WARNING: Permadeath is enabled!");
    info!("");

    // Create procedural generation seed
    let seed = ProcGenSeed(42);
    commands.insert_resource(seed);

    // Create loot table
    let loot_table = LootTable {
        entries: vec![
            LootEntry::<String> {
                item_id: "health_potion".into(),
                rarity: LootRarity::Common,
                weight_modifier: 40.0,
            },
            LootEntry::<String> {
                item_id: "attack_scroll".into(),
                rarity: LootRarity::Uncommon,
                weight_modifier: 25.0,
            },
            LootEntry::<String> {
                item_id: "defense_rune".into(),
                rarity: LootRarity::Uncommon,
                weight_modifier: 25.0,
            },
            LootEntry::<String> {
                item_id: "legendary_elixir".into(),
                rarity: LootRarity::Legendary,
                weight_modifier: 10.0,
            },
        ],
        guaranteed_drops: vec![],
    };
    commands.insert_resource(loot_table);

    // Spawn player with starting items
    let player = commands
        .spawn((
            Player,
            Team(1),
            Health(30),
            MaxHealth(30),
            Attack(5),
            Defense(2),
            Position { x: 0, y: 0 },
            Initiative(10.0),
            ActionPoints(1),
            DungeonLevel(1),
            Permadeath,
            Inventory(vec![
                Item {
                    name: "Health Potion".into(),
                    rarity: LootRarity::Common,
                    effect: ItemEffect::Heal(10),
                },
                Item {
                    name: "Health Potion".into(),
                    rarity: LootRarity::Common,
                    effect: ItemEffect::Heal(10),
                },
            ]),
        ))
        .id();

    // Spawn a monster
    let monster = commands
        .spawn((
            Monster,
            Team(2),
            Health(15),
            MaxHealth(15),
            Attack(4),
            Defense(1),
            Position { x: 2, y: 0 },
            Initiative(8.0),
            ActionPoints(1),
        ))
        .id();

    commands.insert_resource(GameEntities {
        player,
        monster: Some(monster),
    });

    info!("Player: HP 30, ATK 5, DEF 2");
    info!("Monster: HP 15, ATK 4, DEF 1");
    info!("Dungeon Level: 1");
}

#[derive(Resource)]
struct GameEntities {
    player: Entity,
    monster: Option<Entity>,
}

fn on_turn_start(ev: On<TurnStartEvent>, query: Query<&Team>) {
    if let Ok(team) = query.get(ev.entity) {
        let side = if team.0 == 1 { "Player" } else { "Monster" };
        info!("--- {}'s turn {} ---", side, ev.turn);
    }
}

fn monster_ai_system(
    ev: On<TurnStartEvent>,
    monster_query: Query<&Monster>,
    entities: Res<GameEntities>,
    mut action_queue: ResMut<ActionQueue>,
) {
    // Simple monster that attacks the player when it is its turn.
    if monster_query.get(ev.entity).is_ok() {
        action_queue.push(AttackAction {
            attacker: ev.entity,
            target: entities.player,
        });
    }
}

fn on_turn_end(_ev: On<TurnEndEvent>) {
    // Actions consume entire turn in roguelikes
}

fn on_permadeath(ev: On<PermadeathEvent>, query: Query<&DungeonLevel>) {
    if let Ok(level) = query.get(ev.entity) {
        info!("=================================================");
        info!("=== PERMADEATH! You died on dungeon level {} ===", level.0);
        info!("=== Your adventure ends here...              ===");
        info!("=================================================");
    }
}

fn on_dungeon_regenerate(
    ev: On<DungeonRegenerateEvent>,
    seed: Res<ProcGenSeed>,
    mut commands: Commands,
    mut entities: ResMut<GameEntities>,
) {
    info!(
        "Generating dungeon level {} with seed {}...",
        ev.level, seed.0
    );

    // Spawn new monster for this level (scaled by depth)
    let monster_hp = 15 + (ev.level as i32 - 1) * 5;
    let monster_atk = 4 + (ev.level as i32 - 1) * 2;
    let monster_def = 1 + (ev.level as i32 - 1);

    let monster = commands
        .spawn((
            Monster,
            Team(2),
            Health(monster_hp),
            MaxHealth(monster_hp),
            Attack(monster_atk),
            Defense(monster_def),
            Position { x: 3, y: 0 },
            Initiative(8.0),
            ActionPoints(1),
        ))
        .id();

    entities.monster = Some(monster);

    info!(
        "A monster appears! HP: {}, ATK: {}, DEF: {}",
        monster_hp, monster_atk, monster_def
    );
}

fn player_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    entities: Res<GameEntities>,
    active_turn: Res<ActiveTurn>,
    mut action_queue: ResMut<ActionQueue>,
    mut player_query: Query<
        (
            &Health,
            &MaxHealth,
            &Attack,
            &Defense,
            &mut ActionPoints,
            &Inventory,
            &DungeonLevel,
        ),
        With<Player>,
    >,
    commands: Commands,
) {
    if active_turn.0 != Some(entities.player) {
        // Only allow player input during the player's active turn.
        return;
    }

    let Ok((health, max_health, attack, defense, mut ap, inventory, level)) =
        player_query.single_mut()
    else {
        return;
    };

    // Movement
    let mut move_dir = None;
    if keys.just_pressed(KeyCode::KeyW) {
        move_dir = Some((0, 1));
    }
    if keys.just_pressed(KeyCode::KeyS) {
        move_dir = Some((0, -1));
    }
    if keys.just_pressed(KeyCode::KeyA) {
        move_dir = Some((-1, 0));
    }
    if keys.just_pressed(KeyCode::KeyD) {
        move_dir = Some((1, 0));
    }

    if let Some(dir) = move_dir {
        // Check if moving into monster = attack
        if let Some(monster) = entities.monster {
            action_queue.push(AttackAction {
                attacker: entities.player,
                target: monster,
            });
        } else {
            action_queue.push(MoveAction {
                entity: entities.player,
                direction: dir,
            });
        }
    }

    // Use item (1-4)
    if keys.just_pressed(KeyCode::Digit1) && !inventory.0.is_empty() {
        action_queue.push(UseItemAction {
            entity: entities.player,
            item_index: 0,
        });
    }
    if keys.just_pressed(KeyCode::Digit2) && inventory.0.len() > 1 {
        action_queue.push(UseItemAction {
            entity: entities.player,
            item_index: 1,
        });
    }
    if keys.just_pressed(KeyCode::Digit3) && inventory.0.len() > 2 {
        action_queue.push(UseItemAction {
            entity: entities.player,
            item_index: 2,
        });
    }
    if keys.just_pressed(KeyCode::Digit4) && inventory.0.len() > 3 {
        action_queue.push(UseItemAction {
            entity: entities.player,
            item_index: 3,
        });
    }

    // Descend stairs
    if keys.just_pressed(KeyCode::Period) && keys.pressed(KeyCode::ShiftLeft) {
        if entities.monster.is_none() {
            action_queue.push(DescendStairsAction {
                entity: entities.player,
            });
        } else {
            info!("Cannot descend - monster still alive!");
        }
    }

    // View inventory
    if keys.just_pressed(KeyCode::KeyI) {
        info!("=== INVENTORY ===");
        for (i, item) in inventory.0.iter().enumerate() {
            info!("[{}] {} ({:?})", i + 1, item.name, item.rarity);
        }
        if inventory.0.is_empty() {
            info!("(empty)");
        }
    }

    // End turn early
    if keys.just_pressed(KeyCode::KeyE) {
        ap.0 = 0;
        info!("Turn ended.");
    }

    // View stats
    if keys.just_pressed(KeyCode::KeyT) {
        info!("=== STATS ===");
        info!("HP: {}/{}", health.0, max_health.0);
        info!("ATK: {}", attack.0);
        info!("DEF: {}", defense.0);
        info!("Dungeon Level: {}", level.0);
    }
}

fn check_monsters_system(
    mut commands: Commands,
    monster_query: Query<(Entity, &Health), With<Monster>>,
    mut entities: ResMut<GameEntities>,
    player_query: Query<(&Health, &DungeonLevel), With<Player>>,
    loot_table: Res<LootTable>,
    seed: Res<ProcGenSeed>,
    mut player_inventory: Query<&mut Inventory, With<Player>>,
) {
    // Check if monster died
    for (entity, health) in monster_query.iter() {
        if health.0 <= 0 {
            info!("Monster defeated!");
            commands.entity(entity).despawn();
            entities.monster = None;

            // Drop loot
            if let (Ok(mut inventory), Ok((_, level))) =
                (player_inventory.single_mut(), player_query.single())
            {
                // Drop 1-2 items, keeping it simple but still interesting.
                let drop_count = 1 + ((seed.0.wrapping_add(level.0 as u64) % 2) as usize);
                let loot =
                    loot_table.pick_multiple(seed.0.wrapping_add(level.0 as u64), drop_count);

                for item_id in loot {
                    let item = match item_id.as_str() {
                        "health_potion" => Item {
                            name: "Health Potion".into(),
                            rarity: LootRarity::Common,
                            effect: ItemEffect::Heal(10),
                        },
                        "attack_scroll" => Item {
                            name: "Attack Scroll".into(),
                            rarity: LootRarity::Uncommon,
                            effect: ItemEffect::AttackBoost(2),
                        },
                        "defense_rune" => Item {
                            name: "Defense Rune".into(),
                            rarity: LootRarity::Uncommon,
                            effect: ItemEffect::DefenseBoost(2),
                        },
                        "legendary_elixir" => Item {
                            name: "Legendary Elixir".into(),
                            rarity: LootRarity::Legendary,
                            effect: ItemEffect::AttackBoost(5),
                        },
                        other => Item {
                            name: other.to_string(),
                            rarity: LootRarity::Common,
                            effect: ItemEffect::Heal(5),
                        },
                    };

                    inventory.0.push(item.clone());
                    info!("Loot dropped: {}!", item.name);
                }
            }

            info!("Stairs revealed. Press Shift+> to descend.");
        }
    }
}
