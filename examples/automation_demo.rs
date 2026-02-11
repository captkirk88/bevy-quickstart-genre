use bevy::prelude::*;
use bevy_genre::prelude::*;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    // Example showing generic machines that produce i32 keys and a matching inventory.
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
        fn remove(&mut self, key: &Self::Key, amount: i64) -> i64 { if let Some(v) = self.items.get_mut(key) { let t = (*v).min(amount); *v -= t; t } else { 0 } }
    }

    app.add_plugins(GenrePlugin(AutomationGenre::<CustomMachine, IntInventory>::default()));

    // Spawn a belt and an entity conveyor (with per-entity i32 inventory)
    let belt = app.world_mut().spawn((Belt::default(), Transform::from_xyz(0.0, 0.0, 0.0))).id();
    let conveyor = app.world_mut().spawn((Transform::from_xyz(1.0, 0.0, 0.0), EntityInventory::<i32>::default())).id();

    // Attach conveyor to belt at runtime via the Automation SystemParam
    app.add_systems(Update, move |mut a: Automation| {
        let _ = a.attach_conveyor(belt, conveyor);
    });

    // Spawn a machine that produces item key `7` and attach an entity inventory to it
    app.world_mut().spawn((CustomMachine { production_rate: 1000.0, product: 7 }, EntityInventory::<i32>::default()));

    // Run a few frames to let production and conveyor tick systems run
    for _ in 0..3 { app.update(); }

    // Inspect global IntInventory resource (should have produced values or moved some via conveyors)
    if let Some(inv) = app.world().get_resource::<IntInventory>() {
        println!("IntInventory[7] = {}", inv.get(&7));
    } else {
        println!("No IntInventory resource present (conveyor may have deposited into entity inventory)");
    }
}
