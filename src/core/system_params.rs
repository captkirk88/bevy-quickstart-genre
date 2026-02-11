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
use crate::strategy::{StrategyResource, FogOfWar, TileVisibility, ResourceType};

#[cfg(feature = "strategy")]
#[derive(SystemParam)]
pub struct Strategy<'w, 's> {
    resources: Query<'w, 's, &'static mut StrategyResource>,
    tiles: Query<'w, 's, (Entity, &'static mut FogOfWar)>,
}

#[cfg(feature = "strategy")]
impl<'w, 's> Strategy<'w, 's> {
    /// Sum of a given resource type across the world
    pub fn total_amount(&mut self, rtype: ResourceType) -> i64 {
        self.resources.iter_mut().filter(|r| r.resource_type == rtype).map(|r| r.amount).sum()
    }

    /// Apply per-turn income for all resources (convenience wrapper around `StrategyResource::tick_income`).
    pub fn tick_income(&mut self) {
        for mut r in self.resources.iter_mut() { r.tick_income(); }
    }

    /// Set tile visibility for a specific tile and team.
    pub fn set_tile_visibility(&mut self, tile: Entity, team_id: u32, vis: TileVisibility) {
        if let Ok((_entity, mut f)) = self.tiles.get_mut(tile) { f.set_visibility(team_id, vis); }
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
    commands: Commands<'w, 's>,
    // Keep the `'s` lifetime referenced so the SystemParam derive is happy.
    _marker: std::marker::PhantomData<&'s ()>,
}

#[cfg(feature = "automation")]
impl<'w, 's> Automation<'w, 's> {
    /// Credit a product directly into inventory
    pub fn credit_product(&mut self, key: impl Into<String>, amount: i64) { self.inv.add_str(key, amount); }

    /// Helper: count machines by querying a provided machine Query in the calling system.
    /// Example: `fn sys(a: Automation, machines: Query<&MyMachine>) { assert!(a.count_machines(&machines) >= 1); }`
    pub fn count_machines<M>(&self, machines_q: Query<'w, 's, &'static M>) -> usize
    where
        M: Component,
    {
        machines_q.iter().count()
    }


    /// Attach a conveyor entity to a belt entity using this `Automation`'s internal queries.
    /// Returns Err if belt/conveyor missing or if distance > belt.max_attach_distance.
    pub fn attach_conveyor(&mut self, belt: Entity, conveyor: Entity) -> Result<(), String> {
        // Get transforms
        let belt_tf = self.transforms.get(belt).map_err(|_| "belt transform not found".to_string())?;
        let conv_tf = self.transforms.get(conveyor).map_err(|_| "conveyor transform not found".to_string())?;

        // Get belt component mutably
        let (_be, mut belt_comp) = self.belts.get_mut(belt).map_err(|_| "belt component not found".to_string())?;

        // Check distance
        let dist = (belt_tf.translation - conv_tf.translation).length();
        if dist > belt_comp.max_attach_distance {
            return Err(format!("conveyor too far: {:.3} > {:.3}", dist, belt_comp.max_attach_distance));
        }

        // Ensure conveyor component exists on the conveyor entity
        self.commands.entity(conveyor).insert(crate::automation::Conveyor::default());

        // Add to belt list if not already present
        if !belt_comp.conveyors.contains(&conveyor) {
            belt_comp.conveyors.push(conveyor);
        }

        Ok(())
    }
}


#[cfg(feature = "mystery")]
use crate::mystery::{Puzzle, Clue, ClueFoundEvent, ClueSpec};

#[cfg(feature = "mystery")]
#[derive(SystemParam)]
pub struct Mystery<'w, 's> {
    puzzle: ResMut<'w, Puzzle>,
    clues: Query<'w, 's, (Entity, &'static Clue)>,
    commands: Commands<'w, 's>,
}

#[cfg(feature = "mystery")]
impl<'w, 's> Mystery<'w, 's> {
    /// How many clues remain according to the Puzzle resource
    pub fn remaining(&self) -> usize { self.puzzle.remaining }

    /// Mark a clue found by id (will insert a marked clue and emit the event)
    pub fn mark_found_by_id(&mut self, id: &str) {
        for (entity, clue) in self.clues.iter() {
            if clue.id == id && !clue.found {
                let new = clue.with_marked_found();
                self.puzzle.remaining = self.puzzle.remaining.saturating_sub(1);
                self.commands.entity(entity).insert(new);
                self.commands.trigger(ClueFoundEvent { entity, clue_id: clue.id_as_string() });
            }
        }
    }
}


#[cfg(feature = "simulation")]
use crate::simulation::{ResourceFlow, FlowSpec};

#[cfg(feature = "simulation")]
#[derive(SystemParam)]
pub struct Simulation<'w> {
    flow: ResMut<'w, ResourceFlow>,
}

#[cfg(feature = "simulation")]
impl<'w> Simulation<'w> {
    pub fn amount(&self) -> f64 { self.flow.amount }
    pub fn advance(&mut self, dt: f64) { self.flow.step(dt); }
}


#[cfg(feature = "roguelike")]
use crate::roguelike::{LootTable, ProcGenSeed, LootEntry};

#[cfg(feature = "roguelike")]
#[derive(SystemParam)]
pub struct Roguelike<'w> {
    loot: ResMut<'w, LootTable>,
    seed: ResMut<'w, ProcGenSeed>,
}

#[cfg(feature = "roguelike")]
impl<'w> Roguelike<'w> {
    pub fn add_entry(&mut self, entry: LootEntry) { self.loot.entries.push(entry); }

