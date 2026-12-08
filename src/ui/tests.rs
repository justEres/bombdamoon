//! Regression: Beim Kauf verschwindet der Kaufbutton. Danach darf kein
//! verzögertes Appearance-Kommando mehr auf seine alte Entity zugreifen.
use super::*;
use crate::{
    app_state::AppStatePlugin,
    game::{BuildingKind, Game, GameAction, GameplayPlugin},
};
use bevy::{state::app::StatesPlugin, ui_widgets::Activate};
use buttons::ActionButton;

#[test]
fn menu_can_switch_from_build_to_upgrade_without_stale_commands() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        AppStatePlugin,
        GameplayPlugin,
        GameUiPlugin,
    ));
    app.update();
    app.world_mut()
        .resource_mut::<Game>()
        .act(GameAction::Select(0));
    app.update();

    let mut query = app.world_mut().query::<(Entity, &ActionButton)>();
    let build_button = query
        .iter(app.world())
        .find_map(|(entity, button)| {
            matches!(button.0, GameAction::Build(BuildingKind::Solar)).then_some(entity)
        })
        .expect("Baumenü muss einen Solar-Kaufbutton haben");
    app.world_mut().trigger(Activate {
        entity: build_button,
    });
    app.update();
    app.update();
    assert_eq!(
        app.world().resource::<Game>().slots[0].unwrap().kind,
        BuildingKind::Solar
    );
    assert!(app.world().get_entity(build_button).is_err());

    let mut query = app.world_mut().query::<(Entity, &ActionButton)>();
    let upgrade_button = query
        .iter(app.world())
        .find_map(|(entity, button)| {
            matches!(button.0, GameAction::Upgrade { secondary: false }).then_some(entity)
        })
        .expect("Nach dem Bau muss das Upgrade-Menü erscheinen");
    app.world_mut().trigger(Activate {
        entity: upgrade_button,
    });
    app.update();
    app.update();
    assert_eq!(app.world().resource::<Game>().slots[0].unwrap().level, 2);
}

#[test]
fn victory_restart_resets_resources_and_resumes_playing() {
    use crate::{app_state::AppState, balance::*};
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        AppStatePlugin,
        GameplayPlugin,
        GameUiPlugin,
    ));
    app.update();
    {
        let mut game = app.world_mut().resource_mut::<Game>();
        game.wallet.u235 = (MOON_MAX_HEALTH / ROCKET_DAMAGE_PER_U235).ceil() as u64;
        game.step(WEATHER_DAY_SECONDS); // Der Mond ist nur nachts ein gültiges Ziel.
        game.act(GameAction::LoadAll);
        game.act(GameAction::Launch);
        assert!(game.hit_moon()); // Treffer kommen jetzt aus der tatsächlichen Kollision.
    }
    app.world_mut()
        .resource_mut::<Time<Fixed>>()
        .advance_by(std::time::Duration::from_secs_f64(0.1));
    app.world_mut().run_schedule(FixedUpdate);
    app.world_mut().run_schedule(StateTransition);
    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::Won
    );
    app.update();
    let mut query = app.world_mut().query::<(Entity, &ActionButton)>();
    let restart = query
        .iter(app.world())
        .find_map(|(entity, button)| matches!(button.0, GameAction::Restart).then_some(entity))
        .unwrap();
    app.world_mut().trigger(Activate { entity: restart });
    app.update();
    let game = app.world().resource::<Game>();
    assert_eq!(game.generation, 1);
    assert_eq!(game.wallet.money, START_MONEY);
    assert_eq!(game.mission.moon_health, MOON_MAX_HEALTH);
    assert!(game.slots.iter().all(Option::is_none));
    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::Playing
    );
}

#[test]
fn slider_change_updates_trade_amount_and_widget_value() {
    use bevy::ui_widgets::{SliderValue, ValueChange};
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        AppStatePlugin,
        GameplayPlugin,
        GameUiPlugin,
    ));
    app.update();
    let mut query = app
        .world_mut()
        .query_filtered::<Entity, With<market::TradeSlider>>();
    let slider = query.single(app.world()).unwrap();
    app.world_mut().trigger(ValueChange {
        source: slider,
        value: 37.0_f32,
        is_final: true,
    });
    app.update();
    assert_eq!(app.world().resource::<Game>().market.trade_amount, 133);
    app.world_mut().resource_mut::<Game>().wallet.money = 1000;
    app.update();
    assert_eq!(app.world().resource::<Game>().market.trade_amount, 370);
    assert_eq!(app.world().get::<SliderValue>(slider).unwrap().0, 37.0);
    app.world_mut().resource_mut::<Game>().wallet.money = 0;
    app.update();
    assert_eq!(app.world().resource::<Game>().market.trade_amount, 0);
    assert_eq!(app.world().get::<SliderValue>(slider).unwrap().0, 37.0);
}

