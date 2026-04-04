//! Card game subgenre module.
//!
//! Provides card ownership, pile tracking, deterministic shuffling, and draw helpers
//! without assuming any rendering or UI model.

use crate::core::{Dice, Genre};
use bevy::prelude::*;

#[cfg(feature = "turn_based")]
use crate::subgenre::turn_based::TurnStartEvent;

pub mod prelude {
    pub use super::{
        Card, CardDeck, CardDrawnEvent, CardGenre, CardMovedEvent, CardOperationError, CardOwner,
        CardShuffleSeed, CardShuffledEvent, CardZone, CardZoneOrder, DrawCardsRequest,
    };
}

/// Marker component for entities that represent a card.
#[derive(Debug, Clone, Copy, Component, Default)]
pub struct Card;

/// Identifies which entity owns a card collection.
#[derive(Debug, Clone, Copy, Component)]
pub struct CardOwner(pub Entity);

/// High-level card locations for generic card game state.
#[derive(Debug, Clone, Copy, Component, Default, PartialEq, Eq, Hash)]
pub enum CardZone {
    #[default]
    DrawPile,
    Hand,
    DiscardPile,
    InPlay,
    Exhausted,
}

/// Order of a card inside its current zone, where lower values are drawn first.
#[derive(Debug, Clone, Copy, Component, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct CardZoneOrder(pub u32);

/// Per-owner deck rules that define hand size and automatic draw behavior.
#[derive(Debug, Clone, Copy, Component)]
pub struct CardDeck {
    pub cards_per_turn: usize,
    pub max_hand_size: usize,
    pub reshuffle_discards: bool,
}

impl Default for CardDeck {
    fn default() -> Self {
        Self {
            cards_per_turn: 1,
            max_hand_size: 10,
            reshuffle_discards: true,
        }
    }
}

impl CardDeck {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_cards_per_turn(mut self, cards_per_turn: usize) -> Self {
        self.cards_per_turn = cards_per_turn;
        self
    }

    pub fn with_hand_limit(mut self, max_hand_size: usize) -> Self {
        self.max_hand_size = max_hand_size;
        self
    }

    pub fn without_discard_reshuffle(mut self) -> Self {
        self.reshuffle_discards = false;
        self
    }
}

/// Event raised whenever a card changes zones.
#[derive(Debug, Clone, Copy, Event)]
pub struct CardMovedEvent {
    pub card: Entity,
    pub owner: Entity,
    pub from: CardZone,
    pub to: CardZone,
}

/// Event raised whenever a card is drawn into hand.
#[derive(Debug, Clone, Copy, Event)]
pub struct CardDrawnEvent {
    pub owner: Entity,
    pub card: Entity,
}

/// Event raised whenever discard is shuffled back into draw pile.
#[derive(Debug, Clone, Copy, Event)]
pub struct CardShuffledEvent {
    pub owner: Entity,
    pub card_count: usize,
}

/// Request that a number of cards should be drawn for an owner.
#[derive(Debug, Clone, Copy, Event)]
pub struct DrawCardsRequest {
    pub owner: Entity,
    pub count: usize,
}

/// Error returned when a card operation cannot complete.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardOperationError {
    UnknownCard(Entity),
}

/// Resource storing the deterministic seed used for card shuffles.
#[derive(Debug, Resource)]
pub struct CardShuffleSeed(pub u64);

impl Default for CardShuffleSeed {
    fn default() -> Self {
        Self(0xC0FFEE)
    }
}

/// Manager that wires generic card systems into the app.
#[derive(Default)]
pub struct CardGenre;

impl Genre for CardGenre {
    fn build(&self, app: &mut App) {
        app.init_resource::<CardShuffleSeed>()
            .add_observer(draw_cards_request_observer);

        #[cfg(feature = "turn_based")]
        {
            app.add_observer(draw_cards_on_turn_start);
        }
    }
}

