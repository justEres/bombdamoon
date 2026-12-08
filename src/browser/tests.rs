use super::*;
use crate::{
    app_state::AppStatePlugin,
    balance::*,
    game::{GameAction, GameplayPlugin},
    ui::GameUiPlugin,
};
use bevy::state::app::StatesPlugin;

fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        AppStatePlugin,
        GameplayPlugin,
        GameUiPlugin,
        BrowserFlightPlugin,
    ));
    app.update();
    app
}
fn part(app: &mut App, predicate: fn(&FlightPart) -> bool) -> Entity {
    app.world_mut()
        .query::<(Entity, &FlightPart)>()
        .iter(app.world())
        .find_map(|(id, part)| predicate(part).then_some(id))
        .unwrap()
}

#[test]
fn sky_is_always_present_and_switches_moon_for_sun_without_extra_windows() {
    let mut app = test_app();
    let count = app.world().entities().len();
    let layer = part(&mut app, |p| matches!(p, FlightPart::Layer));
    let sun = part(&mut app, |p| matches!(p, FlightPart::Sun));
    let moon = part(&mut app, |p| matches!(p, FlightPart::Moon));
    assert_eq!(app.world().get::<Pickable>(layer), Some(&Pickable::IGNORE));
    assert_eq!(
        app.world().get::<Node>(layer).unwrap().display,
        Display::Flex
    );
    assert_eq!(app.world().get::<Node>(sun).unwrap().display, Display::Flex);
    assert_eq!(
        app.world().get::<Node>(moon).unwrap().display,
        Display::None
    );
    assert_eq!(
        app.world_mut()
            .query::<&Camera2d>()
            .iter(app.world())
            .count(),
        1
    );
    assert_eq!(
        app.world_mut().query::<&Window>().iter(app.world()).count(),
        0
    );
    {
        let mut game = app.world_mut().resource_mut::<Game>();
        game.weather.elapsed = game.weather.day_seconds() + game.weather.night_seconds() / 2.;
    }
    app.update();
    assert_eq!(app.world().get::<Node>(sun).unwrap().display, Display::None);
    assert_eq!(
        app.world().get::<Node>(moon).unwrap().display,
        Display::Flex
    );
    assert_eq!(app.world().entities().len(), count);
    assert!(sky_center(0.).x < 0. && sky_center(1.).x > 1000.);
}

#[test]
fn browser_autopilot_hits_moon_without_pointer_input_or_extra_entities() {
    let mut app = test_app();
    let count = app.world().entities().len();
    let rocket = part(&mut app, |p| matches!(p, FlightPart::Rocket));
    {
        let mut game = app.world_mut().resource_mut::<Game>();
        game.weather.elapsed = game.weather.day_seconds() + game.weather.night_seconds() / 2.;
        game.wallet.u235 = 2;
        game.act(GameAction::LoadAll);
        game.act(GameAction::Launch);
    }
    app.update();
    assert_eq!(
        app.world().get::<Node>(rocket).unwrap().display,
        Display::Flex
    );
    let duration = app.world().resource::<Game>().mission.flight_total;
    app.world_mut().resource_mut::<Game>().step(duration);
    app.update();
    assert_eq!(
        app.world().get::<Node>(rocket).unwrap().display,
        Display::None
    );
    assert_eq!(
        app.world().resource::<Game>().mission.moon_health,
        MOON_MAX_HEALTH - 2. * ROCKET_DAMAGE_PER_U235
    );
    assert!(
        app.world()
            .resource::<crate::effects::ImpactAnimation>()
            .active()
    );
    app.world_mut()
        .resource_mut::<Game>()
        .act(GameAction::Restart);
    app.update();
    assert_eq!(app.world().entities().len(), count);
}

#[test]
fn browser_cloud_is_a_fixed_upper_right_target_and_autopilot_destroys_it() {
    let mut app = test_app();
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
    let cloud = part(&mut app, |p| matches!(p, FlightPart::Cloud));
    assert_eq!(
        app.world().get::<Node>(cloud).unwrap().display,
        Display::Flex
    );
    let duration = app.world().resource::<Game>().mission.flight_total;
    app.world_mut().resource_mut::<Game>().step(duration);
    app.update();
    assert!(!app.world().resource::<Game>().weather.cloud_present);
    assert_eq!(
        app.world().get::<Node>(cloud).unwrap().display,
        Display::None
    );
    assert_eq!(
        app.world().resource::<Game>().mission.moon_health,
        MOON_MAX_HEALTH
    );
    assert_eq!(app.world().resource::<Game>().mission.cloud_impacts, 1);
    assert!(
        !app.world()
            .resource::<crate::effects::ImpactAnimation>()
            .active()
    );
}

#[test]
fn narrow_canvas_scales_the_whole_layout_without_resizing_individual_cells() {
    use bevy::{ecs::system::RunSystemOnce, window::PrimaryWindow};
    let mut app = test_app();
    app.insert_resource(UiScale(1.));
    let window = app
        .world_mut()
        .spawn((
            Window {
                resolution: (500, 417).into(),
                ..default()
            },
            PrimaryWindow,
        ))
        .id();
    app.world_mut().run_system_once(fit_canvas).unwrap();
    assert_eq!(app.world().resource::<UiScale>().0, 0.5);
    app.world_mut()
        .get_mut::<Window>(window)
        .unwrap()
        .resolution
        .set(1600., 1334.);
    app.world_mut().run_system_once(fit_canvas).unwrap();
    assert_eq!(app.world().resource::<UiScale>().0, 1.);
}

#[test]
fn shared_sky_scale_keeps_sun_and_cloud_inside_the_header_space() {
    let mut app = test_app();
    {
        let mut game = app.world_mut().resource_mut::<Game>();
        game.weather.elapsed = game.weather.day_seconds() / 2.;
        game.weather.cloud_present = true;
        game.weather.cloud_generation = 1;
    }
    app.world_mut()
        .resource_mut::<crate::effects::MoonSettings>()
        .set_percent(200.);
    app.update();
    let sun = part(&mut app, |p| matches!(p, FlightPart::Sun));
    let cloud = part(&mut app, |p| matches!(p, FlightPart::Cloud));
    let sun_node = app.world().get::<Node>(sun).unwrap();
    assert_eq!(sun_node.width, px(80.));
    assert_eq!(sun_node.height, px(80.));
    let cloud_node = app.world().get::<Node>(cloud).unwrap();
    assert_eq!(cloud_node.width, px(192.));
    assert_eq!(cloud_node.height, px(96.));
    let anchor = cloud_position(2.);
    assert!(anchor.x >= 0. && anchor.x + 192. <= 1000.);
    assert!(anchor.y >= 0. && anchor.y + 96. <= 100.); // HUD begins at y=100.
    assert!(app.world().get::<ImageNode>(sun).is_some());
    assert!(app.world().get::<ImageNode>(cloud).is_some());
    assert_eq!(
        app.world().get::<BackgroundColor>(sun).unwrap().0,
        Color::NONE
    );
}
