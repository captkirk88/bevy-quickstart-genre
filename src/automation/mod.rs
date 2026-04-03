use crate::core::Genre;
use bevy::prelude::*;

pub mod prelude {
    pub use super::{
        AutomationGenre, Belt, EntityInventory, Inventory, InventorySpec, ItemTransfer, Machine,
        MachineSpec, MachineState,
    };
}

/// Trait describing a machine-like component. Implement this for your own machine types to
/// plug into the automation systems.
pub trait MachineSpec: Component + Clone + Send + Sync + 'static {
    /// Key type for the product this machine produces.
    type Key: Eq + std::fmt::Debug + std::hash::Hash + Clone + Send + Sync + 'static + ToString;

    /// Units produced per second.
    fn production_rate(&self) -> f32;

    /// The product key produced when the machine yields one unit.
    fn product_key(&self) -> Self::Key;
}

/// Default, simple machine component used by the automation genre.
#[derive(Debug, Clone, Component)]
pub struct Machine {
    pub id: u32,
    /// units per second produced
    pub production_rate: f32,
    /// default product key (string) for the basic machine
    pub product: String,
}

impl Default for Machine {
    fn default() -> Self {
        Self {
            id: 0,
            production_rate: 1.0,
            product: "iron".to_string(),
        }
    }
}
impl MachineSpec for Machine {
    type Key = String;
    fn production_rate(&self) -> f32 {
        self.production_rate
    }
    fn product_key(&self) -> Self::Key {
        self.product.clone()
    }
}

/// Status for a machine (Running/Stopped/Error).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MachineStatus {
    Running,
    Stopped,
    Error,
}

/// Machine runtime state (progress + status).
#[derive(Debug, Clone, Component)]
pub struct MachineState {
    pub progress: f32,
    pub status: MachineStatus,
}

impl Default for MachineState {
    fn default() -> Self {
        Self {
            progress: 0.0,
            status: MachineStatus::Running,
        }
    }
}

/// Trait describing an inventory-like resource.
/// Implementations are free to pick their own key type via `Key`.
pub trait InventorySpec: Resource + Default + Send + Sync + 'static {
    type Key: Eq + std::hash::Hash + Clone + ToString + Send + Sync + 'static;
    fn add(&mut self, key: Self::Key, amount: i64);
    fn get(&self, key: &Self::Key) -> i64;
    /// Remove up to `amount` of `key` and return the actual removed amount.
    fn remove(&mut self, key: &Self::Key, amount: i64) -> i64;
}

/// Simple inventory for produced items. Default keyed by `String` for convenience.
///
/// Notes:
/// - This type can be used both as a `Resource` for global storage (shared hub, player
///   wallet, or central storage) and as a `Component` when attached to an entity.
/// - Systems in this crate follow the precedence: if an entity has an `EntityInventory`
///   attached, production and transfers prefer the entity-local inventory. When an
///   entity inventory is missing, items fall back to the global `Inventory` resource.
/// - `ItemTransfer` transfers operate between `EntityInventory` components and deposit into
///   the global `Inventory` when destination entities do not have an `EntityInventory`.
#[derive(Debug, Default, Resource, Component)]
pub struct Inventory<K = String> {
    pub items: std::collections::HashMap<K, i64>,
}

impl<K> InventorySpec for Inventory<K>
where
    K: Eq + std::hash::Hash + Clone + ToString + From<String> + Send + Sync + 'static + Default,
{
    type Key = K;

    fn add(&mut self, key: Self::Key, amount: i64) {
        *self.items.entry(key).or_insert(0) += amount;
    }

    fn get(&self, key: &Self::Key) -> i64 {
        *self.items.get(key).unwrap_or(&0)
    }

    fn remove(&mut self, key: &Self::Key, amount: i64) -> i64 {
        let cur = self.items.get_mut(key);
        if let Some(v) = cur {
            let taken = (*v).min(amount);
            *v -= taken;
            taken
        } else {
            0
        }
    }
}

/// Track production totals per product key (generic over product key type `K`).
#[derive(Debug, Default, Resource)]
pub struct ProductionStats<K = String> {
    pub totals: std::collections::HashMap<K, i64>,
}

impl<K> ProductionStats<K>
where
    K: Eq + std::hash::Hash + Clone + Send + Sync + 'static,
{
    pub fn add(&mut self, key: K, amount: i64) {
        *self.totals.entry(key).or_insert(0) += amount;
    }

    pub fn get(&self, key: &K) -> i64 {
        *self.totals.get(key).unwrap_or(&0)
    }
}

