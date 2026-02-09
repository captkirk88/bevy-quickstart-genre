use crate::core::{ActionQueue, Genre};
use bevy::prelude::*;

#[derive(Default)]
pub struct ActionGenre;

impl Genre for ActionGenre {
    fn build(&self, app: &mut App) {
        app.init_resource::<ActionQueue>()
            .add_systems(Update, process_actions_system);
    }
}

fn process_actions_system(world: &mut World) {
    if let Some(mut action) = world.resource_mut::<ActionQueue>().pop() {
        action.run(world);
        debug!("Processed action: {}", action.description());
    }
}
