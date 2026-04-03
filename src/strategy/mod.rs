use crate::core::Genre;
use bevy::prelude::*;

pub mod prelude {
    pub use super::{StrategyGenre, StrategyResource, Territory};
}

/// A strategic resource owned by a team/faction. Generic over the resource ID
/// type (defaults to `String`).
#[derive(Debug, Clone, Component)]
pub struct StrategyResource<R = String> {
    pub resource_type: R,
    pub amount: i64,
    pub capacity: Option<i64>,
    pub per_turn_income: i64,
}

impl<R> StrategyResource<R>
where
    R: Clone + PartialEq + Eq + std::fmt::Debug + Send + Sync + 'static,
{
    pub fn new(resource_type: R, amount: i64) -> Self {
        Self {
            resource_type,
            amount,
            capacity: None,
            per_turn_income: 0,
        }
    }

    pub fn with_capacity(mut self, capacity: i64) -> Self {
        self.capacity = Some(capacity);
        self
    }
    pub fn with_income(mut self, income: i64) -> Self {
        self.per_turn_income = income;
        self
    }

    /// Apply per-turn income, respecting capacity limits.
    pub fn tick_income(&mut self) {
        self.amount += self.per_turn_income;
        if let Some(cap) = self.capacity {
            self.amount = self.amount.min(cap);
        }
    }
}

/// Territory control marker.
#[derive(Debug, Clone, Copy, Component)]
pub struct Territory {
    pub controlling_team: Option<u32>,
    pub contested: bool,
}

impl Default for Territory {
    fn default() -> Self {
        Self {
            controlling_team: None,
            contested: false,
        }
    }
}

#[derive(Default)]
pub struct StrategyGenre;

// Events for unit lifecycle and combat
#[derive(Debug, Clone, Event)]
pub struct UnitCreatedEvent {
    pub entity: Entity,
    pub building: Option<Entity>,
}
#[derive(Debug, Clone, Event)]
pub struct UnitMovedEvent {
    pub entity: Entity,
    pub to: Vec3,
}
#[derive(Debug, Clone, Event)]
pub struct UnitAttackedEvent {
    pub attacker: Entity,
    pub target: Entity,
    pub damage: i32,
}

impl Genre for StrategyGenre {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, resource_income_system)
            .add_systems(Update, update_fog_of_war_system)
            .add_systems(Update, strategy_production_system)
            .add_systems(Update, strategy_unit_movement_system)
            .add_systems(Update, strategy_combat_system);
    }
}

/// Process resource income each frame (should typically be triggered per-turn instead).
fn resource_income_system(query: Query<&StrategyResource>) {
    for resource in query.iter() {
        // In a real game, this would be triggered per-turn, not per-frame
        // For now, this demonstrates the system structure
        let _ = &resource.per_turn_income; // Access to show it's available
    }
}

/// Update fog of war based on unit positions and sight ranges.
fn update_fog_of_war_system(
    _tiles: Query<(Entity, &mut crate::core::visibility::FogOfWar)>,
    _units: Query<(Entity, &Transform, &crate::core::Team)>,
) {
    // In a real implementation:
    // 1. Reset all Visible tiles to Explored for each team
    // 2. For each unit, mark tiles within sight range as Visible for that unit's team
    // 3. Update render state based on visibility
}

// --- Minimal strategy-unit systems (generic, testable) ---

/// A small, generic unit type usable by strategy systems.
#[derive(Debug, Clone, Component)]
pub struct StrategyUnit {
    pub name: String,
    pub speed: f32,
    pub attack_damage: i32,
    pub attack_range: f32,
}

/// Simple health component for units.
#[derive(Debug, Clone, Component)]
pub struct Health(pub i32);

/// Move target for a unit (world position).
#[derive(Debug, Clone, Component)]
pub struct MoveTo(pub Vec3);

/// Attack target wrapper component (entity target).
#[derive(Debug, Clone, Component)]
pub struct AttackTarget(pub Entity);

/// Production building component (lightweight description of what to produce).
#[derive(Debug, Clone, Component)]
pub struct ProductionBuilding {
    pub unit_type: String,
    pub production_time: f32,
}