#[test]
fn market_mode_only_selects_and_confirmation_trades_at_the_current_price() {
    use crate::game::market::TradeMode;
    use bevy::ui_widgets::{SliderRange, SliderValue, ValueChange};
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        AppStatePlugin,
        GameplayPlugin,
        GameUiPlugin,
    ));
    app.world_mut().resource_mut::<Game>().wallet.energy = 75;
    app.update();
    let slider = app
        .world_mut()
        .query_filtered::<Entity, With<market::TradeSlider>>()
        .single(app.world())
        .unwrap();
    let find_button = |app: &mut App, predicate: fn(GameAction) -> bool| {
        app.world_mut()
            .query::<(Entity, &ActionButton)>()
            .iter(app.world())
            .find_map(|(id, button)| predicate(button.0).then_some(id))
            .unwrap()
    };
    let sell = find_button(&mut app, |a| {
        matches!(a, GameAction::SetTradeMode(TradeMode::Sell))
    });
    let confirm = find_button(&mut app, |a| matches!(a, GameAction::ConfirmTrade));
    app.world_mut().trigger(Activate { entity: sell });
    app.update();
    // Moduswahl darf noch keine Kontostände ändern.
    assert_eq!(
        app.world().resource::<Game>().wallet.money,
        crate::balance::START_MONEY
    );
    assert_eq!(app.world().resource::<Game>().wallet.energy, 75);
    assert_eq!(app.world().get::<SliderRange>(slider).unwrap().end(), 100.0);
    app.world_mut().trigger(ValueChange {
        source: slider,
        value: 60.0_f32,
        is_final: true,
    });
    // Der Kurs bei der Bestätigung zählt, nicht der Kurs bei der Slider-Auswahl.
    app.world_mut().resource_mut::<Game>().market.price = 1.25;
    app.world_mut().trigger(Activate { entity: confirm });
    app.update();
    assert_eq!(app.world().resource::<Game>().wallet.energy, 30);
    assert_eq!(
        app.world().resource::<Game>().wallet.money,
        crate::balance::START_MONEY + 55
    );
    assert_eq!(app.world().get::<SliderRange>(slider).unwrap().end(), 100.0);
    assert_eq!(app.world().get::<SliderValue>(slider).unwrap().0, 60.0);
    assert_eq!(app.world().resource::<Game>().market.trade_amount, 18);

    // Das Kaufmaximum folgt dem Geldkonto, einschließlich des Verkaufserlöses.
    let buy = find_button(&mut app, |a| {
        matches!(a, GameAction::SetTradeMode(TradeMode::Buy))
    });
    app.world_mut().trigger(Activate { entity: buy });
    app.update();

    assert_eq!(app.world().get::<SliderRange>(slider).unwrap().end(), 100.0);
    app.world_mut().trigger(ValueChange {
        source: slider,
        value: 100.0_f32,
        is_final: true,
    });
    app.world_mut().trigger(Activate { entity: confirm });
    app.update();
    assert_eq!(app.world().resource::<Game>().wallet.money, 0);
    assert_eq!(app.world().get::<SliderRange>(slider).unwrap().end(), 100.0);
    assert_eq!(app.world().get::<SliderValue>(slider).unwrap().0, 100.0);
    assert!(
        !app.world()
            .resource::<Game>()
            .can_afford_action(GameAction::ConfirmTrade)
    );
}

