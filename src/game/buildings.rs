//! Gebäudedaten und Formeln. Diese Datei kennt keine UI-Entities.
use crate::balance::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildingKind {
    Solar,
    Mine,
    Centrifuge,
    Reactor,
}

impl BuildingKind {
    pub const ALL: [Self; 4] = [Self::Solar, Self::Mine, Self::Centrifuge, Self::Reactor];

    pub fn name(self) -> &'static str {
        match self {
            Self::Solar => "Solarpanel",
            Self::Mine => "Uranmine",
            Self::Centrifuge => "Zentrifuge",
            Self::Reactor => "Atomkraftwerk",
        }
    }

    pub fn cost_for(self, difficulty: Difficulty) -> u64 {
        (self.cost() * difficulty.balance().build_percent).div_ceil(100)
    }

    pub fn cost(self) -> u64 {
        match self {
            Self::Solar => SOLAR_COST,
            Self::Mine => MINE_COST,
            Self::Centrifuge => CENTRIFUGE_COST,
            Self::Reactor => REACTOR_COST,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Building {
    pub kind: BuildingKind,
    pub difficulty: Difficulty,
    /// Erste Upgrade-Achse: Produktion beziehungsweise Effizienz.
    pub level: u32,
    /// Zweite Achse: kürzere Zentrifugenzeit / längere Reaktorlaufzeit.
    pub secondary_level: u32,
    /// Solar immer an, Mine ein/aus, Chargengebäude automatisch neu starten.
    pub enabled: bool,
    /// Bereits bezahlte Charge: läuft beim Ausschalten noch vollständig zu Ende.
    pub batch_active: bool,
    /// Laufende Chargen behalten ihre beim Start bezahlten Werte, auch wenn
    /// inzwischen Produktion/Tempo/Laufzeit verbessert werden.
    pub batch_level: u32,
    pub batch_duration: f64,
    pub progress: f64,
    /// Nur interner Fortschritt, kein Kontostand: angefangene Energieeinheiten
    /// bleiben erhalten und werden erst als ganze Einheit gutgeschrieben.
    pub production_credit: f64,
    /// Minen verbrauchen und produzieren jeweils pro ganzer Betriebssekunde.
    pub work_elapsed: f64,
    pub invested_money: u64,
}

impl Building {
    #[cfg(test)]
    pub fn new(kind: BuildingKind) -> Self {
        Self::new_for(kind, Difficulty::Normal)
    }

    pub fn new_for(kind: BuildingKind, difficulty: Difficulty) -> Self {
        Self {
            kind,
            difficulty,
            level: 1,
            secondary_level: 1,
            enabled: kind == BuildingKind::Solar,
            batch_active: false,
            batch_level: 1,
            batch_duration: 0.0,
            progress: 0.0,
            production_credit: 0.0,
            work_elapsed: 0.0,
            invested_money: kind.cost_for(difficulty),
        }
    }

    pub fn upgrade_cost(self, secondary: bool) -> Option<u64> {
        let level = if secondary {
            self.secondary_level
        } else {
            self.level
        };
        if level >= MAX_LEVEL || (secondary && !self.has_secondary_upgrade()) {
            return None;
        }
        let axis_percent = if secondary {
            SECONDARY_UPGRADE_PERCENT
        } else {
            100
        };
        Some(
            (self.kind.cost()
                * UPGRADE_PERCENT[level as usize - 1]
                * self.difficulty.balance().upgrade_percent
                * axis_percent)
                .div_ceil(1_000_000),
        )
    }

    pub fn has_secondary_upgrade(self) -> bool {
        matches!(self.kind, BuildingKind::Centrifuge | BuildingKind::Reactor)
    }

    pub fn cycle_seconds(self) -> f64 {
        match self.kind {
            BuildingKind::Centrifuge => {
                CENTRIFUGE_CYCLE_SECONDS
                    * self.difficulty.balance().refining_time_factor
                    * CENTRIFUGE_SPEED_FACTOR.powi(self.secondary_level as i32 - 1)
            }
            BuildingKind::Reactor => {
                REACTOR_CYCLE_SECONDS
                    * REACTOR_DURATION_FACTOR.powi(self.secondary_level as i32 - 1)
            }
            _ => 0.0,
        }
    }

    pub fn mine_energy_per_second(self) -> u64 {
        MINE_BASE_ENERGY_PER_SECOND * u64::from(self.level)
    }

    pub fn demolition_refund(self) -> u64 {
        (self.invested_money as f64 * DEMOLISH_REFUND_FACTOR).floor() as u64
    }
}
