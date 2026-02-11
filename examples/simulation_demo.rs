use bevy::prelude::*;
use bevy_genre::prelude::*;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    app.add_plugins(GenrePlugin(SimulationGenre::<ResourceFlow>::default()));

    for _ in 0..5 { app.update(); }
}
