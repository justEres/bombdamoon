//! Gemeinsame Mond- und Trefferdarstellung für Canvas und Desktopfenster.
//! Keine eigenen Spielregeln: Der Einschlagszähler stammt aus der Simulation.
use crate::{app_state::AppState, balance::MOON_MAX_HEALTH, game::Game, visual_assets::GameImages};
use bevy::prelude::*;

mod rocket;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use rocket::RocketSprite;
use rocket::animate_rocket;
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) use rocket::{flight_position, flight_rotation};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use rocket::{rocket_scale, segment_hits_circle, segment_hits_rect, steer_rocket};
pub(crate) use rocket::{rocket_window_size, spawn_rocket};
#[cfg(test)]
mod tests;

pub(crate) const MOON_STAGES: usize = 5;
const MOON_FRAME_SIZE: f32 = 100.0;
const EXPLOSION_FRAME_SIZE: f32 = 200.0;
pub(crate) const EXPLOSION_FRAMES: usize = 17;
pub(crate) const EXPLOSION_FPS: f32 = 20.0;
pub(crate) const IMPACT_SECONDS: f32 = EXPLOSION_FRAMES as f32 / EXPLOSION_FPS;

#[derive(Resource)]
pub(crate) struct MoonSettings {
    scale: f32,
}

impl Default for MoonSettings {
    fn default() -> Self {
        Self { scale: 1.0 }
    }
}

impl MoonSettings {
    pub(crate) fn scale(&self) -> f32 {
        self.scale
    }
    pub(crate) fn set_percent(&mut self, percent: f32) {
        self.scale = if percent.is_finite() {
            (percent / 5.0).round().clamp(10.0, 40.0) * 0.05
        } else {
            1.0
        };
    }
}

#[derive(Component)]
struct MoonBaseSize(f32);

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct MoonEffectsSet;

pub(crate) struct MoonEffectsPlugin;

impl Plugin for MoonEffectsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameImages>()
            .init_resource::<ImpactAnimation>()
            .init_resource::<MoonSettings>()
            .add_systems(
                Update,
                (update_impact, refresh_images, refresh_sizes, animate_rocket)
                    .chain()
                    .in_set(MoonEffectsSet),
            );
    }
}

/// Gemeinsame Uhr: mehrere Ansichten zeigen denselben Explosionsframe.
#[derive(Resource, Default)]
pub(crate) struct ImpactAnimation {
    generation: u32,
    impacts: u32,
    elapsed: Option<f32>,
}

impl ImpactAnimation {
    pub(crate) fn active(&self) -> bool {
        self.elapsed.is_some()
    }

    pub(crate) fn frame(&self) -> usize {
        ((self.elapsed.unwrap_or(0.0) * EXPLOSION_FPS) as usize).min(EXPLOSION_FRAMES - 1)
    }

    fn tick(&mut self, game: &Game, seconds: f32) {
        if self.generation != game.generation {
            *self = Self {
                generation: game.generation,
                impacts: game.mission.impacts,
                elapsed: None,
            };
        }
        if self.impacts != game.mission.impacts {
            self.impacts = game.mission.impacts;
            self.elapsed = Some(0.0);
        } else if let Some(elapsed) = &mut self.elapsed {
            *elapsed += seconds;
            if *elapsed >= IMPACT_SECONDS {
                self.elapsed = None;
            }
        }
    }
}

#[derive(Component)]
struct MoonSprite;
#[derive(Component)]
struct ExplosionSprite;

/// 100–81%, 80–61%, 60–41%, 40–21%, 20–0%: immer links nach rechts.
fn moon_stage(health: f64) -> usize {
    let lost = 1.0 - (health / MOON_MAX_HEALTH).clamp(0.0, 1.0);
    ((lost * MOON_STAGES as f64 + 1e-9).floor() as usize).min(MOON_STAGES - 1)
}

fn frame_rect(index: usize, size: f32) -> Rect {
    Rect::new(index as f32 * size, 0.0, (index + 1) as f32 * size, size)
}

/// Ein wiederverwendeter Bildstapel statt neuer Entities pro Treffer/Frame.
pub(crate) fn spawn_moon(parent: &mut ChildSpawnerCommands, images: &GameImages, size: f32) {
    parent
        .spawn((
            Node {
                width: px(size),
                height: px(size),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
            MoonBaseSize(size),
        ))
        .with_children(|stack| {
            stack.spawn((
                MoonSprite,
                crate::visual_assets::moon_image(images),
                Node {
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                Pickable::IGNORE,
            ));
            stack.spawn((
                ExplosionSprite,
                ImageNode {
                    rect: Some(frame_rect(0, EXPLOSION_FRAME_SIZE)),
                    ..ImageNode::new(images.explosion.clone())
                },
                Node {
                    display: Display::None,
                    position_type: PositionType::Absolute,
                    left: percent(-10),
                    top: percent(-10),
                    width: percent(120),
                    height: percent(120),
                    ..default()
                },
                ZIndex(1),
                Pickable::IGNORE,
            ));
        });
}

fn refresh_sizes(settings: Res<MoonSettings>, mut moons: Query<(&MoonBaseSize, &mut Node)>) {
    for (base, mut node) in &mut moons {
        let size = px(base.0 * settings.scale());
        if node.width != size {
            node.width = size;
        }
        if node.height != size {
            node.height = size;
        }
    }
}

fn update_impact(
    game: Res<Game>,
    time: Res<Time>,
    state: Res<State<AppState>>,
    mut animation: ResMut<ImpactAnimation>,
) {
    let seconds = if *state.get() == AppState::Paused {
        0.0
    } else {
        time.delta_secs()
    };
    // Bei Won läuft die letzte Explosion bewusst noch vollständig zu Ende.
    animation.tick(&game, seconds);
}

type ExplosionQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut ImageNode, &'static mut Node),
    (With<ExplosionSprite>, Without<MoonSprite>),
>;

fn refresh_images(
    game: Res<Game>,
    animation: Res<ImpactAnimation>,
    mut moons: Query<&mut ImageNode, (With<MoonSprite>, Without<ExplosionSprite>)>,
    mut explosions: ExplosionQuery,
) {
    let rect = Some(frame_rect(
        moon_stage(game.mission.moon_health),
        MOON_FRAME_SIZE,
    ));
    for mut image in &mut moons {
        if image.rect != rect {
            image.rect = rect;
        }
    }
    for (mut image, mut node) in &mut explosions {
        let display = if animation.active() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        let rect = Some(frame_rect(animation.frame(), EXPLOSION_FRAME_SIZE));
        if image.rect != rect {
            image.rect = rect;
        }
    }
}