#[test]
fn start_and_pause_menu_keep_volume_independent_of_the_market_and_restart() {
    use crate::{app_state::AppState, sound::SoundSettings};
    use bevy::ui_widgets::ValueChange;
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        AppStatePlugin,
        GameplayPlugin,
        GameUiPlugin,
    ));
    app.insert_state(AppState::MainMenu);
    app.update();
    let volume = app
        .world_mut()
        .query::<(Entity, &menu::VolumeSlider)>()
        .iter(app.world())
        .find_map(|(id, slider)| (slider.0 == crate::sound::SoundChannel::Effects).then_some(id))
        .unwrap();
    let layer = app
        .world_mut()
        .query::<(Entity, &menu::MenuPart)>()
        .iter(app.world())
        .find_map(|(id, part)| matches!(part, menu::MenuPart::Layer).then_some(id))
        .unwrap();
    assert_eq!(
        app.world().get::<Node>(layer).unwrap().display,
        Display::Flex
    );
    assert_eq!(app.world().resource::<SoundSettings>().volume, 0.25);
    let moon = app
        .world_mut()
        .query_filtered::<Entity, With<menu::MoonSizeSlider>>()
        .single(app.world())
        .unwrap();
    app.world_mut().trigger(ValueChange {
        source: moon,
        value: 150.0_f32,
        is_final: true,
    });
    assert_eq!(
        app.world()
            .resource::<crate::effects::MoonSettings>()
            .scale(),
        1.5
    );
    app.world_mut().trigger(ValueChange {
        source: volume,
        value: 0.0_f32,
        is_final: true,
    });
    assert_eq!(app.world().resource::<SoundSettings>().gain(), 0.0);
    app.world_mut().trigger(ValueChange {
        source: volume,
        value: 40.0_f32,
        is_final: true,
    });
    assert_eq!(app.world().resource::<Game>().market.trade_amount, 0);
    let resume = app
        .world_mut()
        .query::<(&menu::MenuText, &ChildOf)>()
        .iter(app.world())
        .find_map(|(text, parent)| {
            matches!(text, menu::MenuText::Resume).then_some(parent.parent())
        })
        .unwrap();
    app.world_mut().trigger(Activate { entity: resume });
    app.update();
    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::Playing
    );
    assert_eq!(
        app.world().get::<Node>(layer).unwrap().display,
        Display::None
    );
    app.world_mut().trigger(Activate { entity: resume });
    app.update();
    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::Paused
    );
    assert_eq!(
        app.world().get::<Node>(layer).unwrap().display,
        Display::Flex
    );
    app.world_mut()
        .resource_mut::<Game>()
        .act(GameAction::Restart);
    assert_eq!(app.world().resource::<SoundSettings>().volume, 0.4);
    assert_eq!(
        app.world()
            .resource::<crate::effects::MoonSettings>()
            .scale(),
        1.5
    );
    let music = app
        .world_mut()
        .query::<(Entity, &menu::VolumeSlider)>()
        .iter(app.world())
        .find_map(|(id, slider)| (slider.0 == crate::sound::SoundChannel::Music).then_some(id))
        .unwrap();
    app.world_mut().trigger(ValueChange {
        source: music,
        value: 70.0_f32,
        is_final: true,
    });
    assert_eq!(app.world().resource::<SoundSettings>().music_volume, 0.7);
    assert_eq!(app.world().resource::<SoundSettings>().volume, 0.4);
}

#[test]
fn difficulty_choice_is_only_available_before_starting_a_new_run() {
    use crate::{app_state::AppState, balance::Difficulty};
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        AppStatePlugin,
        GameplayPlugin,
        GameUiPlugin,
    ));
    app.insert_state(AppState::MainMenu);
    app.update();
    let find = |app: &mut App, predicate: fn(GameAction) -> bool| {
        app.world_mut()
            .query::<(Entity, &ActionButton)>()
            .iter(app.world())
            .find_map(|(id, button)| predicate(button.0).then_some(id))
            .unwrap()
    };
    let hard = find(&mut app, |a| {
        matches!(a, GameAction::ChooseDifficulty(Difficulty::Hard))
    });
    app.world_mut().trigger(Activate { entity: hard });
    app.update();
    assert_eq!(
        app.world().resource::<Game>().wallet.money,
        crate::balance::HARD.start_money
    );
    assert_eq!(
        app.world()
            .resource::<Game>()
            .build_cost(BuildingKind::Solar),
        116
    );
    let start = find(&mut app, |a| matches!(a, GameAction::TogglePause));
    app.world_mut().trigger(Activate { entity: start });
    app.update();
    let easy = find(&mut app, |a| {
        matches!(a, GameAction::ChooseDifficulty(Difficulty::Easy))
    });
    app.world_mut().trigger(Activate { entity: easy });
    assert_eq!(app.world().resource::<Game>().difficulty, Difficulty::Hard);
    let configure = find(&mut app, |a| matches!(a, GameAction::ConfigureRun));
    app.world_mut().trigger(Activate { entity: configure });
    app.update();
    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::MainMenu
    );
    app.world_mut().trigger(Activate { entity: easy });
    app.update();
    assert_eq!(app.world().resource::<Game>().difficulty, Difficulty::Easy);
    assert_eq!(
        app.world().resource::<Game>().wallet.money,
        crate::balance::EASY.start_money
    );
}

