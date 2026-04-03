use bevy::{ecs::system::SystemParam, prelude::*};

#[cfg(feature = "rpg")]
use crate::rpg::{Experience, Level, SkillTree};

#[cfg(feature = "rpg")]
#[derive(SystemParam)]
pub struct Rpg<'w, 's> {
    skill_tree: Res<'w, SkillTree>,
    // Component refs in Query data must be 'static, not 's
    xp_query: Query<'w, 's, (&'static Experience, &'static Level)>,
}

#[cfg(feature = "rpg")]
impl<'w, 's> Rpg<'w, 's> {
    /// Check if a skill exists in the `SkillTree` resource.
    pub fn has_skill(&self, id: &str) -> bool {
        self.skill_tree.has(id)
    }

    /// Compute total XP across all entities that have an `Experience` component.
    pub fn total_xp(&self) -> u64 {
        self.xp_query.iter().map(|(xp, _)| xp.0).sum()
    }
}

#[cfg(feature = "idle")]
use crate::subgenre::idle::{IdleCurrencyStore, IdleUpgrades};

#[cfg(feature = "idle")]
#[derive(SystemParam)]
pub struct Idle<'w> {
    wallet: ResMut<'w, IdleCurrencyStore>,
    upgrades: Res<'w, IdleUpgrades>,
}

#[cfg(feature = "idle")]
impl<'w> Idle<'w> {
    /// Credit currency to the player's wallet.
    pub fn credit(&mut self, key: impl Into<String>, amount: f64) {
        self.wallet.add(key.into(), amount);
    }

    /// Get the current balance of a currency.
    pub fn balance(&self, key: &str) -> f64 {
        self.wallet.balance(&key.to_string())
    }

    /// Get the current multiplier from upgrades, which could affect resource generation or other mechanics.
    pub fn multiplier(&self) -> f32 {
        self.upgrades.multiplier()
    }

    /// Attempt to spend currency; returns true if successful, false if insufficient funds.
    pub fn spend(&mut self, key: impl Into<String>, amount: f64) -> bool {
        self.wallet.spend(&key.into(), amount)
    }
}

// -- Genre SystemParams added below --

#[cfg(feature = "strategy")]
use crate::core::visibility::{FogOfWar, TileVisibility};
#[cfg(feature = "strategy")]
use crate::strategy::StrategyResource;

#[cfg(feature = "strategy")]
#[derive(SystemParam)]
pub struct Strategy<'w, 's> {
    resources: Query<'w, 's, &'static mut StrategyResource>,
    tiles: Query<'w, 's, (Entity, &'static mut FogOfWar)>,
}

#[cfg(feature = "strategy")]
impl<'w, 's> Strategy<'w, 's> {
    /// Sum of a given resource id (string) across the world.
    /// The `StrategyResource` component uses a generic identifier type but the
    /// project default is `String`, so this helper accepts `&str`.
    pub fn total_amount(&mut self, rtype: &str) -> i64 {
        self.resources
            .iter_mut()
            .filter(|r| r.resource_type == rtype)
            .map(|r| r.amount)
            .sum()
    }

    /// Apply per-turn income for all resources (convenience wrapper around `StrategyResource::tick_income`).
    pub fn tick_income(&mut self) {
        for mut r in self.resources.iter_mut() {
            r.tick_income();
        }
    }

    /// Set tile visibility for a specific tile and team.
    pub fn set_tile_visibility(&mut self, tile: Entity, team_id: u32, vis: TileVisibility) {
        if let Ok((_entity, mut f)) = self.tiles.get_mut(tile) {
            f.set_visibility(team_id, vis);
        }
    }
}

#[cfg(feature = "automation")]
use crate::automation::Inventory;

#[cfg(feature = "automation")]
#[derive(SystemParam)]
pub struct Automation<'w, 's> {
    inv: ResMut<'w, Inventory>,
    /// Belt query (entity + mutable belt) to allow attachment operations without external queries.
    belts: Query<'w, 's, (Entity, &'static mut crate::automation::Belt)>,
    /// Read-only transforms used for distance checks.
    transforms: Query<'w, 's, &'static Transform>,
    /// Global automation configuration (default distances, rates, etc.)
    config: Option<Res<'w, crate::automation::AutomationConfig>>,
    commands: Commands<'w, 's>,
    // Keep the `'s` lifetime referenced so the SystemParam derive is happy.
    _marker: std::marker::PhantomData<&'s ()>,
}

#[cfg(feature = "automation")]
impl<'w, 's> Automation<'w, 's> {
    /// Credit a product directly into inventory
    pub fn credit_product(&mut self, key: impl Into<String>, amount: i64) {
        self.inv.add_str(key, amount);
    }

