use crate::core::Genre;
use bevy::prelude::*;

#[cfg(feature = "turn_based")]
use crate::core::ActionPoints;

#[cfg(feature = "turn_based")]
use crate::subgenre::turn_based::TurnStartEvent;

pub mod prelude {
    pub use super::{
        BaseActionPoints, Experience, Health, Level, Mana, SkillInfo, SkillTree, StatusEffect,
        StatusEffects,
    };
}

use std::collections::HashSet;

/// Health component for living entities.
#[derive(Debug, Clone, Copy, Component)]
pub struct Health(pub i32);

/// Maximum health for an entity.
#[derive(Debug, Clone, Copy, Component)]
pub struct MaxHealth(pub i32);

/// Mana component for magic-using entities.
#[derive(Debug, Clone, Copy, Component, Default)]
pub struct Mana(pub i32);

/// Maximum mana for an entity.
#[derive(Debug, Clone, Copy, Component, Default)]
pub struct MaxMana(pub i32);

/// Experience component for RPG entities.
#[derive(Debug, Default, Component)]
pub struct Experience(pub u64);

/// Level component for RPG entities.
#[derive(Debug, Default, Component)]
pub struct Level(pub u32);

/// Base action points granted at the start of each turn.
#[derive(Debug, Clone, Copy, Component)]
pub struct BaseActionPoints(pub i32);

impl Default for BaseActionPoints {
    fn default() -> Self {
        Self(3) // Default 3 AP per turn
    }
}

/// A status effect that can be applied to entities.
#[derive(Debug, Clone, Component)]
pub struct StatusEffect {
    pub name: String,
    pub duration: u32,
    pub effect_type: StatusEffectType,
}

/// Types of status effects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusEffectType {
    /// Damage over time (e.g., poison, burn)
    DamageOverTime(i32),
    /// Healing over time (e.g., regeneration)
    HealOverTime(i32),
    /// Stat buff (positive modifier)
    Buff(i32),
    /// Stat debuff (negative modifier)
    Debuff(i32),
    /// Stun - prevents actions
    Stun,
}

/// Container for multiple status effects on an entity.
#[derive(Debug, Clone, Component, Default)]
pub struct StatusEffects(pub Vec<StatusEffect>);

/// Simple skill metadata used by RPGs.
#[derive(Debug, Clone)]
pub struct SkillInfo {
    pub id: String,
    pub name: String,
    pub cost: i32,
    pub cooldown: f32,
    pub description: String,
}

/// A player's skill tree: unlocked skills by id.
/// Generic over the key type `K`. Defaults to `String` for convenience.
#[derive(Default, Resource)]
pub struct SkillTree<K = String>
where
    K: Eq + std::hash::Hash,
{
    pub unlocked: HashSet<K>,
}

impl<K> SkillTree<K>
where
    K: Eq + std::hash::Hash,
{
    /// Learn/unlock a skill with a key convertible into `K`.
    pub fn learn(&mut self, skill_id: impl Into<K>) {
        self.unlocked.insert(skill_id.into());
    }
}

// Convenience helpers for the common `String` key case
impl SkillTree<String> {
    /// Check membership by `&str` for `String`-backed skill trees.
    pub fn has(&self, skill_id: &str) -> bool {
        self.unlocked.contains(&skill_id.to_string())
    }
}

/// The default RPG feature set implemented as a Genre.
#[derive(Default)]
pub struct RpgGenre;

impl Genre for RpgGenre {
    fn build(&self, app: &mut App) {
        app.init_resource::<SkillTree>()
            .add_systems(Update, gain_xp_system)
            .add_systems(Update, clamp_health_system)
            .add_systems(Update, clamp_mana_system);

        // If the turn-based subgenre is enabled, allow users to hook into turn events
        #[cfg(feature = "turn_based")]
        {
            app.add_observer(rpg_on_turn_start);
            app.add_systems(Update, process_status_effects_system);
        }
    }
}

/// Clamp health to 0..=max_health range.
fn clamp_health_system(mut query: Query<(&mut Health, &MaxHealth)>) {
    for (mut health, max_health) in query.iter_mut() {
        health.0 = health.0.clamp(0, max_health.0);
    }
}

/// Clamp mana to 0..=max_mana range.
fn clamp_mana_system(mut query: Query<(&mut Mana, &MaxMana)>) {
    for (mut mana, max_mana) in query.iter_mut() {
        mana.0 = mana.0.clamp(0, max_mana.0);
    }
}

