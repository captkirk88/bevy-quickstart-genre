use bevy::prelude::*;
use crate::core::Genre;

pub mod prelude {
    pub use super::{StrategyGenre, StrategyResource, ResourceType, FogOfWar, TileVisibility, Territory};
    pub use bevy::prelude::*;
}

/// A resource type for strategy games (gold, wood, food, etc.).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResourceType {
    Gold,
    Wood,
    Food,
    Stone,
    Iron,
    Mana,
    Custom(u32),
}

/// A strategic resource owned by a team/faction.
#[derive(Debug, Clone, Component)]
pub struct StrategyResource {
    pub resource_type: ResourceType,
    pub amount: i64,
    pub capacity: Option<i64>,
    pub per_turn_income: i64,
}

impl StrategyResource {
    pub fn new(resource_type: ResourceType, amount: i64) -> Self {
        Self {
            resource_type,
            amount,
            capacity: None,
            per_turn_income: 0,
        }
    }

    pub fn with_capacity(mut self, capacity: i64) -> Self {
        self.capacity = Some(capacity);
        self
    }

    pub fn with_income(mut self, income: i64) -> Self {
        self.per_turn_income = income;
        self
    }

    /// Apply per-turn income, respecting capacity limits.
    pub fn tick_income(&mut self) {
        self.amount += self.per_turn_income;
        if let Some(cap) = self.capacity {
            self.amount = self.amount.min(cap);
        }
    }
}

/// Fog of war visibility state for a tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Component)]
pub enum TileVisibility {
    /// Never seen
    #[default]
    Unknown,
    /// Previously seen but not currently visible
    Explored,
    /// Currently visible
    Visible,
}

/// Fog of war component for map tiles.
#[derive(Debug, Clone, Component, Default)]
pub struct FogOfWar {
    /// Visibility per team (team_id -> visibility)
    pub team_visibility: Vec<(u32, TileVisibility)>,
}

impl FogOfWar {
    pub fn get_visibility(&self, team_id: u32) -> TileVisibility {
        self.team_visibility
            .iter()
            .find(|(id, _)| *id == team_id)
            .map(|(_, vis)| *vis)
            .unwrap_or(TileVisibility::Unknown)
    }

    pub fn set_visibility(&mut self, team_id: u32, visibility: TileVisibility) {
        if let Some((_, vis)) = self.team_visibility.iter_mut().find(|(id, _)| *id == team_id) {
            *vis = visibility;
        } else {
            self.team_visibility.push((team_id, visibility));
        }
    }
}

/// Territory control marker.
#[derive(Debug, Clone, Copy, Component)]
pub struct Territory {
    pub controlling_team: Option<u32>,
    pub contested: bool,
}

impl Default for Territory {
    fn default() -> Self {
        Self {
            controlling_team: None,
            contested: false,
        }
    }
}

#[derive(Default)]
pub struct StrategyGenre;

impl Genre for StrategyGenre {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, resource_income_system)
            .add_systems(Update, update_fog_of_war_system);
    }
}

/// Process resource income each frame (should typically be triggered per-turn instead).
fn resource_income_system(query: Query<&StrategyResource>) {
    for resource in query.iter() {
        // In a real game, this would be triggered per-turn, not per-frame
        // For now, this demonstrates the system structure
        let _ = &resource.per_turn_income; // Access to show it's available
    }
}

/// Update fog of war based on unit positions and sight ranges.
fn update_fog_of_war_system(
    _tiles: Query<(Entity, &mut FogOfWar)>,
    _units: Query<(Entity, &Transform, &crate::core::Team)>,
) {
    // In a real implementation:
    // 1. Reset all Visible tiles to Explored for each team
    // 2. For each unit, mark tiles within sight range as Visible for that unit's team
    // 3. Update render state based on visibility
}
