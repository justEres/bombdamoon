//! Ein Canvas statt Desktop-Fenstern: oben läuft Sonne/Mond als Marquee.
//! Im Browser übernimmt ein Autopilot die Rakete (auch auf dem Handy); Treffer
//! und Phasengrenzen behandelt ausschließlich die gemeinsame Simulation.
use crate::{
    app_state::AppState,
    game::Game,
    ui::{GameUiCamera, text::label},
};
use bevy::{prelude::*, window::PrimaryWindow};

#[cfg(test)]
mod tests;
const SKY_HEIGHT: f32 = 84.;
const SUN_SIZE: Vec2 = Vec2::splat(40.);
const CLOUD_SIZE: Vec2 = Vec2::new(96., 48.);
// Rechts oben. Bei 200% nutzt die Wolke die 16px Abstand zwischen der
// 84px-Himmelsleiste und dem HUD: maximal96px, weiterhin ohne verdeckte Konten.
fn cloud_position(scale: f32) -> Vec2 {
    let size = CLOUD_SIZE * scale;
    Vec2::new(1000. - 16. - size.x, ((SKY_HEIGHT - size.y) / 2.).max(0.))
}
const MOON_BASE: f32 = 32.;
const LAUNCHPAD: Vec2 = Vec2::new(180., 634.);

pub struct BrowserFlightPlugin;
impl Plugin for BrowserFlightPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BrowserMotion>()
            .add_systems(PreUpdate, fit_canvas)
            .add_systems(PostStartup, setup)
            .add_systems(
                Update,
                (update_motion, refresh, shade_sun)
                    .chain()
                    .after(crate::effects::MoonEffectsSet),
            );
    }
}

/// CSS can make the canvas narrower on phones. Keep the 1000-pixel logical
/// layout intact by changing UiScale rather than squeezing each individual cell.
fn fit_canvas(windows: Query<&Window, With<PrimaryWindow>>, scale: Option<ResMut<UiScale>>) {
    let (Some(window), Some(mut scale)) = (windows.iter().next(), scale) else {
        return;
    };
    let target = (window.width() / 1000.).clamp(0.1, 1.);
    if (scale.0 - target).abs() > 0.0001 {
        scale.0 = target;
    }
}

#[derive(Component)]
enum FlightPart {
    Layer,
    Moon,
    Sun,
    Cloud,
    Rocket,
}
#[derive(Component)]
struct MoonLabel;
#[derive(Component)]
struct SkyBackground;
#[derive(Component)]
struct SunSprite;

#[derive(Resource, Default)]
struct BrowserMotion {
    generation: u32,
    last_launch: u32,
    cloud_generation: u32,
    cloud_arrival: f32,
    rocket_position: Vec2,
    rocket_rotation: Rot2,
    cloud_position: Vec2,
    sky_position: Vec2,
    last_moon_position: Vec2,
    target_is_moon: bool,
}

fn sky_center(progress: f32) -> Vec2 {
    Vec2::new(-70. + 1140. * progress, 36.)
}

fn setup(
    mut commands: Commands,
    camera: Single<Entity, With<GameUiCamera>>,
    images: Res<crate::visual_assets::GameImages>,
    mut game: ResMut<Game>,
) {
    game.browser_autopilot = true;
    commands
        .spawn((
            FlightPart::Layer,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                ..default()
            },
            UiTargetCamera(*camera),
            GlobalZIndex(1000),
            Pickable::IGNORE,
        ))
        .with_children(|layer| {
            layer.spawn((
                SkyBackground,
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: px(SKY_HEIGHT),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.20, 0.28, 0.37)),
                Pickable::IGNORE,
            ));
            layer
                .spawn((
                    FlightPart::Moon,
                    object_node(MOON_BASE, MOON_BASE + 14.),
                    Pickable::IGNORE,
                ))
                .with_children(|moon| {
                    crate::effects::spawn_moon(moon, &images, MOON_BASE);
                    moon.spawn((label("MOND", 10., Color::WHITE), MoonLabel));
                });
            layer.spawn((
                FlightPart::Sun,
                SunSprite,
                object_node(SUN_SIZE.x, SUN_SIZE.y),
                ImageNode::new(images.sun.clone()),
                Pickable::IGNORE,
            ));
            layer.spawn((
                FlightPart::Cloud,
                object_node(CLOUD_SIZE.x, CLOUD_SIZE.y),
                ImageNode::new(images.cloud.clone()),
                ZIndex(2),
                Pickable::IGNORE,
            ));
            layer
                .spawn((
                    FlightPart::Rocket,
                    object_node(160., 160.),
                    ZIndex(3),
                    Pickable::IGNORE,
                ))
                .with_children(|rocket| crate::effects::spawn_rocket(rocket, &images));
        });
}

fn object_node(width: f32, height: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: px(width),
        height: px(height),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        flex_direction: FlexDirection::Column,
        border_radius: BorderRadius::all(px(10)),
        ..default()
    }
}

