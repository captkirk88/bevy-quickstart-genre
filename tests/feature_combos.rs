#![allow(unused_imports)]

use bevy::prelude::*;
use bevy_quickstart_genre::core::*;

#[cfg(all(feature = "rpg", feature = "turn_based"))]
#[test]
fn rpg_turn_based_integration_builds() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_plugins(GenrePlugin(
        bevy_quickstart_genre::subgenre::turn_based::TurnManager::default(),
    ));
    app.add_plugins(GenrePlugin(bevy_quickstart_genre::rpg::RpgGenre::default()));
    // Just ensure systems register and app updates without panic
    app.update();
}

#[cfg(all(feature = "rpg", feature = "real_time"))]
#[test]
fn rpg_real_time_integration_builds() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_plugins(GenrePlugin(
        bevy_quickstart_genre::subgenre::real_time::RealTimeGenre::default(),
    ));
    app.add_plugins(GenrePlugin(bevy_quickstart_genre::rpg::RpgGenre::default()));
    app.update();
}

#[cfg(all(feature = "roguelike", feature = "turn_based"))]
#[test]
fn roguelike_turn_based_integration_builds() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_plugins(GenrePlugin(
        bevy_quickstart_genre::subgenre::turn_based::TurnManager::default(),
    ));
    app.add_plugins(GenrePlugin(
        bevy_quickstart_genre::roguelike::RoguelikeGenre::default(),
    ));
    app.update();
}

#[cfg(all(feature = "quest", feature = "adventure"))]
#[test]
fn quest_adventure_integration_builds() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_plugins(GenrePlugin(
        bevy_quickstart_genre::quest::QuestGenre::default(),
    ));
    app.add_plugins(GenrePlugin(
        bevy_quickstart_genre::adventure::AdventureGenre::<u32>::default(),
    ));
    app.update();
}
