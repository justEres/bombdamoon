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
fn rocket_window_moves_toward_moon() {
    let mut app = test_app();
    launch(&mut app);
    app.update();
    let rocket = companion(&mut app, Companion::Rocket).unwrap();
    let before = app.world().get::<Window>(rocket).unwrap().position;
    app.world_mut()
        .resource_mut::<Game>()
        .step(ROCKET_FLIGHT_SECONDS / 2.0);
    app.world_mut().run_schedule(Update);
    let after = app.world().get::<Window>(rocket).unwrap().position;
    let (WindowPosition::At(before), WindowPosition::At(after)) = (before, after) else {
        panic!("Absolute Positionen erwartet");
    };
    assert!(after.x > before.x);
    assert!(after.y < before.y);
}

#[test]
fn moon_scale_resizes_its_window_and_preserves_its_center() {
    let mut app = test_app();
    let moon = companion(&mut app, Companion::Moon).unwrap();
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
    assert!((new_center - center).length() < 3.0);
}

#[test]
fn manual_drag_does_not_snap_moon_back() {
    let mut app = test_app();
    let moon = companion(&mut app, Companion::Moon).unwrap();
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
    let moon = companion(&mut app, Companion::Moon).unwrap();
    app.world_mut()
        .write_message(WindowCreated { window: moon });
    app.update();
    assert_eq!(
        app.world().get::<Window>(moon).unwrap().window_level,
        WindowLevel::AlwaysOnTop
    );
}
