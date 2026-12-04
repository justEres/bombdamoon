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
                "{} · {:02}:{:02}    Mond: {:.0} HP    Rakete: {} U235",
                game.difficulty.name(),
                game.elapsed_seconds as u64 / 60,
                game.elapsed_seconds as u64 % 60,
                game.mission.moon_health,
                game.mission.cargo
            ),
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
            LiveText::SlotControl(index) => game.slots[*index].map_or(String::new(), |b| {
                if b.batch_active {
                    format!(
                        "Läuft {:.0}s",
                        (b.cycle_seconds() - b.progress).max(0.0).ceil()
                    )
                } else if b.kind == crate::game::BuildingKind::Mine && b.enabled {
                    "Stop".into()
                } else {
                    "Start".into()
                }
            }),
            LiveText::Pause => match state.get() {
                AppState::MainMenu => "Startmenü".into(),
                AppState::Playing => "Pause".into(),
                AppState::Paused => "Weiter".into(),
                AppState::Won => "Gewonnen!".into(),
            },
            LiveText::SelectionStatus => match game.selected_building() {
                None => String::new(),
                Some(b) if b.batch_active => format!(
                    "Verbleibend: {:.1}s",
                    (b.cycle_seconds() - b.progress).max(0.0)
                ),
                Some(b) if b.kind == crate::game::BuildingKind::Solar => {
                    "Läuft immer - ohne Verbrauch".into()
                }
                Some(b) if b.enabled => "Betrieb an - wartet bei fehlender Energie".into(),
                Some(_) => "Start bereit, sobald die benötigten Ressourcen vorhanden sind".into(),
            },
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}
