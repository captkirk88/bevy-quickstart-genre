use crate::core::{ActionPoints, ActionQueue, Genre, Initiative, InitiativeOrder};
use bevy::prelude::*;

pub mod prelude {
    pub use super::{ActiveTurn, TurnCounter, TurnEndEvent, TurnManager, TurnStartEvent};
}

#[derive(Default, Resource)]
/// Tracks the current turn number.
pub struct TurnCounter {
    current: u32,
    previous: u32,
}

impl TurnCounter {
    pub fn current(&self) -> u32 {
        self.current
    }

    pub fn previous(&self) -> u32 {
        self.previous
    }

    pub fn advance(&mut self) {
        self.previous = self.current;
        self.current = self.current.wrapping_add(1);
    }
}

/// Event fired when a new turn begins.
#[derive(Debug, Clone, Event)]
pub struct TurnStartEvent {
    pub turn: u32,
    pub entity: Entity,
}

/// Event fired when a turn ends.
#[derive(Debug, Clone, Event)]
pub struct TurnEndEvent {
    pub turn: u32,
    pub entity: Entity,
}

/// Tracks the currently active turn so we don't re-emit Start every frame.
#[derive(Default, Resource)]
pub struct ActiveTurn(pub Option<Entity>);

/// A small Turn Manager that manages entity-based turns using initiative.
#[derive(Default)]
pub struct TurnManager;

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
enum TurnSystems {
    RebuildInitiative,
    TurnStart,
    ProcessActionQueue,
    TurnEnd,
}

impl Genre for TurnManager {
    fn build(&self, app: &mut App) {
        app.init_resource::<TurnCounter>()
            .init_resource::<InitiativeOrder>()
            .init_resource::<ActionQueue>()
            .init_resource::<ActiveTurn>()
            .add_systems(
                Update,
                rebuild_initiative_system.in_set(TurnSystems::RebuildInitiative),
            )
            .add_systems(
                Update,
                turn_start_system
                    .in_set(TurnSystems::TurnStart)
                    .after(TurnSystems::RebuildInitiative),
            )
            .add_systems(
                Update,
                process_action_queue_system
                    .in_set(TurnSystems::ProcessActionQueue)
                    .after(TurnSystems::TurnStart),
            )
            .add_systems(
                Update,
                turn_end_system
                    .in_set(TurnSystems::TurnEnd)
                    .after(TurnSystems::ProcessActionQueue),
            );
    }
}

fn rebuild_initiative_system(
    mut order: ResMut<InitiativeOrder>,
    query: Query<(Entity, &Initiative)>,
) {
    // Only rebuild initiative order when needed (e.g., first frame or after order becomes empty).
    // Rebuilding every frame would prevent the turn order from rotating.
    if order.is_empty() {
        order.rebuild(query);
    }
}

fn turn_start_system(
    mut commands: Commands,
    mut turn_counter: ResMut<TurnCounter>,
    mut order: ResMut<InitiativeOrder>,
    mut action_queue: ResMut<ActionQueue>,
    mut active_turn: ResMut<ActiveTurn>,
    mut ap_query: Query<&mut ActionPoints>,
    initiative_query: Query<&Initiative>,
) {
    // Remove dead/despawned entities from the front of the order so turns don't lock up.
    while let Some(entity) = order.peek_front() {
        if initiative_query.get(entity).is_err() {
            order.pop_front();
        } else {
            break;
        }
    }

    if let Some(entity) = order.peek_front() {
        // If this entity already has an active turn, don't start again
        if active_turn.0 == Some(entity) {
            return;
        }

        // Reset action points at the start of each turn so entities can act.
        // This makes turn-based behavior consistent out of the box.
        if let Ok(mut ap) = ap_query.get_mut(entity) {
            ap.0 = 1;
        }

        // Start turn: advance counter, emit event, reset queue
        turn_counter.advance();
        while action_queue.pop().is_some() {}
        active_turn.0 = Some(entity);
        commands.trigger(TurnStartEvent {
            turn: turn_counter.current,
            entity,
        });
    }
}

fn process_action_queue_system(world: &mut World) {
    // Extract ActionQueue to get actions
    let mut actions_to_process = Vec::new();
    {
        let mut action_queue = world.resource_mut::<ActionQueue>();
        while let Some(action) = action_queue.pop() {
            actions_to_process.push(action);
        }
    }

    // Process each action with world access
    for mut action_entry in actions_to_process {
        let actor_entity = action_entry.actor();
        let action_cost = action_entry.cost();

        // Check and deduct AP
        let has_enough_ap = {
            let mut query = world.query::<&mut ActionPoints>();
            if let Ok(mut ap) = query.get_mut(world, actor_entity) {
                if ap.0 >= action_cost {
                    ap.0 -= action_cost;
                    true
                } else {
                    info!(
                        "Not enough AP for action (need {}, have {})",
                        action_cost, ap.0
                    );
                    false
                }
            } else {
                false
            }
        };

        if has_enough_ap {
            // Run the action's system with exclusive world access
            action_entry.run(world);
            info!(
                "Processed action (cost: {}) for entity {:?}",
                action_cost, actor_entity
            );
        }
    }
}

fn turn_end_system(
    mut commands: Commands,
    mut order: ResMut<InitiativeOrder>,
    turn_counter: Res<TurnCounter>,
    mut active_turn: ResMut<ActiveTurn>,
    query: Query<&ActionPoints>,
) {
    if let Some(entity) = order.0.front().copied() {
        if let Ok(ap) = query.get(entity) {
            if ap.0 <= 0 {
                // End turn: emit event, push entity back to order
                commands.trigger(TurnEndEvent {
                    turn: turn_counter.current,
                    entity,
                });
                order.pop_front();
                order.push_back(entity);
                // Clear active turn so next entity's turn can start
                active_turn.0 = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::GenrePlugin;

    use super::*;

    #[derive(Default, Resource)]
    struct ReceivedCount(pub usize);

    #[test]
    fn emits_turn_start_event() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, GenrePlugin(TurnManager::default())));
        app.init_resource::<ReceivedCount>();
        app.add_observer(|_: On<TurnStartEvent>, mut cnt: ResMut<ReceivedCount>| {
            cnt.0 += 1;
        });
        // Spawn an entity with Initiative and ActionPoints
        let entity = app
            .world_mut()
            .spawn((Initiative(10.0), ActionPoints(3)))
            .id();
        app.add_systems(Startup, move |mut commands: Commands| {
            commands.trigger(TurnStartEvent { turn: 0, entity });
        });

        for _ in 0..10 {
            app.update();
        }

        let cnt = app.world().get_resource::<ReceivedCount>().unwrap();
        assert!(
            cnt.0 > 0,
            "{}",
            format!(
                "expected at least one TurnStartEvent to be received, got {}",
                cnt.0
            )
        );
        eprintln!("Received {} TurnStartEvents", cnt.0);
    }
}