#[cfg(feature = "turn_based")]
fn rpg_on_turn_start(
    ev: On<TurnStartEvent>,
    mut query: Query<(
        &mut ActionPoints,
        Option<&BaseActionPoints>,
        Option<&StatusEffects>,
    )>,
) {
    let entity = ev.entity;

    if let Ok((mut ap, base_ap, status_effects)) = query.get_mut(entity) {
        // Check if stunned - stunned entities get 0 AP
        let is_stunned = status_effects
            .map(|effects| {
                effects
                    .0
                    .iter()
                    .any(|e| e.effect_type == StatusEffectType::Stun)
            })
            .unwrap_or(false);

        if is_stunned {
            ap.0 = 0;
            debug!("Entity {:?} is stunned and cannot act this turn!", entity);
        } else {
            // Grant action points based on BaseActionPoints or default
            let base = base_ap.map(|b| b.0).unwrap_or(3);
            ap.0 = base;
            debug!(
                "Entity {:?} granted {} action points for turn {}",
                entity, base, ev.turn
            );
        }
    }
}

#[cfg(feature = "turn_based")]
fn process_status_effects_system(mut query: Query<(Entity, &mut Health, &mut StatusEffects)>) {
    for (entity, mut health, mut effects) in query.iter_mut() {
        // Process each status effect
        for effect in effects.0.iter() {
            match effect.effect_type {
                StatusEffectType::DamageOverTime(damage) => {
                    health.0 -= damage;
                    debug!(
                        "Entity {:?} takes {} damage from {}",
                        entity, damage, effect.name
                    );
                }
                StatusEffectType::HealOverTime(heal) => {
                    health.0 += heal;
                    debug!("Entity {:?} heals {} from {}", entity, heal, effect.name);
                }
                _ => {} // Buffs/debuffs/stun are handled elsewhere
            }
        }

        // Decrement durations and remove expired effects
        effects.0.retain_mut(|effect| {
            if effect.duration > 0 {
                effect.duration -= 1;
                true
            } else {
                debug!(
                    "Status effect '{}' expired on entity {:?}",
                    effect.name, entity
                );
                false
            }
        });
    }
}

fn gain_xp_system(mut query: Query<(&mut Experience, &mut Level)>) {
    for (mut xp, mut level) in query.iter_mut() {
        if xp.0 >= 100 {
            xp.0 -= 100;
            level.0 += 1;
            debug!("Level up! New level = {}", level.0);
        }
    }
}

#[cfg(test)]
mod skill_tests {
    use super::*;
    use crate::GenrePlugin;
    use crate::core::{SkillSystem, SkillTrait, Skills, process_skill_queue_system};

    #[test]
    fn fireball_skill_reduces_health_and_mana() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(RpgGenre::default()));

        // Spawn caster with Mana and an empty Skills component, plus target with Health
        let caster = app
            .world_mut()
            .spawn((Mana(50_i32), Skills::default()))
            .id();
        let target = app.world_mut().spawn((Health(60_i32),)).id();

        // Define Fireball skill (no attacker field)
        struct Fireball {
            target: Entity,
        }
        impl SkillTrait for Fireball {
            fn cost(&self) -> i32 {
                10
            }
            fn description(&self) -> &str {
                "Fireball"
            }
            fn system(&self, actor: Entity) -> SkillSystem {
                let target = self.target;
                SkillSystem::new(
                    move |mut mana_q: Query<&mut Mana>, mut health_q: Query<&mut Health>| {
                        if let Ok(mut man) = mana_q.get_mut(actor) {
                            if man.0 >= 10 {
                                man.0 -= 10;
                                if let Ok(mut h) = health_q.get_mut(target) {
                                    h.0 -= 15;
                                }
                            }
                        }
                    },
                )
            }
        }

        // Enqueue a one-shot usage on caster's Skills and process it
        {
            let mut em = app.world_mut().entity_mut(caster);
            em.get_mut::<Skills>()
                .unwrap()
                .push_temp(Fireball { target });
        }

        process_skill_queue_system(app.world_mut());

        // Check results
        let mana = app.world().get::<Mana>(caster).unwrap();
        let health = app.world().get::<Health>(target).unwrap();
        assert_eq!(mana.0, 40);
        assert_eq!(health.0, 45);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_up_on_xp() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_systems(Update, gain_xp_system);

        let entity = app
            .world_mut()
            .spawn((Experience(200_u64), Level(1_u32)))
            .id();
        app.update();

        let xp = app.world().get::<Experience>(entity).unwrap();
        let level = app.world().get::<Level>(entity).unwrap();
        assert_eq!(xp.0, 100);
        assert_eq!(level.0, 2);
    }
}
