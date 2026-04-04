//! Core utilities and traits for building genre features with Bevy.

use bevy::prelude::*;
use std::collections::VecDeque;
use std::fmt::Debug;

mod dice;
pub use dice::Dice;

pub mod prelude {
    pub use super::{
        ActionPoints, ActionSystem, ActionTrait, Genre, GenrePlugin, Initiative, InitiativeOrder,
        QueuedAction, SkillSystem, SkillTrait, Skills, Team, dice::Dice,
    };

    // Visibility API is commonly useful across genres (strategy, roguelike).
    pub use super::visibility::{FogOfWar, TileVisibility};

    #[cfg(feature = "action")]
    pub use super::system_params::Action;
    #[cfg(feature = "adventure")]
    pub use super::system_params::Adventure;
    #[cfg(feature = "automation")]
    pub use super::system_params::Automation;
    #[cfg(feature = "card")]
    pub use super::system_params::Cards;
    #[cfg(feature = "idle")]
    pub use super::system_params::Idle;
    #[cfg(feature = "mystery")]
    pub use super::system_params::Mystery;
    #[cfg(feature = "quest")]
    pub use super::system_params::Quest;
    #[cfg(feature = "roguelike")]
    pub use super::system_params::Roguelike;
    #[cfg(feature = "rpg")]
    pub use super::system_params::Rpg;
    #[cfg(feature = "strategy")]
    pub use super::system_params::Strategy;
}

pub mod system_params;

// Fog-of-war / visibility utilities moved into their own module so multiple
// genres can reuse them (strategy, roguelike, etc.).
pub mod visibility;

#[cfg(feature = "action")]
pub use system_params::Action;
#[cfg(feature = "adventure")]
pub use system_params::Adventure;
#[cfg(feature = "automation")]
pub use system_params::Automation;
#[cfg(feature = "card")]
pub use system_params::Cards;
#[cfg(feature = "idle")]
pub use system_params::Idle;
#[cfg(feature = "mystery")]
pub use system_params::Mystery;
#[cfg(feature = "quest")]
pub use system_params::Quest;
#[cfg(feature = "roguelike")]
pub use system_params::Roguelike;
#[cfg(feature = "rpg")]
pub use system_params::Rpg;
#[cfg(feature = "strategy")]
pub use system_params::Strategy;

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
    /// The entity that performs the action.
    fn actor(&self) -> Entity;
    /// The cost of the action (e.g. action points, mana, etc.).
    fn cost(&self) -> i32;
    /// Human-readable description of the action (for UI, logs, etc.).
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

impl<T: Genre + Default> Default for GenrePlugin<T> {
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
    /// Push a new action into the queue.
    pub fn push<A: ActionTrait>(&mut self, action: A) {
        let actor = action.actor();
        let cost = action.cost();
        let description = action.description().to_string();
        let ActionSystem(mut sys) = action.system();
        let mut initialized = false;

        let runner: Box<dyn FnMut(&mut World) + Send + Sync> =
            Box::new(move |world: &mut World| {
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

    /// Run this `SkillSystem` immediately using exclusive `World` access.
    ///
    /// Convenience helper so callers outside this crate (integration tests, examples)
    /// can execute the boxed system without needing access to the inner tuple field.
    pub fn run_in_world(mut self, world: &mut World) {
        self.0.initialize(world);
        let _ = self.0.run((), world);
        self.0.apply_deferred(world);
    }
}

/// A trait for skills (similar to `ActionTrait`) that can be stored on entities and executed.
/// Implementations should not assume ownership of an `actor` field — the actor is the entity
/// that owns the `Skills` component. `SkillTrait` is object-safe so it can be stored as a
/// trait object inside the `Skills` component.
pub trait SkillTrait: Send + Sync {
    /// The mana/cost of the skill.
    fn cost(&self) -> i32;
    /// Optional cooldown in seconds for this skill.
    fn cooldown(&self) -> f32 {
        0.0
    }
    /// Human-readable description of the skill.
    fn description(&self) -> &str;

    /// Build the `SkillSystem` for this skill for `actor`.
    ///
    /// This takes `&self` (object-safe) and must capture any needed state by value into the
    /// returned system closure.
    fn system(&self, actor: Entity) -> SkillSystem;
}

/// A component that holds a FIFO list of skills for an entity. Each skill is stored as a
/// boxed trait object so skills are owned by the entity and executed with that entity as the
/// actor.
pub struct SkillEntry {
    pub skill: Box<dyn SkillTrait + Send + Sync>,
    /// persistent == true means this is an ability template attached to an actor and
    /// should NOT be removed after being executed; persistent == false means this is
    /// a one-shot usage (queued) and will be removed after processing.
    pub persistent: bool,
}

impl SkillEntry {
    pub fn new<S: SkillTrait + Send + Sync + 'static>(skill: S, persistent: bool) -> Self {
        Self {
            skill: Box::new(skill),
            persistent,
        }
    }
}

#[derive(Component, Default)]
pub struct Skills(pub Vec<SkillEntry>);

impl Skills {
    /// Add a persistent ability to the actor (won't be removed after execution).
    pub fn push<S: SkillTrait + Send + Sync + 'static>(&mut self, skill: S) {
        self.0.push(SkillEntry::new(skill, true));
    }

    /// Enqueue a one-shot skill usage for the actor (will be removed after it runs).
    pub fn push_temp<S: SkillTrait + Send + Sync + 'static>(&mut self, skill: S) {
        self.0.push(SkillEntry::new(skill, false));
    }

