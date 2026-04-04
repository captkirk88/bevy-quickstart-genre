# bevy-quickstart-genre

Lightweight Bevy utilities for experimenting with game genres and subgenres.

> [!NOTE]
> This is designed for quick experimentation and prototyping, not as a comprehensive genre framework. It provides small, focused plugins and utilities that can be mixed and matched as needed.  It is mainly for my personal use but may be useful to others as well.

## Features
- core (default): Shared resources and traits
- rpg: RPG components & systems
- strategy: Strategy-specific utilities (units, buildings, production, movement, combat) (added)
- action: RTS / action utilities (planned)
- roguelike: Roguelike helpers (builds on RPG)
- quest: Cross-genre quest definitions, progress tracking, and checker-driven objectives
- turn_based: Subgenre plugin providing turn progression
- real_time: Subgenre mode for real-time games
- idle: Subgenre helpers for clicker and offline progression loops
- card: Subgenre helpers for deck, hand, discard, draw, and reshuffle flows

Quickstart

Enable features when depending on the crate or running examples.

## Examples & feature mapping (run with `--features "..."`):
- `rpg_turn_based` — features: `rpg turn_based` — `cargo run --example rpg_turn_based --features "rpg turn_based"`
- `rpg_real_time` — features: `rpg real_time`
- `strategy_turn_based` — features: `strategy turn_based`
- `strategy_real_time` — features: `strategy real_time`
- `action_turn_based` — features: `action turn_based`
- `action_real_time` — features: `action real_time`
- `roguelike_turn_based` — features: `roguelike turn_based`
- `roguelike_real_time` — features: `roguelike real_time`
- `idle_demo` — features: `idle` (add `persistence` to test save/load helpers)
- `card_demo` — features: `card turn_based` (shows automatic turn-start draws plus manual draw requests)
- `automation_demo` — features: `automation` (automation recipes, transfers, production stats)
- `mystery_demo` — features: `mystery` (mystery clue discovery and tracking)
- `adventure_demo` — features: `adventure` (chapter-based progression)
- `quest_demo` — features: `quest` (checker-driven quest definitions and progress tracking)
- `bevy_pkv_demo` — features: `persistence bevy_pkv` — `cargo run --example bevy_pkv_demo --features "persistence bevy_pkv"` (demonstrates `PersistencePlugin` + `init_persistent_resource::<T>()`)

To build all examples locally (CI uses a similar check):

`cargo build --examples --all-features`

Persistence

- Engine-backed PKV (recommended when available): enable the optional `bevy_pkv` dependency and use `PersistencePlugin` + `init_persistent_resource::<T>()` to load/save typed resources automatically.

  Example: run the demo
  `cargo run --example bevy_pkv_demo --features "persistence bevy_pkv"`

  Example usage in your `App`:

  ```rust
  app.add_plugins(MinimalPlugins)
      .add_plugins(bevy_quickstart_genre::persistence::PersistencePlugin::new("company", "game"))
      .init_persistent_resource::<GameSettings>();
  ```

- File-backed fallback (no `bevy_pkv`): use `init_fallback_persistent_resource::<T>(app, "key")` to load a resource from a per-type JSON file and enable save-on-change behavior (writes when the resource mutates).

  Example: persist roguelike state
  `cargo run --example roguelike_turn_based --features "roguelike persistence"`

  Example usage in a genre build:

  ```rust
  use bevy_quickstart_genre::persistence::init_fallback_persistent_resource;
  init_fallback_persistent_resource::<ProcGenSeed>(app, "procgen_seed");
  init_fallback_persistent_resource::<LootTable>(app, "loot_table");
  ```

Design notes

- Each genre is a small `Genre` implementation. The crate exposes `GenrePlugin` to add them to a Bevy `App`.
- Subgenres like `turn_based` expose small manager plugins and events that genres can optionally hook into.
- `card` adds ECS-first card state primitives only: card ownership, zone/order tracking, draw requests, and discard reshuffling without imposing any UI or rendering model.
- The feature flags allow conditional compilation so projects only pay for what they use.
- `quest` provides authored `QuestAsset` definitions, saveable `QuestJournalAsset` snapshots, and a `QuestCheckerRegistry` that maps checker ids to Bevy systems using `In<QuestCheckContext>`.
