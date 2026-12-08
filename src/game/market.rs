//! Fortlaufende OHLC-Kerzen: Open/High/Low/Close stammen aus echten Kursticks.
use crate::balance::*;
use std::collections::VecDeque;

/// Die Moduswahl handelt noch nicht; erst die Bestätigung tauscht Währungen.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum TradeMode {
    #[default]
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy)]
pub struct Candle {
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
}

impl Candle {
    fn new(price: f64) -> Self {
        Self {
            open: price,
            high: price,
            low: price,
            close: price,
        }
    }
}

#[derive(Debug)]
pub struct Market {
    pub price: f64,
    pub candles: VecDeque<Candle>,
    pub current: Candle,
    pub trade_amount: u64,
    /// Reglerposition bleibt auch bei leerem/verändertem Konto unverändert.
    pub trade_percent: u32,
    pub trade_mode: TradeMode,
    /// Nur bei echten Kursticks ändern; die UI muss den Chart nicht pro Frame neu layouten.
    pub revision: u64,
    tick_elapsed: f64,
    candle_elapsed: f64,
    // Eigener deterministischer Zufallsstrom: einfach reproduzierbare Spieltests.
    random: u64,
    offset: f64,
    velocity: f64,
    short_offset: f64,
    short_velocity: f64,
    difficulty: Difficulty,
    target_volatility: f64,
    volatility: f64,
}

impl Default for Market {
    fn default() -> Self {
        Self::new(Difficulty::Normal, RANDOM_SEED)
    }
}

impl Market {
    pub fn new(difficulty: Difficulty, seed: u64) -> Self {
        let mut random = seed;
        let direction = if random_unit(&mut random) < 0.5 {
            -1.0
        } else {
            1.0
        };
        Self {
            price: MARKET_START_PRICE,
            candles: VecDeque::new(),
            current: Candle::new(MARKET_START_PRICE),
            trade_amount: TRADE_START_AMOUNT,
            trade_percent: 0,
            trade_mode: TradeMode::Buy,
            revision: 0,
            tick_elapsed: 0.0,
            candle_elapsed: 0.0,
            random,
            offset: 0.0,
            velocity: direction * MARKET_TREND_NOISE,
            short_offset: 0.0,
            short_velocity: 0.0,
            difficulty,
            target_volatility: 1.,
            volatility: 1.,
        }
    }
}

impl Market {
    pub fn buy_price(&self) -> f64 {
        self.price * (1.0 + self.difficulty.balance().market_fee)
    }
    pub fn sell_price(&self) -> f64 {
        self.price * (1.0 - self.difficulty.balance().market_fee)
    }
    /// Der Slider stellt den Einsatz ein, nicht eine garantierte Ausgabemenge.
    /// Es wird nur die erhaltene Währung abgerundet; der Einsatz wird vollständig bezahlt.
    pub fn buy_output(&self) -> u64 {
        self.buy_output_for(self.trade_amount)
    }
    pub fn buy_output_for(&self, amount: u64) -> u64 {
        (amount as f64 / self.buy_price()).floor() as u64
    }

    pub fn sell_output(&self) -> u64 {
        self.sell_output_for(self.trade_amount)
    }
    pub fn sell_output_for(&self, amount: u64) -> u64 {
        (amount as f64 * self.sell_price()).floor() as u64
    }

    /// Solarzustand steuert nur die Zufallsstärke, nicht den Preis-Bezugspunkt.
    /// Tag und Nacht können gleichermaßen steigen oder fallen. Der Übergang
    /// wird geglättet, ohne beim Sonnenaufgang einen Verkaufstrend zu erzwingen.
    pub fn set_supply(&mut self, solar_multiplier: f64) {
        self.target_volatility = if solar_multiplier <= SOLAR_NIGHT_FACTOR + 1e-8 {
            MARKET_NIGHT_VOLATILITY
        } else if solar_multiplier <= SOLAR_CLOUD_FACTOR + 1e-8 {
            MARKET_CLOUD_VOLATILITY
        } else {
            MARKET_DAY_VOLATILITY
        };
    }

