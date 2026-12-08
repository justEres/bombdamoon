//! Geldflüsse, Rundung, Chargen und State-Grenzen ohne Grafikfenster.
use super::*;
use bevy::state::app::StatesPlugin;

fn close(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-6, "{actual} != {expected}");
}

fn advance(game: &mut Game, seconds: u32) {
    for _ in 0..seconds * SIMULATION_HZ as u32 {
        game.step(1.0 / SIMULATION_HZ);
    }
}

#[test]
fn building_requires_empty_selection_and_money() {
    let mut game = Game::default();
    game.act(GameAction::Build(BuildingKind::Solar));
    assert_eq!(game.wallet.money, START_MONEY);
    game.act(GameAction::Select(0));
    game.act(GameAction::Build(BuildingKind::Solar));
    assert_eq!(game.wallet.money, START_MONEY - SOLAR_COST);
    game.act(GameAction::Build(BuildingKind::Mine));
    assert_eq!(game.slots[0].unwrap().kind, BuildingKind::Solar);
    game.wallet.money = 0;
    game.act(GameAction::Select(1));
    game.act(GameAction::Build(BuildingKind::Mine));
    assert!(game.slots[1].is_none());
}

#[test]
fn upgrade_costs_and_level_cap_are_enforced() {
    let mut game = Game::default();
    game.wallet.money = 100_000;
    game.act(GameAction::Select(0));
    game.act(GameAction::Build(BuildingKind::Solar));
    let before = game.wallet.money;
    game.act(GameAction::Upgrade { secondary: false });
    assert_eq!(
        before - game.wallet.money,
        SOLAR_COST * UPGRADE_PERCENT[0] / 100
    );
    for _ in 0..10 {
        game.act(GameAction::Upgrade { secondary: false });
    }
    assert_eq!(game.slots[0].unwrap().level, MAX_LEVEL);
    let before = game.wallet.money;
    game.act(GameAction::Upgrade { secondary: false });
    assert_eq!(game.wallet.money, before);
}

#[test]
fn solar_and_mine_form_a_balanced_integer_production_chain() {
    let mut game = Game::default();
    game.slots[0] = Some(Building::new(BuildingKind::Solar));
    let mut mine = Building::new(BuildingKind::Mine);
    mine.level = SOLAR_ENERGY_PER_SECOND as u32;
    game.slots[1] = Some(mine);
    game.act(GameAction::Operate(1));
    advance(&mut game, 10);
    assert_eq!(game.wallet.energy, 0);
    assert_eq!(game.wallet.u238, 10 * SOLAR_ENERGY_PER_SECOND);
    game.slots[0] = None;
    advance(&mut game, 5);
    assert_eq!(game.wallet.u238, 10 * SOLAR_ENERGY_PER_SECOND);
}

#[test]
fn partial_production_is_preserved_until_a_whole_unit_is_ready() {
    let mut game = Game::default();
    game.slots[0] = Some(Building::new(BuildingKind::Solar));
    game.step(0.4);
    assert_eq!(game.wallet.energy, 0);
    game.step(0.1);
    assert_eq!(game.wallet.energy, 1);
    game.step(9.5);
    assert_eq!(game.wallet.energy, 10 * SOLAR_ENERGY_PER_SECOND);
}

#[test]
fn centrifuge_pays_once_and_finishes_after_automation_is_disabled() {
    let mut game = Game::default();
    game.slots[0] = Some(Building::new(BuildingKind::Centrifuge));
    game.wallet.energy = CENTRIFUGE_ENERGY_COST;
    game.wallet.u238 = CENTRIFUGE_U238_COST;
    game.act(GameAction::Operate(0));
    advance(&mut game, 5);
    assert_eq!(game.wallet.energy, 0);
    assert_eq!(game.wallet.u238, 0);
    assert_eq!(game.wallet.u235, 0);
    game.slots[0].as_mut().unwrap().enabled = false;
    advance(&mut game, 10);
    close(game.slots[0].unwrap().progress, 15.0);
    game.slots[0].as_mut().unwrap().enabled = true;
    advance(&mut game, (CENTRIFUGE_CYCLE_SECONDS - 15.0).ceil() as u32);
    assert_eq!(game.wallet.u235, CENTRIFUGE_U235_OUTPUT);
    advance(&mut game, 25);
    assert_eq!(game.wallet.u235, CENTRIFUGE_U235_OUTPUT);
}

