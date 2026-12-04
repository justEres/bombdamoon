//! Fester Simulationstakt: Produktion bleibt unabhängig von der Bildrate.
//! UI und Eingaben laufen separat in Update, also in JEDEM dargestellten Frame.
use super::{market::random_unit, *};

pub(super) fn simulate(
    time: Res<Time<Fixed>>,
    mut game: ResMut<Game>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    // Ein Frame kann mehrere FixedUpdates enthalten. Nach dem entscheidenden
    // Treffer nicht bis zum nächsten StateTransition Zeit/Ressourcen weiterzählen.
    if game.mission.moon_health <= 0.0 {
        next_state.set(AppState::Won);
        return;
    }
    game.step(time.delta_secs_f64());
    if game.mission.moon_health <= 0.0 {
        next_state.set(AppState::Won);
    }
}

/// Nur der Fortschritt darf Bruchteile enthalten. Ohne diesen Rest würden
/// 10 Schritte à 0,1 Energie bei Ganzzahlkonten jedes Mal auf null verfallen.
fn take_whole_units(credit: &mut f64) -> u64 {
    let whole = (*credit + 1e-9).floor() as u64;
    *credit = (*credit - whole as f64).max(0.0);
    whole
}

impl Game {
    /// Ein kleiner Simulationsschritt, auch ohne Fenster testbar.
    pub fn step(&mut self, seconds: f64) {
        self.started = true;
        self.elapsed_seconds += seconds;
        // Erzeuger zuerst: Eine Mine kann den im selben Takt erzeugten Strom nutzen.
        for kind in [
            BuildingKind::Solar,
            BuildingKind::Reactor,
            BuildingKind::Mine,
            BuildingKind::Centrifuge,
        ] {
            for slot in &mut self.slots {
                let Some(building) = slot.as_mut().filter(|b| b.kind == kind && b.enabled) else {
                    continue;
                };
                let level = u64::from(building.level);
                match kind {
                    BuildingKind::Solar => {
                        building.production_credit +=
                            (SOLAR_ENERGY_PER_SECOND * level) as f64 * seconds;
                        self.wallet.energy += take_whole_units(&mut building.production_credit);
                    }
                    BuildingKind::Mine => {
                        building.work_elapsed += seconds;
                        while building.work_elapsed + 1e-9 >= 1.0 {
                            building.work_elapsed -= 1.0;
                            let cost = building.mine_energy_per_second();
                            if self.wallet.energy < cost {
                                continue;
                            }
                            self.wallet.energy -= cost;
                            self.wallet.u238 += MINE_U238_PER_SECOND * level;
                            if random_unit(&mut self.mine_random) < MINE_RARE_CHANCE {
                                self.wallet.u235 += 1;
                                self.pending_sounds.push(SoundCue::Notify);
                                info!("Uranmine: seltenes U235 gefunden.");
                            }
                        }
                    }
                    BuildingKind::Centrifuge | BuildingKind::Reactor => {
                        // Der Startknopf hat Ressourcen bereits vollständig abgebucht.
                        if !building.batch_active {
                            continue;
                        }
                        let duration = building.cycle_seconds();
                        let worked = seconds.min((duration - building.progress).max(0.0));
                        if kind == BuildingKind::Reactor {
                            building.production_credit +=
                                (REACTOR_ENERGY_PER_SECOND * level) as f64 * worked;
                            self.wallet.energy += take_whole_units(&mut building.production_credit);
                        }
                        building.progress += worked;
                        if building.progress + 1e-9 >= duration {
                            if kind == BuildingKind::Centrifuge {
                                self.wallet.u235 += CENTRIFUGE_U235_OUTPUT * level;
                                self.pending_sounds.push(SoundCue::Notify);
                            } else {
                                self.pending_sounds.push(SoundCue::Shutdown);
                            }
                            building.batch_active = false;
                            building.enabled = false;
                            building.progress = 0.0;
                        }
                    }
                }
            }
        }
        self.market.tick(seconds);
        if self.mission.flight_remaining > 0.0 {
            self.mission.flight_remaining = (self.mission.flight_remaining - seconds).max(0.0);
            if self.mission.flight_remaining <= 1e-9 {
                self.mission.flight_remaining = 0.0;
                self.mission.moon_health =
                    (self.mission.moon_health - self.mission.pending_damage).max(0.0);
                self.mission.pending_damage = 0.0;
                self.mission.impacts = self.mission.impacts.wrapping_add(1);
                self.pending_sounds.push(SoundCue::Impact);
                self.notify(if self.mission.moon_health == 0.0 {
                    "Der Mond ist gesprengt! Gewonnen."
                } else {
                    "Einschlag! Der Mond hat Schaden genommen."
                });
            }
        }
    }
}
