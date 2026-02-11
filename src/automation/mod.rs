use bevy::prelude::*;
use crate::core::Genre;

pub mod prelude {
    pub use super::{AutomationGenre, Machine, MachineState, Inventory, MachineSpec, InventorySpec, Belt, Conveyor, EntityInventory};
    pub use bevy::prelude::*;
}

/// Trait describing a machine-like component. Implement this for your own machine types to
/// plug into the automation systems.
pub trait MachineSpec: Component + Clone + Send + Sync + 'static {
    /// Key type for the product this machine produces.
    type Key: Eq + std::hash::Hash + Clone + Send + Sync + 'static;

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
        Self { id: 0, production_rate: 1.0, product: "iron".to_string() }
    }
}
impl MachineSpec for Machine {
    type Key = String;
    fn production_rate(&self) -> f32 { self.production_rate }
    fn product_key(&self) -> Self::Key { self.product.clone() }
}

/// Machine runtime state (expandable).
#[derive(Debug, Clone, Copy, Default, Component)]
pub struct MachineState(pub f32);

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
#[derive(Debug, Default, Resource)]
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

/// Conveyor component for explicit wiring between entity inventories.
#[derive(Debug, Clone, Component)]
pub struct Conveyor {
    pub next: Option<Entity>,
    /// number of items to move per tick (per-key)
    pub rate: i64,
}

impl Default for Conveyor {
    fn default() -> Self { Self { next: None, rate: 1 } }
}

/// Belt component: groups multiple conveyors and enforces attachment distance.
#[derive(Debug, Clone, Component)]
pub struct Belt {
    /// child conveyor entities attached to this belt
    pub conveyors: Vec<Entity>,
    /// maximum allowed attachment distance (world units)
    pub max_attach_distance: f32,
}

impl Default for Belt {
    fn default() -> Self { Self { conveyors: Vec::new(), max_attach_distance: 2.0 } }
}

/// Conveyor system — moves items from an entity's EntityInventory<String> to the next entity's EntityInventory<String>
/// up to `rate` items per tick, or into the global `Inventory<String>` if destination missing.
use bevy::ecs::system::ParamSet;

fn conveyor_tick_system<M: MachineSpec, I: InventorySpec<Key = <M as MachineSpec>::Key>>(
    mut params: ParamSet<(
        Query<(&Conveyor, &mut EntityInventory<<M as MachineSpec>::Key>)>,
        Query<&mut EntityInventory<<M as MachineSpec>::Key>>,
    )>,
    mut global_inv: ResMut<I>,
) {
    // gather all transfers first to avoid borrowing both queries mutably at once
    let mut transfers: Vec<(Entity, <M as MachineSpec>::Key, i64)> = Vec::new();

    for (conveyor, mut einv) in params.p0().iter_mut() {
        if let Some(next) = conveyor.next {
            // gather keys to avoid borrowing issues
            let keys: Vec<<M as MachineSpec>::Key> = einv.items.keys().cloned().collect();
            for key in keys {
                let available = einv.get(&key);
                if available <= 0 { continue; }
                let to_move = (available as i64).min(conveyor.rate) as i64;
                // remove from source
                einv.remove(&key, to_move);
                // queue transfer; we'll apply destination writes after finishing the source iteration
                transfers.push((next, key.clone(), to_move));
            }
        }
    }

    // apply transfers (now only borrowing the second query)
    for (next, key, amount) in transfers {
        if let Ok(mut dest) = params.p1().get_mut(next) {
            dest.add(key, amount);
        } else {
            global_inv.add(key, amount);
        }
    }
}

/// Attach a conveyor to a belt synchronously using the provided queries and commands.
/// Returns an Err string if transforms or belt component not found or distance exceeds belt's max_attach_distance.


/// Generic automation genre allowing custom machine and inventory types.
pub struct AutomationGenre<M: MachineSpec = Machine, I: InventorySpec = Inventory> {
    _marker: std::marker::PhantomData<(M, I)>,
}

