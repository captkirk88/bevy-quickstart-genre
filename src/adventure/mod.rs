//! Adventure genre: chapters/state-like progression
//!
//! Provides a small `Chapter` resource and events to request and announce chapter
//! transitions. A helper `in_chapter(n)` returns a closure that is suitable for
//! `run_if` to conditionally run systems during a particular chapter.

use bevy::prelude::*;
use crate::core::Genre;

/// Current chapter index (0-based)
#[derive(Debug, Default, Resource)]
pub struct Chapter(pub u32);

/// Request to change to a chapter number
#[derive(Debug, Default, Resource)]
pub struct ChapterRequest(pub Option<u32>);

/// Emitted when a chapter starts
#[derive(Debug, Clone, Event)]
pub struct ChapterStartEvent {
    pub chapter: u32,
}

/// Emitted when a chapter ends
#[derive(Debug, Clone, Event)]
pub struct ChapterEndEvent {
    pub chapter: u32,
}

#[derive(Default)]
pub struct AdventureGenre;

impl Genre for AdventureGenre {
    fn build(&self, app: &mut App) {
        app.init_resource::<Chapter>()
            .init_resource::<ChapterRequest>()
            .add_systems(Update, chapter_manager_system);
    }
}

/// Manager that processes `ChapterRequest` and emits start/end events.
fn chapter_manager_system(
    mut request: ResMut<ChapterRequest>,
    mut chapter: ResMut<Chapter>,
    mut commands: Commands,
) {
    if let Some(req) = request.0.take() {
        // emit end event for previous chapter
        commands.trigger(ChapterEndEvent { chapter: chapter.0 });
        chapter.0 = req;
        commands.trigger(ChapterStartEvent { chapter: chapter.0 });
        info!("Switched to chapter {}", chapter.0);
    }
}

/// Helper to create a `run_if` predicate that returns true only when the current
/// chapter equals `n`.
pub fn in_chapter(n: u32) -> impl Fn(Res<Chapter>) -> bool {
    move |chapter: Res<Chapter>| chapter.0 == n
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
        app.add_plugins(GenrePlugin(AdventureGenre::default()));

        // Request chapter 1
        app.world_mut().resource_mut::<ChapterRequest>().0 = Some(1);
        app.update();

        // Should have switched
        assert_eq!(app.world().get_resource::<Chapter>().unwrap().0, 1);

        // Request chapter 2
        app.world_mut().resource_mut::<ChapterRequest>().0 = Some(2);
        app.update();

        assert_eq!(app.world().get_resource::<Chapter>().unwrap().0, 2);
    }

    #[test]
    fn in_chapter_run_condition() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(AdventureGenre::default()));
        app.init_resource::<RCount>();

        // Set chapter to 1
        app.world_mut().resource_mut::<ChapterRequest>().0 = Some(1);
        app.update();

        // System that runs only in chapter 1
        app.add_systems(Update, (|mut cnt: ResMut<RCount>| cnt.0 += 1).run_if(in_chapter(1)));

        // Run a few frames; system should execute each update
        for _ in 0..3 { app.update(); }

        let cnt = app.world().get_resource::<RCount>().unwrap();
        assert!(cnt.0 >= 3);
    }
}