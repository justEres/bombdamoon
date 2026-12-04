//! Automatische Flugbahn und manuelles Ziehen ergänzen sich über einen Versatz.
//! Während der Fenstermanager zieht, überschreiben wir seine Position nicht.
use super::{
    Companion,
    windows::{ROCKET_SIZE, moon_size},
};
use crate::{app_state::AppState, balance::ROCKET_FLIGHT_SECONDS, game::Game};
use bevy::{
    input::{ButtonState, mouse::MouseButtonInput},
    prelude::*,
    window::{PrimaryWindow, WindowPosition},
};

const MOON_ENTRY_PIXELS_PER_SECOND: f32 = 24.0;
const MOON_FLOAT_AMPLITUDE: f32 = 12.0;

#[derive(Component, Default)]
pub(super) struct WindowDrag {
    pub active: bool,
    pub offset: Vec2,
    pub last_automatic_position: Vec2,
}

#[derive(Resource, Default)]
pub(super) struct DesktopMotion {
    pub initialized: bool,
    pub screen_origin: IVec2,
    pub screen_size: UVec2,
    /// Tatsächliche Mondposition, auch nach manuellem Verschieben.
    pub moon_position: Vec2,
    moon_anchor: Vec2,
    moon_entering: bool,
    elapsed: f32,
    last_launch: u32,
    generation: u32,
    flight_origin: Vec2,
    rocket_rotation: Rot2,
}

impl DesktopMotion {
    pub fn reset_moon(&mut self) {
        self.moon_anchor = Vec2::new(
            (self.screen_origin.x + self.screen_size.x as i32 - 24) as f32,
            (self.screen_origin.y + 80) as f32,
        );
        self.moon_position = self.moon_anchor;
        self.moon_entering = true;
    }
}

pub(super) fn launchpad(primary: &Window, motion: &DesktopMotion) -> Vec2 {
    let origin = match primary.position {
        WindowPosition::At(position) => position,
        _ => {
            motion.screen_origin
                + (motion.screen_size.as_ivec2() - primary.resolution.physical_size().as_ivec2())
                    / 2
        }
    };
    origin.as_vec2()
        + Vec2::new(
            32.0 * primary.scale_factor(),
            primary.physical_height() as f32
                - ROCKET_SIZE.y as f32
                - 116.0 * primary.scale_factor(),
        )
}

/// Wie in window-test übernimmt der Fenstermanager den eigentlichen Drag.
/// Danach bleibt die neue Position erhalten; der Mond gleitet nicht zurück.
pub(super) fn drag_windows(
    mut events: MessageReader<MouseButtonInput>,
    mut motion: ResMut<DesktopMotion>,
    mut companions: Query<(&Companion, &mut Window, &mut WindowDrag)>,
) {
    for event in events.read() {
        if event.button != MouseButton::Left {
            continue;
        }
        let Ok((kind, mut window, mut drag)) = companions.get_mut(event.window) else {
            continue;
        };
        match event.state {
            ButtonState::Pressed => {
                window.start_drag_move();
                drag.active = true;
            }
            ButtonState::Released if drag.active => {
                if let WindowPosition::At(position) = window.position {
                    let previous = drag.last_automatic_position;
                    drag.offset += position.as_vec2() - previous;
                }
                if *kind == Companion::Moon {
                    motion.moon_entering = false;
                }
                drag.active = false;
            }
            _ => {}
        }
    }
}

pub(super) fn move_windows(
    time: (Res<Time>, Res<Time<Fixed>>),
    state: Res<State<AppState>>,
    game: Res<Game>,
    moon_settings: Res<crate::effects::MoonSettings>,
    primary: Single<&Window, With<PrimaryWindow>>,
    mut motion: ResMut<DesktopMotion>,
    mut companions: Query<(&Companion, &mut Window, &mut WindowDrag), Without<PrimaryWindow>>,
) {
    if companions.is_empty() {
        return;
    }
    let moon_size = moon_size(&moon_settings);
    for (kind, mut window, mut drag) in &mut companions {
        if *kind != Companion::Moon {
            continue;
        }
        let old_size = window.resolution.physical_size();
        if old_size != moon_size {
            // Mittelpunkt beim Vergrößern erhalten, kein Sprung der Flugbahn.
            if !drag.active {
                drag.offset += (old_size.as_vec2() - moon_size.as_vec2()) / 2.0;
            }
            window
                .resolution
                .set(moon_size.x as f32, moon_size.y as f32);
        }
    }
    if motion.generation != game.generation {
        motion.generation = game.generation;
        motion.elapsed = 0.0;
        motion.last_launch = 0;
        motion.reset_moon();
        for (_, _, mut drag) in &mut companions {
            *drag = WindowDrag::default();
        }
    }
    let moon_dragging = companions
        .iter()
        .any(|(kind, _, drag)| *kind == Companion::Moon && drag.active);
    if *state.get() == AppState::Playing {
        motion.elapsed += time.0.delta_secs();
        if motion.moon_entering && !moon_dragging {
            let target_x = (motion.screen_origin.x + motion.screen_size.x as i32
                - moon_size.x as i32
                - 70) as f32;
            motion.moon_anchor.x = (motion.moon_anchor.x
                - MOON_ENTRY_PIXELS_PER_SECOND * time.0.delta_secs())
            .max(target_x);
        }
    }
    // Erst den Mond bestimmen, damit die Rakete auch einen verschobenen Mond trifft.
    let automatic_moon =
        motion.moon_anchor + Vec2::Y * (motion.elapsed * 0.35).sin() * MOON_FLOAT_AMPLITUDE;
    for (kind, mut window, mut drag) in &mut companions {
        if *kind != Companion::Moon {
            continue;
        }
        if drag.active {
            if let WindowPosition::At(position) = window.position {
                motion.moon_position = position.as_vec2();
            }
        } else {
            motion.moon_position = automatic_moon + drag.offset;
            set_position(&mut window, &mut drag, motion.moon_position);
        }
    }

    if game.mission.launches != motion.last_launch {
        motion.flight_origin = launchpad(&primary, &motion);
        motion.last_launch = game.mission.launches;
    }
    let interpolation = if *state.get() == AppState::Playing {
        time.1.overstep().as_secs_f64()
    } else {
        0.0
    };
    let t = (1.0 - (game.mission.flight_remaining - interpolation).max(0.0) / ROCKET_FLIGHT_SECONDS)
        .clamp(0.0, 1.0) as f32;
    let target =
        motion.moon_position + (moon_size.as_vec2() - ROCKET_SIZE.as_vec2()) / 2.0 - Vec2::Y * 14.0;
    let automatic_rocket = crate::effects::flight_position(motion.flight_origin, target, t);
    motion.rocket_rotation = crate::effects::flight_rotation(motion.flight_origin, target, t);
    for (kind, mut window, mut drag) in &mut companions {
        if *kind == Companion::Rocket && !drag.active {
            let position = automatic_rocket + drag.offset;
            set_position(&mut window, &mut drag, position);
        }
    }
}

fn set_position(window: &mut Window, drag: &mut WindowDrag, position: Vec2) {
    drag.last_automatic_position = position;
    let position = WindowPosition::At(position.as_ivec2());
    if window.position != position {
        window.position = position;
    }
}

pub(super) fn rotate_rocket(
    motion: Res<DesktopMotion>,
    mut sprites: Query<&mut UiTransform, With<crate::effects::RocketSprite>>,
) {
    for mut transform in &mut sprites {
        transform.rotation = motion.rocket_rotation;
    }
}
