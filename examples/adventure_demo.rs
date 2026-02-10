use bevy::prelude::*;
use bevy_genre::GenrePlugin;

#[cfg(feature = "adventure")]
use bevy_genre::adventure::{AdventureGenre, ChapterRequest, ChapterStartEvent, ChapterEndEvent, in_chapter};

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);

    #[cfg(feature = "adventure")]
    app.add_plugins(GenrePlugin(AdventureGenre::default()));

    #[cfg(feature = "adventure")]
    app.add_systems(Startup, setup);

    #[cfg(feature = "adventure")]
    app.add_observer(|_chapter_event: On<ChapterStartEvent>| {
        // trivial hook for demo
    });

    app.run();
}

#[cfg(feature = "adventure")]
fn setup(mut req: ResMut<ChapterRequest>) {
    // Jump to chapter 1 on startup
    req.0 = Some(1);
}