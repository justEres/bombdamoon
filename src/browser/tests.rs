use super::*;
use crate::{
    app_state::AppStatePlugin,
    game::{GameAction, GameplayPlugin},
    ui::GameUiPlugin,
};
use bevy::state::app::StatesPlugin;

#[test]
fn flight_overlay_reuses_camera_and_entities_and_does_not_capture_clicks() {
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
    let count = app.world().entities().len();
    let layer = app
        .world_mut()
        .query::<(Entity, &FlightPart)>()
        .iter(app.world())
        .find_map(|(id, part)| matches!(part, FlightPart::Layer).then_some(id))
        .unwrap();
    assert_eq!(
        app.world().get::<Node>(layer).unwrap().display,
        Display::None
    );
    assert_eq!(app.world().get::<Pickable>(layer), Some(&Pickable::IGNORE));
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
        game.wallet.u235 = 1;
        game.act(GameAction::LoadOne);
        game.act(GameAction::Launch);
    }
    app.update();
    assert_eq!(
        app.world().get::<Node>(layer).unwrap().display,
        Display::Flex
    );
    app.world_mut()
        .resource_mut::<Game>()
        .step(ROCKET_FLIGHT_SECONDS);
    app.update();
    assert!(
        app.world()
            .resource::<crate::effects::ImpactAnimation>()
            .active()
    );
    // Ein Neustart darf keinen Treffer des vorigen Spielstands anzeigen.
    app.world_mut()
        .resource_mut::<Game>()
        .act(GameAction::Restart);
    app.update();
    assert_eq!(
        app.world().get::<Node>(layer).unwrap().display,
        Display::None
    );
    assert_eq!(app.world().entities().len(), count);
}

#[test]
fn trajectory_reaches_the_moon() {
    assert_eq!(rocket_position(0.0, MOON_POSITION), Vec2::new(180.0, 550.0));
    assert!((rocket_position(1.0, MOON_POSITION) - MOON_POSITION).length() < 0.001);
}