/// Per-building production state.
#[derive(Debug, Clone, Component, Default)]
pub struct ProductionState {
    pub remaining: f32,
}

/// Production system: processes `ProductionBuilding` entities and spawns `StrategyUnit`s when
/// their `production_time` elapses. Emits `UnitCreatedEvent`.
fn strategy_production_system(
    mut commands: Commands,
    time: Res<Time>,
    mut buildings: Query<(Entity, &ProductionBuilding, Option<&mut ProductionState>)>,
) {
    for (entity, building, maybe_state) in buildings.iter_mut() {
        // Use a dynamic per-building timer stored in `ProductionState`.
        // If not present, initialize it to the building's production_time.
        if maybe_state.is_none() {
            commands.entity(entity).insert(ProductionState {
                remaining: building.production_time,
            });
            continue;
        }

        if let Some(mut ps) = maybe_state {
            ps.remaining -= time.delta_secs();

            if ps.remaining <= 0.0 {
                // Spawn a unit
                let new_ent = commands
                    .spawn((
                        StrategyUnit {
                            name: building.unit_type.clone(),
                            speed: 5.0,
                            attack_damage: 5,
                            attack_range: 1.5,
                        },
                        Health(30),
                        crate::core::Team(0),
                        Transform::default(),
                    ))
                    .id();

                commands.trigger(UnitCreatedEvent {
                    entity: new_ent,
                    building: Some(entity),
                });

                // reset timer
                commands.entity(entity).insert(ProductionState {
                    remaining: building.production_time,
                });
            }
        }
    }
}

/// Move units towards their `MoveTo` target. Emits `UnitMovedEvent` when a unit reaches its target.
fn strategy_unit_movement_system(
    time: Res<Time>,
    mut units: Query<(Entity, &StrategyUnit, &mut Transform, Option<&MoveTo>)>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    for (entity, unit, mut transform, target) in units.iter_mut() {
        if let Some(t) = target {
            let dir = (t.0 - transform.translation).normalize_or_zero();
            transform.translation += dir * unit.speed * dt;
            if transform.translation.distance(t.0) < 0.1 {
                commands.trigger(UnitMovedEvent {
                    entity,
                    to: transform.translation,
                });
            }
        }
    }
}

/// Combat system: units with `AttackTarget` will deal damage to the target's `Health` and emit `UnitAttackedEvent`.
fn strategy_combat_system(
    mut commands: Commands,
    mut units: Query<(Entity, &StrategyUnit, Option<&AttackTarget>)>,
    mut healths: Query<&mut Health>,
) {
    let mut actions = Vec::new();
    for (entity, unit, target) in units.iter_mut() {
        if let Some(t) = target {
            actions.push((entity, t.0, unit.attack_damage));
        }
    }

    for (attacker, target, damage) in actions {
        if let Ok(mut h) = healths.get_mut(target) {
            h.0 -= damage;
            commands.trigger(UnitAttackedEvent {
                attacker,
                target,
                damage,
            });
            if h.0 <= 0 {
                commands.entity(target).despawn();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq)]
    enum ResKind {
        Gold,
        Food,
    }

    #[test]
    fn strategy_resource_generic_enum() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);

        // spawn a StrategyResource using a custom enum as the ID
        app.world_mut()
            .spawn((StrategyResource::<ResKind>::new(ResKind::Gold, 10).with_income(2),));

        app.add_systems(Update, |mut q: Query<&mut StrategyResource<ResKind>>| {
            for mut r in q.iter_mut() {
                assert_eq!(r.resource_type, ResKind::Gold);
                r.tick_income();
                assert_eq!(r.amount, 12);
            }
        });

        app.update();
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct ResKey(String);

    #[test]
    fn strategy_resource_generic_newtype() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);

        app.world_mut().spawn((
            StrategyResource::<ResKey>::new(ResKey("mana".to_string()), 5).with_capacity(10),
        ));

        app.add_systems(Update, |q: Query<&StrategyResource<ResKey>>| {
            for r in q.iter() {
                assert_eq!(r.resource_type.0, "mana");
                assert_eq!(r.capacity, Some(10));
            }
        });

        app.update();
    }
}
