use bevy::prelude::*;
use bevy_quickstart_genre::prelude::*;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    // Example showing generic machines that produce i32 keys and a matching inventory.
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
                let t = (*v).min(amount);
                *v -= t;
                t
            } else {
                0
            }
        }
    }

    app.add_plugins(GenrePlugin(
        AutomationGenre::<CustomMachine, IntInventory>::default(),
    ));

    // Spawn a belt and an entity transfer (with per-entity i32 inventory)
    let belt = app
        .world_mut()
        .spawn((Belt::default(), Transform::from_xyz(0.0, 0.0, 0.0)))
        .id();
    let transfer = app
        .world_mut()
        .spawn((
            Transform::from_xyz(1.0, 0.0, 0.0),
            EntityInventory::<i32>::default(),
        ))
        .id();

    // Attach transfer to belt at runtime via the Automation SystemParam
    app.add_systems(Update, move |mut a: Automation| {
        let _ = a.attach_item_transfer(belt, transfer);
    });

    // Register a simple recipe for product "iron": consumes 1 "ore" -> produces 1 unit
    app.world_mut().resource_mut::<RecipeRegistry>().register(
        "iron".to_string(),
        Recipe::new(
            {
                let mut m = std::collections::HashMap::new();
                m.insert("ore".to_string(), 1);
                m
            },
            {
                let mut o = std::collections::HashMap::new();
                o.insert("iron".to_string(), 1);
                o
            },
        ),
    );

    // Seed global Inventory with some input raw material ("ore")
    app.world_mut().resource_mut::<IntInventory>().add(0, 10); // keep IntInventory seeded too for demonstration
    // Also seed string inventory fallback in case flows to global Inventory<String>
    app.world_mut()
        .resource_mut::<Inventory<String>>()
        .add("ore".to_string(), 10);

    // Spawn a default string-keyed machine that produces "iron" and give it an entity inventory
    app.world_mut().spawn((
        Machine {
            id: 1,
            production_rate: 1000.0,
            product: "iron".to_string(),
        },
        EntityInventory::<String>::default(),
        MachineState::default(),
    ));

    // Spawn another entity with an EntityInventory to act as a sink (string-keyed)
    let sink = app
        .world_mut()
        .spawn((
            EntityInventory::<String>::default(),
            Transform::from_xyz(2.0, 0.0, 0.0),
        ))
        .id();

    // Wire an additional transfer from the belt to sink
    let conv2 = app
        .world_mut()
        .spawn((Transform::from_xyz(1.0, 0.0, 0.0),))
        .id();
    app.add_systems(Update, move |mut a: Automation| {
        let _ = a.attach_item_transfer(belt, conv2);
    });

    // Run a few frames to let production and transfer tick systems run
    for _ in 0..6 {
        app.update();
    }

    // Inspect global IntInventory resource (should have produced values or moved some via conveyors)
    if let Some(inv) = app.world().get_resource::<IntInventory>() {
        println!("IntInventory[7] = {}", inv.get(&7));
        println!("IntInventory[0 (ore)] = {}", inv.get(&0));
    } else {
        println!(
            "No IntInventory resource present (transfer may have deposited into entity inventory)"
        );
    }

    // Print production stats
    if let Some(stats) = app.world().get_resource::<ProductionStats>() {
        println!("Production Stats for key 7: {}", stats.get(&7.to_string()));
    } else {
        println!("No ProductionStats resource present");
    }
}
