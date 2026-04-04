use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy_quickstart_genre::prelude::*;

#[derive(Component)]
struct Player;

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_plugins(LogPlugin::default());
    app.add_plugins((
        GenrePlugin(TurnManager::default()),
        GenrePlugin(CardGenre::default()),
    ));

    app.add_systems(Startup, setup);
    app.add_observer(log_turn_start);
    app.add_observer(log_card_drawn);

    for _ in 0..4 {
        app.update();
    }
}

fn setup(mut commands: Commands) {
    let player = commands
        .spawn((
            Player,
            Initiative(10.0),
            ActionPoints(0),
            CardDeck::new().with_cards_per_turn(2).with_hand_limit(5),
        ))
        .id();

    for (index, name) in ["Strike", "Guard", "Scout", "Charge", "Focus"]
        .into_iter()
        .enumerate()
    {
        let Ok(order) = u32::try_from(index) else {
            continue;
        };
        commands.spawn((
            Name::new(name),
            Card,
            CardOwner(player),
            CardZone::DrawPile,
            CardZoneOrder(order),
        ));
    }

    commands.trigger(DrawCardsRequest {
        owner: player,
        count: 3,
    });
}

fn log_turn_start(turn: On<TurnStartEvent>) {
    info!("Turn {} started for {:?}", turn.turn, turn.entity);
}

fn log_card_drawn(event: On<CardDrawnEvent>, names: Query<&Name>) {
    if let Ok(name) = names.get(event.card) {
        info!("{:?} drew {}", event.owner, name.as_str());
    } else {
        info!("{:?} drew {:?}", event.owner, event.card);
    }
}
