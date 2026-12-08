//! Reproduzierbare Durchläufe mit den echten Regeln, ohne UI/GPU und ohne
//! geschenkte Konten. Alle fünf Sekunden handelt ein einfacher Referenz-Spieler.
use super::*;

#[derive(Clone, Copy)]
enum Step {
    Build(BuildingKind, usize),
    Upgrade(usize, bool),
}

const PLAN: &[Step] = &[
    Step::Build(BuildingKind::Solar, 0),
    Step::Build(BuildingKind::Solar, 1),
    Step::Build(BuildingKind::Solar, 2),
    Step::Build(BuildingKind::Mine, 3),
    Step::Build(BuildingKind::Solar, 4),
    Step::Build(BuildingKind::Solar, 7),
    Step::Upgrade(3, false),
    Step::Build(BuildingKind::Solar, 8),
    Step::Build(BuildingKind::Centrifuge, 5),
    Step::Build(BuildingKind::Reactor, 6),
    Step::Upgrade(5, false),
    Step::Upgrade(0, false),
    Step::Upgrade(5, false),
    Step::Upgrade(5, true),
    Step::Upgrade(6, true),
    Step::Upgrade(1, false),
];

struct Run {
    seconds: f64,
    log: Vec<String>,
    fueled: u64,
    clouds_hit: u32,
    covered_seconds: f64,
    return_days: u32,
}

