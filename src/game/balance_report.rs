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
    completed_plan: bool,
    fueled: u64,
}

fn run(difficulty: Difficulty, seed: u64, nuclear: bool) -> Run {
    let mut game = Game::new(difficulty, seed);
    let mut stage = 0;
    let mut fueled = 0;
    let mut log = Vec::new();
    for tick in 0..36_000 {
        let seconds = tick as f64 / SIMULATION_HZ;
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
            if game.slots[3].is_some_and(|b| !b.enabled) {
                game.act(GameAction::Operate(3));
            }
            // Zwei bezahlte Reaktorladungen zeigen den Investitionsumweg.
            if nuclear && fueled < 2 && game.slots[6].is_some() && game.can_operate(6) {
                game.act(GameAction::Operate(6));
                fueled += 1;
                log.push(format!("{seconds:.0}s: Reaktorladung {fueled}"));
            }
            if game.slots[5].is_some() && game.can_operate(5) {
                game.act(GameAction::Operate(5));
                log.push(format!("{seconds:.0}s: Veredelung gestartet"));
            }
            let reserved_u235 = if nuclear { 2 - fueled } else { 0 };
            let needed = (game.mission.moon_health / ROCKET_DAMAGE_PER_U235).ceil() as u64;
            let cargo = needed.min(4);
            if cargo > 0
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
                completed_plan: stage == PLAN.len(),
                fueled,
            };
        }
    }
    Run {
        seconds: 3600.0,
        log,
        completed_plan: stage == PLAN.len(),
        fueled,
    }
}

#[test]
fn normal_reference_route_shows_all_buildings_and_wins_around_fifteen_minutes() {
    for seed in 1..=8 {
        let normal = run(Difficulty::Normal, seed * 7919, true);
        assert!(
            (12.0 * 60.0..16.0 * 60.0).contains(&normal.seconds),
            "Seed {seed}: {}s",
            normal.seconds
        );
        assert!(normal.completed_plan);
        assert_eq!(normal.fueled, 2);
        assert!(run(Difficulty::Easy, seed * 7919, true).seconds < normal.seconds);
        assert!(run(Difficulty::Hard, seed * 7919, true).seconds > normal.seconds);
    }
}

/// Erneut ausführbar nach jedem Balancing: schreibt nur diesen Messbericht.
#[test]
#[ignore]
fn balance_report() {
    let mut report = String::from(
        "# Gemessene Spielwege\n\nErzeugt mit `cargo test balance_report -- --ignored --nocapture`.\n32 Seeds je Modus, feste 0,1-s-Simulation, Bedienentscheidungen alle 5 s.\nKeine geschenkten Ressourcen, alle Käufe über GameAction.\nReferenz-Script: `src/game/balance_report.rs`.\n\n| Modus | Strategie | Min. | Median | Max. | Siege | kompletter Ausbauplan |\n|---|---|---:|---:|---:|---:|---:|\n",
    );
    for difficulty in Difficulty::ALL {
        for nuclear in [true, false] {
            let mut times = Vec::new();
            let mut completed = 0;
            let mut wins = 0;
            let mut fueled = 0;
            for seed in 1..=32 {
                let result = run(difficulty, seed * 7919, nuclear);
                wins += usize::from(result.seconds < 3600.0);
                completed += usize::from(result.completed_plan);
                fueled += usize::from(result.fueled == 2);
                times.push(result.seconds / 60.0);
            }
            times.sort_by(f64::total_cmp);
            let line = format!(
                "| {} | {} | {:.2} | {:.2} | {:.2} | {wins}/32 | {completed}/32 |\n",
                difficulty.name(),
                if nuclear {
                    "mit Reaktor"
                } else {
                    "ohne Reaktor"
                },
                times[0],
                (times[15] + times[16]) / 2.0,
                times[31]
            );
            print!("{line}");
            report.push_str(&line);
            if nuclear {
                assert_eq!(
                    fueled, 32,
                    "Reaktor muss tatsächlich zweimal eingesetzt werden"
                );
            }
        }
    }
    report.push_str("\nAlle Reaktor-Spielwege verbrauchen tatsächlich zwei bezahlte Brennstoffladungen.\nOhne-Reaktor-Spielwege lassen Bau und Laufzeit-Upgrade des Reaktors aus; alle anderen\nSchritte sind gleich. Ein unvollständiger Ausbauplan bei bereits erreichtem Sieg\nist kein verlorener Lauf. Diese Wege sind Referenzen, kein Beweis für eine optimale Strategie.\n");
    report.push_str(&market_measurements());
    report.push_str("\n## Beispiel: Normal, Seed 7919, mit Reaktor\n\n```text\n");
    let example = run(Difficulty::Normal, 7919, true);
    for line in example.log {
        report.push_str(&line);
        report.push('\n');
    }
    report.push_str(&format!("Sieg nach {:.1} Sekunden\n```\n", example.seconds));
    std::fs::write("docs/BALANCING_RESULTS.md", report).unwrap();
}

fn market_measurements() -> String {
    let mut prices = Vec::new();
    let mut phases = Vec::new();
    for seed in 1..=128 {
        let mut market = Market::new(Difficulty::Normal, seed * 7919);
        let mut side = 0;
        let mut last = 0;
        for second in 1..=7200 {
            market.tick(1.0);
            prices.push(market.price);
            let next = if market.price >= 1.025 {
                1
            } else if market.price <= 0.975 {
                -1
            } else {
                side
            };
            if next != side {
                if side != 0 {
                    phases.push(second - last);
                }
                side = next;
                last = second;
            }
        }
    }
    let mean = prices.iter().sum::<f64>() / prices.len() as f64;
    let phase_mean = phases.iter().sum::<usize>() as f64 / phases.len() as f64;
    prices.sort_by(f64::total_cmp);
    phases.sort_unstable();
    format!(
        "\n## Markt: tatsächliche Rust-Regeln\n\n128 Seeds × 7.200 Sekunden, {} Kursticks.\n\n- Mittlerer Spotkurs: {:.4}.\n- 5.–95. Preisperzentil: {:.3}–{:.3}.\n- Phasenmedian: {} Sekunden; Mittel: {:.1} Sekunden.\n- 10.–90. Phasenperzentil: {}–{} Sekunden.\n\nPhasen werden nur für die Messung mit ±0,025 Hysterese gezählt.\nUnvollständige Anfangs-/Endphasen werden nicht in die Phasenlängen aufgenommen.\nDiese Auswertung greift nicht in die Kursgenerierung ein.\n",
        prices.len(),
        mean,
        prices[prices.len() / 20],
        prices[prices.len() * 19 / 20],
        phases[phases.len() / 2],
        phase_mean,
        phases[phases.len() / 10],
        phases[phases.len() * 9 / 10]
    )
}
