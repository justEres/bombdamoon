//! Alle Klick-Aktionen laufen durch dieselben Regeln (auch in Tests).
use super::market::TradeMode;
use super::*;

#[derive(Debug, Clone, Copy)]
pub enum GameAction {
    Select(usize),
    Build(BuildingKind),
    Upgrade { secondary: bool },
    ToggleBuilding,
    Operate(usize),
    Demolish,
    BuyEnergy,
    SellEnergy,
    SetTradeMode(TradeMode),
    ConfirmTrade,
    LoadOne,
    LoadAll,
    Unload,
    Launch,
    OpenLeaderboard,
    TogglePause,
    PlayTestSound,
    Restart,
    ConfigureRun,
    ChooseDifficulty(Difficulty),
}

impl Game {
    pub fn trade_action(&self) -> GameAction {
        match self.market.trade_mode {
            TradeMode::Buy => GameAction::BuyEnergy,
            TradeMode::Sell => GameAction::SellEnergy,
        }
    }

    /// Einsatzwährung bestimmt die Obergrenze des Sliders.
    pub fn trade_available(&self) -> u64 {
        match self.market.trade_mode {
            TradeMode::Buy => self.wallet.money,
            TradeMode::Sell => self.wallet.energy,
        }
    }

    /// u128 verhindert Überlauf auch bei u64::MAX und 100 %. Nur der Einsatz
    /// wird hier aus dem Prozentanteil gebildet; Börsenausgaben runden wie zuvor ab.
    pub fn percent_trade_amount(&self) -> u64 {
        (u128::from(self.trade_available()) * u128::from(self.market.trade_percent.min(100)) / 100)
            as u64
    }

    pub fn can_afford_action(&self, action: GameAction) -> bool {
        use GameAction::*;
        match action {
            Select(index) => index < SLOT_COUNT,
            Build(kind) => {
                self.selected.is_some_and(|i| self.slots[i].is_none())
                    && self.wallet.money >= self.build_cost(kind)
            }
            Upgrade { secondary } => self
                .selected_building()
                .and_then(|b| b.upgrade_cost(secondary))
                .is_some_and(|cost| self.wallet.money >= cost),
            ToggleBuilding => self.selected.is_some_and(|index| self.can_operate(index)),
            Operate(index) => self.can_operate(index),
            Demolish => self.selected_building().is_some(),
            BuyEnergy => {
                self.wallet.money >= self.market.trade_amount && self.market.buy_output() > 0
            }
            SellEnergy => {
                self.wallet.energy >= self.market.trade_amount && self.market.sell_output() > 0
            }
            SetTradeMode(_) => true,
            ConfirmTrade => {
                let amount = self.percent_trade_amount();
                match self.market.trade_mode {
                    TradeMode::Buy => self.market.buy_output_for(amount) > 0,
                    TradeMode::Sell => self.market.sell_output_for(amount) > 0,
                }
            }
            LoadOne | LoadAll => self.wallet.u235 >= 1 && self.mission.flight_remaining <= 0.0,
            Unload => self.mission.cargo > 0 && self.mission.flight_remaining <= 0.0,
            Launch => {
                self.mission.cargo >= 1
                    && self.mission.flight_remaining <= 0.0
                    && self.mission.moon_health > 0.0
                    && (self.weather.is_night() || self.weather.cloud_present)
            }
            ChooseDifficulty(_) => !self.started,
            TogglePause | PlayTestSound | Restart | ConfigureRun | OpenLeaderboard => true,
        }
    }

    pub fn can_operate(&self, index: usize) -> bool {
        let Some(building) = self.slots.get(index).copied().flatten() else {
            return false;
        };
        building.kind != BuildingKind::Solar
    }