#[test]
fn reactor_stops_after_paid_fuel_is_used() {
    let mut game = Game::default();
    game.slots[0] = Some(Building::new(BuildingKind::Reactor));
    game.wallet.u238 = REACTOR_U238_COST;
    game.wallet.u235 = REACTOR_U235_COST;
    game.act(GameAction::Operate(0));
    advance(&mut game, REACTOR_CYCLE_SECONDS as u32 + 10);
    assert_eq!(
        game.wallet.energy,
        REACTOR_CYCLE_SECONDS as u64 * REACTOR_ENERGY_PER_SECOND
    );
    assert_eq!(game.wallet.u238, 0);
    assert_eq!(game.wallet.u235, 0);
}

#[test]
fn percentage_confirmation_uses_the_current_wallet_and_handles_empty_accounts() {
    let mut game = Game::default();
    game.market.trade_percent = 50;
    game.wallet.money = 100;
    game.market.trade_amount = game.percent_trade_amount();
    assert_eq!(game.market.trade_amount, 50);
    // Vorschau war 50 Geld, beim Klick stehen aber bereits 200 zur Verfügung.
    game.wallet.money = 200;
    let expected_energy = game.market.buy_output_for(100);
    game.act(GameAction::ConfirmTrade);
    assert_eq!(game.wallet.money, 100);
    assert_eq!(game.wallet.energy, expected_energy);
    assert_eq!(game.market.trade_percent, 50);
    game.wallet.money = 0;
    assert_eq!(game.percent_trade_amount(), 0);
    assert!(!game.can_afford_action(GameAction::ConfirmTrade));
    assert_eq!(game.market.trade_percent, 50);
    game.wallet.money = u64::MAX;
    assert_eq!(game.percent_trade_amount(), u64::MAX / 2);
    game.market.trade_percent = 100;
    assert_eq!(game.percent_trade_amount(), u64::MAX);
}

#[test]
fn buying_rounds_only_received_energy_down() {
    let mut game = Game::default();
    game.market.trade_amount = 10;
    game.market.price = 10.0 / 14.8;
    let before = game.wallet.money;
    game.act(GameAction::BuyEnergy);
    assert_eq!(game.wallet.money, before - 10);
    assert_eq!(game.wallet.energy, 14); // Beispiel aus der Anforderung.
}

#[test]
fn selling_rounds_only_received_money_down() {
    let mut game = Game::default();
    game.market.trade_amount = 10;
    game.market.price = 1.48;
    game.wallet.energy = 10;
    let before = game.wallet.money;
    game.act(GameAction::SellEnergy);
    assert_eq!(game.wallet.energy, 0);
    assert_eq!(game.wallet.money, before + 14);
}

#[test]
fn trades_reject_overdrafts_and_zero_output() {
    let mut game = Game::default();
    let original = game.wallet.money;
    game.act(GameAction::SellEnergy);
    assert_eq!(game.wallet.money, original);
    game.wallet.money = 0;
    game.act(GameAction::BuyEnergy);
    assert_eq!(game.wallet.energy, 0);
    game.wallet.money = 10;
    game.market.trade_amount = 1;
    game.market.price = 10.0;
    game.act(GameAction::BuyEnergy); // 0 Energie wäre kein sinnvoller Kauf.
    assert_eq!(game.wallet.money, 10);
}

#[test]
fn market_candles_are_consistent_and_history_is_bounded() {
    let mut market = Market::default();
    for _ in 0..1000 {
        market.tick(MARKET_TICK_SECONDS);
    }
    assert!(market.visible_candles().count() <= CHART_CANDLES);
    assert!(market.price >= MARKET_MIN_PRICE && market.price <= MARKET_MAX_PRICE);
    for candle in market.visible_candles() {
        assert!(candle.high >= candle.open.max(candle.close));
        assert!(candle.low <= candle.open.min(candle.close));
    }
}

