use bevy::prelude::*;
use crate::core::Genre;

pub mod prelude {
    pub use super::{SimulationGenre, ResourceFlow, FlowSpec};
    pub use bevy::prelude::*;
}

/// Trait allowing custom simulation state types to implement stepping behavior.
pub trait FlowSpec: Resource + Default + Send + Sync + 'static {
    fn step(&mut self, dt: f64);
}

/// Simple resource flow for the simulation genre.
#[derive(Debug, Default, Resource)]
pub struct ResourceFlow {
    pub amount: f64,
}

impl FlowSpec for ResourceFlow {
    fn step(&mut self, dt: f64) {
        // For MVP: simple exponential decay + small inflow
        let inflow = 1.0 * dt; // 1 unit per second
        let decay = 0.1 * self.amount * dt; // 10% per second
        self.amount = (self.amount + inflow) - decay;
    }
}

/// Generic simulation genre allowing custom flow resource types.
#[derive(Default)]
pub struct SimulationGenre<S: FlowSpec = ResourceFlow> {
    _marker: std::marker::PhantomData<S>,
}

impl<S: FlowSpec> Genre for SimulationGenre<S> {
    fn build(&self, app: &mut App) {
        app.init_resource::<S>()
            .add_systems(Update, simulate_flow_system::<S>);
    }
}

fn simulate_flow_system<S: FlowSpec>(time: Res<Time>, mut flow: ResMut<S>) {
    let dt = time.delta_secs_f64();
    flow.step(dt);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GenrePlugin;

    #[test]
    fn resource_flow_changes() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(SimulationGenre::<ResourceFlow>::default()));

        let before = app.world().get_resource::<ResourceFlow>().unwrap().amount;
        for _ in 0..5 { app.update(); }
        let after = app.world().get_resource::<ResourceFlow>().unwrap().amount;
        assert!(after > before, "Expected flow to increase from {}, got {}", before, after);
    }

    #[test]
    fn custom_flow_type() {
        #[derive(Default, Resource)]
        struct CustomFlow { pub value: f64 }

        impl FlowSpec for CustomFlow {
            fn step(&mut self, dt: f64) { self.value += dt * 2.0 }
        }

        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(SimulationGenre::<CustomFlow>::default()));

        let before = app.world().get_resource::<CustomFlow>().unwrap().value;
        for _ in 0..3 { app.update(); }
        let after = app.world().get_resource::<CustomFlow>().unwrap().value;
        assert!(after > before, "Expected custom flow to increase");
    }
}