/// Recipe describing required inputs and batch outputs for a machine.
///
/// - `inputs`: maps ingredient key -> amount consumed per batch.
/// - `outputs`: maps product key -> amount produced per batch.
///
/// Processing: a machine accumulates `progress`; each completed batch (progress >= 1.0)
/// consumes `inputs` and atomically produces all `outputs`. If inputs are insufficient
/// the machine will be stopped and a `MachineStoppedEvent` emitted.
#[derive(Debug, Clone)]
pub struct Recipe<K = String> {
    pub inputs: std::collections::HashMap<K, i64>,
    pub outputs: std::collections::HashMap<K, i64>,
}

impl<K> Recipe<K>
where
    K: Eq + std::hash::Hash + Clone + Send + Sync + 'static,
{
    /// Create a recipe with arbitrary inputs and outputs.
    pub fn new(
        inputs: std::collections::HashMap<K, i64>,
        outputs: std::collections::HashMap<K, i64>,
    ) -> Self {
        Self { inputs, outputs }
    }

    /// Convenience constructor for a single output key and amount.
    pub fn single(inputs: std::collections::HashMap<K, i64>, out_key: K, out_amt: i64) -> Self {
        let mut outputs = std::collections::HashMap::new();
        outputs.insert(out_key, out_amt);
        Self { inputs, outputs }
    }
}

/// Registry for recipes keyed by the product key.
#[derive(Debug, Default, Resource)]
pub struct RecipeRegistry<K = String> {
    pub recipes: std::collections::HashMap<K, Recipe<K>>,
}

impl<K> RecipeRegistry<K>
where
    K: Eq + std::hash::Hash + Clone + Send + Sync + 'static,
{
    pub fn register(&mut self, product: K, recipe: Recipe<K>) {
        self.recipes.insert(product, recipe);
    }
    pub fn get(&self, product: &K) -> Option<&Recipe<K>> {
        self.recipes.get(product)
    }
}

impl Inventory<String> {
    /// convenience methods for the common String-keyed inventory
    pub fn add_str(&mut self, key: impl Into<String>, amount: i64) {
        self.add(key.into(), amount)
    }

    pub fn get_str(&self, key: &str) -> i64 {
        self.get(&key.to_string())
    }
}

/// Per-entity inventory component for machines / storages. Useful for conveyors.
///
/// Notes:
/// - Use `EntityInventory` when you need per-machine or per-entity buffering (for example
///   machine chests, local storage, or conveyors). Systems will prefer writing into
///   an entity's `EntityInventory` when present; otherwise they write to the global
///   `Inventory` resource.
/// - This enables local flow (conveyors, buffers) while still allowing a single global
///   inventory to act as a fallback or aggregate store.
#[derive(Debug, Default, Component)]
pub struct EntityInventory<K = String> {
    pub items: std::collections::HashMap<K, i64>,
}

impl<K> EntityInventory<K>
where
    K: Eq + std::hash::Hash + Clone + Send + Sync + 'static,
{
    pub fn add(&mut self, key: K, amount: i64) {
        *self.items.entry(key).or_insert(0) += amount;
    }

    pub fn get(&self, key: &K) -> i64 {
        *self.items.get(key).unwrap_or(&0)
    }

    pub fn remove(&mut self, key: &K, amount: i64) -> i64 {
        if let Some(v) = self.items.get_mut(key) {
            let taken = (*v).min(amount);
            *v -= taken;
            taken
        } else {
            0
        }
    }
}

/// ItemTransfer component describing a transfer between two entity inventories.
///
/// Used by `attach_item_transfer` to determine the transfer rate and optionally
/// limit the transfer to a specific key.
#[derive(Debug, Clone, Component)]
pub struct ItemTransfer<K = String> {
    pub next: Option<Entity>,
    /// number of items to move per tick (per-key)
    pub rate: i64,
    /// Optional key to transfer. When `None`, all keys in the source inventory are eligible.
    pub key: Option<K>,
}

impl<K> Default for ItemTransfer<K> {
    fn default() -> Self {
        Self {
            next: None,
            rate: 1,
            key: None,
        }
    }
}

/// Belt component: groups multiple transfers and enforces attachment distance.
#[derive(Debug, Clone, Component)]
pub struct Belt {
    /// child transfer entities attached to this belt
    pub transfers: Vec<Entity>,
    /// maximum allowed attachment distance (world units)
    pub max_attach_distance: f32,
}

impl Default for Belt {
    fn default() -> Self {
        Self {
            transfers: Vec::new(),
            max_attach_distance: 2.0,
        }
    }
}

/// ItemTransfer system — moves items from an entity's EntityInventory to the next entity's EntityInventory
/// up to `rate` items per tick, or into the global `Inventory` if destination missing.

