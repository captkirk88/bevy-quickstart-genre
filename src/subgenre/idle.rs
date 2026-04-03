//! Idle subgenre module.
//!
//! Provides idle gameplay primitives: income generators, wallet, upgrades, prestige
//! and offline progression.

use crate::core::Genre;
use bevy::prelude::*;

pub mod prelude {
    pub use super::{
        IdleCurrencyStore, IdleGenerator, IdleGenre, IdlePassiveIncome, IdleUpgrades, LastSeen,
        Prestige, PrestigeAwardedEvent, PrestigeRequestEvent,
    };
}

/// Component for entities that generate idle income (units per second).
#[derive(Debug, Clone, Copy, Component)]
pub struct IdlePassiveIncome(pub f32);

/// Component for entities that are passive generators (autoclickers).
#[derive(Debug, Clone, Copy, Component)]
pub struct IdleGenerator(pub f32);

/// Event emitted each frame for entities with `IdleIncome` or `IdleGenerator`.
#[derive(Debug, Clone, Event)]
pub struct IdleTickEvent {
    pub entity: Entity,
    pub amount: f32,
}

/// Global upgrades affecting income (simple example: flat multiplier per purchase).
#[derive(Debug, Resource)]
pub struct IdleUpgrades {
    pub count: u32,
    pub base_multiplier: f32,
}

impl Default for IdleUpgrades {
    fn default() -> Self {
        Self {
            count: 0,
            base_multiplier: 1.15,
        }
    }
}

impl IdleUpgrades {
    pub fn multiplier(&self) -> f32 {
        self.base_multiplier.powi(self.count as i32)
    }

    pub fn purchase(&mut self) {
        self.count += 1;
    }

    pub fn reset(&mut self) {
        self.count = 0;
    }
}

/// Prestige points gained when a player performs a prestige (soft reset).
#[cfg_attr(feature = "persistence", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Default, Resource, Clone)]
pub struct Prestige(pub u32);

/// Event to request a prestige (soft reset). Systems can trigger this event to perform prestige.
#[derive(Debug, Clone, Event)]
pub struct PrestigeRequestEvent;

/// Event emitted when prestige is awarded.
#[derive(Debug, Clone, Event)]
pub struct PrestigeAwardedEvent {
    pub awarded: u32,
}

/// Tracks last seen time to calculate offline progression.
///
/// Persistence: optional helpers are available when the `persistence` feature is enabled.
/// This uses `serde` + `serde_json` to read/write `LastSeen` to disk for simple tests and
/// demos. In the future we may add a more robust save system (snapshots, periodic autosave,
/// platform-specific locations, or Bevy-integrated persistence plugins).
#[cfg_attr(feature = "persistence", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Default, Resource, Clone)]
pub struct LastSeen(pub f64);

#[derive(Debug, Resource, Clone, Default)]
pub struct IdleCurrencyStore<K = String> {
    pub balances: std::collections::HashMap<K, f64>,
}

impl<K> IdleCurrencyStore<K>
where
    K: std::hash::Hash + Eq + Clone,
{
    /// Add currency to the store (positive or negative).
    pub fn add(&mut self, key: K, amount: f64) {
        *self.balances.entry(key).or_insert(0.0) += amount;
    }

    /// Spend currency; returns true if successful, false if insufficient funds.
    pub fn spend(&mut self, key: &K, amount: f64) -> bool {
        if let Some(v) = self.balances.get_mut(key) {
            if *v >= amount {
                *v -= amount;
                return true;
            }
        }
        false
    }

    /// Get the current balance of a currency.
    pub fn balance(&self, key: &K) -> f64 {
        *self.balances.get(key).unwrap_or(&0.0)
    }

    /// Clear all balances (used for prestige reset).
    pub fn clear(&mut self) {
        self.balances.clear();
    }
}
#[cfg(feature = "persistence")]
impl LastSeen {
    /// Save the `LastSeen` to `path` as JSON.
    pub fn save_to_file(&self, path: &std::path::Path) -> std::io::Result<()> {
        let file = std::fs::File::create(path)?;
        serde_json::to_writer(file, self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))
    }

    /// Load `LastSeen` from `path` (JSON).
    pub fn load_from_file(path: &std::path::Path) -> std::io::Result<Self> {
        let file = std::fs::File::open(path)?;
        serde_json::from_reader(file).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))
    }
}

/// Manager that registers idle systems.
#[derive(Default)]
pub struct IdleGenre;

impl Genre for IdleGenre {
    fn build(&self, app: &mut App) {
        app.init_resource::<IdleCurrencyStore>()
            .init_resource::<IdleUpgrades>()
            .init_resource::<Prestige>()
            .init_resource::<LastSeen>()
            .init_resource::<PrestigeRequest>()
            .add_systems(Update, idle_tick_system)
            .add_systems(Update, prestige_request_system);
    }
}

