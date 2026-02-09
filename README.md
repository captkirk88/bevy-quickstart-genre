# bevy-genre

Lightweight Bevy utilities for experimenting with game genres and subgenres.

Features
- core (default): Shared resources and traits
- rpg: RPG components & systems
- strategy: Strategy-specific utilities (planned)
- action: RTS / action utilities (planned)
- roguelike: Roguelike helpers (builds on RPG)
- turn_based: Subgenre plugin providing turn progression
- real_time: Subgenre mode for real-time games

Quickstart

Enable features when depending on the crate or running examples.

Run the example with the turn-based RPG combination:

cargo run --example rpg_turn_based --features "rpg turn_based"

Design notes

- Each genre is a small `Genre` implementation. The crate exposes `GenrePlugin` to add them to a Bevy `App`.
- Subgenres like `turn_based` expose small manager plugins and events that genres can optionally hook into.
- The feature flags allow conditional compilation so projects only pay for what they use.