#[test]
fn end_screen_waits_for_the_explosion_and_shows_time_and_difficulty() {
    use crate::{app_state::AppState, balance::Difficulty};
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        AppStatePlugin,
        GameplayPlugin,
        GameUiPlugin,
    ));
    let mut game = Game::new(Difficulty::Hard, 7919);
    game.elapsed_seconds = 754.3;
    game.mission.moon_health = 0.0;
    game.mission.impacts = 1;
    app.insert_resource(game).insert_state(AppState::Won);
    app.update();
    let layer = app
        .world_mut()
        .query::<(Entity, &menu::MenuPart)>()
        .iter(app.world())
        .find_map(|(id, part)| matches!(part, menu::MenuPart::Layer).then_some(id))
        .unwrap();
    assert_eq!(
        app.world().get::<Node>(layer).unwrap().display,
        Display::None
    );
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs(2));
    app.world_mut().run_schedule(Update);
    assert_eq!(
        app.world().get::<Node>(layer).unwrap().display,
        Display::Flex
    );
    let mut labels = app.world_mut().query::<(&menu::MenuText, &Text)>();
    assert!(
        labels
            .iter(app.world())
            .any(|(kind, text)| matches!(kind, menu::MenuText::EndTime)
                && text.0 == "Spielzeit: 12:34,3")
    );
    assert!(
        labels
            .iter(app.world())
            .any(|(kind, text)| matches!(kind, menu::MenuText::EndDifficulty)
                && text.0 == "Schwierigkeit: Schwer")
    );
    assert_eq!(app.world().resource::<Game>().elapsed_seconds, 754.3);
    let leaderboard = app
        .world_mut()
        .query::<(Entity, &ActionButton)>()
        .iter(app.world())
        .find_map(|(id, b)| matches!(b.0, GameAction::OpenLeaderboard).then_some(id))
        .unwrap();
    assert!(
        app.world()
            .get::<bevy::ui::InteractionDisabled>(leaderboard)
            .is_none()
    );
    app.world_mut().trigger(Activate {
        entity: leaderboard,
    });
    assert!(app.world().resource::<Game>().leaderboard_requested);
    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::Won
    );
    let configure = app
        .world_mut()
        .query::<(Entity, &ActionButton)>()
        .iter(app.world())
        .find_map(|(id, button)| matches!(button.0, GameAction::ConfigureRun).then_some(id))
        .unwrap();
    assert!(
        !app.world()
            .entity(configure)
            .contains::<bevy::ui::InteractionDisabled>()
    );
    app.world_mut().trigger(Activate { entity: configure });
    app.update();
    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::MainMenu
    );
    assert_eq!(app.world().resource::<Game>().difficulty, Difficulty::Hard);
    assert_eq!(app.world().resource::<Game>().elapsed_seconds, 0.0);
}

#[test]
fn grid_start_button_operates_its_own_slot_without_changing_selection() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        AppStatePlugin,
        GameplayPlugin,
        GameUiPlugin,
    ));
    app.update();
    {
        let mut game = app.world_mut().resource_mut::<Game>();
        game.slots[4] = Some(crate::game::Building::new(BuildingKind::Mine));
        game.selected = Some(0);
    }
    app.update();
    let mut query = app.world_mut().query::<(Entity, &ActionButton)>();
    let control = query
        .iter(app.world())
        .find_map(|(entity, b)| matches!(b.0, GameAction::Operate(4)).then_some(entity))
        .unwrap();
    app.world_mut().trigger(Activate { entity: control });
    app.update();
    let game = app.world().resource::<Game>();
    assert!(game.slots[4].unwrap().enabled);
    assert_eq!(game.selected, Some(0));
}

#[test]
fn weather_header_and_solar_recipe_follow_real_day_and_night_output() {
    use crate::balance::WEATHER_DAY_SECONDS;
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        AppStatePlugin,
        GameplayPlugin,
        GameUiPlugin,
    ));
    app.world_mut()
        .resource_mut::<Game>()
        .act(GameAction::Select(0));
    app.update();
    let output = |app: &mut App| {
        app.world_mut()
            .query::<(&text::LiveText, &Text)>()
            .iter(app.world())
            .find_map(|(kind, text)| {
                matches!(kind, text::LiveText::SolarOutput(1)).then_some(text.0.clone())
            })
            .unwrap()
    };
    assert_eq!(output(&mut app), "+2,0");
    app.world_mut()
        .resource_mut::<Game>()
        .step(WEATHER_DAY_SECONDS);
    app.update();
    assert_eq!(output(&mut app), "+0,2");
    assert!(
        app.world_mut()
            .query::<(&text::LiveText, &Text)>()
            .iter(app.world())
            .any(|(kind, text)| matches!(kind, text::LiveText::Weather)
                && text.0.contains("NACHT")
                && text.0.contains("10%"))
    );
}

