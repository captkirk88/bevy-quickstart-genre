use bevy::prelude::*;
use std::collections::HashMap;

use crate::quest::{QuestAsset, QuestCompletedEvent};

#[derive(Clone)]
pub struct RewardContext {
    pub completer: Option<Entity>,
    pub quest_id: String,
    pub payload: serde_json::Value,
}

pub struct RegisteredReward {
    pub check_system: Box<dyn System<In = In<RewardContext>, Out = bool> + Send + Sync>,
    pub give_system: Box<dyn System<In = In<RewardContext>, Out = ()> + Send + Sync>,
}

#[derive(Resource, Default)]
pub struct RewardRegistry {
    pub registry: HashMap<String, RegisteredReward>,
}

impl RewardRegistry {
    pub fn register<C, G, M1, M2>(&mut self, name: &str, check: C, give: G)
    where
        C: IntoSystem<In<RewardContext>, bool, M1> + Send + Sync + 'static,
        G: IntoSystem<In<RewardContext>, (), M2> + Send + Sync + 'static,
    {
        let reward = RegisteredReward {
            check_system: Box::new(IntoSystem::into_system(check)),
            give_system: Box::new(IntoSystem::into_system(give)),
        };
        self.registry.insert(name.to_string(), reward);
    }
}

/// An observer that processes completions and dynamically dispatches to the registered generic reward systems.
pub fn process_quest_rewards(
    trigger: On<QuestCompletedEvent>,
    mut commands: Commands,
    quest_assets: Res<Assets<QuestAsset>>,
) {
    let quest_id = trigger.quest_id.clone();

    let mut rewards_to_run = Vec::new();
    for (_, asset) in quest_assets.iter() {
        if asset.id == quest_id {
            for reward in &asset.rewards {
                rewards_to_run.push(reward.clone());
            }
        }
    }

    if rewards_to_run.is_empty() {
        return;
    }

    commands.queue(move |world: &mut World| {
        world.resource_scope(|world, mut registry: Mut<RewardRegistry>| {
            for reward in rewards_to_run {
                if let Some(registered) = registry.registry.get_mut(&reward.kind) {
                    let ctx = RewardContext {
                        completer: None, // The library doesn't inherently track an entity per quest.
                        quest_id: quest_id.clone(),
                        payload: reward.payload.clone(),
                    };

                    registered.check_system.initialize(world);
                    let can_give = registered
                        .check_system
                        .run(ctx.clone().into(), world)
                        .unwrap_or_else(|e| {
                            error!("Error running check system: {}", e);
                            false
                        });
                    registered.check_system.apply_deferred(world);

                    if can_give {
                        registered.give_system.initialize(world);
                        let _ = registered.give_system.run(ctx.into(), world);
                        registered.give_system.apply_deferred(world);
                    } else {
                        info!(
                            "Failed to give reward: {} for quest {}. Check returned false.",
                            reward.kind, quest_id
                        );
                    }
                } else {
                    warn!("Unknown reward kind: {}", reward.kind);
                }
            }
        });
    });
}
