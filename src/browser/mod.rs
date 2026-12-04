//! Browser haben nur ein Canvas. Mond und Rakete sind deshalb UI-Dekorationen
//! über der Fabrik, ohne eigene Kamera, Betriebssystemfenster oder Spielregeln.
use crate::{
    app_state::AppState,
    balance::ROCKET_FLIGHT_SECONDS,
    game::Game,
    ui::{GameUiCamera, text::label},
};
use bevy::prelude::*;

#[cfg(test)]
mod tests;

const MOON_POSITION: Vec2 = Vec2::new(820.0, 80.0);

pub struct BrowserFlightPlugin;

impl Plugin for BrowserFlightPlugin {
    fn build(&self, app: &mut App) {
        app
            // Die Hauptkamera wird von GameUiPlugin in Startup angelegt.
            .add_systems(PostStartup, setup)
            .add_systems(Update, animate.after(crate::effects::MoonEffectsSet));
    }
}

#[derive(Component)]
enum FlightPart {
    Layer,
    Moon,
    Rocket,
}

#[derive(Component)]
struct MoonLabel;

fn setup(
    mut commands: Commands,
    camera: Single<Entity, With<GameUiCamera>>,
    images: Res<crate::visual_assets::GameImages>,
) {
    commands
        .spawn((
            FlightPart::Layer,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                ..default()
            },
            UiTargetCamera(*camera),
            GlobalZIndex(1000),
            // Auch während des Flugs bleiben Markt und Buttons bedienbar.
            Pickable::IGNORE,
        ))
        .with_children(|layer| {
            spawn_moon(layer, &images);
            spawn_rocket(layer, &images);
        });
}

/// Mond und Explosion verwenden den gemeinsamen Bildstapel aus effects/.
fn spawn_moon(parent: &mut ChildSpawnerCommands, images: &crate::visual_assets::GameImages) {
    parent
        .spawn((
            FlightPart::Moon,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(3),
                ..placeholder_node(148.0, 182.0)
            },
            Pickable::IGNORE,
        ))
        .with_children(|moon| {
            crate::effects::spawn_moon(moon, images, 148.0);
            moon.spawn((label("MOND", 13.0, Color::WHITE), MoonLabel));
        });
}

/// Der Flugcontainer bewegt das gemeinsame animierte Raketenbild.
fn spawn_rocket(parent: &mut ChildSpawnerCommands, images: &crate::visual_assets::GameImages) {
    parent
        .spawn((
            FlightPart::Rocket,
            placeholder_node(160.0, 160.0),
            Pickable::IGNORE,
        ))
        .with_children(|rocket| crate::effects::spawn_rocket(rocket, images));
}

fn placeholder_node(width: f32, height: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: px(width),
        height: px(height),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::all(px(12)),
        ..default()
    }
}

/// Positionen in den logischen 1000 × 750 UI-Pixeln, mit kleinem Flug-Bogen.
fn rocket_position(progress: f32, target: Vec2) -> Vec2 {
    crate::effects::flight_position(Vec2::new(180.0, 550.0), target, progress)
}

fn animate(
    game: Res<Game>,
    fixed: Res<Time<Fixed>>,
    state: Res<State<AppState>>,
    impact: Res<crate::effects::ImpactAnimation>,
    settings: Res<crate::effects::MoonSettings>,
    mut parts: Query<(&FlightPart, &mut Node, &mut UiTransform)>,
    mut labels: Query<&mut Text, With<MoonLabel>>,
) {
    let flying = game.mission.flight_remaining > 0.0;
    let visible = flying || impact.active();
    let size = 148.0 * settings.scale();
    // Größerer Mond bleibt samt Explosion innerhalb der rechten Canvas-Kante.
    let moon_position = MOON_POSITION - Vec2::X * (size - 148.0);
    let target = moon_position + Vec2::splat(size / 2.0) - Vec2::splat(80.0);
    // Zwischen den 10-Hz-Simulationsschritten flüssig pro Renderframe bewegen.
    let interpolation = if *state.get() == AppState::Playing {
        fixed.overstep().as_secs_f64()
    } else {
        0.0
    };
    let progress = (1.0
        - (game.mission.flight_remaining - interpolation).max(0.0) / ROCKET_FLIGHT_SECONDS)
        as f32;
    for (part, mut node, mut transform) in &mut parts {
        match part {
            FlightPart::Layer => {
                node.display = if visible {
                    Display::Flex
                } else {
                    Display::None
                };
            }
            FlightPart::Moon => {
                // Der Mond schiebt sich beim Start kurz von rechts herein.
                node.width = px(size);
                node.height = px(size + 34.0);
                node.left = px(moon_position.x + (1.0 - (progress * 5.0).min(1.0)) * (size + 32.0));
                node.top = px(moon_position.y);
            }
            FlightPart::Rocket => {
                node.display = if flying { Display::Flex } else { Display::None };
                transform.rotation =
                    crate::effects::flight_rotation(Vec2::new(180.0, 550.0), target, progress);
                let position = rocket_position(progress, target);
                node.left = px(position.x);
                node.top = px(position.y);
            }
        }
    }
    if visible {
        for mut text in &mut labels {
            let value = format!(
                "{}\n{:.0} HP",
                if flying { "MOND" } else { "TREFFER!" },
                game.mission.moon_health
            );
            if text.0 != value {
                text.0 = value;
            }
        }
    }
}