fn run(
    difficulty: Difficulty,
    seed: u64,
    nuclear: bool,
    clear_cloud: bool,
    phase: Option<f64>,
) -> Run {
    let mut game = Game::new(difficulty, seed);
    game.browser_autopilot = true;
    if let Some(duration) = phase {
        game.weather = weather::Weather::with_cycle(seed, duration, duration);
    }
    let mut cloud_generation = 0;
    let mut arrival = 0.;
    let mut covered_seconds = 0.;
    let mut return_days = 0;
    let mut was_night = false;
    let mut stage = 0;
    let mut fueled = 0;
    let mut log = Vec::new();
    for tick in 0..36_000 {
        let seconds = tick as f64 / SIMULATION_HZ;
        if game.weather.cloud_generation != cloud_generation {
            cloud_generation = game.weather.cloud_generation;
            arrival = seconds;
        }
        game.weather.cloud_cover =
            game.weather.cloud_present && !game.weather.is_night() && seconds - arrival >= 3.;
        if game.weather.cloud_cover {
            covered_seconds += 1. / SIMULATION_HZ;
        }
        if was_night && !game.weather.is_night() && game.weather.cloud_present {
            return_days += 1;
        }
        was_night = game.weather.is_night();
        if tick % 50 == 0 {
            // Geplanter Kauf zuerst, damit eine freie Zentrifuge vor der nächsten
            // Charge aufgerüstet werden kann. Kein Vorauswissen über spätere Kurse.
            while let Some(step) = PLAN.get(stage).copied() {
                if !nuclear
                    && matches!(
                        step,
                        Step::Build(BuildingKind::Reactor, _) | Step::Upgrade(6, _)
                    )
                {
                    stage += 1;
                    continue;
                }
                let (slot, action) = match step {
                    Step::Build(kind, slot) => (slot, GameAction::Build(kind)),
                    Step::Upgrade(slot, secondary) => (slot, GameAction::Upgrade { secondary }),
                };
                game.act(GameAction::Select(slot));
                if !game.can_afford_action(action) {
                    break;
                }
                game.act(action);
                log.push(format!("{seconds:.0}s: {action:?}"));
                stage += 1;
            }
            // Uranvorrat begrenzen: endloses Abbauen würde in einer persistenten
            // Wolke den gesamten knappen Strom verbrennen und Veredelung blockieren.
            let uranium_target = 2 * CENTRIFUGE_U238_COST
                + if nuclear {
                    (2 - fueled) * REACTOR_U238_COST
                } else {
                    0
                };
            if let Some(mine) = game.slots[3] {
                let should_mine = game.wallet.u238 < uranium_target
                    && !(game.wallet.u238 >= CENTRIFUGE_U238_COST
                        && game.wallet.energy < CENTRIFUGE_ENERGY_COST + 20);
                if mine.enabled != should_mine {
                    game.act(GameAction::Operate(3));
                }
            }
            // Zwei bezahlte Reaktorladungen zeigen den Investitionsumweg.
            if nuclear
                && fueled < 2
                && game.slots[6].is_some_and(|b| !b.batch_active)
                && game.wallet.u238 >= REACTOR_U238_COST
                && game.wallet.u235 >= REACTOR_U235_COST
            {
                game.act(GameAction::Operate(6));
                game.act(GameAction::Operate(6)); // Eine bezahlte Referenz-Charge, keine Folgecharge.
                fueled += 1;
                log.push(format!("{seconds:.0}s: Reaktorladung {fueled}"));
            }
            if game.slots[5].is_some_and(|b| !b.batch_active)
                && (!nuclear || game.slots[6].is_some())
                && game.wallet.energy >= CENTRIFUGE_ENERGY_COST
                && game.wallet.u238 >= CENTRIFUGE_U238_COST
            {
                game.act(GameAction::Operate(5));
                game.act(GameAction::Operate(5));
                log.push(format!("{seconds:.0}s: Veredelung gestartet"));
            }
            if clear_cloud
                && game.weather.cloud_present
                && !game.weather.is_night()
                && game.wallet.u235 > 0
                && game.mission.flight_remaining == 0.
            {
                game.act(GameAction::LoadOne);
                game.act(GameAction::Launch);
                log.push(format!("{seconds:.0}s: bezahlter Wolkenschuss"));
            }
            let reserved_u235 = if nuclear { 2 - fueled } else { 0 };
            let needed = (game.mission.moon_health / ROCKET_DAMAGE_PER_U235).ceil() as u64;
            let cargo = needed.min(4);
            if cargo > 0
                && (!nuclear || fueled >= 2)
                && game.weather.is_night()
                && game.weather.phase_progress() < 0.94
                && game.wallet.u235 >= cargo + reserved_u235
                && game.mission.flight_remaining == 0.0
            {
                for _ in 0..cargo {
                    game.act(GameAction::LoadOne);
                }
                game.act(GameAction::Launch);
                log.push(format!(
                    "{seconds:.0}s: Rakete {} ({} U235)",
                    game.mission.launches, cargo
                ));
            }
            // Vor Veredelung kaum Reserve, danach eine Charge + 10 s Minenbetrieb.
            let reserve = if game.slots[5].is_some() {
                CENTRIFUGE_ENERGY_COST + 20
            } else {
                10
            };
            if game.wallet.energy > reserve {
                game.market.trade_amount = game.wallet.energy - reserve;
                game.act(GameAction::SellEnergy);
            }
        }
        game.step(1.0 / SIMULATION_HZ);
        game.pending_sounds.clear();
        if game.mission.moon_health <= 0.0 {
            return Run {
                seconds: seconds + 0.1,
                log,
                fueled,
                clouds_hit: game.mission.cloud_impacts,
                covered_seconds,
                return_days,
            };
        }
    }
    Run {
        seconds: 3600.0,
        log,
        fueled,
        clouds_hit: game.mission.cloud_impacts,
        covered_seconds,
        return_days,
    }
}

#[test]
fn weather_reference_route_can_still_finish_with_all_buildings() {
    for nuclear in [true, false] {
        for clear_cloud in [true, false] {
            let mut shadows = 0.;
            let mut clouds_hit = 0;
            let mut return_days = 0;
            for seed in 1..=32 {
                let result = run(Difficulty::Normal, seed * 7919, nuclear, clear_cloud, None);
                assert!(result.seconds < 3600., "Seed {seed}: Fabrik blockiert");
                if nuclear {
                    assert_eq!(result.fueled, 2);
                }
                shadows += result.covered_seconds;
                clouds_hit += result.clouds_hit;
                return_days += result.return_days;
            }
            assert!(
                shadows > 0.,
                "Referenz muss tatsächlichen Wolkenschatten messen"
            );
            if clear_cloud {
                assert!(clouds_hit > 0);
            } else {
                assert_eq!(clouds_hit, 0);
                assert!(
                    return_days > 0,
                    "Persistente Wolken müssen am Folgetag zurückkehren"
                );
            }
        }
    }
}

