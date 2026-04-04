# Design notes for bevy-quickstart-genre

## Core ideas

- Each genre is implemented as a small object that implements the `Genre` trait. The crate exposes `GenrePlugin<T>` so genres can be added to a Bevy `App` like any other plugin.
- Common building blocks (components/resources/events) live in `core` and are intentionally minimal so downstream games can extend them.
- Subgenres (e.g., `turn_based`) are independent plugins that emit events and host small resources that genres can optionally listen to. Because modules are feature-gated, genres can reference subgenre events only when the corresponding feature is enabled.

## Extensibility pattern

- To add a new genre, implement `Genre` and register your systems and resources in `build`.
- To subscribe a genre to a subgenre (e.g., turn-based), use `#[cfg(feature = "turn_based")]` to conditionally add systems that listen for subgenre events or resources.

## Automation design notes

- `automation` provides machine components, per-entity `EntityInventory` components, a global `Inventory` fallback resource, transfer components (`ItemTransfer`, `Belt`), recipe processing (`Recipe`/`RecipeRegistry`), and production tracking (`ProductionStats`).
- Machines prefer `EntityInventory` when present and fall back to the global `Inventory` resource; conveyors move items between `EntityInventory` components and deposit to global inventory when a destination lacks an inventory.
- `AutomationConfig` provides global defaults (e.g., default transfer attach distance and default conveyor rate).
- Recipes are explicit mappings of `inputs` -> `amount` consumed per batch and `outputs` -> `amount` produced per batch; each completed batch (machine progress >= 1.0) atomically consumes inputs and produces all outputs. If inputs are missing, the machine will be stopped and a `MachineStoppedEvent` emitted.

## Card design notes

- `card` is a reusable subgenre rather than a full card-game ruleset. It focuses on the shared state almost every deckbuilder or battler needs: a `Card` marker, `CardOwner`, `CardZone`, and `CardZoneOrder`.
- `CardDeck` lives on the owning entity and defines hand limits, per-turn draw count, and whether discard should be reshuffled automatically.
- `CardGenre` handles `DrawCardsRequest` events, emits `CardMovedEvent` and `CardDrawnEvent`, and uses deterministic shuffling through `core::Dice` so tests remain reproducible.
- When `turn_based` is also enabled, `CardGenre` listens for `TurnStartEvent` and draws cards automatically for the active entity, which keeps the feature usable alongside existing genres without extra glue code.

## Strategy design notes

- `strategy` provides lightweight unit and building components and example systems implementing unit production, movement, and combat.
- Events like `UnitCreatedEvent`, `UnitMovedEvent`, and `UnitAttackedEvent` allow downstream systems and examples to observe and react to unit lifecycle changes.

## Mystery design notes

- `mystery` provides a simple clue discovery system using generic clue types (any component implementing `ClueSpec`).
- The `MysteryState<T>` resource tracks which clues have been discovered using a `HashSet`.
- User systems emit `ClueDiscoveredEvent<T>` events to record discoveries (e.g., when the player interacts with or finds a clue).
- The `Discovered` marker component can be used to tag clue entities that have been found.
- Default `Clue` uses `String` IDs, but custom clue types can use any hashable ID type via the generic `ClueSpec` trait.

## Quest design notes

- `quest` is intentionally cross-genre: quest definitions live in `QuestAsset`, runtime progress lives in `QuestState`, and save snapshots live in `QuestJournalAsset`.
- Objectives and checker-based prerequisites are evaluated through `QuestCheckerRegistry`, which maps authored checker ids to Bevy systems taking `In<QuestCheckContext>` and returning `bool`.
- Optional objectives do not block completion. A quest completes when all non-optional objectives are complete.
- Reward data is modeled structurally in authored assets, but reward execution remains the responsibility of downstream games so the crate does not hard-code RPG or adventure semantics.

Example: Turn-based RPG

- `turn_based::TurnManager` publishes `TurnStartEvent` and `TurnEndEvent` and keeps a `TurnCounter` resource.
- `rpg::RpgGenre` optionally subscribes to `TurnStartEvent` and grants resources or consumes action points.

This approach keeps things decoupled and lets a downstream project pick only the pieces they need.

Notes:
- Examples live in the `examples/` directory and are feature-gated; use the mapping in `README.md` to run them locally.
- Experimental persistence helpers (JSON via `serde`) are available behind the `persistence` feature and are intentionally minimal to keep the core small and testable.

## Persistence design notes

- File-based helpers: The crate provides small JSON save/load helpers for idle-related resources (`LastSeen`, `IdleCurrencyStore<String>`, `Prestige`) behind the `persistence` feature. These helpers are intentionally simple for tests and CI.
- Platform-aware default path: `default_save_path()` uses the `directories` crate to choose a reasonable location for application data (e.g., `%APPDATA%/bevy-quickstart-genre/save.json` on Windows).
- Runtime key/value store: A lightweight `PkvStore` (file-backed JSON) and `PersistencePlugin` are included for simple runtime persistence needs and for testing.
- Optional engine integration: If consumers want a robust, engine-level persistent key-value store with autosave semantics and typed persistent resources, enable the optional `bevy_pkv` dependency. The crate exposes `PersistencePlugin::new(company, game)` which inserts a `bevy_pkv::PkvStore` resource (when `bevy_pkv` is enabled). Apps can then call `init_persistent_resource::<T>()` to load/save typed resources automatically.
- Future work: Consider wiring autosave, or adding a small convenience helper to automatically persist selected resources on a timer. For engine-grade persistence consider adopting `bevy_pkv` as the primary persistence backend.
