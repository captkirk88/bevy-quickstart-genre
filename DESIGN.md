Design notes for bevy-genre

Core ideas

- Each genre is implemented as a small object that implements the `Genre` trait. The crate exposes `GenrePlugin<T>` so genres can be added to a Bevy `App` like any other plugin.
- Common building blocks (components/resources/events) live in `core` and are intentionally minimal so downstream games can extend them.
- Subgenres (e.g., `turn_based`) are independent plugins that emit events and host small resources that genres can optionally listen to. Because modules are feature-gated, genres can reference subgenre events only when the corresponding feature is enabled.

Extensibility pattern

- To add a new genre, implement `Genre` and register your systems and resources in `build`.
- To subscribe a genre to a subgenre (e.g., turn-based), use `#[cfg(feature = "turn_based")]` to conditionally add systems that listen for subgenre events or resources.
- Subgenres can be written to be generic (e.g., "turn manager" or "initiative manager") and include extension points via events and resources.

Example: Turn-based RPG

- `turn_based::TurnManager` publishes `TurnStartEvent` and `TurnEndEvent` and keeps a `TurnCounter` resource.
- `rpg::RpgGenre` optionally subscribes to `TurnStartEvent` and grants resources or consumes action points.

This approach keeps things decoupled and lets a downstream project pick only the pieces they need.

Notes:
- Examples live in the `examples/` directory and are feature-gated; use the mapping in `README.md` to run them locally.
- Experimental persistence helpers (JSON via `serde`) are available behind the `persistence` feature and are intentionally minimal to keep the core small and testable.
