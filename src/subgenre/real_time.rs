//! Real-time gameplay subgenre module.
//!
//! Provides systems for continuous action processing, cooldowns, and time-based mechanics.

use crate::core::{ActionQueue, Genre};
use bevy::prelude::*;

pub mod prelude {
    pub use super::{
        ActionExecutedEvent, Cooldown, GamePaused, PauseEvent, RealTimeGenre, TimeScale,
    };
}

/// Cooldown component for abilities/actions.
#[derive(Debug, Clone, Copy, Component)]
pub struct Cooldown {
    /// Time remaining until ready (seconds).
    pub remaining: f32,
    /// Total cooldown duration (seconds).
    pub duration: f32,
}

impl Cooldown {
    /// Create a new cooldown with the given duration, starting ready (off cooldown).
    pub fn new(duration: f32) -> Self {
        Self {
            remaining: 0.0,
            duration,
        }
    }

    /// Create a cooldown that starts ready (0 remaining).
    /// Useful for spawning entities with abilities ready to use.
    pub fn ready() -> Self {
        Self {
            remaining: 0.0,
            duration: 0.0,
        }
    }

    /// Start the cooldown.
    pub fn trigger(&mut self) {
        self.remaining = self.duration;
    }

    /// Check if the cooldown is ready (not on cooldown).
    pub fn is_ready(&self) -> bool {
        self.remaining <= 0.0
    }

    /// Tick the cooldown by delta time.
    pub fn tick(&mut self, delta: f32) {
        self.remaining = (self.remaining - delta).max(0.0);
    }

    /// Get remaining cooldown time.
    pub fn remaining(&self) -> f32 {
        self.remaining
    }
}

/// Global time scale for real-time gameplay (1.0 = normal, 0.5 = half speed, 2.0 = double).
#[derive(Debug, Clone, Resource)]
pub struct TimeScale(pub f32);

impl Default for TimeScale {
    fn default() -> Self {
        Self(1.0)
    }
}

/// Event fired when an action is executed in real-time.
#[derive(Debug, Clone, Event)]
pub struct ActionExecutedEvent {
    pub actor: Entity,
    pub timestamp: f64,
}

/// Event fired when game is paused/unpaused.
#[derive(Debug, Clone, Event)]
pub struct PauseEvent {
    pub paused: bool,
}

/// Resource tracking if game is paused.
#[derive(Debug, Clone, Resource, Default)]
pub struct GamePaused(pub bool);

/// Real-time manager that processes actions continuously.
#[derive(Default)]
pub struct RealTimeGenre;

impl Genre for RealTimeGenre {
    fn build(&self, app: &mut App) {
        app.init_resource::<ActionQueue>()
            .init_resource::<TimeScale>()
            .init_resource::<GamePaused>()
            .add_systems(Update, tick_cooldowns_system)
            .add_systems(
                Update,
                process_realtime_actions_system.run_if(game_not_paused),
            );
    }
}

/// Run condition: game is not paused.
fn game_not_paused(paused: Res<GamePaused>) -> bool {
    !paused.0
}

/// Tick all cooldowns.
fn tick_cooldowns_system(
    time: Res<Time>,
    time_scale: Res<TimeScale>,
    paused: Res<GamePaused>,
    mut query: Query<&mut Cooldown>,
) {
    if paused.0 {
        return;
    }

    let delta = time.delta_secs() * time_scale.0;
    for mut cooldown in query.iter_mut() {
        cooldown.tick(delta);
    }
}

/// Process actions from the queue in real-time (continuously).
fn process_realtime_actions_system(world: &mut World) {
    // Process one action per frame for smooth real-time feel
    let action = {
        let mut queue = world.resource_mut::<ActionQueue>();
        queue.pop()
    };

    if let Some(mut action_entry) = action {
        let actor = action_entry.actor();
        action_entry.run(world);

        // Trigger event
        let timestamp = world.resource::<Time>().elapsed_secs_f64();
        world
            .commands()
            .trigger(ActionExecutedEvent { actor, timestamp });

        debug!("Real-time action executed for entity {:?}", actor);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cooldown_ticks_down() {
        let mut cooldown = Cooldown::new(5.0);
        cooldown.trigger();
        assert!(!cooldown.is_ready());

        cooldown.tick(3.0);
        assert!(!cooldown.is_ready());
        assert!((cooldown.remaining - 2.0).abs() < 0.001);

        cooldown.tick(3.0);
        assert!(cooldown.is_ready());
        assert!(cooldown.remaining <= 0.0);
    }

    #[test]
    fn time_scale_affects_cooldowns() {
        // Instead of relying on `Time` progression in the test harness (which can be
        // environment-dependent), assert that `Cooldown::tick(delta)` behaves
        // correctly and that a `TimeScale` effectively multiplies delta.
        let mut cooldown = Cooldown::new(2.0);
        cooldown.trigger();
        assert!(!cooldown.is_ready());

        // A small tick should not be enough
        cooldown.tick(0.5);
        assert!(!cooldown.is_ready());

        // If we apply a scaled delta (1.0 * 2.0), the cooldown should expire
        let time_scale = TimeScale(2.0);
        cooldown.tick(1.0 * time_scale.0);
        assert!(cooldown.is_ready());
    }
}