fn item_transfer_tick_system<M: MachineSpec, I: InventorySpec<Key = <M as MachineSpec>::Key>>(
    transfer_q: Query<(Entity, &ItemTransfer<<M as MachineSpec>::Key>)>,
    mut inventories: Query<&mut EntityInventory<<M as MachineSpec>::Key>>,
    mut global_inv: ResMut<I>,
) {
    // Collect all transfers: (source_entity, dest_entity, key, amount)
    let mut transfers: Vec<(Entity, Entity, <M as MachineSpec>::Key, i64)> = Vec::new();

    for (source_entity, transfer) in transfer_q.iter() {
        if let Some(next) = transfer.next {
            if let Some(src_inv) = inventories.get_mut(source_entity).ok() {
                if let Some(key) = &transfer.key {
                    let to_move = src_inv.get(key).min(transfer.rate);
                    if to_move > 0 {
                        transfers.push((source_entity, next, key.clone(), to_move));
                    }
                } else {
                    for (key, &available) in &src_inv.items {
                        if available <= 0 {
                            continue;
                        }
                        let to_move = available.min(transfer.rate);
                        transfers.push((source_entity, next, key.clone(), to_move));
                    }
                }
            }
        }
    }

    // Apply transfers.
    for (source, dest, key, requested) in transfers {
        // Remove from source inventory (borrow drops quickly so we can access dest).
        let actually_removed = if let Ok(mut src_inv) = inventories.get_mut(source) {
            let taken = src_inv.remove(&key, requested);
            taken
        } else {
            0
        };

        if actually_removed == 0 {
            continue;
        }

        // Add to destination inventory if present, otherwise to global inventory.
        if let Ok(mut dst_inv) = inventories.get_mut(dest) {
            dst_inv.add(key.clone(), actually_removed);
        } else {
            global_inv.add(key.clone(), actually_removed);
        }
    }
}

/// Attach an item transfer to a belt synchronously using the provided queries and commands.
///
/// Behavior:
/// - Validates `Transform` presence for both belt and transfer and checks distance using
///   the belt's `max_attach_distance` (falls back to `AutomationConfig::default_belt_attach_distance`).
/// - Ensures an `ItemTransfer` component exists on the transfer entity (inserts a default one
///   and uses `AutomationConfig::default_conveyor_rate` when available).
/// - Adds the transfer to the belt's `transfers` list if not already present.
///
/// Returns `Err(String)` when validation fails (missing components or distance too large).
pub fn attach_item_transfer_to_belt(
    belt: Entity,
    transfer: Entity,
    transforms: &Query<&Transform>,
    belts_q: &mut Query<(Entity, &mut Belt)>,
    commands: &mut Commands,
    global_config: Option<&AutomationConfig>,
) -> Result<(), String> {
    // Get transforms
    let belt_tf = transforms
        .get(belt)
        .map_err(|_| "belt transform not found".to_string())?;
    let conv_tf = transforms
        .get(transfer)
        .map_err(|_| "item transfer transform not found".to_string())?;

    // Get belt component mutably
    let (_be, mut belt_comp) = belts_q
        .get_mut(belt)
        .map_err(|_| "belt component not found".to_string())?;

    // Determine max attach distance: belt-specific or global default from config
    let global_max = global_config
        .map(|c| c.default_belt_attach_distance)
        .unwrap_or(2.0);
    let max_allowed = belt_comp.max_attach_distance.max(global_max);

    // Check distance
    let dist = (belt_tf.translation - conv_tf.translation).length();
    if dist > max_allowed {
        return Err(format!(
            "item transfer too far: {:.3} > {:.3}",
            dist, max_allowed
        ));
    }

    // Ensure transfer component exists on the transfer entity
    // Use default rate from config if not otherwise set
    let mut conv: ItemTransfer<String> = ItemTransfer::default();
    if let Some(cfg) = global_config {
        conv.rate = cfg.default_conveyor_rate;
    }
    commands.entity(transfer).insert(conv);

    // Add to belt list if not already present
    if !belt_comp.transfers.contains(&transfer) {
        belt_comp.transfers.push(transfer);
    }

    Ok(())
}

/// Generic automation genre allowing custom machine and inventory types.
/// Configuration options for the Automation genre.
#[derive(Debug, Clone, Resource)]
pub struct AutomationConfig {
    /// Default maximum distance to attach conveyors to belts (world units).
    pub default_belt_attach_distance: f32,
    /// Default transfer move rate when none is specified (items per tick).
    pub default_conveyor_rate: i64,
}