#[test]
fn automation_switch_remains_clickable_without_resources_and_during_paid_batch() {
    use crate::{balance::*, game::Building};
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        AppStatePlugin,
        GameplayPlugin,
        GameUiPlugin,
    ));
    {
        let mut game = app.world_mut().resource_mut::<Game>();
        game.slots[0] = Some(Building::new(BuildingKind::Centrifuge));
        game.selected = Some(0);
        game.wallet.money = 10_000;
    }
    app.update();
    let find_control = |app: &mut App| {
        app.world_mut()
            .query::<(Entity, &ActionButton)>()
            .iter(app.world())
            .find_map(|(id, b)| matches!(b.0, GameAction::Operate(0)).then_some(id))
            .unwrap()
    };
    let control = find_control(&mut app);
    assert!(
        app.world()
            .get::<bevy::ui::InteractionDisabled>(control)
            .is_none()
    );
    app.world_mut().trigger(Activate { entity: control });
    app.update();
    assert!(app.world().resource::<Game>().slots[0].unwrap().enabled);
    {
        let mut game = app.world_mut().resource_mut::<Game>();
        game.wallet.energy = CENTRIFUGE_ENERGY_COST;
        game.wallet.u238 = CENTRIFUGE_U238_COST;
        game.step(0.1);
    }
    app.update();
    assert!(
        app.world().resource::<Game>().slots[0]
            .unwrap()
            .batch_active
    );
    let upgrade = app
        .world_mut()
        .query::<(Entity, &ActionButton)>()
        .iter(app.world())
        .find_map(|(id, b)| matches!(b.0, GameAction::Upgrade { secondary: false }).then_some(id))
        .unwrap();
    assert!(
        app.world()
            .get::<bevy::ui::InteractionDisabled>(upgrade)
            .is_none()
    );
    app.world_mut().trigger(Activate { entity: upgrade });
    app.update();
    assert_eq!(app.world().resource::<Game>().slots[0].unwrap().level, 2);
    let control = find_control(&mut app);
    app.world_mut().trigger(Activate { entity: control });
    app.update();
    let building = app.world().resource::<Game>().slots[0].unwrap();
    assert!(!building.enabled);
    assert!(building.batch_active);
    assert_eq!(text::operation_caption(&building), "Auto: AUS");
}

#[test]
fn rocket_footer_uses_icons_and_preserves_load_and_unload_actions() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        AppStatePlugin,
        GameplayPlugin,
        GameUiPlugin,
    ));
    app.world_mut().resource_mut::<Game>().wallet.u235 = 3;
    app.update();
    let find = |app: &mut App, predicate: fn(GameAction) -> bool| {
        app.world_mut()
            .query::<(Entity, &ActionButton)>()
            .iter(app.world())
            .find_map(|(id, b)| predicate(b.0).then_some(id))
            .unwrap()
    };
    let one = find(&mut app, |a| matches!(a, GameAction::LoadOne));
    let all = find(&mut app, |a| matches!(a, GameAction::LoadAll));
    let unload = find(&mut app, |a| matches!(a, GameAction::Unload));
    let launch = find(&mut app, |a| matches!(a, GameAction::Launch));
    for id in [one, all, unload, launch] {
        let children = app.world().get::<Children>(id).unwrap();
        assert!(
            children
                .iter()
                .any(|child| app.world().get::<ImageNode>(child).is_some()),
            "Raketenaktion braucht ein Icon"
        );
    }
    let one_color = app.world().get::<BackgroundColor>(one).unwrap().0;
    assert_ne!(
        one_color,
        app.world().get::<BackgroundColor>(unload).unwrap().0
    );
    assert_ne!(
        one_color,
        app.world().get::<BackgroundColor>(launch).unwrap().0
    );
    app.world_mut().trigger(Activate { entity: one });
    app.update();
    assert_eq!(app.world().resource::<Game>().mission.cargo, 1);
    assert_eq!(app.world().resource::<Game>().wallet.u235, 2);
    app.world_mut().trigger(Activate { entity: all });
    app.update();
    assert_eq!(app.world().resource::<Game>().mission.cargo, 3);
    app.world_mut().trigger(Activate { entity: unload });
    app.update();
    assert_eq!(app.world().resource::<Game>().mission.cargo, 0);
    assert_eq!(app.world().resource::<Game>().wallet.u235, 3);
}