fn draw_cards_request_observer(request: On<DrawCardsRequest>, world: &mut World) {
    let _ = draw_cards_in_world(world, request.owner, request.count);
}

#[cfg(feature = "turn_based")]
fn draw_cards_on_turn_start(turn: On<TurnStartEvent>, world: &mut World) {
    let Ok(deck) = world.query::<&CardDeck>().get(world, turn.entity).copied() else {
        return;
    };

    let hand_count = zone_count_in_world(world, turn.entity, CardZone::Hand);
    if hand_count >= deck.max_hand_size {
        return;
    }

    let available_space = deck.max_hand_size.saturating_sub(hand_count);
    let draw_count = deck.cards_per_turn.min(available_space);
    let _ = draw_cards_in_world(world, turn.entity, draw_count);
}

fn draw_cards_in_world(world: &mut World, owner: Entity, count: usize) -> usize {
    let mut drawn = 0;
    for _ in 0..count {
        if draw_one_in_world(world, owner).is_some() {
            drawn += 1;
        } else {
            break;
        }
    }
    drawn
}

fn draw_one_in_world(world: &mut World, owner: Entity) -> Option<Entity> {
    let deck = world
        .query::<&CardDeck>()
        .get(world, owner)
        .copied()
        .unwrap_or_default();

    if zone_count_in_world(world, owner, CardZone::Hand) >= deck.max_hand_size {
        return None;
    }

    let mut next_card = top_card_in_zone_in_world(world, owner, CardZone::DrawPile);
    if next_card.is_none() && deck.reshuffle_discards {
        let reshuffled = shuffle_discard_into_deck_in_world(world, owner);
        if reshuffled > 0 {
            next_card = top_card_in_zone_in_world(world, owner, CardZone::DrawPile);
        }
    }

    let card = next_card?;
    if move_card_in_world(world, card, CardZone::Hand).is_err() {
        return None;
    }

    world.commands().trigger(CardDrawnEvent { owner, card });
    Some(card)
}

fn move_card_in_world(
    world: &mut World,
    card: Entity,
    to: CardZone,
) -> Result<(), CardOperationError> {
    let Some((owner, from)) = card_owner_and_zone_in_world(world, card) else {
        return Err(CardOperationError::UnknownCard(card));
    };

    let next_order = next_order_in_world(world, owner, to);
    world
        .entity_mut(card)
        .insert((to, CardZoneOrder(next_order)));
    world.commands().trigger(CardMovedEvent {
        card,
        owner,
        from,
        to,
    });
    Ok(())
}

fn shuffle_discard_into_deck_in_world(world: &mut World, owner: Entity) -> usize {
    let mut cards: Vec<Entity> = world
        .query::<(Entity, &CardOwner, &CardZone)>()
        .iter(world)
        .filter(|(_, card_owner, zone)| card_owner.0 == owner && **zone == CardZone::DiscardPile)
        .map(|(entity, _, _)| entity)
        .collect();

    if cards.is_empty() {
        return 0;
    }

    let current_seed = world.resource::<CardShuffleSeed>().0;
    let mut dice = Dice::new(current_seed, 1);
    let mut end = cards.len();
    while end > 1 {
        let Ok(sides) = u32::try_from(end) else {
            break;
        };
        let Ok(swap_index) = usize::try_from(dice.roll_sides(sides)) else {
            break;
        };
        cards.swap(end - 1, swap_index);
        end -= 1;
    }
    world.resource_mut::<CardShuffleSeed>().0 = dice.seed;

    for (index, card) in cards.iter().copied().enumerate() {
        let Ok(order) = u32::try_from(index) else {
            break;
        };
        world
            .entity_mut(card)
            .insert((CardZone::DrawPile, CardZoneOrder(order)));
        world.commands().trigger(CardMovedEvent {
            card,
            owner,
            from: CardZone::DiscardPile,
            to: CardZone::DrawPile,
        });
    }

    world.commands().trigger(CardShuffledEvent {
        owner,
        card_count: cards.len(),
    });

    cards.len()
}