    /// Helper: count machines by querying a provided machine Query in the calling system.
    /// Example: `fn sys(a: Automation, machines: Query<&MyMachine>) { assert!(a.count_machines(&machines) >= 1); }`
    pub fn count_machines<M>(&self, machines_q: Query<'w, 's, &'static M>) -> usize
    where
        M: Component,
    {
        machines_q.iter().count()
    }

    /// Attach an item transfer entity to a belt entity using this `Automation`'s internal queries.
    /// Delegates to `crate::automation::attach_item_transfer_to_belt` for the actual attachment logic.
    /// Returns Err if belt/transfer missing or if distance > belt.max_attach_distance.
    pub fn attach_item_transfer(&mut self, belt: Entity, transfer: Entity) -> Result<(), String> {
        crate::automation::attach_item_transfer_to_belt(
            belt,
            transfer,
            &self.transforms,
            &mut self.belts,
            &mut self.commands,
            self.config.as_deref(),
        )
    }
}

#[cfg(feature = "mystery")]
use crate::mystery::{Clue, MysteryState};

#[cfg(feature = "mystery")]
#[derive(SystemParam)]
pub struct Mystery<'w, 's> {
    state: ResMut<'w, MysteryState>,
    clues: Query<'w, 's, (Entity, &'static Clue)>,
}

#[cfg(feature = "mystery")]
impl<'w, 's> Mystery<'w, 's> {
    /// How many clues have been discovered
    pub fn discovered_count(&self) -> usize {
        self.state.discovered_count()
    }

    /// Check if a clue has been discovered
    pub fn is_discovered(&self, id: &str) -> bool {
        self.state.is_discovered(&id.to_string())
    }

    /// Get all clue entities that haven't been discovered yet
    pub fn undiscovered_clues(&self) -> impl Iterator<Item = (Entity, &Clue)> {
        self.clues
            .iter()
            .filter(|(_, clue)| !self.state.is_discovered(&clue.id))
    }
}

#[cfg(feature = "roguelike")]
use crate::roguelike::{LootEntry, LootTable, ProcGenSeed};

#[cfg(feature = "roguelike")]
#[derive(SystemParam)]
pub struct Roguelike<'w> {
    loot: ResMut<'w, LootTable>,
    seed: ResMut<'w, ProcGenSeed>,
}

#[cfg(feature = "roguelike")]
impl<'w> Roguelike<'w> {
    pub fn add_entry(&mut self, entry: LootEntry) {
        self.loot.entries.push(entry);
    }

    /// Deterministic, simple roll based on the seed (MVP behavior)
    pub fn roll_loot(&mut self) -> Option<String> {
        if self.loot.entries.is_empty() {
            return None;
        }
        let idx = (self.seed.0 as usize) % self.loot.entries.len();
        let item = self.loot.entries[idx].item_id.clone();
        self.seed.0 = self.seed.0.wrapping_add(1);
        Some(item)
    }

