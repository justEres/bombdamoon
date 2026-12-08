//! GameplayPlugin besitzt den Spielstand; die UI sendet nur GameAction-Befehle.
//! So lassen sich Spielregeln ohne Fenster oder GPU testen.
mod actions;
#[cfg(test)]
mod balance_report;
pub mod buildings;
pub mod market;
#[cfg(test)]
mod research;
mod simulation;
#[cfg(test)]
mod tests;
pub mod weather;

use crate::{app_state::AppState, balance::*};
pub use actions::GameAction;
use bevy::prelude::*;
pub use buildings::{Building, BuildingKind};
pub use market::Market;

/// Fachliche Sound-Ereignisse: Gameplay kennt weder Audio-Dateien noch Geräte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundCue {
    Button,
    Select,
    Place,
    Solar,
    Upgrade,
    Centrifuge,
    Shutdown,
    Notify,
    Tear,
    Trade,
    Impact,
}

/// Konten enthalten ausschließlich ganze Einheiten. Nur Produktionsfortschritt
/// und Marktpreise dürfen intern Bruchteile verwenden.
#[derive(Debug, Default)]
pub struct Wallet {
    pub money: u64,
    pub energy: u64,
    pub u238: u64,
    pub u235: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RocketTarget {
    Moon,
    Cloud,
}

#[derive(Debug)]
pub struct Mission {
    pub moon_health: f64,
    pub cargo: u64,
    pub flight_remaining: f64,
    pub flight_total: f64,
    pub target: RocketTarget,
    pub pending_damage: f64,
    pub flying_cargo: u64,
    pub cloud_impacts: u32,
    pub launches: u32,
    /// Jeder echte Einschlag zählt, auch wenn seitdem kein Renderframe lief.
    pub impacts: u32,
}

#[derive(Resource, Debug)]
pub struct Game {
    /// Wird beim Neustart erhöht, damit auch Desktop-Animationen zurücksetzen.
    pub generation: u32,
    pub difficulty: Difficulty,
    pub seed: u64,
    pub started: bool,
    pub leaderboard_requested: bool,
    pub browser_autopilot: bool,
    pub elapsed_seconds: f64,
    pub wallet: Wallet,
    pub slots: [Option<Building>; SLOT_COUNT],
    pub selected: Option<usize>,
    pub market: Market,
    pub weather: weather::Weather,
    pub mission: Mission,
    pub notice: String,
    pub pending_sounds: Vec<SoundCue>,
    mine_random: u64,
}

impl Default for Game {
    fn default() -> Self {
        Self::new(Difficulty::Normal, RANDOM_SEED)
    }
}

impl Game {
    pub fn new(difficulty: Difficulty, seed: u64) -> Self {
        Self {
            generation: 0,
            difficulty,
            seed,
            started: false,
            leaderboard_requested: false,
            browser_autopilot: cfg!(target_arch = "wasm32"),
            elapsed_seconds: 0.0,
            wallet: Wallet {
                money: difficulty.balance().start_money,
                energy: START_ENERGY,
                u238: START_U238,
                u235: START_U235,
            },
            slots: [None; SLOT_COUNT],
            selected: None,
            market: Market::new(difficulty, seed),
            weather: weather::Weather::new_for(difficulty, seed),
            mission: Mission {
                moon_health: MOON_MAX_HEALTH,
                cargo: 0,
                flight_remaining: 0.0,
                flight_total: ROCKET_FLIGHT_SECONDS,
                target: RocketTarget::Moon,
                pending_damage: 0.0,
                flying_cargo: 0,
                cloud_impacts: 0,
                launches: 0,
                impacts: 0,
            },
            notice: "Wähle einen Bauplatz. Ein Solarpanel ist ein guter Anfang.".into(),
            mine_random: seed ^ 12345,
            pending_sounds: Vec::new(),
        }
    }
}

impl Game {
    /// Desktop und Browser benutzen dieselbe Betriebssystem-/Browser-Entropie.
    /// Tests wählen explizite Seeds und bleiben damit vollständig reproduzierbar.
    pub fn fresh_seed() -> u64 {
        let mut bytes = [0; 8];
        if getrandom::fill(&mut bytes).is_ok() {
            u64::from_le_bytes(bytes)
        } else {
            RANDOM_SEED
        }
    }

    pub fn build_cost(&self, kind: BuildingKind) -> u64 {
        kind.cost_for(self.difficulty)
    }

    pub fn selected_building(&self) -> Option<Building> {
        self.selected
            .and_then(|index| self.slots.get(index).copied().flatten())
    }

    pub fn notify(&mut self, message: impl Into<String>) {
        self.notice = message.into();
    }
}

pub struct GameplayPlugin;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Game>()
            .insert_resource(Time::<Fixed>::from_hz(SIMULATION_HZ))
            .add_systems(
                FixedUpdate,
                simulation::simulate.run_if(in_state(AppState::Playing)),
            );
    }
}
