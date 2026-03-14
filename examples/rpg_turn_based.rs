use bevy::prelude::*;
use bevy_quickstart_genre::{core::ActionQueue, prelude::*};

// Define components for the example
#[derive(Component)]
struct Player;

#[derive(Component)]
struct Enemy;

// Define a custom action for attacking
#[derive(Debug)]
struct AttackAction {
    attacker: Entity,
    target: Entity,
    damage: i32,
}

impl ActionTrait for AttackAction {
    fn actor(&self) -> Entity {
        self.attacker
    }

    fn cost(&self) -> i32 {
        2 // Costs 2 AP
    }

    fn description(&self) -> &str {
        "Attack an enemy"
    }

    fn system(self) -> ActionSystem {
        ActionSystem::new(move |mut query: Query<&mut Health>| {
            if let Ok(mut health) = query.get_mut(self.target) {
                health.0 -= self.damage;
                info!(
                    "Attacked entity {:?} for {} damage!",
                    self.target, self.damage
                );
            }
        })
    }
}

// Another custom action for moving
#[derive(Debug)]
struct MoveAction {
    mover: Entity,
    destination: Vec3,
}

impl ActionTrait for MoveAction {
    fn actor(&self) -> Entity {
        self.mover
    }

    fn cost(&self) -> i32 {
        1 // Costs 1 AP
    }

    fn description(&self) -> &str {
        "Move to a location"
    }

    fn system(self) -> ActionSystem {
        ActionSystem::new(move |mut query: Query<&mut Transform>| {
            if let Ok(mut transform) = query.get_mut(self.mover) {
                transform.translation = self.destination;
                info!("Moved entity {:?} to {:?}", self.mover, self.destination);
            }
        })
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);

    // Add the turn-based subgenre (if feature enabled)
    #[cfg(feature = "turn_based")]
    app.add_plugins(GenrePlugin(
        bevy_quickstart_genre::subgenre::turn_based::TurnManager::default(),
    ));

    // Add the RPG genre (if feature enabled)
    #[cfg(feature = "rpg")]
    app.add_plugins(GenrePlugin(bevy_quickstart_genre::rpg::RpgGenre::default()));

    app.add_systems(Startup, setup);
    app.add_systems(Update, queue_actions);

    app.run();
}

fn setup(mut commands: Commands) {
    #[cfg(feature = "rpg")]
    {
        let player = commands
            .spawn((
                Player,
                Team(1),
                bevy_quickstart_genre::rpg::Health(10),
                bevy_quickstart_genre::rpg::Experience(0),
                bevy_quickstart_genre::rpg::Level(1),
                Initiative(10.0),
                ActionPoints(5),
                Transform::from_translation(Vec3::ZERO),
            ))
            .id();

        let enemy = commands
            .spawn((
                Enemy,
                Team(2),
                bevy_quickstart_genre::rpg::Health(8),
                bevy_quickstart_genre::rpg::Experience(0),
                bevy_quickstart_genre::rpg::Level(1),
                Initiative(8.0),
                ActionPoints(3),
                Transform::from_translation(Vec3::new(5.0, 0.0, 0.0)),
            ))
            .id();

        // Store entities for later use
        commands.insert_resource(PlayerEntities { player, enemy });
    }

    #[cfg(not(feature = "rpg"))]
    {
        commands.spawn((Team(1),));
    }
}

#[derive(Resource)]
struct PlayerEntities {
    player: Entity,
    enemy: Entity,
}

fn queue_actions(
    mut action_queue: ResMut<ActionQueue>,
    entities: Res<PlayerEntities>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if keys.just_pressed(KeyCode::Space) {
        // Queue an attack action from player to enemy
        let attack = AttackAction {
            attacker: entities.player,
            target: entities.enemy,
            damage: 3,
        };
        action_queue.push(attack);

        // Queue a move action (example)
        let move_action = MoveAction {
            mover: entities.player,
            destination: Vec3::new(1.0, 0.0, 0.0),
        };
        action_queue.push(move_action);

        info!("Queued attack and move actions!");
    }
}
