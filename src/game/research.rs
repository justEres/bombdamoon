//! Messwerkzeuge für Balancing, nicht Teil der ausgelieferten Simulation.
//! Dieselben Market-/Weather-Regeln wie im Spiel; CSVs dienen echten Diagrammen.
use super::*;
use std::{fmt::Write as _, fs};

#[test]
#[ignore]
fn market_research() {
    let label = std::env::var("BOMBDAMOON_RESEARCH_LABEL").unwrap_or_else(|_| "current".into());
    let dir = std::path::Path::new("docs/analysis");
    fs::create_dir_all(dir).unwrap();
    let mut csv = String::from("seed,seconds,price,night,cloud\n");
    let mut prices = Vec::new();
    let mut day_move = 0.;
    let mut night_move = 0.;
    let mut day_time = 0.;
    let mut night_time = 0.;
    let mut day_up = 0;
    let mut day_down = 0;
    let mut night_up = 0;
    let mut night_down = 0;
    let mut boundary = 0;
    let mut candles = 0;
    let mut turns = 0;
    let mut max_run = 0;
    let mut durations = Vec::new();
    for seed in 1..=64 {
        let mut weather = weather::Weather::new_for(Difficulty::Normal, seed * 7919);
        let mut market = Market::new(Difficulty::Normal, seed * 7919);
        let mut old_candle = market.price;
        let mut candle_elapsed = 0.;
        let mut direction = 0;
        let mut run = 0;
        let mut side = 0;
        let mut last_cross = 0.;
        for tick in 1..=14_400 {
            let dt = 0.5;
            // Eine aktive Wolke verdeckt im Referenzfall nach ihrer Ankunft die Sonne.
            weather.cloud_cover = weather.cloud_present && !weather.is_night();
            weather.tick(dt);
            let before = market.price;
            market.set_supply(weather.solar_multiplier());
            market.tick(dt);
            let seconds = tick as f64 * dt;
            let delta = market.price - before;
            if weather.is_night() {
                night_move += delta.abs();
                night_time += dt;
                night_up += usize::from(delta > 0.);
                night_down += usize::from(delta < 0.);
            } else {
                day_move += delta.abs();
                day_time += dt;
                day_up += usize::from(delta > 0.);
                day_down += usize::from(delta < 0.);
            }
            boundary += usize::from(
                market.price <= MARKET_MIN_PRICE + 0.005
                    || market.price >= MARKET_MAX_PRICE - 0.005,
            );
            prices.push(market.price);
            if seed <= 6 {
                writeln!(
                    csv,
                    "{seed},{seconds:.1},{:.6},{},{}",
                    market.price,
                    u8::from(weather.is_night()),
                    u8::from(weather.cloud_cover)
                )
                .unwrap();
            }
            let next = if market.price > 1.05 {
                1
            } else if market.price < 0.95 {
                -1
            } else {
                side
            };
            if next != side {
                if side != 0 {
                    durations.push(seconds - last_cross);
                }
                side = next;
                last_cross = seconds;
            }
            candle_elapsed += dt;
            if candle_elapsed + 1e-8 >= CANDLE_SECONDS {
                candle_elapsed -= CANDLE_SECONDS;
                candles += 1;
                let sign = if market.price - old_candle > 0.004 {
                    1
                } else if old_candle - market.price > 0.004 {
                    -1
                } else {
                    0
                };
                if sign != 0 {
                    if sign != direction {
                        if direction != 0 {
                            turns += 1;
                        }
                        direction = sign;
                        run = 1;
                    } else {
                        run += 1;
                    }
                    max_run = max_run.max(run);
                }
                old_candle = market.price;
            }
        }
    }
    let mean = prices.iter().sum::<f64>() / prices.len() as f64;
    prices.sort_by(f64::total_cmp);
    durations.sort_by(f64::total_cmp);
    let summary = serde_json::json!({"label":label,"seeds":64,"seconds_per_seed":7200,"mean_price":mean,
        "price_p05":prices[prices.len()/20],"price_p95":prices[prices.len()*19/20],
        "near_bounds_percent":100.*boundary as f64/prices.len() as f64,
        "day_abs_move_per_second":day_move/day_time,"night_abs_move_per_second":night_move/night_time,
        "night_day_movement_ratio":(night_move/night_time)/(day_move/day_time),
        "day_rising_fraction":day_up as f64/(day_up+day_down) as f64,
        "night_rising_fraction":night_up as f64/(night_up+night_down) as f64,
        "candle_seconds":CANDLE_SECONDS,"candle_direction_changes_per_minute":turns as f64/(64.*120.),
        "longest_same_direction_candles":max_run,"candles":candles,
        "median_above_below_one_phase_seconds":durations[durations.len()/2]});
    fs::write(dir.join(format!("market_{label}.csv")), csv).unwrap();
    fs::write(
        dir.join(format!("market_{label}.json")),
        serde_json::to_string_pretty(&summary).unwrap(),
    )
    .unwrap();
    println!("{}", serde_json::to_string_pretty(&summary).unwrap());
}