#[test]
fn difficulty_scales_actual_payments_and_cannot_change_a_running_factory() {
    let mut game = Game::default();
    game.act(GameAction::ChooseDifficulty(Difficulty::Easy));
    assert_eq!(game.wallet.money, EASY.start_money);
    game.act(GameAction::Select(0));
    game.act(GameAction::Build(BuildingKind::Solar));
    let building = game.slots[0].unwrap();
    assert_eq!(building.invested_money, 52);
    assert_eq!(building.upgrade_cost(false), Some(52));
    game.act(GameAction::ChooseDifficulty(Difficulty::Hard));
    assert_eq!(game.difficulty, Difficulty::Easy);
    let seed = game.seed;
    game.act(GameAction::Restart);
    assert_eq!(game.difficulty, Difficulty::Easy);
    assert_eq!(game.wallet.money, EASY.start_money);
    assert_ne!(game.seed, seed);
    assert_eq!(game.elapsed_seconds, 0.0);
    assert_eq!(BuildingKind::Solar.cost_for(Difficulty::Hard), 116);
    assert_eq!(
        Building::new_for(BuildingKind::Solar, Difficulty::Hard).upgrade_cost(false),
        Some(132)
    );
}

#[test]
fn mid_cycle_upgrades_apply_to_next_batch_without_changing_paid_output() {
    let mut game = Game::default();
    game.wallet.money = 100_000;
    game.wallet.energy = CENTRIFUGE_ENERGY_COST * 2;
    game.wallet.u238 = CENTRIFUGE_U238_COST * 2;
    game.selected = Some(0);
    game.slots[0] = Some(Building::new(BuildingKind::Centrifuge));
    game.act(GameAction::Operate(0));
    game.step(5.);
    assert!(game.can_afford_action(GameAction::Upgrade { secondary: false }));
    game.act(GameAction::Upgrade { secondary: false });
    game.act(GameAction::Upgrade { secondary: true });
    assert_eq!(game.slots[0].unwrap().batch_level, 1);
    close(
        game.slots[0].unwrap().batch_duration,
        CENTRIFUGE_CYCLE_SECONDS,
    );
    game.step(CENTRIFUGE_CYCLE_SECONDS - 5.);
    assert_eq!(game.wallet.u235, 1);
    let next = game.slots[0].unwrap();
    assert!(next.batch_active);
    assert_eq!(next.batch_level, 2);
    close(
        next.batch_duration,
        CENTRIFUGE_CYCLE_SECONDS * CENTRIFUGE_SPEED_FACTOR,
    );
    game.step(next.batch_duration);
    assert_eq!(game.wallet.u235, 3);
}

#[test]
fn same_seed_replays_the_market_and_round_trips_never_print_money() {
    for difficulty in Difficulty::ALL {
        let mut left = Market::new(difficulty, 7919);
        let mut right = Market::new(difficulty, 7919);
        for _ in 0..1000 {
            left.tick(1.0);
            for _ in 0..10 {
                right.tick(0.1);
            }
            close(left.price, right.price);
            assert!(left.buy_price() >= left.sell_price());
            left.trade_amount = 1000;
            let energy = left.buy_output();
            left.trade_amount = energy;
            assert!(left.sell_output() <= 1000);
        }
    }
}

#[test]
fn market_returns_to_both_sides_of_one_without_a_long_term_downward_drift() {
    let mut total = 0.0;
    let mut phases = Vec::new();
    for seed in 1..=32 {
        let mut market = Market::new(Difficulty::Normal, seed * 7919);
        let mut side = 0;
        let mut last_change = 0;
        let mut low = false;
        let mut high = false;
        for second in 1..=7200 {
            market.tick(1.0);
            total += market.price;
            low |= market.price < 0.95;
            high |= market.price > 1.05;
            let next = if market.price > 1.025 {
                1
            } else if market.price < 0.975 {
                -1
            } else {
                side
            };
            if next != side {
                if side != 0 {
                    phases.push(second - last_change);
                }
                side = next;
                last_change = second;
            }
        }
        assert!(low && high);
    }
    let mean = total / (32.0 * 7200.0);
    assert!((0.97..1.03).contains(&mean), "Mittelwert {mean}");
    phases.sort_unstable();
    let median = phases[phases.len() / 2];
    assert!((30..300).contains(&median), "Phasenmedian {median}s");
    assert!(phases.iter().any(|seconds| *seconds < 120));
    assert!(phases.iter().any(|seconds| *seconds > 300));
}