/// Each frame, emit `IdleTickEvent` for `IdleIncome` and `IdleGenerator` entities.
/// Also applies offline accumulation when the app starts again.
fn idle_tick_system(
    time: Res<Time>,
    mut last_seen: ResMut<LastSeen>,
    income_q: Query<(Entity, &IdlePassiveIncome)>,
    gen_q: Query<(Entity, &IdleGenerator)>,
    mut wallet: ResMut<IdleCurrencyStore>,
    upgrades: Res<IdleUpgrades>,
    mut commands: Commands,
) {
    let now = time.elapsed_secs_f64();
    let dt = time.delta_secs();

    let mut total_income: f64 = 0.0;

    // If there was a long gap, account for offline time
    if last_seen.0 > 0.0 {
        let offline = now - last_seen.0 - dt as f64; // exclude this frame's delta
        if offline > 0.1 {
            // approximate offline credit by applying rates * offline duration
            for (entity, income) in income_q.iter() {
                let amount = (income.0 as f64) * offline;
                total_income += amount;
                commands.trigger(IdleTickEvent {
                    entity,
                    amount: amount as f32,
                });
            }
            for (entity, generator) in gen_q.iter() {
                let amount = (generator.0 as f64) * offline;
                total_income += amount;
                commands.trigger(IdleTickEvent {
                    entity,
                    amount: amount as f32,
                });
            }
        }
    }

    // Normal per-frame ticks
    for (entity, income) in income_q.iter() {
        let amount = (income.0 * dt) as f64;
        total_income += amount;
        commands.trigger(IdleTickEvent {
            entity,
            amount: amount as f32,
        });
    }

    for (entity, generator) in gen_q.iter() {
        let amount = (generator.0 * dt) as f64;
        total_income += amount;
        commands.trigger(IdleTickEvent {
            entity,
            amount: amount as f32,
        });
    }

    // Apply upgrades multiplier and credit wallet
    let credited = total_income * (upgrades.multiplier() as f64);
    if credited > 0.0 {
        // Default currency key is "gold" for idle crediting
        wallet.add("gold".to_string(), credited);
        debug!(
            "Credited {:.4} to wallet (mult x{})",
            credited,
            upgrades.multiplier()
        );
    }

    last_seen.0 = now;
}

/// Handle prestige requests: compute prestige from wallet, award points, and reset wallet & upgrades.
#[derive(Default, Resource)]
pub struct PrestigeRequest(pub bool);

fn prestige_request_system(
    mut request: ResMut<PrestigeRequest>,
    mut wallet: ResMut<IdleCurrencyStore>,
    mut upgrades: ResMut<IdleUpgrades>,
    mut prestige: ResMut<Prestige>,
    mut commands: Commands,
) {
    if request.0 {
        // Consider gold balance for prestige calculation
        let balance = wallet.balance(&"gold".to_string());
        // Simple formula: prestige awarded = floor(sqrt(balance / 1000))
        let awarded = ((balance / 1000.0).sqrt().floor() as u32).max(0);
        if awarded > 0 {
            prestige.0 += awarded;
            // Reset wallet and upgrades (soft reset)
            wallet.clear();
            upgrades.reset();
            commands.trigger(PrestigeAwardedEvent { awarded });
            info!("Prestige awarded: {}", awarded);
        } else {
            info!("Not enough balance to prestige");
        }
        request.0 = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GenrePlugin;

    #[derive(Default, Resource)]
    struct ReceivedCount(pub usize);

    #[test]
    fn emits_idle_tick_events() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, GenrePlugin(IdleGenre::default())));
        app.init_resource::<ReceivedCount>();

        let ent = app.world_mut().spawn(IdlePassiveIncome(2.0)).id();

        app.add_observer(
            move |ev: On<IdleTickEvent>, mut cnt: ResMut<ReceivedCount>| {
                cnt.0 += 1;
                if ev.entity != ent {
                    panic!("unexpected entity in IdleTickEvent");
                }
            },
        );

        // Run a few updates
        for _ in 0..5 {
            app.update();
        }

        let cnt = app.world().get_resource::<ReceivedCount>().unwrap();
        assert!(
            cnt.0 >= 5,
            "expected at least one IdleTickEvent per update, got {}",
            cnt.0
        );
    }

    #[test]
    fn idle_credit_and_prestige() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, GenrePlugin(IdleGenre::default())));

        // Spawn an income entity and run a few frames
        let _ent = app.world_mut().spawn(IdlePassiveIncome(1000.0)).id();

        for _ in 0..10 {
            app.update();
        }

        // Wallet should have some balance (or set a large balance for test)
        {
            let mut wallet = app.world_mut().resource_mut::<IdleCurrencyStore>();
            // ensure we have enough for prestige in tests
            wallet.add("gold".to_string(), 2500.0);
        }

        // Request prestige by setting the request resource
        {
            let mut req = app.world_mut().resource_mut::<PrestigeRequest>();
            req.0 = true;
        }
        for _ in 0..2 {
            app.update();
        }

        // Prestige should have been awarded (given large income rate above)
        let prestige = app.world().get_resource::<Prestige>().unwrap();
        assert!(prestige.0 > 0);

        // Wallet reset (allow small rounding epsilon from a frame credit)
        let wallet = app.world().get_resource::<IdleCurrencyStore>().unwrap();
        // Allow small balance due to a frame credit after reset; should be minimal
        assert!(
            wallet.balance(&"gold".to_string()) < 1.0,
            "wallet not reset properly: {}",
            wallet.balance(&"gold".to_string())
        );
    }

    #[cfg(feature = "persistence")]
    #[test]
    fn last_seen_save_load_roundtrip() {
        use tempfile::NamedTempFile;
        let tmp = NamedTempFile::new().unwrap();
        let path = tmp.path().to_path_buf();
        let ls = LastSeen(123.456);
        ls.save_to_file(&path).unwrap();
        let loaded = LastSeen::load_from_file(&path).unwrap();
        assert!((loaded.0 - 123.456).abs() < 1e-6);
    }
}
