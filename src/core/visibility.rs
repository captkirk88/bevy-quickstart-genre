use bevy::prelude::*;

// TODO make this more efficient using Transform components to track visibility changes and only update tiles that are affected by unit movement, etc.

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
        if let Some((_, vis)) = self
            .team_visibility
            .iter_mut()
            .find(|(id, _)| *id == team_id)
        {
            *vis = visibility;
        } else {
            self.team_visibility.push((team_id, visibility));
        }
    }
}
