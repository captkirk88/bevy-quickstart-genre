use bevy::prelude::*;
use crate::core::Genre;

pub mod prelude {
    pub use super::{MysteryGenre, Clue, ClueFoundEvent, Puzzle, ClueSpec};
    pub use bevy::prelude::*;
}

/// Trait to allow custom clue types to be used by the mystery systems.
pub trait ClueSpec: Component + Clone + Send + Sync + 'static {
    type Id: ToString + Clone;
    fn is_found(&self) -> bool;
    /// Return a new instance that is marked found (immutable-friendly API).
    fn with_marked_found(&self) -> Self;
    fn id_as_string(&self) -> String;
}

/// A clue that can be found in the world. Generic `T` allows non-string ids (e.g., enums).
#[derive(Debug, Clone, Component)]
pub struct Clue<T = String> {
    pub id: T,
    pub found: bool,
}

impl<T> ClueSpec for Clue<T>
where
    T: ToString + Clone + Send + Sync + 'static,
{
    type Id = T;
    fn is_found(&self) -> bool { self.found }
    fn with_marked_found(&self) -> Self { let mut v = self.clone(); v.found = true; v }
    fn id_as_string(&self) -> String { self.id.to_string() }
}

impl<C: ClueSpec> Default for MysteryGenre<C> {
    fn default() -> Self { Self { _marker: std::marker::PhantomData } }
}

/// Event emitted when a clue is found.
#[derive(Debug, Clone, Event)]
pub struct ClueFoundEvent {
    pub entity: Entity,
    pub clue_id: String,
}

/// A small puzzle resource that records remaining clues.
#[derive(Debug, Resource, Default)]
pub struct Puzzle {
    pub remaining: usize,
}

/// Generic mystery genre that works with custom clue types.
pub struct MysteryGenre<C: ClueSpec = Clue> {
    _marker: std::marker::PhantomData<C>,
}

impl<C: ClueSpec> Genre for MysteryGenre<C> {
    fn build(&self, app: &mut App) {
        app.init_resource::<Puzzle>()
            .add_systems(Update, reveal_clue_system::<C>);
    }
}

/// Reveal clues marked as found and emit an event.
fn reveal_clue_system<C: ClueSpec>(
    mut commands: Commands,
    mut puzzle: ResMut<Puzzle>,
    query: Query<(Entity, &C)>,
) {
    for (entity, clue) in query.iter() {
        if !clue.is_found() {
            // For MVP, we consider the clue "found" by the system itself (could be replaced by player input)
            let new = clue.with_marked_found();
            puzzle.remaining = puzzle.remaining.saturating_sub(1);
            commands.entity(entity).insert(new);
            commands.trigger(ClueFoundEvent { entity, clue_id: clue.id_as_string() });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GenrePlugin;

    #[test]
    fn clue_found_event_emitted() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(MysteryGenre::<Clue>::default()));

        let ent = app.world_mut().spawn(Clue { id: "c1".to_string(), found: false }).id();

        #[derive(Default, Resource)]
        struct ReceivedCount(pub usize);
        app.init_resource::<ReceivedCount>();

        app.add_observer(move |ev: On<ClueFoundEvent>, mut cnt: ResMut<ReceivedCount>| {
            if ev.clue_id == "c1" { cnt.0 += 1; }
        });

        // Run a couple frames
        for _ in 0..3 { app.update(); }

        let cnt = app.world().get_resource::<ReceivedCount>().unwrap();
        assert!(cnt.0 >= 1, "Expected at least one ClueFoundEvent, got {}", cnt.0);

        let clue = app.world().get::<Clue>(ent).unwrap();
        assert!(clue.found, "Clue should be marked found by system");
    }

    #[test]
    fn custom_clue_type() {
        #[derive(Component, Clone)]
        struct NumericClue { id: u32, found: bool }

        impl ClueSpec for NumericClue {
            type Id = u32;
            fn is_found(&self) -> bool { self.found }
            fn with_marked_found(&self) -> Self { Self { id: self.id, found: true } }
            fn id_as_string(&self) -> String { self.id.to_string() }
        }

        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(MysteryGenre::<NumericClue>::default()));

        let ent = app.world_mut().spawn(NumericClue { id: 42, found: false }).id();

        app.update();

        let clue = app.world().get::<NumericClue>(ent).unwrap();
        assert!(clue.found, "Custom clue should be marked found by system");
    }
}
