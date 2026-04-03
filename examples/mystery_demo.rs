use bevy::prelude::*;
use bevy_quickstart_genre::prelude::*;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    app.add_plugins(GenrePlugin(MysteryGenre::<Clue>::default()));

    app.add_systems(Startup, setup);
    app.add_observer(on_clue_event);
    app.add_systems(Update, simulate_discoveries);

    app.run();
}

fn setup(world: &mut World) {
    // Spawn several clues in the world
    world.spawn(Clue {
        id: "letter_fragment_1".to_string(),
    });
    world.spawn(Clue {
        id: "letter_fragment_2".to_string(),
    });
    world.spawn(Clue {
        id: "diary_entry".to_string(),
    });
    world.spawn(Clue {
        id: "photograph".to_string(),
    });
    world.spawn(Clue {
        id: "witness_statement".to_string(),
    });

    info!("Mystery: Find all 5 clues to solve the mystery!");
}

fn on_clue_event(
    trigger: On<ClueDiscoveredEvent>,
    mut mystery_state: ResMut<MysteryState<String>>,
) {
    let total_clues = 5; // We spawned 5 clues in setup
    mystery_state.discover(trigger.clue_id.clone());

    info!(
        "🔍 Discovered clue: '{}' ({}/{})",
        trigger.clue_id,
        mystery_state.discovered_count(),
        total_clues
    );

    if mystery_state.discovered_count() == total_clues {
        info!("✅ Mystery Solved! All clues discovered!");
    }
}

fn simulate_discoveries(
    query: Query<(Entity, &Clue), Without<Discovered>>,
    mut commands: Commands,
    time: Res<Time>,
) {
    // Simulate discoveries every 0.5 seconds (for demo purposes)
    static mut ELAPSED: f32 = 0.0;
    unsafe {
        ELAPSED += time.delta_secs();
        if ELAPSED >= 0.5 && !query.is_empty() {
            ELAPSED = 0.0;
            if let Some((entity, clue)) = query.iter().next() {
                commands.trigger(ClueDiscoveredEvent {
                    entity,
                    clue_id: clue.id.clone(),
                });
                commands.entity(entity).insert(Discovered);
            }
        }
    }
}

// Example: In a real game, you would call this from interaction/pickup systems
#[allow(dead_code)]
fn player_discovers_clue(
    entity: Entity,
    clue: &Clue,
    mystery_state: &MysteryState<String>,
    commands: &mut Commands,
) {
    // Check if not already discovered
    if !mystery_state.is_discovered(&clue.id) {
        commands.trigger(ClueDiscoveredEvent {
            entity,
            clue_id: clue.id.clone(),
        });
    }
}