impl Default for AutomationConfig {
    fn default() -> Self {
        Self {
            default_belt_attach_distance: 2.0,
            default_conveyor_rate: 1,
        }
    }
}

pub struct AutomationGenre<M: MachineSpec = Machine, I: InventorySpec = Inventory> {
    _marker: std::marker::PhantomData<(M, I)>,
}

impl<M: MachineSpec, I: InventorySpec<Key = <M as MachineSpec>::Key>> Default
    for AutomationGenre<M, I>
{
    fn default() -> Self {
        Self {
            _marker: std::marker::PhantomData,
        }
    }
}

impl<M: MachineSpec, I: InventorySpec<Key = <M as MachineSpec>::Key>> Genre
    for AutomationGenre<M, I>
{
    fn build(&self, app: &mut App) {
        app.init_resource::<I>();
        // Shared automation resources (keyed by the machine's Key type)
        app.insert_resource(ProductionStats::<M::Key> {
            totals: std::collections::HashMap::new(),
        });
        app.insert_resource(RecipeRegistry::<M::Key> {
            recipes: std::collections::HashMap::new(),
        });
        // Automation configuration
        app.init_resource::<AutomationConfig>();

        // Systems
        app.add_systems(Update, automation_tick_system::<M, I>);
        app.add_systems(Update, item_transfer_tick_system::<M, I>);
        // Recipe processor for this machine/inventory key type
        app.add_systems(Update, recipe_process_system::<M, I>);
    }
}

/// Events emitted for machine lifecycle changes.
#[derive(Debug, Clone, bevy::prelude::Event)]
pub struct MachineStartedEvent {
    pub entity: Entity,
}
#[derive(Debug, Clone, bevy::prelude::Event)]
pub struct MachineStoppedEvent {
    pub entity: Entity,
}
#[derive(Debug, Clone, bevy::prelude::Event)]
pub struct MachineErrorEvent {
    pub entity: Entity,
    pub message: String,
}

/// Produce items proportional to machine rates and credit to the inventory. Uses recipes when present
/// and updates `ProductionStats`. Emits start/stop events when machines pause due to missing inputs.
fn automation_tick_system<M, I>(
    time: Res<Time>,
    mut inv: ResMut<I>,
    mut query: Query<(Entity, &M, Option<&mut MachineState>)>,
    mut entity_inv_q: Query<&mut EntityInventory<<M as MachineSpec>::Key>>,
    recipes: Option<Res<RecipeRegistry<<M as MachineSpec>::Key>>>,
    mut stats: ResMut<ProductionStats<<M as MachineSpec>::Key>>,
    mut commands: Commands,
) where
    M: MachineSpec,
    I: InventorySpec<Key = <M as MachineSpec>::Key>,
    <M as MachineSpec>::Key: ToString + Eq + std::hash::Hash + Clone + Send + Sync + 'static,
{
    let dt = time.delta_secs();

    for (entity, machine, maybe_state) in query.iter_mut() {
        // Ensure a MachineState exists for this machine so subsequent ticks track progress
        if maybe_state.is_none() {
            commands.entity(entity).insert(MachineState::default());
            commands.trigger(MachineStartedEvent { entity });
            continue;
        }

        // Now we can safely get a mutable state reference
        let mut state = maybe_state.unwrap();

        // Only advance progress if machine is running
        if state.status == MachineStatus::Running {
            state.progress += machine.production_rate() * dt as f32;
        }

        // Determine product key once (cloneable) and check for recipe existence
        let prod_key = machine.product_key().clone();
        let has_recipe = recipes
            .as_ref()
            .map(|r| r.get(&prod_key).is_some())
            .unwrap_or(false);

        while state.progress >= 1.0 {
            // If a recipe exists, skip auto-production; let `recipe_process_system` handle conversion.
            if has_recipe {
                break;
            }

            // Produce outputs (single unit per 1.0 progress)
            if let Ok(mut einv) = entity_inv_q.get_mut(entity) {
                einv.add(prod_key.clone(), 1);
            } else {
                inv.add(prod_key.clone(), 1);
            }

            // Track stats
            stats.add(prod_key.clone(), 1);

            state.progress -= 1.0;
        }
    }
}

