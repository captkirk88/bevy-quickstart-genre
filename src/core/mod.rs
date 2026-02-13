//! Core utilities and traits for building genre features with Bevy.

use bevy::prelude::*;
use std::collections::VecDeque;
use std::fmt::Debug;

pub mod prelude {
    pub use super::{QueuedAction, ActionPoints, ActionSystem, ActionTrait, Genre, GenrePlugin, Initiative, InitiativeOrder, Team, SkillSystem, SkillTrait, SkillQueue};
    pub use bevy::prelude::*;

    // Visibility API is commonly useful across genres (strategy, roguelike).
    pub use super::visibility::{FogOfWar, TileVisibility};

    #[cfg(feature = "rpg")]
    pub use super::system_params::Rpg;
    #[cfg(feature = "strategy")]
    pub use super::system_params::Strategy;
    #[cfg(feature = "automation")]
    pub use super::system_params::Automation;
    #[cfg(feature = "mystery")]
    pub use super::system_params::Mystery;
    #[cfg(feature = "simulation")]
    pub use super::system_params::Simulation;
    #[cfg(feature = "roguelike")]
    pub use super::system_params::Roguelike;
    #[cfg(feature = "adventure")]
    pub use super::system_params::Adventure;
    #[cfg(feature = "action")]
    pub use super::system_params::Action;
    #[cfg(feature = "idle")]
    pub use super::system_params::Idle;
}

pub mod system_params;

// Fog-of-war / visibility utilities moved into their own module so multiple
// genres can reuse them (strategy, roguelike, etc.).
pub mod visibility;


#[cfg(feature = "rpg")]
pub use system_params::Rpg;
#[cfg(feature = "strategy")]
pub use system_params::Strategy;
#[cfg(feature = "automation")]
pub use system_params::Automation;
#[cfg(feature = "mystery")]
pub use system_params::Mystery;
#[cfg(feature = "simulation")]
pub use system_params::Simulation;
#[cfg(feature = "roguelike")]
pub use system_params::Roguelike;
#[cfg(feature = "adventure")]
pub use system_params::Adventure;
#[cfg(feature = "action")]
pub use system_params::Action;
#[cfg(feature = "idle")]
pub use system_params::Idle;

/// A lightweight marker for game "teams" or factions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub struct Team(pub u32);

/// A small action queue resource useful for action/rts genres.
#[derive(Default, Resource)]
pub struct ActionQueue {
    actions: VecDeque<ActionEntry>,
}

pub struct ActionEntry {
    actor: Entity,
    cost: i32,
    description: String,
    runner: Box<dyn FnMut(&mut World) + Send + Sync>,
}

impl std::fmt::Debug for ActionQueue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ActionQueue")
            .field("len", &self.actions.len())
            .finish()
    }
}

/// Simple action representation; games will typically extend/replace this.
/// An item queued for later execution. Renamed from `Action` to make the intent clearer.
#[derive(Debug, Clone)]
pub struct QueuedAction {
    pub actor: Entity,
    pub cost: i32,
    pub description: String,
}

/// A boxed Bevy system ready to be queued as an action.
///
/// Use [`ActionSystem::new`] to wrap any closure or function that is a valid Bevy system.
///
/// # Example
/// ```ignore
/// ActionSystem::new(move |mut query: Query<&mut Health>| {
///     // system logic here
/// })
/// ```
pub struct ActionSystem(Box<dyn System<In = (), Out = ()> + Send + Sync>);

impl ActionSystem {
    /// Wrap a Bevy system (closure or function) into an ActionSystem.
    ///
    /// This erases the internal marker type that Bevy uses for `IntoSystem`.
    pub fn new<S, M>(system: S) -> Self
    where
        S: IntoSystem<(), (), M> + Send + Sync + 'static,
        M: 'static,
    {
        Self(Box::new(IntoSystem::into_system(system)))
    }
}

/// A trait for actions that can be queued and processed with a custom system.
///
/// Return an [`ActionSystem`] from `system()` by calling [`ActionSystem::new`]
/// with your closure.
///
/// # Example
/// ```ignore
/// impl ActionTrait for MyAction {
///     fn actor(&self) -> Entity { self.entity }
///     fn cost(&self) -> i32 { 2 }
///     fn description(&self) -> &str { "My custom action" }
///     fn system(self) -> ActionSystem {
///         ActionSystem::new(move |mut query: Query<&mut Health>| {
///             // Your system logic here
///         })
///     }
/// }
/// ```
pub trait ActionTrait {
    fn actor(&self) -> Entity;
    fn cost(&self) -> i32;
    fn description(&self) -> &str;

