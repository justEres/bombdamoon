use super::*;
use crate::{
    bundled_assets::BundledAssetsPlugin,
    game::{Game, GameAction, SoundCue},
};
use bevy::{
    asset::AssetPlugin,
    audio::{Decodable, PlaybackMode},
};

#[test]
fn every_bundled_effect_and_the_music_decode_as_vorbis() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, BundledAssetsPlugin, AssetPlugin::default()));
    for path in SoundCue::ALL
        .into_iter()
        .map(SoundCue::asset_path)
        .chain([assets::MUSIC_PATH])
    {
        let source = AudioSource {
            bytes: crate::bundled_assets::read_bytes(app.world(), path).into(),
        };
        assert!(
            source
                .decoder()
                .any(|sample| sample.is_finite() && sample.abs() > 0.00001),
            "Leere Audiodatei: {path}"
        );
    }
}

#[test]
fn music_loop_decodes_to_exactly_sixteen_bars_at_ninety_bpm() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, BundledAssetsPlugin, AssetPlugin::default()));
    let source = AudioSource {
        bytes: crate::bundled_assets::read_bytes(app.world(), assets::MUSIC_PATH).into(),
    };
    // 16 Takte × 4 Viertel × 60/90 Sekunden, 44.100 Hz, Stereo.
    // Decoderzahl prüfen: Container-Metadaten allein würden Codec-Padding verbergen.
    assert_eq!(source.decoder().count(), 1_881_600 * 2);
}

#[test]
fn trade_confirmation_emits_one_trade_sound_and_rejected_actions_stay_silent() {
    let mut game = Game::default();
    game.market.trade_percent = 50;
    game.act(GameAction::ConfirmTrade);
    assert_eq!(game.pending_sounds, vec![SoundCue::Trade]);
    game.wallet.money = 0;
    game.act(GameAction::ConfirmTrade);
    assert_eq!(game.pending_sounds, vec![SoundCue::Trade]);
}

#[test]
fn selections_and_operations_use_the_specific_effects() {
    use crate::{
        balance::*,
        game::{Building, BuildingKind},
    };
    let mut game = Game::default();
    game.act(GameAction::Select(0));
    assert_eq!(game.pending_sounds.pop(), Some(SoundCue::Select));
    game.act(GameAction::Build(BuildingKind::Solar));
    assert_eq!(game.pending_sounds.pop(), Some(SoundCue::Solar));
    game.wallet.money = 100_000;
    game.act(GameAction::Upgrade { secondary: false });
    assert_eq!(game.pending_sounds.pop(), Some(SoundCue::Upgrade));
    game.slots[1] = Some(Building::new(BuildingKind::Mine));
    game.act(GameAction::Operate(1));
    game.act(GameAction::Operate(1));
    assert_eq!(game.pending_sounds.pop(), Some(SoundCue::Shutdown));
    game.slots[2] = Some(Building::new(BuildingKind::Centrifuge));
    game.wallet.energy = CENTRIFUGE_ENERGY_COST;
    game.wallet.u238 = CENTRIFUGE_U238_COST;
    game.act(GameAction::Operate(2));
    assert_eq!(game.pending_sounds.pop(), Some(SoundCue::Centrifuge));
    game.pending_sounds.clear();
    game.step(CENTRIFUGE_CYCLE_SECONDS);
    assert_eq!(game.pending_sounds, vec![SoundCue::Notify]);
}

#[test]
fn pause_menu_pauses_music_and_resume_keeps_the_same_player() {
    use crate::app_state::{AppState, AppStatePlugin};
    use bevy::state::app::StatesPlugin;
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin, AppStatePlugin))
        .init_resource::<Game>()
        .add_plugins(GameSoundPlugin);
    app.update();
    let music = app
        .world_mut()
        .query_filtered::<Entity, With<playback::BackgroundMusic>>()
        .single(app.world())
        .unwrap();
    for state in [
        AppState::Paused,
        AppState::Playing,
        AppState::MainMenu,
        AppState::Won,
    ] {
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(state);
        app.update();
        assert_eq!(
            app.world().get::<PlaybackSettings>(music).unwrap().paused,
            state == AppState::Paused
        );
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<playback::BackgroundMusic>>()
                .single(app.world())
                .unwrap(),
            music
        );
    }
}

#[test]
fn one_music_loop_survives_restarts_and_has_an_independent_gain() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Game>()
        .add_plugins(GameSoundPlugin);
    app.update();
    let music = app
        .world_mut()
        .query_filtered::<Entity, With<playback::BackgroundMusic>>()
        .single(app.world())
        .unwrap();
    assert!(matches!(
        app.world().get::<PlaybackSettings>(music).unwrap().mode,
        PlaybackMode::Loop
    ));
    let effect_gain = app.world().resource::<SoundSettings>().gain();
    app.world_mut()
        .resource_mut::<SoundSettings>()
        .set_level(SoundChannel::Music, 0.0);
    assert_eq!(
        app.world()
            .resource::<SoundSettings>()
            .channel_gain(SoundChannel::Music),
        0.0
    );
    assert_eq!(app.world().resource::<SoundSettings>().gain(), effect_gain);
    app.world_mut()
        .resource_mut::<Game>()
        .act(GameAction::Restart);
    app.update();
    assert_eq!(
        app.world_mut()
            .query_filtered::<Entity, With<playback::BackgroundMusic>>()
            .single(app.world())
            .unwrap(),
        music
    );
}
