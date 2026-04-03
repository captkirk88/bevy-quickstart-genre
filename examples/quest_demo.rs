use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy_quickstart_genre::prelude::*;
use std::collections::HashMap;

// Components for our game
#[derive(Component)]
struct Player {
    name: String,
}

#[derive(Component, Default)]
struct Inventory {
    gold: u32,
    items: Vec<String>,
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_plugins(bevy::asset::AssetPlugin::default());
    app.add_plugins(LogPlugin::default()); // Added to see the outputs
    app.add_plugins(GenrePlugin(QuestGenre));

    app.add_systems(Startup, setup);

    // Simulate some frames to process the events
    for _ in 0..5 {
        app.update();
    }
}

// ----------------------------------------------------------------------------
// Quest Setup
// ----------------------------------------------------------------------------
fn setup(
    mut commands: Commands,
    mut quest_registry: ResMut<QuestCheckerRegistry>,
    mut reward_registry: ResMut<RewardRegistry>,
    mut quests: ResMut<Assets<QuestAsset>>,
    mut quest_state: ResMut<QuestState>,
) {
    // 1. Spawn a Completer (Player) with an Inventory
    commands.spawn((
        Player {
            name: "Hero".into(),
        },
        Inventory {
            gold: 0,
            items: vec![],
        },
    ));

    // 2. Register a quest checker that is always true
    quest_registry.register_system("always_true", |_: In<QuestCheckContext>| true);

    // 3. Register Rewards (check and give systems)
    reward_registry.register("give_gold", check_can_receive_gold, give_gold_reward);

    reward_registry.register("give_item", check_can_receive_item, give_item_reward);

    reward_registry.register(
        "quiet_log",
        |_: In<RewardContext>| true, // always valid check
        quiet_log_reward,
    );

    // 4. Create a dummy quest
    let quest = QuestAsset {
        id: "first_adventure".to_string(),
        title: "The First Adventure".to_string(),
        summary: "Do a thing".to_string(),
        tags: vec![],
        metadata: HashMap::new(),
        prerequisites: vec![],
        objectives: vec![QuestObjectiveAsset {
            id: "obj1".to_string(),
            title: "Walk forward".to_string(),
            description: "Just move".to_string(),
            // Marking as non-optional means its completion is required to finish the quest.
            optional: false,
            checker: "always_true".to_string(),
            config: serde_json::json!({}),
        }],
        rewards: vec![
            QuestReward {
                kind: "give_gold".to_string(),
                payload: serde_json::json!({ "amount": 100 }),
            },
            QuestReward {
                kind: "give_item".to_string(),
                payload: serde_json::json!({ "item_id": "magic_sword" }),
            },
            // Quiet reward that just performs a background task without visual notification
            QuestReward {
                kind: "quiet_log".to_string(),
                payload: serde_json::json!({ "message": "Secret achievement unlocked!" }),
            },
        ],
    };

    quests.add(quest);

    // Make quest available and active
    quest_state.set_available("first_adventure");
    quest_state.activate("first_adventure");

    info!("Setup complete: Player spawned and quest initialized.");
}

// ----------------------------------------------------------------------------
// Concrete Reward Systems
// ----------------------------------------------------------------------------

fn check_can_receive_gold(
    _: In<RewardContext>,
    inventory_q: Query<&Inventory, With<Player>>,
) -> bool {
    // Check if player has inventory at all
    inventory_q.iter().next().is_some()
}

fn give_gold_reward(
    In(ctx): In<RewardContext>,
    mut inventory_q: Query<&mut Inventory, With<Player>>,
) {
    let Some(mut inventory) = inventory_q.iter_mut().next() else {
        return;
    };
    if let Some(amount) = ctx.payload.get("amount").and_then(|v| v.as_u64()) {
        inventory.gold += amount as u32;
        info!(
            "Quest '{}' rewarded {} gold! Total gold: {}",
            ctx.quest_id, amount, inventory.gold
        );
    }
}

fn check_can_receive_item(
    _: In<RewardContext>,
    inventory_q: Query<&Inventory, With<Player>>,
) -> bool {
    let Some(inventory) = inventory_q.iter().next() else {
        return false;
    };
    // Simulated check: Only accept new items if inventory has fewer than 10 slots used
    inventory.items.len() < 10
}

fn give_item_reward(
    In(ctx): In<RewardContext>,
    mut inventory_q: Query<&mut Inventory, With<Player>>,
) {
    let Some(mut inventory) = inventory_q.iter_mut().next() else {
        return;
    };
    if let Some(item_id) = ctx.payload.get("item_id").and_then(|v| v.as_str()) {
        inventory.items.push(item_id.to_string());
        info!("Quest '{}' rewarded item: {}!", ctx.quest_id, item_id);
    }
}

fn quiet_log_reward(In(ctx): In<RewardContext>) {
    if let Some(msg) = ctx.payload.get("message").and_then(|v| v.as_str()) {
        // Quiet rewards useful for background progression or simple tasks.
        info!("[Quiet Task Executed] {}", msg);
    }
}
