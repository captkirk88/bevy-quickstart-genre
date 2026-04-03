//! Idle demo example
//!
//! Run with: `cargo run --example idle_demo --features "idle"`

use bevy::prelude::*;
use bevy_quickstart_genre::core::GenrePlugin;
use bevy_quickstart_genre::subgenre::idle::{
    IdleCurrencyStore, IdleGenerator, IdleGenre, IdlePassiveIncome, IdleUpgrades, Prestige,
    PrestigeRequest,
};

#[derive(Resource)]
struct ClickPower(f64);

#[derive(Component)]
struct ClickBtn;

#[derive(Component)]
struct PrestigeBtn;

#[derive(Component)]
struct StatusText;

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    info!("=== Idle Demo (Clicker UI) ===");
    info!("Left click the big button or press Space to CLICK");
    info!("Press G: Buy generator (cost 50)");
    info!("Press U: Buy global upgrade (cost 100)");
    info!("Press C: Buy click upgrade (cost 25)");
    info!("Press P: Prestige (soft reset)");

    // Seed some income generators and incomes
    commands.spawn(IdlePassiveIncome(5.0)); // passive income
    commands.spawn(IdleGenerator(1.0)); // autoclicker

    // Small initial balance for testing
    let mut store = IdleCurrencyStore::default();
    store.add("gold".to_string(), 150.0);
    commands.insert_resource(store);

    // Click power
    commands.insert_resource(ClickPower(1.0));

    // UI
    commands.spawn((
        // Accepts a `String` or any type that converts into a `String`, such as `&str`
        Text::new("Wallet: 0.00 | Upgrades: 0"),
        TextFont {
            // This font is loaded and will be used instead of the default font.
            font_size: 30.0,
            ..default()
        },
        TextShadow::default(),
        // Set the justification of the Text
        TextLayout::new_with_justify(Justify::Center),
        // Set the style of the Node itself.
        Node {
            position_type: PositionType::Absolute,
            bottom: px(5),
            right: px(5),
            ..default()
        },
        StatusText,
    ));

    // Center big button
    commands.spawn((button(&asset_server, "CLICK"), ClickBtn));

    // Prestige popup button, hidden initially
    commands.spawn((button(&asset_server, "Prestige"), PrestigeBtn));
}

fn button(asset_server: &AssetServer, text: &str) -> impl Bundle {
    (
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Button,
            Node {
                width: px(150),
                height: px(65),
                border: UiRect::all(px(5)),
                // horizontally center child text
                justify_content: JustifyContent::Center,
                // vertically center child text
                align_items: AlignItems::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BorderColor::all(Color::WHITE),
            BackgroundColor(Color::BLACK),
            children![(
                Text::new(text),
                TextFont {
                    font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                    font_size: 33.0,
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.9, 0.9)),
                TextShadow::default(),
            )]
        )],
    )
}

fn keyboard_system(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut commands: Commands,
    mut wallet: ResMut<IdleCurrencyStore>,
    mut upgrades: ResMut<IdleUpgrades>,
    mut prestige_req: ResMut<PrestigeRequest>,
    mut click_power: ResMut<ClickPower>,
    prestige: Res<Prestige>,
) {
    // Click (mouse left or space)
    if mouse.just_pressed(MouseButton::Left) || keys.just_pressed(KeyCode::Space) {
        wallet.add("gold".to_string(), click_power.0);
        info!("Clicked! +{:.2}", click_power.0);
    }

    // Buy generator
    if keys.just_pressed(KeyCode::KeyG) {
        if wallet.spend(&"gold".to_string(), 50.0) {
            commands.spawn(IdleGenerator(1.0));
            info!("Bought generator for 50.00");
        } else {
            info!("Not enough funds to buy generator");
        }
    }

    // Buy upgrade (global multiplier)
    if keys.just_pressed(KeyCode::KeyU) {
        if wallet.spend(&"gold".to_string(), 100.0) {
            upgrades.purchase();
            info!("Bought upgrade; total upgrades: {}", upgrades.count);
        } else {
            info!("Not enough funds to buy upgrade");
        }
    }

    // Buy click upgrade
    if keys.just_pressed(KeyCode::KeyC) {
        if wallet.spend(&"gold".to_string(), 25.0) {
            click_power.0 += 1.0; // +1 currency per click
            info!("Bought click upgrade; click power: {:.2}", click_power.0);
        } else {
            info!("Not enough funds to buy click upgrade");
        }
    }

    // Prestige (soft reset)
    if keys.just_pressed(KeyCode::KeyP) {
        prestige_req.0 = true;
        info!("Prestige requested");
    }

    // Print state
    if keys.just_pressed(KeyCode::KeyO) {
        info!(
            "Wallet: {:.2} | Prestige: {} | Upgrades: {} | Click: {:.2}",
            wallet.balance(&"gold".to_string()),
            prestige.0,
            upgrades.count,
            click_power.0
        );
    }
}

const PRESTIGE_THRESHOLD: f64 = 1000.0;

fn click_button_system(
    mut interaction_query: Query<
        (&bevy::ui::Interaction, &ClickBtn),
        (Changed<bevy::ui::Interaction>, With<Button>),
    >,
    mut wallet: ResMut<IdleCurrencyStore>,
    click_power: Res<ClickPower>,
) {
    for (interaction, _) in interaction_query.iter_mut() {
        if *interaction == bevy::ui::Interaction::Pressed {
            wallet.add("gold".to_string(), click_power.0);
            info!("Clicked UI button! +{:.2}", click_power.0);
        }
    }
}

fn prestige_button_system(
    mut interaction_query: Query<
        (&bevy::ui::Interaction, &PrestigeBtn),
        (Changed<bevy::ui::Interaction>, With<Button>),
    >,
    mut prestige_req: ResMut<PrestigeRequest>,
) {
    for (interaction, _) in interaction_query.iter_mut() {
        if *interaction == bevy::ui::Interaction::Pressed {
            prestige_req.0 = true;
            info!("Prestige requested via UI button");
        }
    }
}

fn prestige_visibility_system(
    wallet: Res<IdleCurrencyStore>,
    mut q: Query<&mut Visibility, With<PrestigeBtn>>,
) {
    for mut vis in q.iter_mut() {
        if wallet.balance(&"gold".to_string()) >= PRESTIGE_THRESHOLD {
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

fn status_text_system(
    wallet: Res<IdleCurrencyStore>,
    prestige: Res<Prestige>,
    upgrades: Res<IdleUpgrades>,
    mut q: Query<&mut ::bevy::prelude::Text, With<StatusText>>,
) {
    for mut text in q.iter_mut() {
        let prestige_part = if prestige.0 > 0 {
            format!(" | Prestige: {}", prestige.0)
        } else {
            "".to_string()
        };
        text.0 = format!(
            "Wallet: {:.2}{} | Upgrades: {}",
            wallet.balance(&"gold".to_string()),
            prestige_part,
            upgrades.count
        );
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(GenrePlugin::<IdleGenre>::default())
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                keyboard_system,
                click_button_system,
                prestige_button_system,
                prestige_visibility_system,
                status_text_system,
            ),
        )
        .run();
}