    pub fn tick(&mut self, seconds: f64) {
        self.tick_elapsed += seconds;
        while self.tick_elapsed + 1e-9 >= MARKET_TICK_SECONDS {
            self.tick_elapsed -= MARKET_TICK_SECONDS;
            self.revision = self.revision.wrapping_add(1);
            let dt = MARKET_TICK_SECONDS;
            let response = 1. - (1. - MARKET_VOLATILITY_RESPONSE).powf(dt);
            self.volatility += (self.target_volatility - self.volatility) * response;
            // Gefärbter Zufallstrend statt Feder-Oszillator: Richtung und Dauer
            // entstehen zufällig; es gibt keine vorgegebene Sinus-Periode.
            self.velocity = MARKET_TREND_MOMENTUM.powf(dt) * self.velocity
                + (random_unit(&mut self.random) * 2. - 1.) * MARKET_TREND_NOISE * dt.sqrt();
            self.offset += self.velocity * dt - MARKET_TREND_REVERSION * self.offset * dt;
            // Ein zweiter, kurzlebiger Zufallstrend erzeugt Gegenbewegungen
            // innerhalb einer langen Marktphase. Nachrichten können den Preis
            // sofort in beide Richtungen versetzen, ohne einen Termin zu erzwingen.
            let unrest = ((self.volatility - MARKET_DAY_VOLATILITY)
                / (MARKET_NIGHT_VOLATILITY - MARKET_DAY_VOLATILITY))
                .clamp(0., 1.);
            let momentum =
                MARKET_DAY_MOMENTUM + (MARKET_NIGHT_MOMENTUM - MARKET_DAY_MOMENTUM) * unrest;
            self.short_velocity = momentum.powf(dt) * self.short_velocity
                + (random_unit(&mut self.random) * 2.0 - 1.0)
                    * MARKET_SHORT_NOISE
                    * self.volatility
                    * dt.sqrt();
            self.short_offset +=
                (self.short_velocity - MARKET_SHORT_REVERSION * self.short_offset) * dt;
            if random_unit(&mut self.random)
                < 1. - (1. - (MARKET_JUMP_CHANCE * self.volatility).min(1.)).powf(dt)
            {
                self.short_offset += (random_unit(&mut self.random) * 2.0 - 1.0)
                    * MARKET_JUMP_SIZE
                    * self.volatility;
            }
            let noise = (random_unit(&mut self.random) * 2.0 - 1.0)
                * MARKET_TICK_NOISE
                * self.volatility
                * dt.sqrt();
            self.price = (MARKET_START_PRICE
                + self.difficulty.balance().market_amplitude
                    * (self.offset + self.short_offset + noise))
                .clamp(MARKET_MIN_PRICE, MARKET_MAX_PRICE);
            self.current.high = self.current.high.max(self.price);
            self.current.low = self.current.low.min(self.price);
            self.current.close = self.price;
            self.candle_elapsed += MARKET_TICK_SECONDS;
            if self.candle_elapsed + 1e-9 >= CANDLE_SECONDS {
                self.candle_elapsed -= CANDLE_SECONDS;
                self.candles.push_back(self.current);
                // Ein Platz bleibt für die noch laufende Kerze.
                while self.candles.len() >= CHART_CANDLES {
                    self.candles.pop_front();
                }
                self.current = Candle::new(self.price);
            }
        }
    }

    pub fn visible_candles(&self) -> impl Iterator<Item = &Candle> {
        self.candles.iter().chain(std::iter::once(&self.current))
    }
}

/// Kleiner Spiel-Zufallsgenerator, bewusst unabhängig von Render-Framerate und UI.
pub(super) fn random_unit(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    ((*seed >> 11) as f64) / ((1_u64 << 53) as f64)
}
