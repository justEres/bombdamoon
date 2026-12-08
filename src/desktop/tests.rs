//! Lebensdauer und Drag-Versatz ohne echten Fenstermanager.
//! Der native XWayland-Pfad wird zusätzlich im laufenden Spiel geprüft.
use super::*;
use crate::{
    balance::*,
    game::{GameAction, GameplayPlugin},
};
use bevy::{
    input::{ButtonState, mouse::MouseButtonInput},
    state::app::StatesPlugin,
    window::{Monitor, PrimaryMonitor, PrimaryWindow, WindowCreated, WindowLevel, WindowPosition},
};

fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        crate::app_state::AppStatePlugin,
        GameplayPlugin,
    ));
    app.add_message::<MouseButtonInput>()
        .add_message::<WindowCreated>();
    app.world_mut().spawn((
        Window {
            resolution: (1000, 750).into(),
            position: WindowPosition::At(IVec2::new(100, 100)),
            ..default()
        },
        PrimaryWindow,
    ));
    app.world_mut().spawn((
        Monitor {
            name: Some("Test".into()),
            physical_width: 1920,
            physical_height: 1080,
            physical_position: IVec2::ZERO,
            scale_factor: 1.0,
            refresh_rate_millihertz: Some(60_000),
            video_modes: vec![],
        },
        PrimaryMonitor,
    ));
    app.add_plugins(DesktopPlugin);
    app.update();
    app
}

fn companion(app: &mut App, kind: Companion) -> Option<Entity> {
    let mut query = app.world_mut().query::<(Entity, &Companion)>();
    query
        .iter(app.world())
        .find_map(|(entity, k)| (*k == kind).then_some(entity))
}

fn launch(app: &mut App) {
    let mut game = app.world_mut().resource_mut::<Game>();
    game.weather.elapsed = game.weather.day_seconds() + game.weather.night_seconds() / 2.;
    game.wallet.u235 = 1;
    game.act(GameAction::LoadAll);
    game.act(GameAction::Launch);
}

#[test]
fn rocket_exists_only_during_flight_and_cleans_up_render_entities() {
    let mut app = test_app();
    assert!(companion(&mut app, Companion::Rocket).is_none());
    let baseline = app.world().entities().count_spawned();
    // Wiederholte Flüge dürfen weder Kameras noch UI-Wurzeln zurücklassen.
    app.world_mut().resource_mut::<Game>().mission.moon_health = 10000.0;
    for _ in 0..5 {
        launch(&mut app);
        app.update();
        let rocket = companion(&mut app, Companion::Rocket).unwrap();
        let scene = app.world().get::<windows::WindowScene>(rocket).unwrap();
        let (root, camera) = (scene.root, scene.camera);
        app.world_mut()
            .resource_mut::<Game>()
            .step(ROCKET_FLIGHT_SECONDS);
        app.update();
        assert!(companion(&mut app, Companion::Rocket).is_none());
        assert!(app.world().get_entity(root).is_err());
        assert!(app.world().get_entity(camera).is_err());
        assert_eq!(app.world().entities().count_spawned(), baseline);
    }
}

#[test]
fn rocket_window_follows_the_global_cursor_instead_of_the_moon() {
    let mut app = test_app();
    launch(&mut app);
    app.update();
    let rocket = companion(&mut app, Companion::Rocket).unwrap();
    let before = app.world().get::<Window>(rocket).unwrap().position;
    let position = app
        .world()
        .resource::<motion::DesktopMotion>()
        .rocket_position;
    app.world_mut()
        .resource_mut::<pointer::DesktopPointer>()
        .position = Some(position + Vec2::new(300., -300.));
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs_f32(0.1));
    app.world_mut().run_schedule(Update);
    let after = app.world().get::<Window>(rocket).unwrap().position;
    let (WindowPosition::At(before), WindowPosition::At(after)) = (before, after) else {
        panic!("Absolute Positionen erwartet");
    };
    assert!(after.x > before.x && after.y < before.y);
    assert!((after - before).as_vec2().length() <= ROCKET_SPEED * 0.1 + 2.);
}