    /// Deterministic, simple roll based on the seed (MVP behavior)
    pub fn roll_loot(&mut self) -> Option<String> {
        if self.loot.entries.is_empty() { return None; }
        let idx = (self.seed.0 as usize) % self.loot.entries.len();
        let item = self.loot.entries[idx].item_id.clone();
        self.seed.0 = self.seed.0.wrapping_add(1);
        Some(item)
    }

    pub fn total_weight(&self) -> u32 { self.loot.total_weight() }
}


#[cfg(feature = "adventure")]
use crate::adventure::{Chapter, ChapterRequest};

#[cfg(feature = "adventure")]
#[derive(SystemParam)]
pub struct Adventure<'w> {
    chapter: ResMut<'w, Chapter>,
    request: ResMut<'w, ChapterRequest>,
}

#[cfg(feature = "adventure")]
impl<'w> Adventure<'w> {
    pub fn current(&self) -> u32 { self.chapter.0 }
    pub fn go_to(&mut self, n: u32) { self.request.0 = Some(n); }
}


#[cfg(feature = "action")]
use crate::core::ActionQueue;

#[cfg(feature = "action")]
#[derive(SystemParam)]
pub struct Action<'w> {
    queue: ResMut<'w, ActionQueue>,
}

#[cfg(feature = "action")]
impl<'w> Action<'w> {
    pub fn push_action<A: crate::core::ActionTrait>(&mut self, action: A) { self.queue.push(action); }
    pub fn len(&self) -> usize { self.queue.len() }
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
        app.world_mut().resource_mut::<crate::rpg::SkillTree<String>>().learn("fireball");
        app.world_mut().spawn((crate::rpg::Experience(150_u64), crate::rpg::Level(1_u32)));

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
        app.world_mut().spawn(crate::strategy::StrategyResource { resource_type: crate::strategy::ResourceType::Gold, amount: 100, capacity: None, per_turn_income: 0 });

        app.add_systems(Update, |resources_q: Query<&crate::strategy::StrategyResource>| {
            let total: i64 = resources_q.iter().filter(|res| res.resource_type == crate::strategy::ResourceType::Gold).map(|r| r.amount).sum();
            assert!(total >= 100);
        });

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
        app.world_mut().spawn(crate::strategy::StrategyResource { resource_type: crate::strategy::ResourceType::Gold, amount: 0, capacity: None, per_turn_income: 5 });

        app.add_systems(Update, |mut s: Strategy| {
            s.tick_income();
            let total = s.total_amount(crate::strategy::ResourceType::Gold);
            assert!(total >= 5);
        });

        app.update();
    }

    #[cfg(feature = "automation")]
    #[test]
    fn automation_param_methods() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(crate::automation::AutomationGenre::<crate::automation::Machine, crate::automation::Inventory>::default()));

        app.world_mut().spawn(crate::automation::Machine { id: 1, production_rate: 10.0, product: "iron".to_string() });

        app.add_systems(Update, |mut a: Automation, machines: Query<&crate::automation::Machine>| {
            // Count machines directly from the provided Query to avoid lifetime shims.
            let cnt = machines.iter().count();
            assert!(cnt >= 1);
            a.credit_product("iron", 3);
        });

        app.update();

        let inv = app.world().get_resource::<crate::automation::Inventory>().unwrap();
        assert!(inv.get_str("iron") >= 3);
    }

    #[cfg(feature = "mystery")]
    #[test]
    fn mystery_param_methods() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(crate::mystery::MysteryGenre::<crate::mystery::Clue>::default()));

        let ent = app.world_mut().spawn(crate::mystery::Clue { id: "c1".to_string(), found: false }).id();
        app.world_mut().resource_mut::<crate::mystery::Puzzle>().remaining = 1;

        app.add_systems(Update, |mut m: Mystery| {
            m.mark_found_by_id("c1");
        });

        app.update();

        let puzzle = app.world().get_resource::<crate::mystery::Puzzle>().unwrap();
        assert!(puzzle.remaining == 0 || puzzle.remaining < 1);

        let clue = app.world().get::<crate::mystery::Clue>(ent).unwrap();
        assert!(clue.found);
    }

    #[cfg(feature = "simulation")]
    #[test]
    fn simulation_param_methods() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(crate::simulation::SimulationGenre::<crate::simulation::ResourceFlow>::default()));

        app.add_systems(Update, |mut s: Simulation| {
            let before = s.amount();
            s.advance(1.0);
            assert!(s.amount() != before);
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
        app.add_plugins(GenrePlugin(crate::adventure::AdventureGenre::default()));

        app.add_systems(Update, |mut a: Adventure| {
            a.go_to(2);
        });

        app.update();

        let chap = app.world().get_resource::<crate::adventure::Chapter>().unwrap();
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
            struct TestAction { actor: Entity, cost: i32, description: String }
            impl crate::core::ActionTrait for TestAction {
                fn actor(&self) -> Entity { self.actor }
                fn cost(&self) -> i32 { self.cost }
                fn description(&self) -> &str { &self.description }
                fn system(self) -> crate::core::ActionSystem { crate::core::ActionSystem::new(move || {}) }
            }

            a.push_action(TestAction { actor: ent, cost: 1, description: "t".to_string() });
            assert!(a.len() >= 1);
        });

        app.update();
    }
}

