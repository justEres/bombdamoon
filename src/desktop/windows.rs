//! Ein Fenster besitzt auch seine Kamera und UI-Wurzel. Bei einem Einschlag
//! werden alle drei Entities entfernt, nicht nur das sichtbare Betriebssystemfenster.
use super::{
    Companion, CompanionLabel,
    motion::{DesktopMotion, WindowDrag},
};
use crate::{game::Game, ui::text::label};
#[cfg(any(target_os = "linux", target_os = "windows"))]
use bevy::window::CompositeAlphaMode;
use bevy::{
    camera::RenderTarget,
    prelude::*,
    window::{
        CursorOptions, EnabledButtons, Monitor, PresentMode, PrimaryMonitor, PrimaryWindow,
        WindowCreated, WindowLevel, WindowPosition, WindowRef, WindowResizeConstraints,
        WindowResolution,
    },
};

#[cfg(test)]
pub(super) const MOON_SIZE: UVec2 = UVec2::new(180, 186);
pub(super) const SUN_SIZE: UVec2 = UVec2::new(128, 128);
pub(super) const CLOUD_SIZE: UVec2 = UVec2::new(220, 110);
pub(super) const ROCKET_SIZE: UVec2 = UVec2::new(160, 160);

/// Rand für Explosion plus feste HP-Beschriftung; auch 50 % bleibt lesbar.
pub(super) fn moon_size(settings: &crate::effects::MoonSettings) -> UVec2 {
    let visual = 128.0 * settings.scale();
    UVec2::new(
        (visual * 1.2 + 26.0).ceil() as u32,
        (visual * 1.2 + 32.0).ceil() as u32,
    )
}

/// Sonne und Wolke folgen demselben Größenregler wie der Mond. Die Wolke
/// behält das 2:1-Seitenverhältnis ihres Assets; Darstellung und Trefferbereich
/// lesen diese identischen Maße statt unabhängiger Skalierungswerte.
pub(super) fn sun_size(settings: &crate::effects::MoonSettings) -> UVec2 {
    (SUN_SIZE.as_vec2() * settings.scale()).ceil().as_uvec2()
}
pub(super) fn cloud_size(settings: &crate::effects::MoonSettings) -> UVec2 {
    (CLOUD_SIZE.as_vec2() * settings.scale()).ceil().as_uvec2()
}

#[derive(Component)]
pub(super) struct WindowScene {
    pub camera: Entity,
    pub root: Entity,
}

pub(super) fn spawn_sky(
    mut commands: Commands,
    monitors: Query<(&Monitor, Has<PrimaryMonitor>)>,
    mut motion: ResMut<DesktopMotion>,
    images: Res<crate::visual_assets::GameImages>,
    settings: Res<crate::effects::MoonSettings>,
) {
    if motion.initialized {
        return;
    }
    // Monitor-Entities entstehen erst durch Winit: deshalb Update statt Startup.
    let Some((monitor, _)) = monitors
        .iter()
        .find(|(_, primary)| *primary)
        .or_else(|| monitors.iter().next())
    else {
        return;
    };
    motion.initialized = true;
    motion.screen_origin = monitor.physical_position;
    motion.screen_size = UVec2::new(monitor.physical_width, monitor.physical_height);
    let size = sun_size(&settings);
    let tallest = moon_size(&settings)
        .y
        .max(size.y)
        .max(cloud_size(&settings).y);
    let position =
        super::motion::sky_position(motion.screen_origin, motion.screen_size, size, 0., tallest);
    spawn_window(&mut commands, Companion::Sky, position, &images, size);
}

/// Keine versteckte Rakete im Leerlauf: Das Fenster existiert nur während eines
/// Flugs. Ein Neustart oder Einschlag räumt auch seine Render-Entities auf.
pub(super) fn sync_rocket(
    mut commands: Commands,
    game: Res<Game>,
    primary: Single<&Window, With<PrimaryWindow>>,
    motion: Res<DesktopMotion>,
    companions: Query<(Entity, &Companion, &WindowScene)>,
    images: Res<crate::visual_assets::GameImages>,
    settings: Res<crate::effects::MoonSettings>,
) {
    if !motion.initialized {
        return;
    }
    for kind in [Companion::Rocket, Companion::Cloud] {
        let wanted = match kind {
            Companion::Rocket => game.mission.flight_remaining > 0.0,
            Companion::Cloud => game.weather.cloud_present,
            _ => false,
        };
        let mut exists = false;
        for (entity, current, scene) in &companions {
            if *current != kind {
                continue;
            }
            exists = true;
            if !wanted {
                commands.entity(scene.root).despawn();
                commands.entity(scene.camera).despawn();
                commands.entity(entity).despawn();
            }
        }
        if wanted && !exists {
            let position = if kind == Companion::Rocket {
                super::motion::launchpad(&primary, &motion)
            } else {
                motion.sun_position + Vec2::new(240., -20.)
            };
            spawn_window(
                &mut commands,
                kind,
                position,
                &images,
                if kind == Companion::Rocket {
                    crate::effects::rocket_window_size(game.mission.flying_cargo)
                } else {
                    cloud_size(&settings)
                },
            );
        }
    }
}

