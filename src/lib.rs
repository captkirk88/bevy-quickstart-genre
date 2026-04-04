//! bevy-quickstart-genre
//!
//! Small utility crate to provide genre-oriented building blocks for Bevy games.
//!
//! Features:
//! - `core` (default): Basic components, resources and traits for genre systems.
//! - `rpg`, `strategy`, `action`, `roguelike`: Genre modules that add components/systems.
//! - `turn_based`, `real_time`, `idle`, `card`: Subgenre plug-ins that can be activated independently.

// Re-export the core prelude when core feature is enabled.
#[cfg(feature = "core")]
pub mod core;
#[cfg(feature = "core")]
pub use core::prelude::*;

// Subgenres (enabled when any subgenre feature is active)
#[cfg(any(
    feature = "turn_based",
    feature = "real_time",
    feature = "idle",
    feature = "card"
))]
pub mod subgenre;

#[cfg(feature = "adventure")]
pub mod adventure;

#[cfg(feature = "persistence")]
pub mod persistence;

#[cfg(feature = "quest")]
pub mod quest;

// Genres
#[cfg(feature = "action")]
pub mod action;
#[cfg(feature = "automation")]
pub mod automation;
#[cfg(feature = "mystery")]
pub mod mystery;
#[cfg(feature = "roguelike")]
pub mod roguelike;
#[cfg(feature = "rpg")]
pub mod rpg;
#[cfg(feature = "strategy")]
pub mod strategy;

// A small, intentionally minimal prelude for convenience when multiple features are enabled.
pub mod prelude {
    #[cfg(feature = "core")]
    pub use crate::core::prelude::*;

    #[cfg(feature = "turn_based")]
    #[allow(ambiguous_glob_reexports)]
    pub use crate::subgenre::turn_based::*;

    #[cfg(feature = "real_time")]
    #[allow(ambiguous_glob_reexports)]
    pub use crate::subgenre::real_time::*;

    #[cfg(feature = "idle")]
    #[allow(ambiguous_glob_reexports)]
    pub use crate::subgenre::idle::*;

    #[cfg(feature = "card")]
    #[allow(ambiguous_glob_reexports)]
    pub use crate::subgenre::card::*;

    #[cfg(feature = "quest")]
    #[allow(ambiguous_glob_reexports)]
    pub use crate::quest::*;

    #[cfg(feature = "rpg")]
    #[allow(ambiguous_glob_reexports)]
    pub use crate::rpg::*;

    #[cfg(feature = "automation")]
    #[allow(ambiguous_glob_reexports)]
    pub use crate::automation::*;

    #[cfg(feature = "mystery")]
    #[allow(ambiguous_glob_reexports)]
    pub use crate::mystery::*;
}