    /// Pop the next one-shot usage (FIFO among one-shot entries). Persistent entries
    /// are skipped and not removed by this method.
    pub fn pop_front(&mut self) -> Option<Box<dyn SkillTrait + Send + Sync>> {
        if let Some(pos) = self.0.iter().position(|e| !e.persistent) {
            Some(self.0.remove(pos).skill)
        } else {
            None
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }
}

/// Process one skill per entity per frame. For each entity that has a `Skills` component
/// pop the next skill (FIFO) and execute it using the entity as the `actor`.
pub fn process_skill_queue_system(world: &mut World) {
    // First pass: collect one skill (if any) from each entity into a temporary list
    let mut to_run: Vec<(Entity, Box<dyn SkillTrait + Send + Sync>)> = Vec::new();
    {
        let mut query = world.query::<(Entity, &mut Skills)>();
        for (entity, mut skills) in query.iter_mut(world) {
            if let Some(skill_box) = skills.pop_front() {
                to_run.push((entity, skill_box));
            }
        }
    }

    // Second pass: execute collected skill systems (no overlapping world borrows)
    for (entity, skill_box) in to_run {
        let SkillSystem(mut sys) = skill_box.system(entity);
        sys.initialize(world);
        let _ = sys.run((), world);
        sys.apply_deferred(world);
        debug!("Skill executed for entity {:?}", entity);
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

fn rebuild_initiative_system(
    mut order: ResMut<InitiativeOrder>,
    query: Query<(Entity, &Initiative)>,
) {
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

        // Create entities: caster (with Skills) and target
        let caster = app.world_mut().spawn((Team(1), Skills::default())).id();
        #[derive(Component)]
        struct TestHealth(i32);
        let target = app.world_mut().spawn((TestHealth(50_i32),)).id();

        // Define a simple skill struct (does not store the actor)
        struct FireballSkill {
            target: Entity,
        }

        impl SkillTrait for FireballSkill {
            fn cost(&self) -> i32 {
                5
            }
            fn description(&self) -> &str {
                "Fireball"
            }
            fn system(&self, _actor: Entity) -> SkillSystem {
                let target = self.target;
                SkillSystem::new(move |mut query: Query<&mut TestHealth>| {
                    if let Ok(mut h) = query.get_mut(target) {
                        h.0 -= 10;
                    }
                })
            }
        }

        // Enqueue a one-shot usage onto the caster's Skills component
        {
            let mut em = app.world_mut().entity_mut(caster);
            em.get_mut::<Skills>()
                .unwrap()
                .push_temp(FireballSkill { target });
        }

        // Run the process system once (consumes one-shot usages)
        process_skill_queue_system(app.world_mut());

        // Verify target health decreased
        let h = app.world().get::<TestHealth>(target).unwrap();
        assert_eq!(h.0, 40);

        // Ensure the one-shot usage was removed from the Skills list
        let em = app.world().entity(caster);
        let skills = em.get::<Skills>().unwrap();
        assert_eq!(skills.len(), 0);
    }
}
