#![cfg(all(feature = "persistence", feature = "bevy_pkv"))]

use bevy::prelude::*;
use bevy_pkv::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Resource, Serialize, Deserialize, Default, Debug)]
struct GameSettings {
    volume: f32,
    difficulty: u8,
}

fn print_settings(settings: Res<GameSettings>) {
    println!(
        "Loaded settings: volume={} difficulty={}",
        settings.volume, settings.difficulty
    );
}

fn tick_settings(mut settings: ResMut<GameSettings>) {
    settings.volume = (settings.volume + 0.1).min(1.0);
}

fn main() {
    // This example demonstrates using `PersistencePlugin` (backed by `bevy_pkv`) and `init_persistent_resource::<T>()` to
    // automatically persist a typed resource across runs when `bevy_pkv` is enabled.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        // Initialize the engine-backed PKV store with an application id
        .add_plugins(bevy_quickstart_genre::persistence::PersistencePlugin::new(
            "bevy-quickstart-genre",
            "bevy_pkv_demo",
        ))
        // Register `GameSettings` as a persistent resource (loads on startup, saves on change)
        .init_persistent_resource::<GameSettings>()
        // Register systems on the main `Update` schedule.
        .add_systems(Update, (print_settings, tick_settings));

    // Drive the app for a few frames and exit (small deterministic demo)
    for _ in 0..3 {
        app.update();
    }
    println!("Example complete; check your platform PKV store for persisted data.");
}