    /// Get the system to run for this action.
    fn system(self) -> ActionSystem;
}

/// A generic trait representing a 'genre' that can register itself with a Bevy `App`.
pub trait Genre: Send + Sync + 'static {
    /// Called to configure the `App` when the genre is enabled.
    fn build(&self, app: &mut App);
}

/// Adapter to make any `Genre` implement Bevy's `Plugin` so it can be added to `App`.
pub struct GenrePlugin<T: Genre>(pub T);

impl <T: Genre + Default> Default for GenrePlugin<T> {
    fn default() -> Self {
        Self(T::default())
    }
}

impl<T: Genre> Plugin for GenrePlugin<T> {
    fn build(&self, app: &mut App) {
        self.0.build(app);
    }
}

impl ActionQueue {
    pub fn push<A: ActionTrait>(&mut self, action: A) {
        let actor = action.actor();
        let cost = action.cost();
        let description = action.description().to_string();
        let ActionSystem(mut sys) = action.system();
        let mut initialized = false;

        let runner: Box<dyn FnMut(&mut World) + Send + Sync> = Box::new(move |world: &mut World| {
            if !initialized {
                sys.initialize(world);
                initialized = true;
            }
            let _ = sys.run((), world);
            sys.apply_deferred(world);
        });

        self.actions.push_back(ActionEntry {
            actor,
            cost,
            description,
            runner,
        });
    }
    
    pub fn pop(&mut self) -> Option<ActionEntry> {
        self.actions.pop_front()
    }

    pub fn is_empty(&self) -> bool {
        self.actions.is_empty()
    }

    pub fn len(&self) -> usize {
        self.actions.len()
    }
}

impl ActionEntry {
    pub fn actor(&self) -> Entity {
        self.actor
    }
    
    pub fn cost(&self) -> i32 {
        self.cost
    }

    pub fn description(&self) -> &str {
        &self.description
    }
    
    pub fn run(&mut self, world: &mut World) {
        (self.runner)(world);
    }
}

/// A boxed Bevy system ready to be queued and executed as a skill.
pub struct SkillSystem(Box<dyn System<In = (), Out = ()> + Send + Sync>);

impl SkillSystem {
    /// Wrap a Bevy system (closure or function) into a SkillSystem.
    ///
    /// This erases the internal marker type that Bevy uses for `IntoSystem`.
    pub fn new<S, M>(system: S) -> Self
    where
        S: IntoSystem<(), (), M> + Send + Sync + 'static,
        M: 'static,
    {
        Self(Box::new(IntoSystem::into_system(system)))
    }
}

/// A trait for skills (similar to `ActionTrait`) that can be queued and executed.
pub trait SkillTrait {
    /// The entity that performs the skill.
    fn actor(&self) -> Entity;
    /// The mana/cost of the skill.
    fn cost(&self) -> i32;
    /// Optional cooldown in seconds for this skill.
    fn cooldown(&self) -> f32 { 0.0 }
    /// Human-readable description of the skill.
    fn description(&self) -> &str;

    /// Get the system to run for this skill.
    fn system(self) -> SkillSystem;
}

/// A small queue for skills to be processed in real-time.
#[derive(Default, Resource)]
pub struct SkillQueue {
    skills: VecDeque<SkillEntry>,
}

pub struct SkillEntry {
    actor: Entity,
    cost: i32,
    description: String,
    runner: Box<dyn FnMut(&mut World) + Send + Sync>,
}

impl SkillQueue {
    pub fn push<S: SkillTrait>(&mut self, skill: S) {
        let actor = skill.actor();
        let cost = skill.cost();
        let description = skill.description().to_string();
        let SkillSystem(mut sys) = skill.system();
        let mut initialized = false;

        let runner: Box<dyn FnMut(&mut World) + Send + Sync> = Box::new(move |world: &mut World| {
            if !initialized {
                sys.initialize(world);
                initialized = true;
            }
            let _ = sys.run((), world);
            sys.apply_deferred(world);
        });

        self.skills.push_back(SkillEntry { actor, cost, description, runner });
    }

    pub fn pop(&mut self) -> Option<SkillEntry> {
        self.skills.pop_front()
    }

    pub fn is_empty(&self) -> bool { self.skills.is_empty() }

    pub fn len(&self) -> usize { self.skills.len() }
}

impl SkillEntry {
    pub fn actor(&self) -> Entity { self.actor }
    pub fn cost(&self) -> i32 { self.cost }
    pub fn description(&self) -> &str { &self.description }

    pub fn run(&mut self, world: &mut World) { (self.runner)(world); }
}