#[test]
fn rocket_consumes_loaded_material_only_hits_visible_moon_and_never_auto_hits() {
    let mut game = Game::default();
    game.wallet.u235 = 2;
    game.act(GameAction::LoadAll);
    game.act(GameAction::Launch);
    assert_eq!(game.mission.launches, 0); // Tag ohne Wolke: kein Ziel.
    game.weather.elapsed = WEATHER_DAY_SECONDS;
    game.act(GameAction::Launch);
    assert_eq!(game.mission.flying_cargo, 2);
    assert_eq!(game.mission.cargo, 0);
    game.step(1.);
    assert_eq!(game.mission.moon_health, MOON_MAX_HEALTH);
    assert!(game.hit_moon());
    assert!(!game.hit_moon()); // Kein doppelter Einschlag.
    assert_eq!(game.mission.moon_health, MOON_MAX_HEALTH - 20.);
    game.wallet.u235 = 1;
    game.act(GameAction::LoadOne);
    game.act(GameAction::Launch);
    game.step(ROCKET_FLIGHT_SECONDS);
    assert_eq!(game.mission.flight_remaining, 0.);
    assert_eq!(game.wallet.u235, 0);
    assert_eq!(game.mission.pending_damage, 0.);
    assert_eq!(game.mission.moon_health, MOON_MAX_HEALTH - 20.);
}

#[test]
fn demolishing_refunds_whole_money_once() {
    let mut game = Game::default();
    game.act(GameAction::Select(0));
    game.act(GameAction::Build(BuildingKind::Solar));
    game.act(GameAction::Upgrade { secondary: false });
    let refund = game.slots[0].unwrap().demolition_refund();
    let before = game.wallet.money;
    game.act(GameAction::Demolish);
    assert_eq!(game.wallet.money, before + refund);
    let after = game.wallet.money;
    game.act(GameAction::Demolish);
    assert_eq!(game.wallet.money, after);
}

#[test]
fn bevy_pause_and_victory_stop_fixed_simulation() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        crate::app_state::AppStatePlugin,
        GameplayPlugin,
    ));
    app.update();
    app.world_mut().resource_mut::<Game>().slots[0] = Some(Building::new(BuildingKind::Solar));
    app.world_mut()
        .resource_mut::<Time<Fixed>>()
        .advance_by(std::time::Duration::from_secs_f64(1.0));
    app.world_mut().run_schedule(FixedUpdate);
    let energy = app.world().resource::<Game>().wallet.energy;
    assert!(energy > 0);
    for state in [AppState::MainMenu, AppState::Paused, AppState::Won] {
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(state);
        app.world_mut().run_schedule(StateTransition);
        app.world_mut().run_schedule(FixedUpdate);
        assert_eq!(app.world().resource::<Game>().wallet.energy, energy);
    }
}

#[test]
fn winning_stops_the_clock_before_the_next_state_transition() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        crate::app_state::AppStatePlugin,
        GameplayPlugin,
    ));
    app.update();
    {
        let mut game = app.world_mut().resource_mut::<Game>();
        game.mission.flight_remaining = 0.1;
        game.mission.pending_damage = MOON_MAX_HEALTH;
        game.weather.elapsed = WEATHER_DAY_SECONDS;
        assert!(game.hit_moon());
    }
    app.world_mut()
        .resource_mut::<Time<Fixed>>()
        .advance_by(std::time::Duration::from_secs_f64(0.1));
    app.world_mut().run_schedule(FixedUpdate);
    let finished = app.world().resource::<Game>().elapsed_seconds;
    assert_eq!(app.world().resource::<Game>().mission.moon_health, 0.0);
    app.world_mut().run_schedule(FixedUpdate);
    assert_eq!(app.world().resource::<Game>().elapsed_seconds, finished);
}

#[test]
fn solar_is_automatic_but_other_buildings_wait_for_start() {
    let mut game = Game::default();
    game.wallet.energy = 1000;
    game.wallet.u238 = 1000;
    game.wallet.u235 = 10;
    for (index, kind) in BuildingKind::ALL.into_iter().enumerate() {
        game.slots[index] = Some(Building::new(kind));
    }
    assert!(!game.can_afford_action(GameAction::Operate(0)));
    advance(&mut game, 30);
    assert_eq!(game.wallet.energy, 1000 + SOLAR_ENERGY_PER_SECOND * 30);
    assert_eq!(game.wallet.u238, 1000);
    assert_eq!(game.wallet.u235, 10);
}