    /// Einschalten reserviert keine zukünftigen Ressourcen. Kann die erste Charge
    /// sofort bezahlt werden, startet sie hier; sonst wartet der Automat darauf.
    fn operate(&mut self, index: usize) {
        let building = self.slots[index].as_mut().unwrap();
        building.enabled = !building.enabled;
        let enabled = building.enabled;
        let kind = building.kind;
        if enabled && matches!(kind, BuildingKind::Centrifuge | BuildingKind::Reactor) {
            self.try_start_batch(index);
        }
        self.notify(if kind == BuildingKind::Mine {
            if enabled {
                "Uranmine eingeschaltet."
            } else {
                "Uranmine ausgeschaltet."
            }
        } else if enabled {
            "Automatik eingeschaltet; wartet bei fehlenden Ressourcen."
        } else {
            "Automatik ausgeschaltet; die bezahlte Charge läuft zu Ende."
        });
    }

    /// Einziger Zahlungsweg für manuelle Erstcharge und automatische Folgecharge.
    /// Zuerst vollständig prüfen, danach atomar zahlen und Stufenwerte einfrieren.
    pub(super) fn try_start_batch(&mut self, index: usize) -> bool {
        let Some(building) = self.slots[index] else {
            return false;
        };
        if !building.enabled || building.batch_active {
            return false;
        }
        match building.kind {
            BuildingKind::Centrifuge => {
                if self.wallet.energy < CENTRIFUGE_ENERGY_COST
                    || self.wallet.u238 < CENTRIFUGE_U238_COST
                {
                    return false;
                }
                self.wallet.energy -= CENTRIFUGE_ENERGY_COST;
                self.wallet.u238 -= CENTRIFUGE_U238_COST;
            }
            BuildingKind::Reactor => {
                if self.wallet.u238 < REACTOR_U238_COST || self.wallet.u235 < REACTOR_U235_COST {
                    return false;
                }
                self.wallet.u238 -= REACTOR_U238_COST;
                self.wallet.u235 -= REACTOR_U235_COST;
            }
            _ => return false,
        }
        let batch = self.slots[index].as_mut().unwrap();
        batch.batch_active = true;
        batch.batch_level = batch.level;
        batch.batch_duration = batch.cycle_seconds();
        batch.progress = 0.;
        true
    }