/// Process one skill per frame (run as a system using exclusive world access).
pub fn process_skill_queue_system(world: &mut World) {
    let skill = {
        let mut queue = world.resource_mut::<SkillQueue>();
        queue.pop()
    };

    if let Some(mut skill_entry) = skill {
        let actor = skill_entry.actor();
        skill_entry.run(world);
        debug!("Skill executed for entity {:?}", actor);
    }
}

/// Initiative value for ordering actors in initiative-based systems.
#[derive(Debug, Clone, Copy, Component, Default)]
pub struct Initiative(pub f32);

/// Action points awarded to actors (useful for turn-based or action economies).
#[derive(Debug, Clone, Copy, Component, Default)]
pub struct ActionPoints(pub i32);

/// A computed initiative order based on current entities with `Initiative`.
#[derive(Debug, Default, Resource)]
pub struct InitiativeOrder(pub VecDeque<Entity>);

impl InitiativeOrder {
    /// Rebuild the initiative order from the World via a Query.
    pub fn rebuild(&mut self, query: Query<(Entity, &Initiative)>) {
        let mut vec: Vec<(Entity, f32)> = query.iter().map(|(e, i)| (e, i.0)).collect();
        // higher initiative acts first
        vec.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        self.0 = vec.into_iter().map(|(e, _)| e).collect();
    }

    /// Pop the front of the initiative order, returning the next actor to act.
    pub fn pop_front(&mut self) -> Option<Entity> {
        self.0.pop_front()
    }

    /// Add an entity to the back of the initiative order (e.g. for new spawns or after acting).
    pub fn push_back(&mut self, e: Entity) {
        self.0.push_back(e)
    }

    /// Peek at the front of the initiative order without modifying it.
    pub fn peek_front(&self) -> Option<Entity> {
        self.0.front().copied()
    }

    /// Check if the initiative order is empty.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// A small manager that keeps `InitiativeOrder` up-to-date.
#[derive(Default)]
pub struct InitiativeManager;

impl Genre for InitiativeManager {
    fn build(&self, app: &mut App) {
        app.init_resource::<InitiativeOrder>()
            .add_systems(Update, rebuild_initiative_system);
    }
}

fn rebuild_initiative_system(mut order: ResMut<InitiativeOrder>, query: Query<(Entity, &Initiative)>) {
    order.rebuild(query);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initiative_order_sorted() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_systems(Update, rebuild_initiative_system);
        app.init_resource::<InitiativeOrder>();

        let a = app.world_mut().spawn((Initiative(10.0_f32),)).id();
        let b = app.world_mut().spawn((Initiative(20.0_f32),)).id();
        let c = app.world_mut().spawn((Initiative(15.0_f32),)).id();

        app.update();

        let order = app.world().get_resource::<InitiativeOrder>().unwrap();
        let ids: Vec<_> = order.0.iter().copied().collect();
        assert_eq!(ids, vec![b, c, a]);
    }

    #[test]
    fn action_points_basic() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);

        let ent = app.world_mut().spawn((ActionPoints(3_i32),)).id();

        // simple system that consumes AP
        app.add_systems(Update, |mut query: Query<&mut ActionPoints>| {
            for mut ap in query.iter_mut() {
                ap.0 -= 1;
            }
        });

        app.update();
        let ap = app.world().get::<ActionPoints>(ent).unwrap();
        assert_eq!(ap.0, 2);
    }

    #[test]
    fn skill_queue_runs_skill_system() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);

        // Create entities: caster and target
        let caster = app.world_mut().spawn((Team(1),)).id();
        #[derive(Component)] struct TestHealth(i32);
        let target = app.world_mut().spawn((TestHealth(50_i32),)).id();

        // Define a simple skill struct
        struct FireballSkill {
            attacker: Entity,
            target: Entity,
        }

        impl SkillTrait for FireballSkill {
            fn actor(&self) -> Entity { self.attacker }
            fn cost(&self) -> i32 { 5 }
            fn description(&self) -> &str { "Fireball" }
            fn system(self) -> SkillSystem {
                SkillSystem::new(move |mut query: Query<&mut TestHealth>| {
                    if let Ok(mut h) = query.get_mut(self.target) {
                        h.0 -= 10;
                    }
                })
            }
        }

        // Push the skill into the queue
        app.init_resource::<SkillQueue>();
        {
            let mut q = app.world_mut().resource_mut::<SkillQueue>();
            q.push(FireballSkill { attacker: caster, target });
        }

        // Run the process system once
        process_skill_queue_system(app.world_mut());

        // Verify target health decreased
        let h = app.world().get::<TestHealth>(target).unwrap();
        assert_eq!(h.0, 40);
    }
}
