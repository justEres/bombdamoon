//! Tagesgestirne ziehen in einer Phase über den Bildschirm. Eine weggeschobene
//! Wolke folgt der Sonne langsam wieder; Raketen steuert dagegen der Mauszeiger.
use super::{
    Companion,
    pointer::DesktopPointer,
    windows::{ROCKET_SIZE, cloud_size, moon_size, sun_size},
};
use crate::{app_state::AppState, game::Game};
use bevy::{
    input::{ButtonState, mouse::MouseButtonInput},
    prelude::*,
    window::{PrimaryWindow, WindowPosition},
};

const CLOUD_SPEED: f32 = 55.;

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
    pub moon_position: Vec2,
    pub sun_position: Vec2,
    previous_sun_center: Vec2,
    previous_cloud_dimensions: UVec2,
    pub cloud_position: Vec2,
    pub rocket_position: Vec2,
    rocket_rotation: Rot2,
    last_launch: u32,
    cloud_generation: u32,
    generation: u32,
    last_night: bool,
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
            32. * primary.scale_factor(),
            primary.physical_height() as f32 - ROCKET_SIZE.y as f32 - 116. * primary.scale_factor(),
        )
}

pub(super) fn drag_windows(
    mut events: MessageReader<MouseButtonInput>,
    mut companions: Query<(&Companion, &mut Window, &mut WindowDrag)>,
) {
    for event in events.read() {
        if event.button != MouseButton::Left {
            continue;
        }
        let Ok((kind, mut window, mut drag)) = companions.get_mut(event.window) else {
            continue;
        };
        if *kind == Companion::Rocket {
            continue;
        }
        match event.state {
            ButtonState::Pressed => {
                window.start_drag_move();
                drag.active = true;
            }
            ButtonState::Released => finish_drag(&window, &mut drag),
        }
    }
}

fn finish_drag(window: &Window, drag: &mut WindowDrag) {
    if !drag.active {
        return;
    }
    if let WindowPosition::At(position) = window.position {
        drag.offset += position.as_vec2() - drag.last_automatic_position;
    }
    drag.active = false;
}

/// Bei Phasenbeginn berührt die rechte Fensterkante den linken Monitorrand.
pub(super) fn sky_position(
    origin: IVec2,
    screen: UVec2,
    size: UVec2,
    progress: f32,
    tallest: u32,
) -> Vec2 {
    let width = size.x as f32;
    let x = -width + (screen.x as f32 + width) * progress;
    let y = (140. - (progress * std::f32::consts::PI).sin() * 40.).max(tallest as f32 / 2. + 8.)
        - size.y as f32 / 2.;
    origin.as_vec2() + Vec2::new(x, y)
}

