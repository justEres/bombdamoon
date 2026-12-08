//! Gemeinsame Wetterregeln, unabhängig von Fenstern, Maus oder Render-Framerate.
//! Ob eine Wolke die Sonne wirklich überlappt, meldet die jeweilige Darstellung.
use super::market::random_unit;
use crate::balance::*;

#[derive(Debug)]
pub struct Weather {
    pub elapsed: f64,
    pub cloud_present: bool,
    pub cloud_cover: bool,
    pub cloud_generation: u32,
    random: u64,
    day_seconds: f64,
    night_seconds: f64,
    cooldown: f64,
}

impl Weather {
    #[cfg(test)]
    pub fn new(seed: u64) -> Self {
        Self::new_for(Difficulty::Normal, seed)
    }
    pub fn new_for(difficulty: Difficulty, seed: u64) -> Self {
        let balance = difficulty.balance();
        Self::with_cycle(seed, balance.day_seconds, balance.night_seconds)
    }
    pub(crate) fn with_cycle(seed: u64, day: f64, night: f64) -> Self {
        Self {
            elapsed: 0.,
            cloud_present: false,
            cloud_cover: false,
            cloud_generation: 0,
            random: seed ^ 0xC10D_5EED,
            day_seconds: day,
            night_seconds: night,
            cooldown: f64::from(WEATHER_CLOUD_SAFE_DAYS) * (day + night),
        }
    }
    pub fn day_seconds(&self) -> f64 {
        self.day_seconds
    }
    pub fn night_seconds(&self) -> f64 {
        self.night_seconds
    }
    pub fn cycle_seconds(&self) -> f64 {
        self.day_seconds + self.night_seconds
    }
    pub fn phase_seconds(&self) -> f64 {
        if self.is_night() {
            self.night_seconds()
        } else {
            self.day_seconds()
        }
    }
    pub fn is_night(&self) -> bool {
        self.elapsed.rem_euclid(self.cycle_seconds()) + 1e-8 >= self.day_seconds
    }
    pub fn phase_progress(&self) -> f32 {
        let phase = self.elapsed.rem_euclid(self.cycle_seconds());
        if self.is_night() {
            ((phase - self.day_seconds) / self.night_seconds).clamp(0., 1.) as f32
        } else {
            (phase / self.day_seconds).clamp(0., 1.) as f32
        }
    }
    pub fn solar_multiplier(&self) -> f64 {
        if self.is_night() {
            SOLAR_NIGHT_FACTOR
        } else if self.cloud_present && self.cloud_cover {
            SOLAR_CLOUD_FACTOR
        } else {
            1.
        }
    }
    pub(super) fn tick(&mut self, seconds: f64) {
        self.elapsed += seconds;
        let cycle = self.cycle_seconds();
        let nearest_cycle = (self.elapsed / cycle).round() * cycle;
        if (self.elapsed - nearest_cycle).abs() < 1e-7 {
            self.elapsed = nearest_cycle;
        }
        let protected_before = self.cooldown;
        self.cooldown = (self.cooldown - seconds).max(0.);
        // Nur der ungeschützte Anteil eines Schritts zählt. Ein Schritt, der
        // genau die Schutzfrist beendet, kann deshalb noch keine Wolke erzeugen.
        let eligible_seconds = (seconds - protected_before.min(seconds)).max(0.);
        let probability =
            1. - (1. - WEATHER_CLOUD_DAY_CHANCE).powf(eligible_seconds / self.day_seconds);
        if self.is_night() {
            self.cloud_cover = false; // Die Wolke bleibt bestehen und kehrt am nächsten Tag zurück.
        } else if !self.cloud_present
            && eligible_seconds > 0.
            && random_unit(&mut self.random) < probability
        {
            self.cloud_present = true;
            self.cloud_cover = false;
            self.cloud_generation = self.cloud_generation.wrapping_add(1);
        }
    }

    pub(super) fn destroy_cloud(&mut self) {
        self.cloud_present = false;
        self.cloud_cover = false;
        self.cooldown = f64::from(WEATHER_CLOUD_SAFE_DAYS) * self.cycle_seconds();
    }
}

#[cfg(test)]
fn cloud_protection_seconds() -> f64 {
    f64::from(WEATHER_CLOUD_SAFE_DAYS) * (WEATHER_DAY_SECONDS + WEATHER_NIGHT_SECONDS)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cloud_survives_night_and_next_day_until_destroyed() {
        let mut weather = Weather::new(7919);
        weather.cloud_present = true;
        weather.cloud_cover = true;
        let generation = weather.cloud_generation;
        weather.tick(weather.day_seconds());
        assert!(weather.is_night());
        assert!(weather.cloud_present);
        assert!(!weather.cloud_cover);
        weather.tick(weather.night_seconds());
        assert!(!weather.is_night());
        assert!(weather.cloud_present);
        assert_eq!(weather.cloud_generation, generation);
        weather.destroy_cloud();
        assert!(!weather.cloud_present);
    }

    #[test]
    fn first_three_days_and_three_days_after_destruction_are_guaranteed_clear() {
        let safe = cloud_protection_seconds();
        for seed in 1..=64 {
            let mut weather = Weather::new(seed * 7919);
            for _ in 0..(safe * SIMULATION_HZ) as usize - 1 {
                weather.tick(1. / SIMULATION_HZ);
                assert!(!weather.cloud_present, "Wolke in der Start-Schutzfrist");
            }
            weather.elapsed = safe + 5.;
            weather.cloud_present = true;
            weather.destroy_cloud();
            for _ in 0..(safe * SIMULATION_HZ) as usize - 1 {
                weather.tick(1. / SIMULATION_HZ);
                assert!(!weather.cloud_present, "Wolke in der Abschuss-Schutzfrist");
            }
        }
    }

    #[test]
    fn eligible_days_spawn_occasionally_instead_of_every_day() {
        let mut cloudy = 0;
        for seed in 1..=2000 {
            let mut weather = Weather {
                cooldown: 0.,
                ..Weather::new(seed * 7919)
            };
            for _ in 0..(WEATHER_DAY_SECONDS * SIMULATION_HZ) as usize - 1 {
                weather.tick(1. / SIMULATION_HZ);
                if weather.cloud_present {
                    cloudy += 1;
                    break;
                }
            }
        }
        let share = cloudy as f64 / 2000.;
        assert!((0.11..0.19).contains(&share), "Wolkentage: {share}");
    }
}
