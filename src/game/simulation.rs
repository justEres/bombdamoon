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
    /// Große Testschritte werden auf denselben festen Takt wie das Spiel geteilt.
    /// Dadurch bleiben Tagwechsel, Kosten, Chargen und Bruchteilerträge identisch.
    pub fn step(&mut self, seconds: f64) {
        if !seconds.is_finite() || seconds <= 0. {
            return;
        }
        let mut remaining = seconds;
        while remaining > 1e-9 {
            if self.mission.moon_health <= 0. {
                break;
            }
            let dt = remaining.min(1. / SIMULATION_HZ);
            self.step_fixed(dt);
            remaining -= dt;
        }
    }

    fn step_fixed(&mut self, seconds: f64) {
        self.started = true;
        self.elapsed_seconds += seconds;
        // Werte vor dem Schritt gelten für dieses Zeitintervall (keine verlorene
        // Produktionssekunde direkt am Wechsel zwischen Tag und Nacht).
        let solar = self.weather.solar_multiplier();
        for kind in [
            BuildingKind::Solar,
            BuildingKind::Reactor,
            BuildingKind::Mine,
            BuildingKind::Centrifuge,
        ] {
            for index in 0..SLOT_COUNT {
                if !self.slots[index].is_some_and(|b| b.kind == kind) {
                    continue;
                }
                if matches!(kind, BuildingKind::Centrifuge | BuildingKind::Reactor) {
                    self.try_start_batch(index);
                }
                let building = self.slots[index].as_mut().unwrap();
                let level = u64::from(building.level);
                match kind {
                    BuildingKind::Solar => {
                        building.production_credit +=
                            (SOLAR_ENERGY_PER_SECOND * level) as f64 * solar * seconds;
                        self.wallet.energy += take_whole_units(&mut building.production_credit);
                    }
                    BuildingKind::Mine if building.enabled => {
                        building.work_elapsed += seconds;
                        while building.work_elapsed + 1e-9 >= 1. {
                            building.work_elapsed -= 1.;
                            let cost = building.mine_energy_per_second();
                            if self.wallet.energy < cost {
                                continue;
                            }
                            self.wallet.energy -= cost;
                            self.wallet.u238 += MINE_U238_PER_SECOND * level;
                            if random_unit(&mut self.mine_random) < MINE_RARE_CHANCE {
                                self.wallet.u235 += 1;
                                self.pending_sounds.push(SoundCue::Notify);
                            }
                        }
                    }
                    BuildingKind::Centrifuge | BuildingKind::Reactor if building.batch_active => {
                        let duration = building.batch_duration;
                        let worked = seconds.min((duration - building.progress).max(0.));
                        if kind == BuildingKind::Reactor {
                            building.production_credit += (REACTOR_ENERGY_PER_SECOND
                                * u64::from(building.batch_level))
                                as f64
                                * worked;
                            self.wallet.energy += take_whole_units(&mut building.production_credit);
                        }
                        building.progress += worked;
                        if building.progress + 1e-9 >= duration {
                            if kind == BuildingKind::Centrifuge {
                                self.wallet.u235 +=
                                    CENTRIFUGE_U235_OUTPUT * u64::from(building.batch_level);
                                self.pending_sounds.push(SoundCue::Notify);
                            } else {
                                self.pending_sounds.push(SoundCue::Shutdown);
                            }
                            building.batch_active = false;
                            building.progress = 0.;
                        }
                    }
                    _ => {}
                }
                // Am selben Chargenende automatisch neu bezahlen, falls aktiviert.
                if matches!(kind, BuildingKind::Centrifuge | BuildingKind::Reactor) {
                    self.try_start_batch(index);
                }
            }
        }
        if self.mission.flight_remaining > 0. {
            if self.mission.flight_remaining <= seconds + 1e-8 {
                // Vor dem Wetterwechsel auflösen: Auf Mobilgeräten ist Zielen
                // automatisch, selbst wenn zwischen Renderframes eine Phase endet.
                let hit = if self.browser_autopilot {
                    match self.mission.target {
                        RocketTarget::Moon => self.hit_moon(),
                        RocketTarget::Cloud => self.hit_cloud(),
                    }
                } else {
                    false
                };
                if !hit {
                    self.finish_flight();
                    self.notify("Rakete verfehlt: Flugzeit abgelaufen, Ladung verbraucht.");
                }
            } else {
                self.mission.flight_remaining -= seconds;
            }
        }
        self.weather.tick(seconds);
        self.market.set_supply(self.weather.solar_multiplier());
        self.market.tick(seconds);
    }

    fn finish_flight(&mut self) {
        self.mission.flight_remaining = 0.;
        self.mission.pending_damage = 0.;
        self.mission.flying_cargo = 0;
    }

    /// Nur die Darstellung kennt die räumliche Berührung. Die Spielregeln prüfen
    /// nochmals die Phase und den Flug, sodass es keine doppelten Treffer gibt.
    pub fn hit_moon(&mut self) -> bool {
        if !self.weather.is_night()
            || self.mission.flight_remaining <= 0.
            || self.mission.moon_health <= 0.
        {
            return false;
        }
        self.mission.moon_health = (self.mission.moon_health - self.mission.pending_damage).max(0.);
        self.mission.impacts = self.mission.impacts.wrapping_add(1);
        self.finish_flight();
        self.pending_sounds.push(SoundCue::Impact);
        self.notify(if self.mission.moon_health <= 0. {
            "Der Mond ist gesprengt! Gewonnen."
        } else {
            "Treffer am Mond!"
        });
        true
    }

    pub fn hit_cloud(&mut self) -> bool {
        if self.weather.is_night()
            || !self.weather.cloud_present
            || self.mission.flight_remaining <= 0.
        {
            return false;
        }
        self.weather.destroy_cloud();
        self.mission.cloud_impacts = self.mission.cloud_impacts.wrapping_add(1);
        self.finish_flight();
        self.pending_sounds.push(SoundCue::Impact);
        self.notify("Wolke zerstört – die Sonne ist wieder frei!");
        true
    }
}
