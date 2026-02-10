use bevy::prelude::*;
use crate::core::Genre;

#[cfg(feature = "persistence")]
use serde::{Serialize, Deserialize};

pub mod prelude {
    pub use super::{RoguelikeGenre, Permadeath, DungeonLevel, ProcGenSeed, LootTable, LootRarity};
    pub use bevy::prelude::*;
}

/// Marker component for entities with permadeath (no respawn).
#[derive(Debug, Clone, Copy, Component, Default)]
pub struct Permadeath;

/// Current dungeon level/depth.
#[derive(Debug, Clone, Copy, Component)]
pub struct DungeonLevel(pub u32);

impl Default for DungeonLevel {
    fn default() -> Self {
        Self(1)
    }
}

/// Seed for procedural generation, allowing deterministic dungeon creation.
#[cfg_attr(feature = "persistence", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Resource)]
pub struct ProcGenSeed(pub u64);

impl Default for ProcGenSeed {
    fn default() -> Self {
        Self(rand_seed())
    }
}

/// Simple pseudo-random seed generation.
fn rand_seed() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(42)
}

/// Loot rarity tiers.
#[cfg_attr(feature = "persistence", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LootRarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

impl LootRarity {
    /// Get the drop weight for this rarity (higher = more common).
    pub fn weight(&self) -> u32 {
        match self {
            LootRarity::Common => 100,
            LootRarity::Uncommon => 40,
            LootRarity::Rare => 15,
            LootRarity::Epic => 5,
            LootRarity::Legendary => 1,
        }
    }
}

/// A loot table entry.
#[cfg_attr(feature = "persistence", derive(Serialize, Deserialize, PartialEq))]
#[derive(Debug, Clone)]
pub struct LootEntry {
    /// Identifier for the item to drop (could be an item ID or a reference to an item definition).
    pub item_id: String,
    /// Rarity tier of the item, affecting drop chances.
    pub rarity: LootRarity,
    /// Optional weight modifier to adjust drop chances (e.g., for player luck).
    pub weight_modifier: f32,
}

impl LootEntry {
    pub fn common(item_id: impl Into<String>) -> Self {
        Self {
            item_id: item_id.into(),
            rarity: LootRarity::Common,
            weight_modifier: 1.0,
        }
    }

    pub fn uncommon(item_id: impl Into<String>) -> Self {
        Self {
            item_id: item_id.into(),
            rarity: LootRarity::Uncommon,
            weight_modifier: 1.0,
        }
    }

    pub fn rare(item_id: impl Into<String>) -> Self {
        Self {
            item_id: item_id.into(),
            rarity: LootRarity::Rare,
            weight_modifier: 1.0,
        }
    }

    pub fn epic(item_id: impl Into<String>) -> Self {
        Self {
            item_id: item_id.into(),
            rarity: LootRarity::Epic,
            weight_modifier: 1.0,
        }
    }

    pub fn legendary(item_id: impl Into<String>) -> Self {
        Self {
            item_id: item_id.into(),
            rarity: LootRarity::Legendary,
            weight_modifier: 1.0,
        }
    }
}

/// Loot table component/resource for enemies, chests, or global loot settings.
#[cfg_attr(feature = "persistence", derive(Serialize, Deserialize, PartialEq))]
#[derive(Debug, Clone, Component, Resource, Default)]
pub struct LootTable {
    pub entries: Vec<LootEntry>,
    pub guaranteed_drops: Vec<String>,
}

impl LootTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_entry(mut self, item_id: impl Into<String>, rarity: LootRarity) -> Self {
        self.entries.push(LootEntry {
            item_id: item_id.into(),
            rarity,
            weight_modifier: 1.0,
        });
        self
    }

    pub fn add_guaranteed(mut self, item_id: impl Into<String>) -> Self {
        self.guaranteed_drops.push(item_id.into());
        self
    }

    /// Calculate total weight for random selection.
    pub fn total_weight(&self) -> u32 {
        self.entries
            .iter()
            .map(|e| (e.rarity.weight() as f32 * e.weight_modifier) as u32)
            .sum()
    }
}

/// Event fired when an entity with Permadeath dies.
#[derive(Debug, Clone, Event)]
pub struct PermadeathEvent {
    pub entity: Entity,
}

#[derive(Default)]
pub struct RoguelikeGenre;

impl Genre for RoguelikeGenre {
    fn build(&self, app: &mut App) {
        app.init_resource::<ProcGenSeed>()
            .add_observer(on_permadeath)
            .add_systems(Update, check_permadeath_system);

        // Initialize persistence for key roguelike resources when the `persistence` feature is enabled.
        #[cfg(feature = "persistence")]
        {
            use crate::persistence::init_fallback_persistent_resource;
            // Persist procedural generation seed and loot table so runs can be made reproducible
            init_fallback_persistent_resource::<ProcGenSeed>(app, "procgen_seed");
            init_fallback_persistent_resource::<LootTable>(app, "loot_table");
        }
    }
}

/// Observer for permadeath events.
fn on_permadeath(ev: On<PermadeathEvent>) {
    info!("Entity {:?} suffered permadeath!", ev.entity);
}

/// Check for dead entities with Permadeath and trigger events.
fn check_permadeath_system(
    mut commands: Commands,
    query: Query<(Entity, &crate::rpg::Health), With<Permadeath>>,
) {
    for (entity, health) in query.iter() {
        if health.0 <= 0 {
            commands.trigger(PermadeathEvent { entity });
            commands.entity(entity).despawn();
        }
    }
}