/// Reale Game.step-Simulation, keine geschenkten Konten oder direkten Treffer.
#[test]
#[ignore]
fn balance_report() {
    let mut report = String::from(
        "# Gemessene Spielwege\n\nErzeugt mit `cargo test balance_report -- --ignored --nocapture`.\n32 Seeds je Fall (seed × 7919), feste 0,1-s-Simulation, Bedienentscheidungen alle 5 s.\nKeine geschenkten Ressourcen; Bau, Upgrades, Brennstoff, Handel und Raketen über GameAction.\nBrowser-Autopilot trifft nach maximal 5 s durch Game.step.\nWolken überdecken nach 3 s die Sonne, bleiben bis zum Abschuss und kehren nach jeder Nacht zurück.\n\n| Modus | Strategie | Wolke | Min. | Median | Max. | Siege | Wolkenschüsse Ø | Schatten s Ø | Rückkehrtage Σ |\n|---|---|---|---:|---:|---:|---:|---:|---:|---:|\n",
    );
    for difficulty in Difficulty::ALL {
        for nuclear in [true, false] {
            for clear_cloud in [true, false] {
                report.push_str(&measure(difficulty, nuclear, clear_cloud, None));
            }
        }
    }
    report.push_str("\n## Vergleich gleich langer Tag-/Nachtphasen auf Normal\n\nAlle übrigen Regeln und derselbe Controller bleiben gleich. 32 Seeds je Fall.\n\n| Modus | Strategie | Wolke | Min. | Median | Max. | Siege | Wolkenschüsse Ø | Schatten s Ø | Rückkehrtage Σ |\n|---|---|---|---:|---:|---:|---:|---:|---:|---:|\n");
    for phase in [30., 45., 60.] {
        for nuclear in [true, false] {
            for clear_cloud in [true, false] {
                report.push_str(&measure(
                    Difficulty::Normal,
                    nuclear,
                    clear_cloud,
                    Some(phase),
                ));
            }
        }
    }
    report.push_str("\nZwei bezahlte Reaktorladungen je Kernroute; Solar lässt nur Reaktorbau und dessen Laufzeit-Upgrade aus. Sechs Panels, Mine Stufe 2 und Zentrifuge Stufe 3 bilden den gemeinsamen Plan. Die letzten Solar-Upgrades sind optional, falls der Sieg früher eintritt. Kein zukünftiger Kurs ist bekannt; alle 5 s wird nur Energie oberhalb der Betriebsreserve verkauft.\n\n## Beispiel: Normal, Seed 7919, Reaktor, Wolken abschießen\n\n```text\n");
    let example = run(Difficulty::Normal, 7919, true, true, None);
    for line in example.log {
        report.push_str(&line);
        report.push('\n');
    }
    report.push_str(&format!("Sieg nach {:.1} Sekunden\n```\n", example.seconds));
    std::fs::write("docs/BALANCING_RESULTS.md", report).unwrap();
}

fn measure(difficulty: Difficulty, nuclear: bool, clear_cloud: bool, phase: Option<f64>) -> String {
    let mut times = Vec::new();
    let mut wins = 0;
    let mut cloud_hits = 0;
    let mut covered = 0.;
    let mut returns = 0;
    for seed in 1..=32 {
        let result = run(difficulty, seed * 7919, nuclear, clear_cloud, phase);
        wins += usize::from(result.seconds < 3600.);
        cloud_hits += result.clouds_hit;
        covered += result.covered_seconds;
        returns += result.return_days;
        if nuclear {
            assert_eq!(result.fueled, 2);
        }
        times.push(result.seconds / 60.);
    }
    times.sort_by(f64::total_cmp);
    let line = format!(
        "| {}{} | {} | {} | {:.2} | {:.2} | {:.2} | {wins}/32 | {:.2} | {:.1} | {} |\n",
        difficulty.name(),
        phase.map_or(String::new(), |v| format!(" ({v:.0} s)")),
        if nuclear { "Reaktor" } else { "Solar" },
        if clear_cloud {
            "abschießen"
        } else {
            "ignorieren"
        },
        times[0],
        (times[15] + times[16]) / 2.,
        times[31],
        cloud_hits as f64 / 32.,
        covered / 32.,
        returns
    );
    print!("{line}");
    line
}