#[test]
fn moon_scale_preserves_horizontal_center_at_midpoint() {
    let mut app = test_app();
    launch(&mut app);
    app.update();
    let moon = companion(&mut app, Companion::Sky).unwrap();
    let window = app.world().get::<Window>(moon).unwrap();
    let WindowPosition::At(position) = window.position else {
        panic!("Absolute Position erwartet");
    };
    let center = position.as_vec2() + window.resolution.physical_size().as_vec2() / 2.0;
    app.world_mut()
        .resource_mut::<crate::effects::MoonSettings>()
        .set_percent(150.0);
    app.update();
    let window = app.world().get::<Window>(moon).unwrap();
    let size = window.resolution.physical_size();
    assert_eq!(
        size,
        windows::moon_size(app.world().resource::<crate::effects::MoonSettings>())
    );
    assert!(size.x > windows::MOON_SIZE.x && size.y > windows::MOON_SIZE.y);
    let WindowPosition::At(position) = window.position else {
        panic!("Absolute Position erwartet");
    };
    let new_center = position.as_vec2() + size.as_vec2() / 2.0;
    assert!((new_center.x - center.x).abs() < 3.0);
    assert!(position.y >= 0);
}

#[test]
fn manual_drag_does_not_snap_moon_back() {
    let mut app = test_app();
    let moon = companion(&mut app, Companion::Sky).unwrap();
    app.world_mut().write_message(MouseButtonInput {
        button: MouseButton::Left,
        state: ButtonState::Pressed,
        window: moon,
    });
    app.update();
    let position = IVec2::new(800, 300);
    app.world_mut().get_mut::<Window>(moon).unwrap().position = WindowPosition::At(position);
    app.update();
    assert_eq!(
        app.world().get::<Window>(moon).unwrap().position,
        WindowPosition::At(position)
    );
    app.world_mut().write_message(MouseButtonInput {
        button: MouseButton::Left,
        state: ButtonState::Released,
        window: moon,
    });
    app.update();
    let WindowPosition::At(after) = app.world().get::<Window>(moon).unwrap().position else {
        panic!("Absolute Position erwartet");
    };
    assert_eq!(after.x, position.x);
    assert!((after.y - position.y).abs() <= 2);
}

#[test]
fn companion_is_promoted_after_native_window_creation() {
    let mut app = test_app();
    let moon = companion(&mut app, Companion::Sky).unwrap();
    app.world_mut()
        .write_message(WindowCreated { window: moon });
    app.update();
    assert_eq!(
        app.world().get::<Window>(moon).unwrap().window_level,
        WindowLevel::AlwaysOnTop
    );
}

#[test]
fn phase_switch_reuses_mapped_windows_and_disables_hidden_cloud_input() {
    let mut app = test_app();
    let sky = companion(&mut app, Companion::Sky).unwrap();
    {
        let mut game = app.world_mut().resource_mut::<Game>();
        game.weather.cloud_present = true;
        game.weather.cloud_generation = 1;
    }
    app.update();
    let cloud = companion(&mut app, Companion::Cloud).unwrap();
    for night in [true, false] {
        let mut game = app.world_mut().resource_mut::<Game>();
        game.weather.elapsed = if night {
            game.weather.day_seconds()
        } else {
            game.weather.cycle_seconds()
        };
        app.update();
        assert_eq!(companion(&mut app, Companion::Sky), Some(sky));
        assert_eq!(companion(&mut app, Companion::Cloud), Some(cloud));
        for entity in [sky, cloud] {
            let window = app.world().get::<Window>(entity).unwrap();
            assert!(window.visible && !window.focused);
        }
        assert_eq!(
            app.world()
                .get::<bevy::window::CursorOptions>(cloud)
                .unwrap()
                .hit_test,
            !night
        );
        let mut images = app.world_mut().query::<(&windows::SkyImage, &Node)>();
        for (part, node) in images.iter(app.world()) {
            assert_eq!(
                node.display != Display::None,
                matches!(part, windows::SkyImage::Moon) == night
            );
        }
    }
}