#[test]
fn mine_grid_control_starts_and_stops_without_consuming_while_stopped() {
    let mut game = Game::default();
    game.wallet.energy = 100;
    game.slots[4] = Some(Building::new(BuildingKind::Mine));
    game.act(GameAction::Operate(4));
    advance(&mut game, 5);
    assert_eq!(game.wallet.u238, MINE_U238_PER_SECOND * 5);
    game.act(GameAction::Operate(4));
    let energy = game.wallet.energy;
    advance(&mut game, 5);
    assert_eq!(game.wallet.energy, energy);
    assert_eq!(game.wallet.u238, MINE_U238_PER_SECOND * 5);
}

#[test]
fn switching_reactor_automation_off_finishes_paid_fuel_without_auto_repeat() {
    let mut game = Game::default();
    game.slots[0] = Some(Building::new(BuildingKind::Reactor));
    game.wallet.u238 = REACTOR_U238_COST * 2;
    game.wallet.u235 = REACTOR_U235_COST * 2;
    game.act(GameAction::Operate(0));
    assert_eq!(game.wallet.u238, REACTOR_U238_COST);
    assert_eq!(game.wallet.u235, REACTOR_U235_COST);
    game.act(GameAction::Operate(0));
    assert_eq!(game.wallet.u238, REACTOR_U238_COST); // Doppelklick zieht nichts ab.
    advance(&mut game, REACTOR_CYCLE_SECONDS as u32 + 10);
    assert_eq!(
        game.wallet.energy,
        REACTOR_ENERGY_PER_SECOND * REACTOR_CYCLE_SECONDS as u64
    );
    assert!(!game.slots[0].unwrap().batch_active);
    assert!(game.can_afford_action(GameAction::Operate(0)));
    assert_eq!(game.wallet.u238, REACTOR_U238_COST);
    game.act(GameAction::Operate(0));
    assert_eq!(game.wallet.u238, 0);
    assert_eq!(game.wallet.u235, 0);
}

#[test]
fn market_has_short_countertrends_and_visible_news_jumps() {
    let mut reversals = 0;
    let mut jumps = 0;
    let mut previous_direction = 0.0_f64;
    let mut market = Market::new(Difficulty::Normal, 7919);
    for _ in 0..900 {
        let before = market.price;
        market.tick(1.0);
        let delta = market.price - before;
        if delta.abs() > 0.002 {
            if previous_direction != 0.0 && delta.signum() != previous_direction {
                reversals += 1;
            }
            previous_direction = delta.signum();
        }
        if delta.abs() > 0.025 {
            jumps += 1;
        }
    }
    // Eine Sinuskurve hätte nur ungefähr fünf Wendepunkte in 15 Minuten.
    assert!(reversals > 100, "Zu glatt: {reversals} Wendepunkte");
    assert!(jumps >= 5, "Zu wenige sichtbare Kurssprünge: {jumps}");
}

#[test]
fn weather_cycles_solar_output_and_cloud_interaction_are_shared_rules() {
    let mut game = Game::default();
    game.slots[0] = Some(Building::new(BuildingKind::Solar));
    assert!(!game.weather.is_night());
    game.step(WEATHER_DAY_SECONDS);
    let day_output = WEATHER_DAY_SECONDS as u64 * SOLAR_ENERGY_PER_SECOND;
    assert_eq!(game.wallet.energy, day_output);
    assert!(game.weather.is_night());
    close(game.weather.solar_multiplier(), 0.1);
    game.step(WEATHER_NIGHT_SECONDS);
    let cycle_output = day_output
        + (WEATHER_NIGHT_SECONDS * SOLAR_NIGHT_FACTOR * SOLAR_ENERGY_PER_SECOND as f64) as u64;
    assert_eq!(game.wallet.energy, cycle_output);
    assert!(!game.weather.is_night());
    game.weather.cloud_present = true;
    game.weather.cloud_cover = true;
    game.step(10.);
    assert_eq!(game.wallet.energy, cycle_output + 6);
    game.weather.cloud_cover = false; // Wolke weggeschoben.
    game.step(10.);
    assert_eq!(game.wallet.energy, cycle_output + 26);
    game.weather.cloud_cover = true;
    game.wallet.u235 = 1;
    game.act(GameAction::LoadOne);
    game.act(GameAction::Launch);
    assert!(!game.hit_moon());
    assert!(game.hit_cloud());
    assert!(!game.weather.cloud_present);
    close(game.weather.solar_multiplier(), 1.);
    assert!(!game.hit_cloud());
}

