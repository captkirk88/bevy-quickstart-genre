use crate::core::Genre;
use bevy::prelude::*;
use std::collections::HashSet;

pub mod prelude {
    pub use super::{Clue, ClueDiscoveredEvent, ClueSpec, Discovered, MysteryGenre, MysteryState};
}

/// Marker component for entities that have been discovered.
#[derive(Debug, Clone, Copy, Component)]
pub struct Discovered;

/// Trait to allow custom clue types to be used by the mystery systems.
pub trait ClueSpec: Component + Clone + Send + Sync + 'static {
    type Id: ToString + Clone + Eq + std::hash::Hash + Send + Sync + Default + 'static;
    fn id(&self) -> Self::Id;
}

/// A clue that can be discovered in the world. Generic `T` allows non-string ids (e.g., enums).
#[derive(Debug, Clone, Component)]
pub struct Clue<T = String>
where
    T: ToString + Clone + Eq + std::hash::Hash + Send + Sync + Default + 'static,
{
    pub id: T,
}

impl<T> ClueSpec for Clue<T>
where
    T: ToString + Clone + Eq + std::hash::Hash + Send + Sync + Default + 'static,
{
    type Id = T;
    fn id(&self) -> Self::Id {
        self.id.clone()
    }
}

impl<T> Default for Clue<T>
where
    T: Default + ToString + Clone + Eq + std::hash::Hash + Send + Sync + 'static,
{
    fn default() -> Self {
        Self { id: T::default() }
    }
}

/// Tracks which clues have been discovered by the player.
#[derive(Debug, Clone, Resource, Default)]
pub struct MysteryState<T = String>
where
    T: Eq + std::hash::Hash + Clone + Send + Sync + 'static,
{
    pub discovered: HashSet<T>,
}

impl<T> MysteryState<T>
where
    T: Eq + std::hash::Hash + Clone + Send + Sync + 'static,
{
    /// Check if a clue has been discovered.
    pub fn is_discovered(&self, id: &T) -> bool {
        self.discovered.contains(id)
    }

    /// Mark a clue as discovered.
    pub fn discover(&mut self, id: T) -> bool {
        self.discovered.insert(id)
    }

    /// Get the count of discovered clues.
    pub fn discovered_count(&self) -> usize {
        self.discovered.len()
    }
}

/// Event emitted when a clue is discovered.
#[derive(Debug, Clone, Event)]
pub struct ClueDiscoveredEvent<T = String>
where
    T: ToString + Clone + Send + Sync + 'static,
{
    pub entity: Entity,
    pub clue_id: T,
}

/// Generic mystery genre that works with custom clue types.
pub struct MysteryGenre<C: ClueSpec = Clue> {
    _marker: std::marker::PhantomData<C>,
}

impl<C: ClueSpec> Default for MysteryGenre<C> {
    fn default() -> Self {
        Self {
            _marker: std::marker::PhantomData,
        }
    }
}

impl<C> Genre for MysteryGenre<C>
where
    C: ClueSpec,
{
    fn build(&self, app: &mut App) {
        app.init_resource::<MysteryState<C::Id>>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GenrePlugin;

    #[test]
    fn mystery_state_tracks_discoveries() {
        let mut state = MysteryState::<String>::default();
        assert!(!state.is_discovered(&"c1".to_string()));
        assert!(state.discover("c1".to_string()));
        assert!(state.is_discovered(&"c1".to_string()));
        assert_eq!(state.discovered_count(), 1);
        // Discovering again returns false (already in set)
        assert!(!state.discover("c1".to_string()));
    }

    #[test]
    fn mystery_genre_initializes_state() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(MysteryGenre::<Clue>::default()));

        let state = app.world().get_resource::<MysteryState<String>>();
        assert!(state.is_some(), "MysteryState should be initialized");
        assert_eq!(state.unwrap().discovered_count(), 0);
    }

    #[test]
    fn custom_clue_type() {
        #[derive(Component, Clone)]
        struct NumericClue {
            id: u32,
        }

        impl ClueSpec for NumericClue {
            type Id = u32;
            fn id(&self) -> Self::Id {
                self.id
            }
        }

        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(MysteryGenre::<NumericClue>::default()));

        let ent = app.world_mut().spawn(NumericClue { id: 42 }).id();
        assert!(app.world().get::<NumericClue>(ent).is_some());

        let _state = app.world().get_resource::<MysteryState<u32>>();
        assert!(_state.is_some());
    }

    #[test]
    fn multiple_clues() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(MysteryGenre::<Clue>::default()));

        app.world_mut().spawn(Clue {
            id: "c1".to_string(),
        });
        app.world_mut().spawn(Clue {
            id: "c2".to_string(),
        });
        app.world_mut().spawn(Clue {
            id: "c3".to_string(),
        });

        app.update();

        let state = app.world().get_resource::<MysteryState<String>>().unwrap();
        assert_eq!(state.discovered_count(), 0, "No clues discovered yet");
    }
}
