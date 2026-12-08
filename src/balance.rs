//! Zentrale Stellschrauben: Zum Balancing zuerst diese Datei bearbeiten.
//! Alle Mengen sind Spieleinheiten; Strom wird als gespeicherte Energie geführt.

pub const SLOT_COUNT: usize = 12;
pub const MAX_LEVEL: u32 = 5;
pub const START_MONEY: u64 = 360;
pub const START_ENERGY: u64 = 0;
pub const START_U238: u64 = 0;
pub const START_U235: u64 = 0;
pub const SIMULATION_HZ: f64 = 10.0;

// Baupreise und zusätzliche Upgrade-Kosten; Herleitung: docs/BALANCING.md.
pub const SOLAR_COST: u64 = 80;
pub const MINE_COST: u64 = 100;
pub const CENTRIFUGE_COST: u64 = 260;
pub const REACTOR_COST: u64 = 360;
pub const UPGRADE_PERCENT: [u64; 4] = [100, 150, 225, 325];
pub const SECONDARY_UPGRADE_PERCENT: u64 = 65;
pub const DEMOLISH_REFUND_FACTOR: f64 = 0.5;

pub const SOLAR_ENERGY_PER_SECOND: u64 = 2;
pub const MINE_U238_PER_SECOND: u64 = 1;
pub const MINE_BASE_ENERGY_PER_SECOND: u64 = 1;
// Pro vollständiger Betriebssekunde EIN Versuch mit 0,01 % Wahrscheinlichkeit.
pub const MINE_RARE_CHANCE: f64 = 0.0001;

pub const CENTRIFUGE_ENERGY_COST: u64 = 100;
pub const CENTRIFUGE_U238_COST: u64 = 120;
pub const CENTRIFUGE_U235_OUTPUT: u64 = 1;
pub const CENTRIFUGE_CYCLE_SECONDS: f64 = 45.0;
pub const CENTRIFUGE_SPEED_FACTOR: f64 = 0.8;

pub const REACTOR_U238_COST: u64 = 40;
pub const REACTOR_U235_COST: u64 = 1;
pub const REACTOR_ENERGY_PER_SECOND: u64 = 12;
pub const REACTOR_CYCLE_SECONDS: f64 = 60.0;
pub const REACTOR_DURATION_FACTOR: f64 = 1.2;

pub const MARKET_START_PRICE: f64 = 1.0;
pub const MARKET_MIN_PRICE: f64 = 0.45;
pub const MARKET_MAX_PRICE: f64 = 1.65;
// Zufälliger makroskopischer Trend ohne feste Schwingungsdauer.
pub const MARKET_TREND_MOMENTUM: f64 = 0.965;
pub const MARKET_TREND_REVERSION: f64 = 0.006;
pub const MARKET_TREND_NOISE: f64 = 0.0013;
pub const MARKET_TICK_NOISE: f64 = 0.001;
// Kurzfristige Gegenbewegungen überlagern die langsame Rückkehr zu Kurs 1.
// Zufällige Nachrichtenstöße haben kein festes Zeitraster und beide Vorzeichen.
pub const MARKET_SHORT_REVERSION: f64 = 0.035;
pub const MARKET_DAY_MOMENTUM: f64 = 0.82;
pub const MARKET_NIGHT_MOMENTUM: f64 = 0.30;
pub const MARKET_SHORT_NOISE: f64 = 0.009;
pub const MARKET_JUMP_CHANCE: f64 = 0.04;
pub const MARKET_JUMP_SIZE: f64 = 0.065;
pub const MARKET_TICK_SECONDS: f64 = 0.5;
pub const CANDLE_SECONDS: f64 = 3.0;
pub const CHART_CANDLES: usize = 40;
// Das Maximum ergibt sich aus dem jeweiligen Konto statt aus einem festen Limit.
pub const TRADE_START_AMOUNT: u64 = 0;

pub const MOON_MAX_HEALTH: f64 = 200.0;
pub const ROCKET_DAMAGE_PER_U235: f64 = 10.0;
// Spielzeit, kein Echtzeit-Timer: Pause friert Wetter und Flug vollständig ein.
pub const WEATHER_DAY_SECONDS: f64 = 45.0;
pub const WEATHER_NIGHT_SECONDS: f64 = 45.0;
// Drei vollständige Tag-/Nacht-Zyklen geschützt, beim Start und nach Abschuss.
pub const WEATHER_CLOUD_SAFE_DAYS: u32 = 3;
pub const WEATHER_CLOUD_DAY_CHANCE: f64 = 0.15;
pub const SOLAR_NIGHT_FACTOR: f64 = 0.10;
pub const SOLAR_CLOUD_FACTOR: f64 = 0.30;
// Wetter ändert die Unruhe, niemals die vorgeschriebene Kursrichtung.
// Nacht: größere Zufallsausschläge und häufigere Nachrichten-Sprünge.
pub const MARKET_DAY_VOLATILITY: f64 = 0.55;
pub const MARKET_CLOUD_VOLATILITY: f64 = 1.20;
pub const MARKET_NIGHT_VOLATILITY: f64 = 2.20;
pub const MARKET_VOLATILITY_RESPONSE: f64 = 0.15;
pub const ROCKET_FLIGHT_SECONDS: f64 = 15.0;
pub const ROCKET_SPEED: f32 = 140.0;
pub const ROCKET_MIN_SCALE: f32 = 1.0;
pub const ROCKET_MAX_SCALE: f32 = 2.0;
pub const ROCKET_SCALE_PER_U235: f32 = 0.06;
pub const RANDOM_SEED: u64 = 0xB0BD_A000;

/// Unterschiede zwischen Partien; während eines laufenden Spiels unveränderlich.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    #[default]
    Normal,
    Hard,
}

pub struct DifficultyBalance {
    pub start_money: u64,
    pub build_percent: u64,
    pub upgrade_percent: u64,
    pub refining_time_factor: f64,
    pub market_amplitude: f64,
    pub market_fee: f64,
    pub day_seconds: f64,
    pub night_seconds: f64,
}

// Sämtliche Moduswerte an einer Stelle, nicht über UI/Simulation verteilt.
pub const EASY: DifficultyBalance = DifficultyBalance {
    start_money: 420,
    build_percent: 65,
    upgrade_percent: 65,
    refining_time_factor: 0.8,
    market_amplitude: 1.2,
    market_fee: 0.0,
    day_seconds: 50.0,
    night_seconds: 50.0,
};
pub const NORMAL: DifficultyBalance = DifficultyBalance {
    start_money: START_MONEY,
    build_percent: 100,
    upgrade_percent: 100,
    refining_time_factor: 1.0,
    market_amplitude: 1.0,
    market_fee: 0.02,
    day_seconds: WEATHER_DAY_SECONDS,
    night_seconds: WEATHER_NIGHT_SECONDS,
};
pub const HARD: DifficultyBalance = DifficultyBalance {
    start_money: 300,
    build_percent: 145,
    upgrade_percent: 165,
    refining_time_factor: 1.55,
    market_amplitude: 0.8,
    market_fee: 0.08,
    day_seconds: 40.0,
    night_seconds: 40.0,
};

impl Difficulty {
    pub const ALL: [Self; 3] = [Self::Easy, Self::Normal, Self::Hard];
    pub fn balance(self) -> &'static DifficultyBalance {
        match self {
            Self::Easy => &EASY,
            Self::Normal => &NORMAL,
            Self::Hard => &HARD,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Easy => "Leicht",
            Self::Normal => "Normal",
            Self::Hard => "Schwer",
        }
    }
}
