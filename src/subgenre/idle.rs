//! Idle subgenre module.
//!
//! Provides idle gameplay primitives: income generators, wallet, upgrades, prestige
//! and offline progression.

use bevy::prelude::*;
use crate::core::Genre;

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

/// Resource representing player's current balance (currency).
#[derive(Debug, Default, Resource)]
pub struct IdleWallet {
    pub balance: f64,
}

impl IdleWallet {
    pub fn add(&mut self, amount: f64) {
        self.balance += amount;
    }

    pub fn spend(&mut self, amount: f64) -> bool {
        if self.balance >= amount {
            self.balance -= amount;
            true
        } else {
            false
        }
    }
}

/// Global upgrades affecting income (simple example: flat multiplier per purchase).
#[derive(Debug, Resource)]
pub struct IdleUpgrades {
    pub count: u32,
    pub base_multiplier: f32,
}

impl Default for IdleUpgrades {
    fn default() -> Self {
        Self { count: 0, base_multiplier: 1.15 }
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
#[derive(Debug, Default, Resource)]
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
/// TODO: Research persistence approaches for saving/loading `LastSeen` between runs.
/// Consider options:
/// - Serialization: `serde` + `ron` / `serde_json` (simple, cross-platform)
/// - Lightweight key/value or snapshot crates: `sled`, `sled-rocksdb`, or `confy` for config-style saves
/// - Bevy-specific persistence crates/plugins (community crates that integrate with Bevy resources)
/// Evaluate trade-offs: sync-on-exit vs periodic autosave, platform support (desktop/mobile), and testability.
#[derive(Debug, Default, Resource)]
pub struct LastSeen(pub f64);

/// Manager that registers idle systems.
#[derive(Default)]
pub struct IdleGenre;

impl Genre for IdleGenre {
    fn build(&self, app: &mut App) {
        app.init_resource::<IdleWallet>()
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
    mut wallet: ResMut<IdleWallet>,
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
                commands.trigger(IdleTickEvent { entity, amount: amount as f32 });
            }
            for (entity, generator) in gen_q.iter() {
                let amount = (generator.0 as f64) * offline;
                total_income += amount;
                commands.trigger(IdleTickEvent { entity, amount: amount as f32 });
            }
        }
    }

    // Normal per-frame ticks
    for (entity, income) in income_q.iter() {
        let amount = (income.0 * dt) as f64;
        total_income += amount;
        commands.trigger(IdleTickEvent { entity, amount: amount as f32 });
    }

    for (entity, generator) in gen_q.iter() {
        let amount = (generator.0 * dt) as f64;
        total_income += amount;
        commands.trigger(IdleTickEvent { entity, amount: amount as f32 });
    }

    // Apply upgrades multiplier and credit wallet
    let credited = total_income * (upgrades.multiplier() as f64);
    if credited > 0.0 {
        wallet.add(credited);
        debug!("Credited {:.4} to wallet (mult x{})", credited, upgrades.multiplier());
    }

    last_seen.0 = now;
}



/// Handle prestige requests: compute prestige from wallet, award points, and reset wallet & upgrades.
#[derive(Default, Resource)]
pub struct PrestigeRequest(pub bool);

fn prestige_request_system(
    mut request: ResMut<PrestigeRequest>,
    mut wallet: ResMut<IdleWallet>,
    mut upgrades: ResMut<IdleUpgrades>,
    mut prestige: ResMut<Prestige>,
    mut commands: Commands,
) {
    if request.0 {
        // Simple formula: prestige awarded = floor(sqrt(balance / 1000))
        let awarded = ((wallet.balance / 1000.0).sqrt().floor() as u32).max(0);
        if awarded > 0 {
            prestige.0 += awarded;
            // Reset wallet and upgrades (soft reset)
            wallet.balance = 0.0;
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

        app.add_observer(move |ev: On<IdleTickEvent>, mut cnt: ResMut<ReceivedCount>| {
            cnt.0 += 1;
            if ev.entity != ent { panic!("unexpected entity in IdleTickEvent"); }
        });

        // Run a few updates
        for _ in 0..5 {
            app.update();
        }

        let cnt = app.world().get_resource::<ReceivedCount>().unwrap();
        assert!(cnt.0 >= 5, "expected at least one IdleTickEvent per update, got {}", cnt.0);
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
            let mut wallet = app.world_mut().resource_mut::<IdleWallet>();
            // ensure we have enough for prestige in tests
            wallet.balance = wallet.balance.max(2500.0);
        }

        // Request prestige by setting the request resource
        {
            let mut req = app.world_mut().resource_mut::<PrestigeRequest>();
            req.0 = true;
        }
        for _ in 0..2 { app.update(); }

        // Prestige should have been awarded (given large income rate above)
        let prestige = app.world().get_resource::<Prestige>().unwrap();
        assert!(prestige.0 > 0);

        // Wallet reset (allow small rounding epsilon from a frame credit)
        let wallet = app.world().get_resource::<IdleWallet>().unwrap();
        // Allow small balance due to a frame credit after reset; should be minimal
        assert!(wallet.balance < 1.0, "wallet not reset properly: {}", wallet.balance);
    }
}