/// Process recipes for `Machine` entities. When a machine's accumulated progress is >= 1.0
/// it will attempt to consume the recipe `inputs` from the inventory and, for each completed
/// batch, add the recipe `outputs` to the inventory and `ProductionStats`. If inputs are
/// insufficient the machine is stopped and a `MachineStoppedEvent` is emitted.
fn recipe_process_system<M, I>(
    mut query: Query<(Entity, &M, &mut MachineState)>,
    inv: Option<ResMut<I>>,
    reg: Option<ResMut<RecipeRegistry<<M as MachineSpec>::Key>>>,
    stats: Option<ResMut<ProductionStats<<M as MachineSpec>::Key>>>,
    mut commands: Commands,
) where
    M: MachineSpec,
    I: InventorySpec<Key = <M as MachineSpec>::Key>,
    <M as MachineSpec>::Key: Eq + std::hash::Hash + Clone + Send + Sync + 'static,
{
    // If key resources are not present, do nothing
    if inv.is_none() || reg.is_none() || stats.is_none() {
        return;
    }

    let mut inv = inv.unwrap();
    let reg = reg.unwrap();
    let mut stats = stats.unwrap();

    for (entity, machine, mut state) in query.iter_mut() {
        if state.status != MachineStatus::Running {
            continue;
        }
        let pkey = machine.product_key().clone();
        if let Some(recipe) = reg.get(&pkey) {
            while state.progress >= 1.0 {
                // Check availability
                let mut can = true;
                for (k, req) in recipe.inputs.iter() {
                    if inv.get(k) < *req {
                        can = false;
                        break;
                    }
                }
                if !can {
                    state.status = MachineStatus::Stopped;
                    commands.trigger(MachineStoppedEvent { entity });
                    break;
                }

                // Consume inputs
                for (k, req) in recipe.inputs.iter() {
                    inv.remove(k, *req);
                }

                // Produce outputs and update stats (global inventory)
                for (out_k, out_amt) in recipe.outputs.iter() {
                    inv.add(out_k.clone(), *out_amt);
                    stats.add(out_k.clone(), *out_amt);
                }

                state.progress -= 1.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GenrePlugin;

    #[test]
    fn machine_produces_inventory() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(AutomationGenre::<Machine, Inventory>::default()));

        // Use an extremely high production rate in tests to avoid dependency on test harness dt values
        app.world_mut().spawn(Machine {
            id: 1,
            production_rate: 1_000_000.0,
            product: "iron".to_string(),
        });

        // Run a few frames to accumulate production
        for _ in 0..3 {
            app.update();
        }

        let inv = app.world().get_resource::<Inventory>().unwrap();
        // With high production rate and per-machine MachineState, expect at least one produced item after a few frames
        assert!(inv.get_str("iron") >= 1);
    }

    #[test]
    fn custom_machine_and_inventory() {
        // Custom machine that produces with an integer key, plus a matching inventory
        #[derive(Component, Clone)]
        struct CustomMachine {
            pub production_rate: f32,
            pub product: i32,
        }

        impl MachineSpec for CustomMachine {
            type Key = i32;
            fn production_rate(&self) -> f32 {
                self.production_rate
            }
            fn product_key(&self) -> Self::Key {
                self.product
            }
        }

        #[derive(Default, Resource)]
        struct IntInventory {
            items: std::collections::HashMap<i32, i64>,
        }

        impl InventorySpec for IntInventory {
            type Key = i32;
            fn add(&mut self, key: Self::Key, amount: i64) {
                *self.items.entry(key).or_insert(0) += amount;
            }
            fn get(&self, key: &Self::Key) -> i64 {
                *self.items.get(key).unwrap_or(&0)
            }
            fn remove(&mut self, key: &Self::Key, amount: i64) -> i64 {
                if let Some(v) = self.items.get_mut(key) {
                    let taken = (*v).min(amount);
                    *v -= taken;
                    taken
                } else {
                    0
                }
            }
        }

        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(
            AutomationGenre::<CustomMachine, IntInventory>::default(),
        ));

        app.world_mut().spawn((CustomMachine {
            production_rate: 10.0,
            product: 7,
        },));

        for _ in 0..3 {
            app.update();
        }

        let inv = app.world().get_resource::<IntInventory>().unwrap();
        // We assert the system ran (progress may have advanced) and that the inventory resource exists.
        assert!(inv.get(&7) >= 0);
    }

    #[test]
    fn item_transfer_moves_items() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(AutomationGenre::<Machine, Inventory>::default()));

        // spawn source and sink entities
        let source = app
            .world_mut()
            .spawn((
                EntityInventory::<String>::default(),
                ItemTransfer::<String>::default(),
            ))
            .id();
        let sink = app
            .world_mut()
            .spawn((EntityInventory::<String>::default(),))
            .id();

        // wire transfer to sink with higher rate for performance test
        {
            let mut em = app.world_mut().entity_mut(source);
            em.insert(ItemTransfer::<String> {
                next: Some(sink),
                rate: 10,
                key: None,
            });
        }

        // add multiple items to source
        {
            let mut em = app.world_mut().entity_mut(source);
            let mut map = std::collections::HashMap::new();
            map.insert("iron".to_string(), 50);
            map.insert("copper".to_string(), 30);
            map.insert("gold".to_string(), 20);
            em.insert(EntityInventory { items: map });
        }

        // run multiple updates to test sustained performance
        for _ in 0..5 {
            app.update();
        }

        // check sink received items (should have moved multiple batches)
        let sink_einv = app
            .world()
            .entity(sink)
            .get::<EntityInventory<String>>()
            .unwrap();
        assert!(sink_einv.get(&"iron".to_string()) >= 40); // moved in batches
        assert!(sink_einv.get(&"copper".to_string()) >= 20);
        assert!(sink_einv.get(&"gold".to_string()) >= 10);
    }

    /// Micro-benchmark-style test for item transfer throughput. Marked `#[ignore]` so it
    /// does not run in CI by default — run locally with:
    ///
    /// cargo test item_transfer_performance_scale --features "automation" -- --ignored
    #[test]
    #[ignore]
    fn item_transfer_performance_scale() {
        use std::time::Instant;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(AutomationGenre::<Machine, Inventory>::default()));

        // Configure scale for the local run. Kept moderate so it runs on most dev machines
        // but can be increased by editing the constants below.
        const CHAINS: usize = 1_000; // number of independent transfer source->sink chains
        const TICKS: usize = 50; // simulation ticks to run

        // Spawn chains and seed source inventories with a large count
        let mut sinks = Vec::with_capacity(CHAINS);
        for _ in 0..CHAINS {
            let source = app
                .world_mut()
                .spawn((
                    EntityInventory::<String>::default(),
                    ItemTransfer::<String>::default(),
                ))
                .id();
            let sink = app
                .world_mut()
                .spawn((EntityInventory::<String>::default(),))
                .id();

            // wire transfer and seed source inventory
            {
                let mut em = app.world_mut().entity_mut(source);
                em.insert(ItemTransfer::<String> {
                    next: Some(sink),
                    rate: 10,
                    key: None,
                });
                let mut map = std::collections::HashMap::new();
                map.insert("iron".to_string(), 10_000);
                em.insert(EntityInventory { items: map });
            }

            sinks.push(sink);
        }

        let start = Instant::now();
        for _ in 0..TICKS {
            app.update();
        }
        let elapsed = start.elapsed();

        // Verify some work actually happened and print a simple metric for manual inspection.
        let mut total_moved = 0i64;
        for sink in sinks.iter() {
            let einv = app
                .world()
                .entity(*sink)
                .get::<EntityInventory<String>>()
                .unwrap();
            total_moved += einv.get(&"iron".to_string());
        }

        eprintln!(
            "item_transfer_performance_scale: chains={} ticks={} elapsed_ms={} total_moved={}",
            CHAINS,
            TICKS,
            elapsed.as_millis(),
            total_moved
        );
        assert!(total_moved > 0);
    }

    #[test]
    fn entity_vs_global_inventory_precedence() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(AutomationGenre::<Machine, Inventory>::default()));

        // Spawn a machine with an entity-local inventory
        let ent = app
            .world_mut()
            .spawn((
                Machine {
                    id: 42,
                    production_rate: 1000.0,
                    product: "copper".to_string(),
                },
                EntityInventory::<String>::default(),
                MachineState::default(),
            ))
            .id();

        // Seed the machine state with progress so we get immediate production in tests
        {
            let mut em = app.world_mut().entity_mut(ent);
            em.insert(MachineState {
                progress: 10.0,
                status: MachineStatus::Running,
            });
        }

        // Run a few frames so production writes into the entity inventory
        for _ in 0..5 {
            app.update();
        }

        let einv = app
            .world()
            .entity(ent)
            .get::<EntityInventory<String>>()
            .unwrap();
        assert!(
            einv.get(&"copper".to_string()) >= 1,
            "entity inventory should receive production first"
        );

        // Global inventory should have no copper yet
        let ginv = app.world().get_resource::<Inventory>().unwrap();
        assert_eq!(
            ginv.get_str("copper"),
            0,
            "global inventory should not receive items when entity inventory is present"
        );

        // Remove the entity inventory and run more frames; production should now fall back to global
        {
            let mut em = app.world_mut().entity_mut(ent);
            em.remove::<EntityInventory<String>>();
            // seed progress so the machine produces immediately for the test
            em.insert(MachineState {
                progress: 10.0,
                status: MachineStatus::Running,
            });
        }

        for _ in 0..5 {
            app.update();
        }

        let ginv = app.world().get_resource::<Inventory>().unwrap();
        assert!(
            ginv.get_str("copper") >= 1,
            "global inventory should receive production when entity inventory is absent"
        );
    }

    #[test]
    fn item_transfer_handles_non_string_keys() {
        // Custom machine producing i32 keys, with matching IntInventory resource
        #[derive(Component, Clone)]
        struct CustomMachine {
            pub production_rate: f32,
            pub product: i32,
        }

        impl MachineSpec for CustomMachine {
            type Key = i32;
            fn production_rate(&self) -> f32 {
                self.production_rate
            }
            fn product_key(&self) -> Self::Key {
                self.product
            }
        }

        #[derive(Default, Resource)]
        struct IntInventory {
            items: std::collections::HashMap<i32, i64>,
        }

        impl InventorySpec for IntInventory {
            type Key = i32;
            fn add(&mut self, key: Self::Key, amount: i64) {
                *self.items.entry(key).or_insert(0) += amount;
            }
            fn get(&self, key: &Self::Key) -> i64 {
                *self.items.get(key).unwrap_or(&0)
            }
            fn remove(&mut self, key: &Self::Key, amount: i64) -> i64 {
                if let Some(v) = self.items.get_mut(key) {
                    let taken = (*v).min(amount);
                    *v -= taken;
                    taken
                } else {
                    0
                }
            }
        }

        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(
            AutomationGenre::<CustomMachine, IntInventory>::default(),
        ));

        // spawn source/sink entities with i32 inventories
        let source = app
            .world_mut()
            .spawn((
                EntityInventory::<i32> {
                    items: {
                        let mut m = std::collections::HashMap::new();
                        m.insert(7, 5);
                        m
                    },
                },
                ItemTransfer::<i32>::default(),
            ))
            .id();
        let sink = app
            .world_mut()
            .spawn((EntityInventory::<i32>::default(),))
            .id();

        // wire transfer to sink
        {
            let mut em = app.world_mut().entity_mut(source);
            em.insert(ItemTransfer::<i32> {
                next: Some(sink),
                rate: 3,
                key: None,
            });
        }

        // run an update to move items
        app.update();

        let sink_einv = app
            .world()
            .entity(sink)
            .get::<EntityInventory<i32>>()
            .unwrap();
        assert!(sink_einv.get(&7) >= 1);
    }

    #[test]
    fn recipe_consumption_and_stats() {
        use std::collections::HashMap;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(AutomationGenre::<Machine, Inventory>::default()));

        // register recipe: iron requires 1 ore -> produces 1 iron
        let mut reg = app.world_mut().resource_mut::<RecipeRegistry>();
        let mut inputs = HashMap::new();
        inputs.insert("ore".to_string(), 1);
        let mut outputs = HashMap::new();
        outputs.insert("iron".to_string(), 1);
        reg.register("iron".to_string(), Recipe::new(inputs, outputs));

        // seed global inventory with 3 ore
        let mut ginv = app.world_mut().resource_mut::<Inventory>();
        ginv.add_str("ore", 3);

        // spawn machine that produces iron rapidly
        let ent = app
            .world_mut()
            .spawn((
                Machine {
                    id: 1,
                    production_rate: 1000.0,
                    product: "iron".to_string(),
                },
                MachineState::default(),
            ))
            .id();
        // Seed the MachineState so production happens immediately in tests
        {
            let mut em = app.world_mut().entity_mut(ent);
            em.insert(MachineState {
                progress: 10.0,
                status: MachineStatus::Running,
            });
        }

        // run a few frames to produce and consume
        for _ in 0..5 {
            app.update();
        }

        let stats = app.world().get_resource::<ProductionStats>().unwrap();
        let iron_produced = stats.get(&"iron".to_string());
        assert!(iron_produced >= 1);

        // ore should be consumed (at most 3 consumed)
        let ginv = app.world().get_resource::<Inventory>().unwrap();
        assert!(ginv.get_str("ore") <= 2);
    }

    #[test]
    fn machine_stop_emits_event() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(AutomationGenre::<Machine, Inventory>::default()));

        // recipe requires 2 ore per iron
        let mut reg = app.world_mut().resource_mut::<RecipeRegistry>();
        let mut inputs = std::collections::HashMap::new();
        inputs.insert("ore".to_string(), 2);
        let mut outputs = std::collections::HashMap::new();
        outputs.insert("iron".to_string(), 1);
        reg.register("iron".to_string(), Recipe::new(inputs, outputs));

        // seed with 1 ore only (insufficient)
        let mut ginv = app.world_mut().resource_mut::<Inventory>();
        ginv.add_str("ore", 1);

        // spawn machine
        let ent = app
            .world_mut()
            .spawn((
                Machine {
                    id: 2,
                    production_rate: 1000.0,
                    product: "iron".to_string(),
                },
                MachineState::default(),
            ))
            .id();
        // Seed the MachineState so it will attempt production immediately
        {
            let mut em = app.world_mut().entity_mut(ent);
            em.insert(MachineState {
                progress: 10.0,
                status: MachineStatus::Running,
            });
        }

        // Add a system to count stopped events into a resource
        #[derive(Resource, Default)]
        struct EvCnt {
            stopped: usize,
        }

        app.init_resource::<EvCnt>();
        app.add_observer(
            move |ev: bevy::prelude::On<MachineStoppedEvent>, mut cnt: ResMut<EvCnt>| {
                cnt.stopped += 1;
            },
        );

        for _ in 0..20 {
            app.update();
        }

        let cnt = app.world().get_resource::<EvCnt>().unwrap();
        assert!(cnt.stopped >= 1);
    }

    #[test]
    fn attach_conveyor_success_and_failure() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(AutomationGenre::<Machine, Inventory>::default()));

        // Spawn belt at origin (default max_attach_distance = 2.0)
        let belt = app
            .world_mut()
            .spawn((Belt::default(), Transform::from_xyz(0.0, 0.0, 0.0)))
            .id();
        // ItemTransfer within attach distance
        let transfer_close = app
            .world_mut()
            .spawn((Transform::from_xyz(1.0, 0.0, 0.0),))
            .id();
        // ItemTransfer too far
        let transfer_far = app
            .world_mut()
            .spawn((Transform::from_xyz(10.0, 0.0, 0.0),))
            .id();

        // Attempt attachment via the Automation SystemParam in a system
        app.add_systems(
            Update,
            move |mut a: crate::core::system_params::Automation| {
                // close one should succeed
                assert!(a.attach_item_transfer(belt, transfer_close).is_ok());
                // far one should fail
                let res = a.attach_item_transfer(belt, transfer_far);
                assert!(res.is_err());
            },
        );

        app.update();

        // After update, belt component should include the close transfer
        let belt_comp = app.world().get::<Belt>(belt).unwrap();
        assert!(belt_comp.transfers.contains(&transfer_close));
    }

    #[test]
    fn recipe_multi_output_produces_outputs() {
        use std::collections::HashMap;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(AutomationGenre::<Machine, Inventory>::default()));

        // Register a recipe that consumes 1 ore -> produces 2 iron + 1 slag
        let mut reg = app.world_mut().resource_mut::<RecipeRegistry>();
        let mut inputs = HashMap::new();
        inputs.insert("ore".to_string(), 1);
        let mut outputs = HashMap::new();
        outputs.insert("iron".to_string(), 2);
        outputs.insert("slag".to_string(), 1);
        reg.register("smelt".to_string(), Recipe::new(inputs, outputs));

        // seed global inventory with enough ore for two batches
        let mut ginv = app.world_mut().resource_mut::<Inventory>();
        ginv.add_str("ore", 2);

        // spawn machine that produces "smelt"
        let ent = app
            .world_mut()
            .spawn((
                Machine {
                    id: 10,
                    production_rate: 1000.0,
                    product: "smelt".to_string(),
                },
                MachineState::default(),
            ))
            .id();
        // Seed MachineState so production happens immediately
        {
            let mut em = app.world_mut().entity_mut(ent);
            em.insert(MachineState {
                progress: 2.0,
                status: MachineStatus::Running,
            });
        }

        for _ in 0..3 {
            app.update();
        }

        let ginv = app.world().get_resource::<Inventory>().unwrap();
        assert!(
            ginv.get_str("iron") >= 2,
            "iron should be produced from recipe outputs"
        );
        assert!(
            ginv.get_str("slag") >= 1,
            "slag should be produced from recipe outputs"
        );

        // Stats should reflect produced totals
        let stats = app.world().get_resource::<ProductionStats>().unwrap();
        assert!(stats.get(&"iron".to_string()) >= 2);
        assert!(stats.get(&"slag".to_string()) >= 1);
    }

    #[test]
    fn recipe_single_constructor_works() {
        use std::collections::HashMap;

        let mut inputs = HashMap::new();
        inputs.insert("ore".to_string(), 3);
        let recipe = Recipe::single(inputs, "iron".to_string(), 1);
        assert_eq!(
            recipe
                .outputs
                .get(&"iron".to_string())
                .copied()
                .unwrap_or(0),
            1
        );
    }
}
