use bevy::prelude::*;
use bevy_genre::GenrePlugin;

#[allow(unused)]
use bevy_genre::adventure::{
    AdventureGenre,
    ChapterRequest,
    ChapterStartEvent,
    ChapterEndEvent,
    in_chapter,
};

#[allow(unused)]
#[derive(Clone, Debug, Default)]
enum MyChapters {
    #[default]
    Intro,
    Middle,
    Ending,
}

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins)
    .add_plugins(GenrePlugin(AdventureGenre::<MyChapters>::default()))
    .add_systems(Startup, setup)
    .add_observer(|_chapter_event: On<ChapterStartEvent<MyChapters>>| {
        // trivial hook for demo
    }).run();
}

fn setup(mut req: ResMut<ChapterRequest<MyChapters>>) {
    // Jump to chapter 1 on startup
    req.0 = Some(MyChapters::Intro);
}