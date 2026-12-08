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
    mut sprites: Query<(&mut ImageNode, &mut Node), With<RocketSprite>>,
) {
    let interpolation = if *state.get() == AppState::Playing {
        fixed.overstep().as_secs_f64()
    } else {
        0.0
    };
    let elapsed = game.mission.flight_total - game.mission.flight_remaining + interpolation;
    let rect = Some(rocket_rect(elapsed));
    let scale = rocket_scale(game.mission.flying_cargo);
    for (mut image, mut node) in &mut sprites {
        let size = Vec2::new(64., 128.) * scale;
        if node.width != px(size.x) {
            node.width = px(size.x);
        }
        if node.height != px(size.y) {
            node.height = px(size.y);
        }
        if image.rect != rect {
            image.rect = rect;
        }
    }
}

/// Position und analytische Tangente verwenden exakt denselben Flug-Bogen.
/// So zeigt die Spitze auch am Scheitelpunkt entlang der Bahn statt zum Ziel.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn flight_position(origin: Vec2, target: Vec2, progress: f32) -> Vec2 {
    let t = progress.clamp(0.0, 1.0);
    origin.lerp(target, t) - Vec2::Y * (t * std::f32::consts::PI).sin() * 100.0
}

#[cfg(any(target_arch = "wasm32", test))]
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

/// Geladenes Uran vergrößert die Rakete, aber nie unter das Originalsprite.
/// Die Obergrenze hält Fenster/Hitbox auch bei sehr großen Vorräten bedienbar.
pub(crate) fn rocket_scale(cargo: u64) -> f32 {
    (crate::balance::ROCKET_MIN_SCALE
        + cargo.saturating_sub(1) as f32 * crate::balance::ROCKET_SCALE_PER_U235)
        .clamp(
            crate::balance::ROCKET_MIN_SCALE,
            crate::balance::ROCKET_MAX_SCALE,
        )
}

pub(crate) fn rocket_window_size(cargo: u64) -> UVec2 {
    UVec2::splat((160.0 * rocket_scale(cargo)).ceil() as u32)
}

/// Begrenzte Geschwindigkeit statt Teleport zum Zeiger. Ohne Mausbewegung
/// wartet die Rakete am Zeiger; Rotation wird aus ihrer echten Bewegung gebildet.
pub(crate) fn steer_rocket(
    position: Vec2,
    target: Vec2,
    rotation: Rot2,
    seconds: f32,
) -> (Vec2, Rot2) {
    let delta = target - position;
    if delta.length_squared() < 0.01 || seconds <= 0.0 {
        return (position, rotation);
    }
    let distance = delta.length();
    let direction = delta / distance;
    let next = position + direction * distance.min(crate::balance::ROCKET_SPEED * seconds);
    (next, Rot2::radians(direction.x.atan2(-direction.y)))
}

/// Durchgehender Segmenttest: selbst ein langsamer Renderframe darf das Ziel
/// nicht überspringen. Getestet wird der Raketenkörper, nicht sein transparentes Fenster.
pub(crate) fn segment_hits_circle(from: Vec2, to: Vec2, center: Vec2, radius: f32) -> bool {
    let direction = to - from;
    let t = if direction.length_squared() > 0.0001 {
        ((center - from).dot(direction) / direction.length_squared()).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (from + direction * t - center).length_squared() <= radius * radius
}

pub(crate) fn segment_hits_rect(from: Vec2, to: Vec2, rect: Rect, padding: f32) -> bool {
    let min = rect.min - Vec2::splat(padding);
    let max = rect.max + Vec2::splat(padding);
    let direction = to - from;
    let mut enter = 0.0_f32;
    let mut leave = 1.0_f32;
    for (origin, delta, low, high) in [
        (from.x, direction.x, min.x, max.x),
        (from.y, direction.y, min.y, max.y),
    ] {
        if delta.abs() < 0.0001 {
            if origin < low || origin > high {
                return false;
            }
        } else {
            let a = (low - origin) / delta;
            let b = (high - origin) / delta;
            enter = enter.max(a.min(b));
            leave = leave.min(a.max(b));
            if enter > leave {
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod steering_tests {
    use super::*;
    #[test]
    fn missile_growth_is_bounded_and_cursor_motion_has_a_speed_limit() {
        assert_eq!(rocket_scale(0), crate::balance::ROCKET_MIN_SCALE);
        assert_eq!(rocket_scale(1), crate::balance::ROCKET_MIN_SCALE);
        assert!(rocket_scale(5) > rocket_scale(1));
        assert_eq!(rocket_scale(u64::MAX), crate::balance::ROCKET_MAX_SCALE);
        let (position, rotation) =
            steer_rocket(Vec2::ZERO, Vec2::new(100., 0.), Rot2::IDENTITY, 0.1);
        assert!((position.x - crate::balance::ROCKET_SPEED * 0.1).abs() < 0.001);
        assert!((rotation * Vec2::NEG_Y - Vec2::X).length() < 0.001);
        assert_eq!(steer_rocket(position, Vec2::ZERO, rotation, 0.).0, position);
    }
    #[test]
    fn swept_collision_catches_crossings_but_not_nearby_targets() {
        assert!(segment_hits_circle(
            Vec2::ZERO,
            Vec2::new(100., 0.),
            Vec2::new(50., 0.),
            10.
        ));
        assert!(!segment_hits_circle(
            Vec2::ZERO,
            Vec2::new(100., 0.),
            Vec2::new(50., 30.),
            10.
        ));
        let rect = Rect::new(40., -10., 60., 10.);
        assert!(segment_hits_rect(Vec2::ZERO, Vec2::new(100., 0.), rect, 0.));
        assert!(!segment_hits_rect(
            Vec2::new(0., 30.),
            Vec2::new(100., 30.),
            rect,
            2.
        ));
    }
}