pub(super) fn move_windows(
    time: (Res<Time>, Res<Time<Fixed>>, Res<State<AppState>>),
    mut game: ResMut<Game>,
    settings: Res<crate::effects::MoonSettings>,
    primary: Single<&Window, With<PrimaryWindow>>,
    pointer: Res<DesktopPointer>,
    mut motion: ResMut<DesktopMotion>,
    mut companions: Query<(&Companion, &mut Window, &mut WindowDrag), Without<PrimaryWindow>>,
) {
    if !motion.initialized {
        return;
    }
    let playing = *time.2.get() == AppState::Playing;
    let dt = if playing {
        time.0.delta_secs().min(0.1)
    } else {
        0.
    };
    let night = game.weather.is_night();
    let generation = motion.generation != game.generation;
    if generation || night != motion.last_night {
        for (_, _, mut drag) in &mut companions {
            *drag = WindowDrag::default();
        }
        motion.last_night = night;
    }
    if generation {
        motion.generation = game.generation;
        motion.last_launch = 0;
        motion.cloud_generation = 0;
    }
    let phase_seconds = game.weather.phase_seconds();
    let interpolation = if playing {
        time.1.overstep().as_secs_f64()
    } else {
        0.
    };
    let progress = (game.weather.phase_progress() + (interpolation / phase_seconds) as f32).min(1.);
    let moon_dimensions = moon_size(&settings);
    let sun_dimensions = sun_size(&settings);
    let cloud_dimensions = cloud_size(&settings);
    let tallest = moon_dimensions
        .y
        .max(sun_dimensions.y)
        .max(cloud_dimensions.y);
    let show_moon = night || *time.2.get() == AppState::Won;
    motion.sun_position = sky_position(
        motion.screen_origin,
        motion.screen_size,
        sun_dimensions,
        progress,
        tallest,
    );
    motion.moon_position = sky_position(
        motion.screen_origin,
        motion.screen_size,
        moon_dimensions,
        progress,
        tallest,
    );
    for (kind, mut window, mut drag) in &mut companions {
        if pointer.native_available && drag.active && !pointer.left_down {
            finish_drag(&window, &mut drag);
        }
        if *kind != Companion::Sky {
            continue;
        }
        let (size, position) = if show_moon {
            (moon_dimensions, &mut motion.moon_position)
        } else {
            (sun_dimensions, &mut motion.sun_position)
        };
        if window.resolution.physical_size() != size {
            window.resolution.set(size.x as f32, size.y as f32);
        }
        if drag.active {
            if let WindowPosition::At(actual) = window.position {
                *position = actual.as_vec2();
            }
        } else {
            *position += drag.offset;
            set_position(&mut window, &mut drag, *position);
        }
    }
    let sun_center = motion.sun_position + sun_dimensions.as_vec2() / 2.;
    let sun_movement = sun_center - motion.previous_sun_center;
    motion.previous_sun_center = sun_center;
    if game.weather.cloud_present {
        let newly_spawned = motion.cloud_generation != game.weather.cloud_generation;
        if newly_spawned {
            motion.cloud_generation = game.weather.cloud_generation;
            motion.cloud_position = motion.sun_position + Vec2::new(240., -20.);
            for (kind, _, mut drag) in &mut companions {
                if *kind == Companion::Cloud {
                    *drag = WindowDrag::default();
                }
            }
        }
        let mut dragging = false;
        for (kind, mut window, drag) in &mut companions {
            if *kind != Companion::Cloud {
                continue;
            }
            if window.resolution.physical_size() != cloud_dimensions {
                window
                    .resolution
                    .set(cloud_dimensions.x as f32, cloud_dimensions.y as f32);
            }
            if drag.active {
                dragging = true;
                if let WindowPosition::At(position) = window.position {
                    motion.cloud_position = position.as_vec2();
                }
            }
        }
        if !dragging {
            if !newly_spawned {
                motion.cloud_position += sun_movement;
                if motion.previous_cloud_dimensions != UVec2::ZERO
                    && motion.previous_cloud_dimensions != cloud_dimensions
                {
                    let shift = (motion.previous_cloud_dimensions.as_vec2()
                        - cloud_dimensions.as_vec2())
                        / 2.;
                    motion.cloud_position += shift;
                }
            }
            // Auch während der unsichtbaren Nacht mitlaufen. Eine Wolke bleibt
            // bestehen, landet am nächsten Morgen aber nicht am alten Bildschirmrand.
            let target = sun_center - cloud_dimensions.as_vec2() / 2.;
            motion.cloud_position = move_towards(motion.cloud_position, target, CLOUD_SPEED * dt);
            for (kind, mut window, mut drag) in &mut companions {
                if *kind == Companion::Cloud {
                    set_position(&mut window, &mut drag, motion.cloud_position);
                }
            }
        }
        motion.previous_cloud_dimensions = cloud_dimensions;
        let cloud = Rect::from_corners(
            motion.cloud_position,
            motion.cloud_position + cloud_dimensions.as_vec2(),
        );
        let covered = !night && cloud.contains(sun_center);
        if game.weather.cloud_cover != covered {
            game.weather.cloud_cover = covered;
        }
    } else if game.weather.cloud_cover {
        game.weather.cloud_cover = false;
    }

    if game.mission.flight_remaining <= 0. {
        return;
    }
    let cargo = game.mission.flying_cargo;
    let dimensions = crate::effects::rocket_window_size(cargo);
    if motion.last_launch != game.mission.launches {
        motion.last_launch = game.mission.launches;
        motion.rocket_position = launchpad(&primary, &motion) + dimensions.as_vec2() / 2.;
        motion.rocket_rotation = Rot2::IDENTITY;
    }
    let from = motion.rocket_position;
    let previous_rotation = motion.rocket_rotation;
    // Native API is preferred; fallback still permits steering while a Winit
    // window has cursor focus (for unsupported platforms / native Wayland).
    let target = pointer
        .position
        .or_else(|| {
            primary.cursor_position().map(|cursor| {
                let origin = match primary.position {
                    WindowPosition::At(p) => p.as_vec2(),
                    _ => Vec2::ZERO,
                };
                origin + cursor * primary.scale_factor()
            })
        })
        .unwrap_or(from);
    let (position, rotation) =
        crate::effects::steer_rocket(from, target, motion.rocket_rotation, dt);
    motion.rocket_position = position;
    motion.rocket_rotation = rotation;
    for (kind, mut window, mut drag) in &mut companions {
        if *kind == Companion::Rocket {
            if window.resolution.physical_size() != dimensions {
                window
                    .resolution
                    .set(dimensions.x as f32, dimensions.y as f32);
            }
            set_position(&mut window, &mut drag, position - dimensions.as_vec2() / 2.);
        }
    }
    if !playing {
        return;
    }
    let scale = crate::effects::rocket_scale(cargo);
    // The visible nose, not the transparent window or the sprite center,
    // determines contact. Sweep it across this frame to avoid tunnelling.
    let from = nose_position(from, previous_rotation, scale);
    let position = nose_position(position, rotation, scale);
    let radius = 8. * scale;
    if night {
        let moon_center = motion.moon_position + moon_dimensions.as_vec2() / 2. - Vec2::Y * 14.;
        if crate::effects::segment_hits_circle(
            from,
            position,
            moon_center,
            64. * settings.scale() + radius,
        ) {
            game.hit_moon();
        }
    } else if game.weather.cloud_present {
        let cloud = Rect::from_corners(
            motion.cloud_position,
            motion.cloud_position + cloud_dimensions.as_vec2(),
        );
        if crate::effects::segment_hits_rect(from, position, cloud, radius) {
            game.hit_cloud();
        }
    }
}

fn nose_position(center: Vec2, rotation: Rot2, scale: f32) -> Vec2 {
    center + rotation * Vec2::NEG_Y * 52. * scale
}

fn move_towards(position: Vec2, target: Vec2, distance: f32) -> Vec2 {
    let delta = target - position;
    position + delta.normalize_or_zero() * distance.min(delta.length())
}

fn set_position(window: &mut Window, drag: &mut WindowDrag, position: Vec2) {
    drag.last_automatic_position = position;
    let target = WindowPosition::At(position.as_ivec2());
    if window.position != target {
        window.position = target;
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
