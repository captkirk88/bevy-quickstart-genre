use bevy::prelude::*;
use bevy_genre::prelude::*;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    app.add_plugins(GenrePlugin(MysteryGenre::<Clue>::default()));

    app.world_mut().spawn(Clue { id: "c-demo".to_string(), found: false });
    for _ in 0..2 { app.update(); }
}