    pub fn total_weight(&self) -> u32 {
        self.loot.total_weight()
    }
}

#[cfg(feature = "adventure")]
use crate::adventure::{Chapter, ChapterRequest};

#[cfg(feature = "adventure")]
#[derive(SystemParam)]
pub struct Adventure<'w, ChapterType: Default + Send + Sync + 'static> {
    chapter: ResMut<'w, Chapter<ChapterType>>,
    request: ResMut<'w, ChapterRequest<ChapterType>>,
}

#[cfg(feature = "adventure")]
impl<'w, ChapterType: Send + Sync + Default + Clone + std::fmt::Debug + 'static>
    Adventure<'w, ChapterType>
{
    pub fn current(&self) -> ChapterType {
        self.chapter.0.clone()
    }
    pub fn go_to(&mut self, n: ChapterType) {
        self.request.0 = Some(n);
    }
}

#[cfg(feature = "action")]
use crate::core::ActionQueue;

#[cfg(feature = "quest")]
use crate::quest::{QuestJournalAsset, QuestState};

#[cfg(feature = "action")]
#[derive(SystemParam)]
pub struct Action<'w> {
    queue: ResMut<'w, ActionQueue>,
}

#[cfg(feature = "action")]
impl<'w> Action<'w> {
    pub fn push_action<A: crate::core::ActionTrait>(&mut self, action: A) {
        self.queue.push(action);
    }
    pub fn len(&self) -> usize {
        self.queue.len()
    }
}

#[cfg(feature = "quest")]
#[derive(SystemParam)]
pub struct Quest<'w> {
    state: ResMut<'w, QuestState>,
}

#[cfg(feature = "quest")]
impl<'w> Quest<'w> {
    pub fn activate(&mut self, quest_id: &str) -> bool {
        self.state.activate(quest_id)
    }

    pub fn is_available(&self, quest_id: &str) -> bool {
        self.state.is_available(quest_id)
    }

    pub fn is_active(&self, quest_id: &str) -> bool {
        self.state.is_active(quest_id)
    }

    pub fn is_completed(&self, quest_id: &str) -> bool {
        self.state.is_completed(quest_id)
    }

    pub fn objective_completed(&self, quest_id: &str, objective_id: &str) -> bool {
        self.state.is_objective_completed(quest_id, objective_id)
    }

    pub fn export_journal(&self) -> QuestJournalAsset {
        QuestJournalAsset::from_state(&self.state)
    }

    pub fn import_journal(&mut self, journal: &QuestJournalAsset) {
        self.state.apply_journal(journal);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GenrePlugin;

    #[cfg(feature = "rpg")]
    #[test]
    fn rpg_param_works_in_system() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(crate::rpg::RpgGenre::default()));

        // Learn a skill and add XP
        app.world_mut()
            .resource_mut::<crate::rpg::SkillTree<String>>()
            .learn("fireball");
        app.world_mut()
            .spawn((crate::rpg::Experience(150_u64), crate::rpg::Level(1_u32)));

        // System using `RpgParam` SystemParam directly
        app.add_systems(Update, |r: Rpg| {
            assert!(r.has_skill("fireball"));
            assert!(r.total_xp() >= 150);
        });

        app.update();
    }

