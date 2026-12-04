//! Gemeinsame Raketenanimation und Flugbahn; keine Spielregeln oder Fensterlogik.
use super::*;

/// Vier 64×128-Frames. Beide Darstellungen verwenden dieselbe Fluguhr;
/// Pause hält damit auch die Flamme an, ein neuer Abschuss startet bei Frame 0.
#[derive(Component)]
pub(crate) struct RocketSprite;
const ROCKET_FRAMES: usize = 4;
pub(super) const ROCKET_FPS: f64 = 12.0;

pub(super) fn rocket_rect(elapsed: f64) -> Rect {
    let frame = (elapsed.max(0.0) * ROCKET_FPS) as usize % ROCKET_FRAMES;
    Rect::new(frame as f32 * 64.0, 0.0, (frame + 1) as f32 * 64.0, 128.0)
}

pub(crate) fn spawn_rocket(parent: &mut ChildSpawnerCommands, images: &GameImages) {
    parent.spawn((
        RocketSprite,
        UiTransform::default(),
        ImageNode {
            rect: Some(rocket_rect(0.0)),
            ..ImageNode::new(images.rocket.clone())
        },
        Node {
            width: px(64),
            height: px(128),
            flex_shrink: 0.0,
            ..default()
        },
        Pickable::IGNORE,
    ));
}

pub(super) fn animate_rocket(
    game: Res<Game>,
    fixed: Res<Time<Fixed>>,
    state: Res<State<AppState>>,
    mut sprites: Query<&mut ImageNode, With<RocketSprite>>,
) {
    let interpolation = if *state.get() == AppState::Playing {
        fixed.overstep().as_secs_f64()
    } else {
        0.0
    };
    let elapsed =
        crate::balance::ROCKET_FLIGHT_SECONDS - game.mission.flight_remaining + interpolation;
    let rect = Some(rocket_rect(elapsed));
    for mut image in &mut sprites {
        if image.rect != rect {
            image.rect = rect;
        }
    }
}

/// Position und analytische Tangente verwenden exakt denselben Flug-Bogen.
/// So zeigt die Spitze auch am Scheitelpunkt entlang der Bahn statt zum Ziel.
pub(crate) fn flight_position(origin: Vec2, target: Vec2, progress: f32) -> Vec2 {
    let t = progress.clamp(0.0, 1.0);
    origin.lerp(target, t) - Vec2::Y * (t * std::f32::consts::PI).sin() * 100.0
}

pub(crate) fn flight_rotation(origin: Vec2, target: Vec2, progress: f32) -> Rot2 {
    let t = progress.clamp(0.0, 1.0);
    let direction =
        target - origin - Vec2::Y * (t * std::f32::consts::PI).cos() * std::f32::consts::PI * 100.0;
    if direction.length_squared() < 0.0001 {
        return Rot2::IDENTITY;
    }
    // Das Asset zeigt nach oben; UI-Koordinaten wachsen nach unten.
    Rot2::radians(direction.x.atan2(-direction.y))
}