#[test]
fn entry_starts_at_left_edge_for_each_window_width_and_monitor_origin() {
    let origin = IVec2::new(-1920, 100);
    let monitor = UVec2::new(1920, 1080);
    for width in [64, 128, 180, 334] {
        let size = UVec2::splat(width);
        let position = |t| motion::sky_position(origin, monitor, size, t, width);
        assert_eq!(position(0.).x + width as f32, origin.x as f32);
        assert!(position(0.001).x + width as f32 > origin.x as f32);
        assert_eq!(position(1.).x, (origin.x + 1920) as f32);
    }
}

#[test]
fn moving_a_cloud_away_removes_coverage_and_it_returns_slowly() {
    let mut app = test_app();
    {
        let mut game = app.world_mut().resource_mut::<Game>();
        game.weather.elapsed = game.weather.day_seconds() / 2.;
        game.weather.cloud_present = true;
        game.weather.cloud_generation = 1;
    }
    app.update();
    let cloud = companion(&mut app, Companion::Cloud).unwrap();
    let sun_center = app.world().resource::<motion::DesktopMotion>().sun_position
        + windows::SUN_SIZE.as_vec2() / 2.;
    let cloud_position = sun_center - windows::CLOUD_SIZE.as_vec2() / 2.;
    app.world_mut()
        .resource_mut::<motion::DesktopMotion>()
        .cloud_position = cloud_position;
    app.world_mut().run_schedule(Update);
    assert!(app.world().resource::<Game>().weather.cloud_cover);
    app.world_mut().write_message(MouseButtonInput {
        button: MouseButton::Left,
        state: ButtonState::Pressed,
        window: cloud,
    });
    app.update();
    app.world_mut().get_mut::<Window>(cloud).unwrap().position =
        WindowPosition::At(IVec2::new(1200, 500));
    app.world_mut().run_schedule(Update);
    assert!(!app.world().resource::<Game>().weather.cloud_cover);
    app.world_mut().write_message(MouseButtonInput {
        button: MouseButton::Left,
        state: ButtonState::Released,
        window: cloud,
    });
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs_f32(0.1));
    app.world_mut().run_schedule(Update);
    let moved = app
        .world()
        .resource::<motion::DesktopMotion>()
        .cloud_position;
    assert!(moved.distance(cloud_position) < Vec2::new(1200., 500.).distance(cloud_position));
    assert!(moved.distance(Vec2::new(1200., 500.)) <= 6.);
}

#[test]
fn actual_rocket_body_contact_hits_moon_at_night_and_cloud_during_day() {
    let mut app = test_app();
    launch(&mut app);
    app.update();
    let target = app
        .world()
        .resource::<motion::DesktopMotion>()
        .moon_position
        + windows::moon_size(app.world().resource::<crate::effects::MoonSettings>()).as_vec2() / 2.
        - Vec2::Y * 14.;
    app.world_mut()
        .resource_mut::<motion::DesktopMotion>()
        .rocket_position = target;
    app.world_mut().run_schedule(Update);
    assert_eq!(app.world().resource::<Game>().mission.impacts, 1);
    assert_eq!(
        app.world().resource::<Game>().mission.moon_health,
        MOON_MAX_HEALTH - ROCKET_DAMAGE_PER_U235
    );
    {
        let mut game = app.world_mut().resource_mut::<Game>();
        game.weather.elapsed = game.weather.day_seconds() / 2.;
        game.weather.cloud_present = true;
        game.weather.cloud_generation = 1;
        game.wallet.u235 = 1;
        game.act(GameAction::LoadAll);
        game.act(GameAction::Launch);
    }
    app.update();
    let target = app
        .world()
        .resource::<motion::DesktopMotion>()
        .cloud_position
        + windows::CLOUD_SIZE.as_vec2() / 2.;
    app.world_mut()
        .resource_mut::<motion::DesktopMotion>()
        .rocket_position = target;
    app.world_mut().run_schedule(Update);
    assert_eq!(app.world().resource::<Game>().mission.cloud_impacts, 1);
    assert!(!app.world().resource::<Game>().weather.cloud_present);
    assert_eq!(
        app.world().resource::<Game>().mission.moon_health,
        MOON_MAX_HEALTH - ROCKET_DAMAGE_PER_U235
    );
}