fn update_motion(
    time: (Res<Time>, Res<Time<Fixed>>),
    state: Res<State<AppState>>,
    mut game: ResMut<Game>,
    mut motion: ResMut<BrowserMotion>,
    settings: Res<crate::effects::MoonSettings>,
) {
    if !game.browser_autopilot {
        game.browser_autopilot = true;
    }
    let playing = *state.get() == AppState::Playing;
    let dt = if playing {
        time.0.delta_secs().min(0.1)
    } else {
        0.
    };
    if motion.generation != game.generation {
        *motion = BrowserMotion {
            generation: game.generation,
            ..default()
        };
    }
    let phase_seconds = game.weather.phase_seconds();
    let interpolation = if playing {
        time.1.overstep().as_secs_f64()
    } else {
        0.
    };
    let center = sky_center(
        (game.weather.phase_progress() + (interpolation / phase_seconds) as f32).min(1.),
    );
    motion.sky_position = center;
    if game.weather.is_night() {
        motion.last_moon_position = center;
    }
    if game.weather.cloud_present && !game.weather.is_night() {
        if motion.cloud_generation != game.weather.cloud_generation {
            motion.cloud_generation = game.weather.cloud_generation;
            motion.cloud_arrival = 0.;
        }
        motion.cloud_arrival = (motion.cloud_arrival + dt / 3.).min(1.);
        motion.cloud_position =
            cloud_position(settings.scale()) + Vec2::X * (1. - motion.cloud_arrival) * 200.;
        let cover = motion.cloud_arrival >= 1.;
        if game.weather.cloud_cover != cover {
            game.weather.cloud_cover = cover;
        }
    } else if game.weather.cloud_cover {
        game.weather.cloud_cover = false;
    }
    if game.mission.flight_remaining <= 0. {
        return;
    }
    if motion.last_launch != game.mission.launches {
        motion.last_launch = game.mission.launches;
        motion.rocket_position = LAUNCHPAD;
        motion.rocket_rotation = Rot2::IDENTITY;
        motion.target_is_moon = game.weather.is_night();
    }
    let progress = (1.
        - (game.mission.flight_remaining - interpolation).max(0.)
            / game.mission.flight_total.max(0.001))
    .clamp(0., 1.) as f32;
    // Mond bewegt sich während des Flugs weiter. Die Kurve führt weiterhin zum
    // sichtbaren Ziel; bei den letzten Phasen-Millisekunden verkürzt der Core den Flug.
    let target = if motion.target_is_moon {
        center
    } else {
        motion.cloud_position + CLOUD_SIZE * settings.scale() / 2.
    };
    let position = crate::effects::flight_position(LAUNCHPAD, target, progress);
    motion.rocket_position = position;
    motion.rocket_rotation = crate::effects::flight_rotation(LAUNCHPAD, target, progress);
}

fn refresh(
    game: Res<Game>,
    settings: Res<crate::effects::MoonSettings>,
    motion: Res<BrowserMotion>,
    impact: Res<crate::effects::ImpactAnimation>,
    mut parts: Query<(&FlightPart, &mut Node, &mut UiTransform)>,
    mut labels: Query<&mut Text, With<MoonLabel>>,
    mut background: Query<&mut BackgroundColor, With<SkyBackground>>,
) {
    let night = game.weather.is_night();
    let center = motion.sky_position;
    let moon_center = if night {
        center
    } else {
        motion.last_moon_position
    };
    let size = MOON_BASE * settings.scale();
    let rocket_size = crate::effects::rocket_window_size(game.mission.flying_cargo).as_vec2();
    for (part, mut node, mut transform) in &mut parts {
        let (visible, position, dimensions) = match part {
            FlightPart::Layer => (true, Vec2::ZERO, None),
            FlightPart::Moon => (
                night || impact.active() || game.mission.moon_health <= 0.,
                moon_center - Vec2::splat(size / 2.),
                Some(Vec2::new(size, size + 14.)),
            ),
            FlightPart::Sun => (
                !night,
                center + Vec2::Y * 6. - SUN_SIZE * settings.scale() / 2.,
                Some(SUN_SIZE * settings.scale()),
            ),
            FlightPart::Cloud => (
                game.weather.cloud_present && !night,
                motion.cloud_position,
                Some(CLOUD_SIZE * settings.scale()),
            ),
            FlightPart::Rocket => {
                transform.rotation = motion.rocket_rotation;
                (
                    game.mission.flight_remaining > 0.,
                    motion.rocket_position - rocket_size / 2.,
                    Some(rocket_size),
                )
            }
        };
        node.display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        node.left = px(position.x);
        node.top = px(position.y);
        if let Some(dimensions) = dimensions {
            node.width = px(dimensions.x);
            node.height = px(dimensions.y);
        }
    }
    for mut text in &mut labels {
        let value = format!("{:.0} HP", game.mission.moon_health);
        if text.0 != value {
            text.0 = value;
        }
    }
    let color = if night {
        Color::srgb(0.10, 0.14, 0.24)
    } else {
        Color::srgb(0.23, 0.36, 0.46)
    };
    for mut background in &mut background {
        if background.0 != color {
            background.0 = color;
        }
    }
}

/// Nur die Sonne wird bei Bewölkung gedimmt. Die Rasterbilder bleiben ansonsten
/// weiß getönt, damit ihre eigenen Pixel-Farben erhalten bleiben.
fn shade_sun(game: Res<Game>, mut suns: Query<&mut ImageNode, With<SunSprite>>) {
    let color = if game.weather.cloud_cover {
        Color::srgb(0.65, 0.68, 0.67)
    } else {
        Color::WHITE
    };
    for mut sun in &mut suns {
        if sun.color != color {
            sun.color = color;
        }
    }
}
