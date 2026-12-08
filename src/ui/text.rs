//! Text::new + TextFont + TextColor ist ein vollständiger UI-Text.
//! Eine Camera2d und ein übergeordnetes Node übernehmen die Darstellung.
use crate::{app_state::AppState, game::Game};
use bevy::prelude::*;

/// Bevy liefert nur FiraMono-subset mit. Die vollständige, eingebettete Schrift
/// enthält ä/ö/ü/ß und funktioniert auch ohne installierte Systemschriften.
/// Einmaliger Austausch des Default-Assets: kein Laden/Allozieren pro Frame.
pub(super) fn install_font(app: &mut App) {
    // Headless-UI-Tests besitzen keine Font-Assets und benötigen keine Schrift.
    if !app.world().contains_resource::<Assets<Font>>() {
        return;
    }
    // Aus dem Asset-Bundle lesen statt ein zweites include_bytes! einzubauen:
    // Die Schrift lag zuvor zweimal in der EXE.
    let bytes = crate::bundled_assets::read_bytes(app.world(), "fonts/LiberationSans-Regular.ttf");
    app.world_mut()
        .resource_mut::<Assets<Font>>()
        .insert(bevy::asset::AssetId::default(), Font::from_bytes(bytes))
        .expect("Default-Font-Asset muss beschreibbar sein");
}

pub(crate) fn label(value: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(value),
        TextFont::from_font_size(size),
        TextColor(color),
        // Dekorationen sollen die darunterliegenden Buttons nicht abfangen.
        Pickable::IGNORE,
    )
}

#[derive(Component)]
pub(super) enum LiveText {
    Money,
    Energy,
    U238,
    U235,
    Price,
    TradeAmount,
    Notice,
    Slot(usize),
    SlotControl(usize),
    SelectionStatus,
    Pause,
    Mission,
    Weather,
    SolarOutput(u32),
    SolarEfficiency,
}

pub(super) fn refresh(
    game: Res<Game>,
    state: Res<State<AppState>>,
    mut labels: Query<(&LiveText, &mut Text)>,
) {
    if !game.is_changed() && !state.is_changed() {
        return;
    }
    for (kind, mut text) in &mut labels {
        let value = match kind {
            LiveText::Mission => format!(
                "{} · {:02}:{:02}    Mond {:.0} HP    {} {} U235",
                game.difficulty.name(),
                game.elapsed_seconds as u64 / 60,
                game.elapsed_seconds as u64 % 60,
                game.mission.moon_health,
                if game.mission.flight_remaining > 0.0 {
                    "Flug"
                } else {
                    "Ladung"
                },
                if game.mission.flight_remaining > 0.0 {
                    game.mission.flying_cargo
                } else {
                    game.mission.cargo
                }
            ),
            LiveText::Weather => {
                let night = game.weather.is_night();
                let duration = game.weather.phase_seconds();
                let remaining =
                    (duration * (1.0 - f64::from(game.weather.phase_progress()))).ceil();
                format!(
                    "{} · {:.0}s · Solar {:.0}%",
                    if night {
                        "NACHT"
                    } else if game.weather.cloud_cover {
                        "BEWÖLKT"
                    } else {
                        "TAG"
                    },
                    remaining,
                    game.weather.solar_multiplier() * 100.0
                )
            }
            LiveText::SolarOutput(level) => format!(
                "+{:.1}",
                crate::balance::SOLAR_ENERGY_PER_SECOND as f64
                    * f64::from(*level)
                    * game.weather.solar_multiplier()
            )
            .replace('.', ","),
            LiveText::SolarEfficiency => {
                format!("({:.0}%)", game.weather.solar_multiplier() * 100.0)
            }
            LiveText::Money => game.wallet.money.to_string(),
            LiveText::Energy => game.wallet.energy.to_string(),
            LiveText::U238 => game.wallet.u238.to_string(),
            LiveText::U235 => game.wallet.u235.to_string(),
            LiveText::Price => format!("STROMMARKT    {:.3} Geld / Energie", game.market.price),
            LiveText::TradeAmount => match game.market.trade_mode {
                crate::game::market::TradeMode::Buy => format!(
                    "Einsatz: {} % = {} / {} Geld\nKaufkurs {:.3}: {} Energie",
                    game.market.trade_percent,
                    game.market.trade_amount,
                    game.trade_available(),
                    game.market.buy_price(),
                    game.market.buy_output()
                ),
                crate::game::market::TradeMode::Sell => format!(
                    "Einsatz: {} % = {} / {} Energie\nVerkaufskurs {:.3}: {} Geld",
                    game.market.trade_percent,
                    game.market.trade_amount,
                    game.trade_available(),
                    game.market.sell_price(),
                    game.market.sell_output()
                ),
            },
            LiveText::Notice => game.notice.clone(),
            LiveText::Slot(index) => super::slot_label(&game, *index),
            LiveText::SlotControl(index) => {
                game.slots[*index].map_or(String::new(), |b| operation_caption(&b))
            }
            LiveText::Pause => match state.get() {
                AppState::MainMenu => "Startmenü".into(),
                AppState::Playing => "Pause".into(),
                AppState::Paused => "Weiter".into(),
                AppState::Won => "Gewonnen!".into(),
            },
            LiveText::SelectionStatus => match game.selected_building() {
                None => String::new(),
                Some(b) if b.kind == crate::game::BuildingKind::Solar => format!(
                    "Läuft immer · aktuell {:.0}% Sonnenleistung",
                    game.weather.solar_multiplier() * 100.0
                ),
                Some(b) if b.kind == crate::game::BuildingKind::Mine => {
                    if b.enabled {
                        "Betrieb AN · wartet bei fehlender Energie".into()
                    } else {
                        "Betrieb AUS".into()
                    }
                }
                Some(b) if b.batch_active => format!(
                    "Charge St. {} · {:.1}s übrig · {}",
                    b.batch_level,
                    (b.batch_duration - b.progress).max(0.0),
                    if b.enabled {
                        "Automatik AN"
                    } else {
                        "Automatik AUS · Charge endet regulär"
                    }
                ),
                Some(b) if b.enabled => "Automatik AN · wartet auf Ressourcen".into(),
                Some(_) => "Automatik AUS · einschalten für fortlaufende Chargen".into(),
            },
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}

/// Ein Schalter beendet keine bereits bezahlte Charge. Seine Beschriftung zeigt
/// deshalb die Automatik an, während der Status separat den Resttimer erklärt.
pub(super) fn operation_caption(building: &crate::game::Building) -> String {
    match building.kind {
        crate::game::BuildingKind::Solar => String::new(),
        crate::game::BuildingKind::Mine => {
            if building.enabled {
                "Stop".into()
            } else {
                "Start".into()
            }
        }
        _ => {
            if building.enabled {
                "Auto: AN".into()
            } else {
                "Auto: AUS".into()
            }
        }
    }
}