    #[cfg(feature = "strategy")]
    #[test]
    fn strategy_param_works() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(crate::strategy::StrategyGenre::default()));

        // spawn some resources
        app.world_mut().spawn(crate::strategy::StrategyResource {
            resource_type: "Gold".to_string(),
            amount: 100,
            capacity: None,
            per_turn_income: 0,
        });

        app.add_systems(
            Update,
            |resources_q: Query<&crate::strategy::StrategyResource>| {
                let total: i64 = resources_q
                    .iter()
                    .filter(|res| res.resource_type == "Gold")
                    .map(|r| r.amount)
                    .sum();
                assert!(total >= 100);
            },
        );

        app.update();
    }

    #[cfg(feature = "idle")]
    #[test]
    fn idle_param_credits() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(crate::subgenre::idle::IdleGenre::default()));

        app.add_systems(Update, |mut p: Idle| {
            p.credit("gold", 10.0);
            assert!(p.balance("gold") >= 10.0);
            assert!(p.multiplier() >= 1.0);
        });

        app.update();
    }

    #[cfg(feature = "strategy")]
    #[test]
    fn strategy_param_methods() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(crate::strategy::StrategyGenre::default()));

        // spawn resource with income
        app.world_mut().spawn(crate::strategy::StrategyResource {
            resource_type: "Gold".to_string(),
            amount: 0,
            capacity: None,
            per_turn_income: 5,
        });

        app.add_systems(Update, |mut s: Strategy| {
            s.tick_income();
            let total = s.total_amount("Gold");
            assert!(total >= 5);
        });

        app.update();
    }

    #[cfg(feature = "automation")]
    #[test]
    fn automation_param_methods() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(crate::automation::AutomationGenre::<
            crate::automation::Machine,
            crate::automation::Inventory,
        >::default()));

        app.world_mut().spawn(crate::automation::Machine {
            id: 1,
            production_rate: 10.0,
            product: "iron".to_string(),
        });

        app.add_systems(
            Update,
            |mut a: Automation, machines: Query<&crate::automation::Machine>| {
                // Count machines directly from the provided Query to avoid lifetime shims.
                let cnt = machines.iter().count();
                assert!(cnt >= 1);
                a.credit_product("iron", 3);
            },
        );

        app.update();

        let inv = app
            .world()
            .get_resource::<crate::automation::Inventory>()
            .unwrap();
        assert!(inv.get_str("iron") >= 3);
    }

    #[cfg(feature = "mystery")]
    #[test]
    fn mystery_param_methods() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(crate::mystery::MysteryGenre::<
            crate::mystery::Clue,
        >::default()));

        app.world_mut().spawn(crate::mystery::Clue {
            id: "c1".to_string(),
        });
        app.world_mut().spawn(crate::mystery::Clue {
            id: "c2".to_string(),
        });

        app.add_systems(Update, |m: Mystery| {
            assert_eq!(m.discovered_count(), 0, "No clues discovered yet");
            assert!(!m.is_discovered("c1"));
            let undiscovered = m.undiscovered_clues().count();
            assert_eq!(undiscovered, 2, "Should have 2 undiscovered clues");
        });

        app.update();
    }

    #[cfg(feature = "roguelike")]
    #[test]
    fn roguelike_param_methods() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        // Don't add the genre plugin here to avoid persistence plugin initialization complexity in tests.
        app.init_resource::<crate::roguelike::ProcGenSeed>();
        app.init_resource::<crate::roguelike::LootTable>();

        app.add_systems(Update, |mut r: Roguelike| {
            r.add_entry(crate::roguelike::LootEntry::common("gem"));
            let item = r.roll_loot();
            assert!(item.is_some());
        });

        app.update();
    }

    #[cfg(feature = "adventure")]
    #[test]
    fn adventure_param_methods() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(
            crate::adventure::AdventureGenre::<u32>::default(),
        ));

        app.add_systems(Update, |mut a: Adventure<u32>| {
            a.go_to(2);
        });

        app.update();

        let chap = app
            .world()
            .get_resource::<crate::adventure::Chapter<u32>>()
            .unwrap();
        assert_eq!(chap.0, 2);
    }

    #[cfg(feature = "action")]
    #[test]
    fn action_param_methods() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(crate::action::ActionGenre::default()));

        let ent = app.world_mut().spawn(()).id();

        app.add_systems(Update, move |mut a: Action| {
            struct TestAction {
                actor: Entity,
                cost: i32,
                description: String,
            }
            impl crate::core::ActionTrait for TestAction {
                fn actor(&self) -> Entity {
                    self.actor
                }
                fn cost(&self) -> i32 {
                    self.cost
                }
                fn description(&self) -> &str {
                    &self.description
                }
                fn system(self) -> crate::core::ActionSystem {
                    crate::core::ActionSystem::new(move || {})
                }
            }

            a.push_action(TestAction {
                actor: ent,
                cost: 1,
                description: "t".to_string(),
            });
            assert!(a.len() >= 1);
        });

        app.update();
    }

    #[cfg(feature = "quest")]
    #[test]
    fn quest_param_methods() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(bevy::asset::AssetPlugin::default());
        app.add_plugins(GenrePlugin(crate::quest::QuestGenre::default()));

        app.world_mut()
            .resource_mut::<crate::quest::QuestState>()
            .set_available("intro");

        app.add_systems(Update, |mut q: Quest| {
            assert!(q.is_available("intro"));
            assert!(q.activate("intro"));
            assert!(q.is_active("intro"));
            let journal = q.export_journal();
            assert!(journal.quests.contains_key("intro"));
        });

        app.update();
    }
}
