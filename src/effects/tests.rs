use super::rocket::{ROCKET_FPS, rocket_rect};
use super::*;
use crate::{
    balance::WEATHER_DAY_SECONDS,
    game::{GameAction, SoundCue},
};

#[test]
fn moon_stages_include_exact_thresholds_and_dead_moon() {
    for (health, expected) in [
        (100., 0),
        (81., 0),
        (80., 1),
        (60., 2),
        (40., 3),
        (20., 4),
        (0., 4),
        (-10., 4),
    ] {
        assert_eq!(
            moon_stage(MOON_MAX_HEALTH * health / 100.0),
            expected,
            "HP % {health}"
        );
    }
}

#[test]
fn every_real_impact_restarts_animation_and_emits_one_boom_even_at_victory() {
    let mut game = Game::default();
    let mut animation = ImpactAnimation::default();
    game.mission.moon_health = 20.0;
    game.weather.elapsed = WEATHER_DAY_SECONDS;
    for health in [10.0, 0.0] {
        game.wallet.u235 = 1;
        game.act(GameAction::LoadAll);
        game.act(GameAction::Launch);
        // Kein Darstellungsframe während des gesamten Flugs nötig.
        game.step(1.);
        assert!(game.hit_moon());
        animation.tick(&game, 0.1);
        assert!(animation.active());
        assert_eq!(animation.frame(), 0);
        assert_eq!(game.mission.moon_health, health);
        assert_eq!(
            game.pending_sounds
                .iter()
                .filter(|cue| **cue == SoundCue::Impact)
                .count(),
            1
        );
        game.pending_sounds.clear();
        // Weitere Simulationsschritte dürfen keinen zweiten Einschlag erzeugen.
        game.step(0.1);
        assert!(game.pending_sounds.is_empty());
        animation.tick(&game, 0.4);
        assert_eq!(animation.frame(), 8);
        animation.tick(&game, 0.0); // Pausierte Darstellungszeit.
        assert_eq!(animation.frame(), 8);
        animation.tick(&game, IMPACT_SECONDS);
        assert!(!animation.active());
    }
    game.act(GameAction::Restart);
    animation.tick(&game, 0.0);
    assert!(!animation.active());
    assert_eq!(moon_stage(game.mission.moon_health), 0);
}

#[test]
fn rocket_animation_stays_inside_its_four_frame_sheet_and_loops() {
    assert_eq!(rocket_rect(0.0), Rect::new(0., 0., 64., 128.));
    assert_eq!(
        rocket_rect(3.0 / ROCKET_FPS),
        Rect::new(192., 0., 256., 128.)
    );
    assert_eq!(rocket_rect(4.0 / ROCKET_FPS), rocket_rect(0.0));
    for frame in 0..1200 {
        let rect = rocket_rect(frame as f64 / 60.0);
        assert_eq!(rect.width(), 64.);
        assert!(rect.min.x >= 0. && rect.max.x <= 256.);
    }
}

#[test]
fn rocket_nose_follows_the_actual_trajectory_tangent() {
    let origin = Vec2::new(0., 400.);
    for target in [
        Vec2::new(600., 0.),
        Vec2::new(-600., 0.),
        Vec2::new(100., 700.),
    ] {
        for t in [0.01, 0.25, 0.5, 0.75, 0.99] {
            let tangent = (flight_position(origin, target, t + 0.001)
                - flight_position(origin, target, t - 0.001))
            .normalize();
            let nose = flight_rotation(origin, target, t) * Vec2::NEG_Y;
            assert!(nose.dot(tangent) > 0.9999);
        }
    }
}
