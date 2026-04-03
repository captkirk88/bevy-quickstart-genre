//! Adventure genre: chapters/state-like progression
//!
//! Provides a small `Chapter` resource and events to request and announce chapter
//! transitions. A helper `in_chapter(n)` returns a closure that is suitable for
//! `run_if` to conditionally run systems during a particular chapter.

use crate::core::Genre;
use bevy::prelude::*;

pub mod prelude {
    pub use super::{
        AdventureGenre, Chapter, ChapterEndEvent, ChapterRequest, ChapterStartEvent, in_chapter,
    };
}

/// Current chapter value. Generic so it can be an integer or a user-defined
/// enum. The type `C` must be `Send + Sync` so it can be used as a Bevy
/// resource; a `Default` bound is required when we automatically initialize the
/// resource via `FromWorld`.
#[derive(Debug, Resource)]
pub struct Chapter<C: Send + Sync>(pub C);

// provide a default implementation used by `init_resource` when the app is
// setting up.  It just uses `C::default()`.
impl<C: Send + Sync + Default> Default for Chapter<C> {
    fn default() -> Self {
        Chapter(C::default())
    }
}

/// Request to change to a chapter value.
///
/// `C` is the same type used by the `Chapter` resource; it can be a user-
/// defined enum. Only `Send + Sync` is required because the initial value is
/// always `None` (no request).
#[derive(Debug, Resource)]
pub struct ChapterRequest<C: Send + Sync + 'static>(pub Option<C>);

impl<C: Send + Sync + 'static> Default for ChapterRequest<C> {
    fn default() -> Self {
        ChapterRequest(None)
    }
}

/// Emitted when a chapter starts
#[derive(Debug, Clone, Event)]
pub struct ChapterStartEvent<ChapterType: Send + Sync + Clone + 'static> {
    pub chapter: ChapterType,
}

/// Emitted when a chapter ends
#[derive(Debug, Clone, Event)]
pub struct ChapterEndEvent<ChapterType: Send + Sync + Clone + 'static> {
    pub chapter: ChapterType,
}

pub struct AdventureGenre<ChapterType: Send + Sync + Default + Clone + std::fmt::Debug + 'static> {
    _marker: std::marker::PhantomData<ChapterType>,
}

impl<ChapterType: Send + Sync + Default + Clone + std::fmt::Debug + 'static> Default
    for AdventureGenre<ChapterType>
{
    fn default() -> Self {
        AdventureGenre {
            _marker: std::marker::PhantomData,
        }
    }
}

impl<ChapterType: Send + Sync + Default + Clone + std::fmt::Debug + 'static> Genre
    for AdventureGenre<ChapterType>
{
    fn build(&self, app: &mut App) {
        app.init_resource::<Chapter<ChapterType>>()
            .init_resource::<ChapterRequest<ChapterType>>()
            .add_systems(
                Update,
                chapter_manager_system::<ChapterType>
                    .run_if(resource_exists::<ChapterRequest<ChapterType>>),
            );
    }
}

/// Manager that processes `ChapterRequest` and emits start/end events.
fn chapter_manager_system<ChapterType: Send + Sync + Clone + std::fmt::Debug + 'static>(
    mut request: ResMut<ChapterRequest<ChapterType>>,
    mut chapter: ResMut<Chapter<ChapterType>>,
    mut commands: Commands,
) {
    if let Some(req) = request.0.take() {
        // emit end event for previous chapter
        commands.trigger(ChapterEndEvent {
            chapter: chapter.0.clone(),
        });
        chapter.0 = req.clone();
        commands.trigger(ChapterStartEvent { chapter: req });
        info!("Switched to chapter {:?}", chapter.0);
    }
}

/// Helper to create a `run_if` predicate that returns true only when the current
/// chapter equals `n`.
pub fn in_chapter<ChapterType: PartialEq + Clone + Send + Sync + 'static>(
    n: ChapterType,
) -> impl Fn(Res<Chapter<ChapterType>>) -> bool {
    move |chapter: Res<Chapter<ChapterType>>| chapter.0 == n
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GenrePlugin;

    #[derive(Default, Resource)]
    struct RCount(u32);

    #[test]
    fn chapter_transitions_emit_events() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(AdventureGenre::<u32>::default()));

        // Request chapter 1
        app.world_mut().resource_mut::<ChapterRequest<u32>>().0 = Some(1);
        app.update();

        // Should have switched
        assert_eq!(app.world().get_resource::<Chapter<u32>>().unwrap().0, 1);

        // Request chapter 2
        app.world_mut().resource_mut::<ChapterRequest<u32>>().0 = Some(2);
        app.update();

        assert_eq!(app.world().get_resource::<Chapter<u32>>().unwrap().0, 2);
    }

    #[test]
    fn in_chapter_run_condition() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(AdventureGenre::<u32>::default()));
        app.init_resource::<RCount>();

        // Set chapter to 1
        app.world_mut().resource_mut::<ChapterRequest<u32>>().0 = Some(1);
        app.update();

        // System that runs only in chapter 1
        app.add_systems(
            Update,
            (|mut cnt: ResMut<RCount>| cnt.0 += 1).run_if(in_chapter(1_u32)),
        );

        // Run a few frames; system should execute each update
        for _ in 0..3 {
            app.update();
        }

        let cnt = app.world().get_resource::<RCount>().unwrap();
        assert!(cnt.0 >= 3);
    }
}