    /// Transaktionen zuerst prüfen, dann gemeinsam abbuchen und gutschreiben.
    /// Dadurch entstehen weder negative Guthaben noch kostenlose Gebäude.
    pub fn act(&mut self, action: GameAction) {
        use GameAction::*;
        // Beim Klick nochmals mit dem aktuellen Konto rechnen, nicht mit einer
        // Vorschau aus dem vorigen Frame. Direkte Buy/Sell-Aktionen bleiben für
        // Tests/Simulationen mit festen Mengen nutzbar.
        if matches!(action, ConfirmTrade) {
            self.market.trade_amount = self.percent_trade_amount();
        }
        if !self.can_afford_action(action) {
            self.notify("Aktion nicht möglich: Ressourcen oder passender Bauplatz fehlen.");
            return;
        }
        match action {
            Select(index) => self.selected = Some(index),
            Build(kind) => {
                let index = self.selected.unwrap();
                self.wallet.money -= self.build_cost(kind);
                self.slots[index] = Some(Building::new_for(kind, self.difficulty));
                self.started = true;
                self.notify(format!(
                    "{} auf Bauplatz {} gebaut.",
                    kind.name(),
                    index + 1
                ));
            }
            Upgrade { secondary } => {
                let building = self.slots[self.selected.unwrap()].as_mut().unwrap();
                let cost = building.upgrade_cost(secondary).unwrap();
                self.wallet.money -= cost;
                building.invested_money += cost;
                if secondary {
                    building.secondary_level += 1;
                } else {
                    building.level += 1;
                }
                self.notify("Upgrade gekauft.");
            }
            ToggleBuilding => self.operate(self.selected.unwrap()),
            Operate(index) => self.operate(index),
            Demolish => {
                let building = self.slots[self.selected.unwrap()].take().unwrap();
                self.wallet.money += building.demolition_refund();
                // Bereits eingesetzter Brennstoff wird beim Abriss nicht zurückerstattet.
                self.notify("Gebäude abgerissen; ein Teil der Geldkosten wurde erstattet.");
            }
            BuyEnergy => {
                let spent = self.market.trade_amount;
                let received = self.market.buy_output();
                self.wallet.money -= spent;
                self.wallet.energy += received;
                self.notify(format!("{spent} Geld -> {received} Energie (abgerundet)."));
            }
            SellEnergy => {
                let spent = self.market.trade_amount;
                let received = self.market.sell_output();
                self.wallet.energy -= spent;
                self.wallet.money += received;
                self.notify(format!("{spent} Energie -> {received} Geld (abgerundet)."));
            }
            SetTradeMode(mode) => {
                self.market.trade_mode = mode;
                self.market.trade_amount = self.percent_trade_amount();
            }
            ConfirmTrade => {
                self.act(self.trade_action());
                return; // Der eigentliche Handel erzeugt bereits seinen Sound.
            }
            LoadOne | LoadAll => {
                let amount = if matches!(action, LoadAll) {
                    self.wallet.u235
                } else {
                    1
                };
                self.wallet.u235 -= amount;
                self.mission.cargo += amount;
                self.notify(format!("{amount} U235 in die Rakete geladen."));
            }
            Unload => {
                self.wallet.u235 += self.mission.cargo;
                self.mission.cargo = 0;
                self.notify("Raketenladung zurück im Lager.");
            }
            Launch => {
                self.mission.flying_cargo = self.mission.cargo;
                self.mission.pending_damage = self.mission.cargo as f64 * ROCKET_DAMAGE_PER_U235;
                self.mission.cargo = 0;
                self.mission.target = if self.weather.is_night() {
                    RocketTarget::Moon
                } else {
                    RocketTarget::Cloud
                };
                // Browser fliegt automatisch und erreicht sein sichtbares Ziel
                // spätestens unmittelbar vor dem nächsten Phasenwechsel.
                self.mission.flight_total = if self.browser_autopilot {
                    let duration = self.weather.phase_seconds();
                    (duration * (1. - f64::from(self.weather.phase_progress()))).clamp(0.1, 5.0)
                } else {
                    ROCKET_FLIGHT_SECONDS
                };
                self.mission.flight_remaining = self.mission.flight_total;
                self.mission.launches += 1;
                self.notify("Rakete gestartet!");
            }
            Restart | ConfigureRun | ChooseDifficulty(_) => {
                let generation = self.generation.wrapping_add(1);
                let difficulty = if let ChooseDifficulty(difficulty) = action {
                    difficulty
                } else {
                    self.difficulty
                };
                let seed = if matches!(action, ChooseDifficulty(_)) {
                    self.seed
                } else {
                    self.seed
                        .wrapping_add(0x9e37_79b9_7f4a_7c15)
                        .rotate_left(17)
                };
                let browser_autopilot = self.browser_autopilot;
                *self = Self::new(difficulty, seed);
                self.generation = generation;
                self.browser_autopilot = browser_autopilot;
            }
            OpenLeaderboard => self.leaderboard_requested = true,
            // Spielpause ist ein Bevy-State-Wechsel und wird im UI-Observer behandelt.
            TogglePause | PlayTestSound => {}
        }
        self.pending_sounds.push(match action {
            Select(_) | SetTradeMode(_) | ChooseDifficulty(_) | LoadOne | LoadAll | Unload
            | Restart | ConfigureRun | PlayTestSound | OpenLeaderboard => SoundCue::Select,
            Build(BuildingKind::Solar) => SoundCue::Solar,
            Build(_) => SoundCue::Place,
            Upgrade { .. } => SoundCue::Upgrade,
            ToggleBuilding => self.operation_sound(self.selected.unwrap()),
            Operate(index) => self.operation_sound(index),
            Demolish => SoundCue::Tear,
            BuyEnergy | SellEnergy | ConfirmTrade => SoundCue::Trade,
            TogglePause | Launch => SoundCue::Button,
        });
    }

    /// Zustand NACH der erfolgreichen Bedienung: Mine aus -> Shutdown,
    /// Zentrifuge an -> eigener Maschinensound; generischer Klick nur als Fallback.
    fn operation_sound(&self, index: usize) -> SoundCue {
        let building = self.slots[index].unwrap();
        match building.kind {
            BuildingKind::Mine if !building.enabled => SoundCue::Shutdown,
            BuildingKind::Centrifuge => SoundCue::Centrifuge,
            _ => SoundCue::Button,
        }
    }
}