#[test]
fn rocket_nose_contacts_the_target_before_its_center_penetrates_it() {
    let mut app = test_app();
    launch(&mut app);
    app.update();
    let moon = app
        .world()
        .resource::<motion::DesktopMotion>()
        .moon_position
        + windows::moon_size(app.world().resource::<crate::effects::MoonSettings>()).as_vec2() / 2.
        - Vec2::Y * 14.;
    // Body center remains 110 px below a 64-px moon; the up-facing nose touches.
    app.world_mut()
        .resource_mut::<motion::DesktopMotion>()
        .rocket_position = moon + Vec2::Y * 110.;
    app.world_mut().run_schedule(Update);
    assert_eq!(app.world().resource::<Game>().mission.impacts, 1);
}

#[test]
fn shared_sky_scale_resizes_sun_cloud_and_moon_together() {
    let mut app = test_app();
    {
        let mut game = app.world_mut().resource_mut::<Game>();
        game.weather.elapsed = game.weather.day_seconds() / 2.;
        game.weather.cloud_present = true;
        game.weather.cloud_generation = 1;
    }
    app.update();
    let sun = companion(&mut app, Companion::Sky).unwrap();
    let cloud = companion(&mut app, Companion::Cloud).unwrap();
    app.world_mut()
        .resource_mut::<crate::effects::MoonSettings>()
        .set_percent(200.);
    app.update();
    let settings = app.world().resource::<crate::effects::MoonSettings>();
    assert_eq!(
        app.world()
            .get::<Window>(sun)
            .unwrap()
            .resolution
            .physical_size(),
        windows::sun_size(settings)
    );
    assert_eq!(
        app.world()
            .get::<Window>(cloud)
            .unwrap()
            .resolution
            .physical_size(),
        windows::cloud_size(settings)
    );
    assert_eq!(windows::sun_size(settings), windows::SUN_SIZE * 2);
    assert_eq!(windows::cloud_size(settings), windows::CLOUD_SIZE * 2);
    let WindowPosition::At(sun_position) = app.world().get::<Window>(sun).unwrap().position else {
        panic!("Absolute Position erwartet");
    };
    assert!(
        sun_position.y >= 0,
        "Sonne darf oben nicht abgeschnitten werden"
    );
    let scene = app.world().get::<windows::WindowScene>(sun).unwrap();
    let image = app
        .world()
        .get::<Children>(scene.root)
        .unwrap()
        .iter()
        .find(|&child| {
            matches!(
                app.world().get::<windows::SkyImage>(child),
                Some(windows::SkyImage::Sun)
            )
        })
        .unwrap();
    assert!(app.world().get::<ImageNode>(image).is_some());
    assert_eq!(
        app.world().get::<BackgroundColor>(image).unwrap().0,
        Color::NONE
    );
}

#[test]
fn persistent_cloud_tracks_the_hidden_sun_and_returns_in_the_next_day() {
    let mut app = test_app();
    {
        let mut game = app.world_mut().resource_mut::<Game>();
        game.weather.elapsed = game.weather.day_seconds() / 2.;
        game.weather.cloud_present = true;
        game.weather.cloud_generation = 1;
    }
    app.update();
    let dimensions = windows::cloud_size(app.world().resource::<crate::effects::MoonSettings>());
    let sun = app.world().resource::<motion::DesktopMotion>().sun_position
        + windows::SUN_SIZE.as_vec2() / 2.;
    app.world_mut()
        .resource_mut::<motion::DesktopMotion>()
        .cloud_position = sun - dimensions.as_vec2() / 2.;
    {
        let mut game = app.world_mut().resource_mut::<Game>();
        game.weather.elapsed = game.weather.day_seconds() + 1.;
    }
    app.update();
    assert!(app.world().resource::<Game>().weather.cloud_present);
    assert!(!app.world().resource::<Game>().weather.cloud_cover);
    assert!(companion(&mut app, Companion::Cloud).is_some());
    {
        let mut game = app.world_mut().resource_mut::<Game>();
        game.weather.elapsed = game.weather.cycle_seconds() + 1.;
    }
    app.update();
    assert!(companion(&mut app, Companion::Cloud).is_some());
    assert!(app.world().resource::<Game>().weather.cloud_cover);
}