#[test]
fn enabled_automation_waits_then_starts_and_repeats_charges_exactly_once() {
    for kind in [BuildingKind::Centrifuge, BuildingKind::Reactor] {
        let mut game = Game::default();
        game.slots[0] = Some(Building::new(kind));
        game.act(GameAction::Operate(0));
        assert!(game.slots[0].unwrap().enabled);
        assert!(!game.slots[0].unwrap().batch_active);
        game.wallet.energy = CENTRIFUGE_ENERGY_COST * 2;
        game.wallet.u238 = 1000;
        game.wallet.u235 = 10;
        game.step(0.1);
        let b = game.slots[0].unwrap();
        assert!(b.batch_active);
        let paid = game.wallet.u238;
        game.step(0.1);
        assert_eq!(game.wallet.u238, paid);
        game.step(b.batch_duration - 0.2);
        assert!(game.slots[0].unwrap().batch_active);
        let cost = if kind == BuildingKind::Reactor {
            REACTOR_U238_COST
        } else {
            CENTRIFUGE_U238_COST
        };
        assert_eq!(game.wallet.u238, paid - cost);
    }
}

#[test]
fn nights_are_more_volatile_without_prescribing_a_daytime_direction() {
    let mut day_movement = 0.;
    let mut night_movement = 0.;
    let mut day_rises = 0;
    let mut day_falls = 0;
    for seed in 1..=32 {
        let mut day = Market::new(Difficulty::Normal, seed * 7919);
        let mut night = Market::new(Difficulty::Normal, seed * 7919);
        day.set_supply(1.);
        night.set_supply(0.1);
        for second in 0..1800 {
            let before_day = day.price;
            let before_night = night.price;
            day.tick(1.);
            night.tick(1.);
            if second >= 60 {
                let delta = day.price - before_day;
                day_movement += delta.abs();
                night_movement += (night.price - before_night).abs();
                day_rises += usize::from(delta > 0.);
                day_falls += usize::from(delta < 0.);
            }
        }
    }
    assert!(
        night_movement > day_movement * 2.,
        "Tag {day_movement}, Nacht {night_movement}"
    );
    let rising_share = day_rises as f64 / (day_rises + day_falls) as f64;
    assert!(
        (0.4..0.6).contains(&rising_share),
        "Tag-Anteil steigender Ticks: {rising_share}"
    );
}

#[test]
fn browser_autopilot_always_hits_even_across_a_phase_boundary_without_render_frames() {
    for (start, moon) in [
        (WEATHER_DAY_SECONDS - 0.05, false),
        (WEATHER_DAY_SECONDS + WEATHER_NIGHT_SECONDS - 0.05, true),
    ] {
        let mut game = Game {
            browser_autopilot: true,
            ..default()
        };
        game.weather.elapsed = start;
        game.weather.cloud_present = !moon;
        game.wallet.u235 = 2;
        game.act(GameAction::LoadAll);
        game.act(GameAction::Launch);
        assert_eq!(game.mission.launches, 1);
        assert!(game.mission.flight_total <= 5.);
        game.step(2.); // Viele FixedUpdates ohne einen einzigen Darstellungsframe.
        assert_eq!(game.mission.flight_remaining, 0.);
        assert_eq!(game.mission.impacts, if moon { 1 } else { 0 });
        assert_eq!(game.mission.cloud_impacts, if moon { 0 } else { 1 });
        assert_eq!(
            game.mission.moon_health,
            if moon {
                MOON_MAX_HEALTH - 20.
            } else {
                MOON_MAX_HEALTH
            }
        );
        game.act(GameAction::Restart);
        assert!(game.browser_autopilot);
    }
}