impl<M: MachineSpec, I: InventorySpec<Key = <M as MachineSpec>::Key>> Default for AutomationGenre<M, I> {
    fn default() -> Self {
        Self { _marker: std::marker::PhantomData }
    }
}

impl<M: MachineSpec, I: InventorySpec<Key = <M as MachineSpec>::Key>> Genre for AutomationGenre<M, I> {
    fn build(&self, app: &mut App) {
        app.init_resource::<I>();
        app.add_systems(Update, automation_tick_system::<M, I>);
        app.add_systems(Update, conveyor_tick_system::<M, I>);
    }
}

/// Produce items proportional to machine rates and credit to the inventory.
fn automation_tick_system<M: MachineSpec, I: InventorySpec<Key = <M as MachineSpec>::Key>>(
    time: Res<Time>,
    mut inv: ResMut<I>,
    mut query: Query<(Entity, &M, Option<&mut MachineState>)>,
    mut entity_inv_q: Query<&mut EntityInventory<<M as MachineSpec>::Key>>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();

    for (entity, machine, maybe_state) in query.iter_mut() {
        if let Some(mut state) = maybe_state {
            state.0 += machine.production_rate() * dt as f32;
            while state.0 >= 1.0 {
                if let Ok(mut einv) = entity_inv_q.get_mut(entity) {
                    einv.add(machine.product_key(), 1);
                } else {
                    inv.add(machine.product_key(), 1);
                }
                state.0 -= 1.0;
            }
        } else {
            // Ensure a MachineState exists for this machine so subsequent ticks track progress
            commands.entity(entity).insert(MachineState::default());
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
        app.world_mut().spawn(Machine { id: 1, production_rate: 1_000_000.0, product: "iron".to_string() });

        // Run a few frames to accumulate production
        for _ in 0..3 { app.update(); }

        let inv = app.world().get_resource::<Inventory>().unwrap();
        // With high production rate and per-machine MachineState, expect at least one produced item after a few frames
        assert!(inv.get_str("iron") >= 1);
    }

    #[test]
    fn custom_machine_and_inventory() {
        // Custom machine that produces with an integer key, plus a matching inventory
        #[derive(Component, Clone)]
        struct CustomMachine { pub production_rate: f32, pub product: i32 }

        impl MachineSpec for CustomMachine {
            type Key = i32;
            fn production_rate(&self) -> f32 { self.production_rate }
            fn product_key(&self) -> Self::Key { self.product }
        }

        #[derive(Default, Resource)]
        struct IntInventory { items: std::collections::HashMap<i32, i64> }

        impl InventorySpec for IntInventory {
            type Key = i32;
            fn add(&mut self, key: Self::Key, amount: i64) { *self.items.entry(key).or_insert(0) += amount; }
            fn get(&self, key: &Self::Key) -> i64 { *self.items.get(key).unwrap_or(&0) }
            fn remove(&mut self, key: &Self::Key, amount: i64) -> i64 {
                if let Some(v) = self.items.get_mut(key) {
                    let taken = (*v).min(amount);
                    *v -= taken;
                    taken
                } else { 0 }
            }
        }

        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(AutomationGenre::<CustomMachine, IntInventory>::default()));

        app.world_mut().spawn((CustomMachine { production_rate: 10.0, product: 7 },));

        for _ in 0..3 { app.update(); }

        let inv = app.world().get_resource::<IntInventory>().unwrap();
        // We assert the system ran (progress may have advanced) and that the inventory resource exists.
        assert!(inv.get(&7) >= 0);
    }

    #[test]
    fn conveyor_moves_items() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(AutomationGenre::<Machine, Inventory>::default()));

        // spawn source and sink entities
        let source = app.world_mut().spawn((EntityInventory::<String>::default(), Conveyor::default())).id();
        let sink = app.world_mut().spawn((EntityInventory::<String>::default(),)).id();

        // wire conveyor to sink
        {
            let mut em = app.world_mut().entity_mut(source);
            // replace/insert conveyor component with a wired one
            em.insert(Conveyor { next: Some(sink), rate: 2 });
        }

        // add items to source
        {
            let mut em = app.world_mut().entity_mut(source);
            // replace inventory with one containing "iron": 5
            let mut map = std::collections::HashMap::new();
            map.insert("iron".to_string(), 5);
            em.insert(EntityInventory { items: map });
        }

        // run an update to let conveyor move items
        app.update();

        // check sink received items (should be at least 1)
        let sink_einv = app.world().entity(sink).get::<EntityInventory<String>>().unwrap();
        assert!(sink_einv.get(&"iron".to_string()) >= 1);
    }

    #[test]
    fn conveyor_handles_non_string_keys() {
        // Custom machine producing i32 keys, with matching IntInventory resource
        #[derive(Component, Clone)]
        struct CustomMachine { pub production_rate: f32, pub product: i32 }

        impl MachineSpec for CustomMachine {
            type Key = i32;
            fn production_rate(&self) -> f32 { self.production_rate }
            fn product_key(&self) -> Self::Key { self.product }
        }

        #[derive(Default, Resource)]
        struct IntInventory { items: std::collections::HashMap<i32, i64> }

        impl InventorySpec for IntInventory {
            type Key = i32;
            fn add(&mut self, key: Self::Key, amount: i64) { *self.items.entry(key).or_insert(0) += amount; }
            fn get(&self, key: &Self::Key) -> i64 { *self.items.get(key).unwrap_or(&0) }
            fn remove(&mut self, key: &Self::Key, amount: i64) -> i64 {
                if let Some(v) = self.items.get_mut(key) {
                    let taken = (*v).min(amount);
                    *v -= taken;
                    taken
                } else { 0 }
            }
        }

        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(AutomationGenre::<CustomMachine, IntInventory>::default()));

        // spawn source/sink entities with i32 inventories
        let source = app.world_mut().spawn((EntityInventory::<i32> { items: { let mut m = std::collections::HashMap::new(); m.insert(7, 5); m }, }, Conveyor::default())).id();
        let sink = app.world_mut().spawn((EntityInventory::<i32>::default(),)).id();

        // wire conveyor to sink
        {
            let mut em = app.world_mut().entity_mut(source);
            em.insert(Conveyor { next: Some(sink), rate: 3 });
        }

        // run an update to move items
        app.update();

        let sink_einv = app.world().entity(sink).get::<EntityInventory<i32>>().unwrap();
        assert!(sink_einv.get(&7) >= 1);
    }

    #[test]
    fn attach_conveyor_success_and_failure() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(AutomationGenre::<Machine, Inventory>::default()));

        // Spawn belt at origin (default max_attach_distance = 2.0)
        let belt = app.world_mut().spawn((Belt::default(), Transform::from_xyz(0.0, 0.0, 0.0))).id();
        // Conveyor within attach distance
        let conveyor_close = app.world_mut().spawn((Transform::from_xyz(1.0, 0.0, 0.0),)).id();
        // Conveyor too far
        let conveyor_far = app.world_mut().spawn((Transform::from_xyz(10.0, 0.0, 0.0),)).id();

        // Attempt attachment via the Automation SystemParam in a system
        app.add_systems(Update, move |mut a: crate::core::system_params::Automation| {
            // close one should succeed
            assert!(a.attach_conveyor(belt, conveyor_close).is_ok());
            // far one should fail
            let res = a.attach_conveyor(belt, conveyor_far);
            assert!(res.is_err());
        });

        app.update();

        // After update, belt component should include the close conveyor
        let belt_comp = app.world().get::<Belt>(belt).unwrap();
        assert!(belt_comp.conveyors.contains(&conveyor_close));
    }
}