/// XWayland kann das beim Erzeugen gesetzte ABOVE-Flag beim Mapping verlieren.
/// Erst nach WindowCreated anheben, damit Winit eine echte Laufzeitänderung sendet.
pub(super) fn promote_windows(
    mut created: MessageReader<WindowCreated>,
    mut windows: Query<&mut Window, With<Companion>>,
) {
    for event in created.read() {
        if let Ok(mut window) = windows.get_mut(event.window) {
            window.window_level = WindowLevel::AlwaysOnTop;
        }
    }
}

fn spawn_window(
    commands: &mut Commands,
    kind: Companion,
    position: Vec2,
    images: &crate::visual_assets::GameImages,
    size: UVec2,
) {
    let title = match kind {
        Companion::Sky => "Bomb da moon - Himmel",
        Companion::Rocket => "Bomb da moon - Rakete",
        Companion::Cloud => "Bomb da moon - Wolke",
    };
    let window = commands
        .spawn((
            Window {
                title: title.into(),
                resolution: WindowResolution::new(size.x, size.y).with_scale_factor_override(1.0),
                position: WindowPosition::At(position.as_ivec2()),
                resize_constraints: WindowResizeConstraints {
                    min_width: 1.0,
                    min_height: 1.0,
                    ..default()
                },
                transparent: true,
                decorations: false,
                resizable: false,
                focused: false,
                skip_taskbar: true,
                // Erst nach dem Mapping auf AlwaysOnTop setzen (siehe promote_windows).
                window_level: WindowLevel::Normal,
                // Jeder FIFO-Swapchain-Wait kann die gesamte App blockieren, wenn ein
                // Zusatzfenster verdeckt ist. Desktop-Fenster dürfen nicht auf VSync warten.
                present_mode: PresentMode::AutoNoVsync,
                enabled_buttons: EnabledButtons {
                    minimize: false,
                    maximize: false,
                    close: false,
                },
                // Windows: DirectComposition benötigt einen expliziten Alpha-Modus;
                // Auto kann auch bei transparent=true eine opaque Surface auswählen.
                #[cfg(any(target_os = "linux", target_os = "windows"))]
                composite_alpha_mode: CompositeAlphaMode::PreMultiplied,
                ..default()
            },
            CursorOptions {
                hit_test: kind != Companion::Rocket,
                ..default()
            }, // Die Rakete darf Klicks nicht verschlucken; Wolken bleiben ziehbar.
            WindowDrag::default(),
            kind,
        ))
        .id();
    let camera = commands
        .spawn((
            Camera2d,
            Camera {
                clear_color: ClearColorConfig::Custom(Color::NONE),
                ..default()
            },
            RenderTarget::Window(WindowRef::Entity(window)),
        ))
        .id();
    let root = spawn_content(commands, camera, kind, images);
    commands.entity(window).insert(WindowScene { camera, root });
}

fn spawn_content(
    commands: &mut Commands,
    camera: Entity,
    kind: Companion,
    images: &crate::visual_assets::GameImages,
) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            UiTargetCamera(camera),
        ))
        .with_children(|root| {
            if kind == Companion::Sky {
                root.spawn((
                    SkyImage::Moon,
                    Node {
                        display: Display::None,
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(2),
                        ..default()
                    },
                ))
                .with_children(|moon| {
                    crate::effects::spawn_moon(moon, images, 128.0);
                    moon.spawn((
                        label("", 11.0, Color::WHITE),
                        TextLayout::justify(Justify::Center),
                        CompanionLabel,
                    ));
                });
            }
            if kind == Companion::Rocket {
                crate::effects::spawn_rocket(root, images);
            } else {
                let (part, image) = if kind == Companion::Sky {
                    (SkyImage::Sun, images.sun.clone())
                } else {
                    (SkyImage::Cloud, images.cloud.clone())
                };
                root.spawn((
                    part,
                    ImageNode::new(image),
                    Node {
                        width: percent(100),
                        height: percent(100),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
            }
        })
        .id()
}

#[derive(Component)]
pub(super) enum SkyImage {
    Moon,
    Sun,
    Cloud,
}

/// Ein Phasenwechsel tauscht nur den Inhalt aus. Das Betriebssystem muss
/// dabei kein Fenster erneut einblenden oder den Fokus neu vergeben.
pub(super) fn refresh_sky(
    game: Res<Game>,
    state: Res<State<crate::app_state::AppState>>,
    mut images: Query<(&SkyImage, &mut Node)>,
    mut clouds: Query<(&Companion, &mut CursorOptions)>,
) {
    let moon = game.weather.is_night() || *state.get() == crate::app_state::AppState::Won;
    for (part, mut node) in &mut images {
        let visible = match part {
            SkyImage::Moon => moon,
            SkyImage::Sun | SkyImage::Cloud => !moon,
        };
        let display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    for (kind, mut cursor) in &mut clouds {
        if *kind == Companion::Cloud && cursor.hit_test == moon {
            cursor.hit_test = !moon;
        }
    }
}