fn card_owner_and_zone_in_world(world: &mut World, card: Entity) -> Option<(Entity, CardZone)> {
    world
        .query::<(Entity, &CardOwner, &CardZone)>()
        .iter(world)
        .find(|(entity, _, _)| *entity == card)
        .map(|(_, owner, zone)| (owner.0, *zone))
}

fn top_card_in_zone_in_world(world: &mut World, owner: Entity, zone: CardZone) -> Option<Entity> {
    world
        .query::<(Entity, &CardOwner, &CardZone, &CardZoneOrder)>()
        .iter(world)
        .filter(|(_, card_owner, card_zone, _)| card_owner.0 == owner && **card_zone == zone)
        .min_by_key(|(_, _, _, order)| order.0)
        .map(|(entity, _, _, _)| entity)
}

fn zone_count_in_world(world: &mut World, owner: Entity, zone: CardZone) -> usize {
    world
        .query::<(&CardOwner, &CardZone)>()
        .iter(world)
        .filter(|(card_owner, card_zone)| card_owner.0 == owner && **card_zone == zone)
        .count()
}

fn next_order_in_world(world: &mut World, owner: Entity, zone: CardZone) -> u32 {
    world
        .query::<(&CardOwner, &CardZone, &CardZoneOrder)>()
        .iter(world)
        .filter(|(card_owner, card_zone, _)| card_owner.0 == owner && **card_zone == zone)
        .map(|(_, _, order)| order.0)
        .max()
        .map_or(0, |value| value.saturating_add(1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GenrePlugin;

    #[test]
    fn draw_request_moves_cards_into_hand() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(CardGenre::default()));

        let owner = app.world_mut().spawn(CardDeck::default()).id();
        for index in 0_u32..3 {
            app.world_mut().spawn((
                Card,
                CardOwner(owner),
                CardZone::DrawPile,
                CardZoneOrder(index),
            ));
        }

        app.world_mut()
            .commands()
            .trigger(DrawCardsRequest { owner, count: 2 });
        app.update();

        let hand_count = app
            .world_mut()
            .query::<(&CardOwner, &CardZone)>()
            .iter(app.world())
            .filter(|(card_owner, zone)| card_owner.0 == owner && **zone == CardZone::Hand)
            .count();
        assert_eq!(hand_count, 2);
    }

    #[test]
    fn reshuffle_recycles_discard_pile() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(GenrePlugin(CardGenre::default()));

        let owner = app.world_mut().spawn(CardDeck::default()).id();
        let discarded_card = app
            .world_mut()
            .spawn((
                Card,
                CardOwner(owner),
                CardZone::DiscardPile,
                CardZoneOrder(0),
            ))
            .id();

        app.world_mut()
            .commands()
            .trigger(DrawCardsRequest { owner, count: 1 });
        app.update();

        let zone = app.world().get::<CardZone>(discarded_card).copied();
        assert_eq!(zone, Some(CardZone::Hand));
    }

    #[cfg(feature = "turn_based")]
    #[test]
    fn turn_start_draws_cards_automatically() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins((
            GenrePlugin(crate::subgenre::turn_based::TurnManager::default()),
            GenrePlugin(CardGenre::default()),
        ));

        let owner = app
            .world_mut()
            .spawn((
                CardDeck::new().with_cards_per_turn(2).with_hand_limit(5),
                crate::core::Initiative(10.0),
                crate::core::ActionPoints(0),
            ))
            .id();

        for index in 0_u32..3 {
            app.world_mut().spawn((
                Card,
                CardOwner(owner),
                CardZone::DrawPile,
                CardZoneOrder(index),
            ));
        }

        app.update();

        let hand_count = app
            .world_mut()
            .query::<(&CardOwner, &CardZone)>()
            .iter(app.world())
            .filter(|(card_owner, zone)| card_owner.0 == owner && **zone == CardZone::Hand)
            .count();
        assert_eq!(hand_count, 2);
    }
}
