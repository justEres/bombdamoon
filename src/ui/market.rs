//! Strommarkt rechts in der Mitte: OHLC-Daten aus Game.market werden hier
//! als schmale UI-Boxen gezeichnet. Kein Bild/Asset und kein Chart-Plugin nötig.
use super::{
    ACCENT, MUTED, TILE,
    buttons::button,
    text::{LiveText, label},
    wood_panel,
};
use crate::game::market::TradeMode;
use crate::{
    balance::*,
    game::{Game, GameAction},
};
use bevy::{
    prelude::*,
    ui_widgets::{
        Slider, SliderRange, SliderStep, SliderThumb, SliderValue, TrackClick, ValueChange, observe,
    },
};

#[derive(Component)]
pub(super) struct CandlePart {
    index: usize,
    wick: bool,
}

#[derive(Component)]
pub(super) struct PriceReference;

#[derive(Component)]
pub(super) struct TradeThumb;

#[derive(Component)]
pub(super) struct TradeSlider;

pub(super) fn spawn(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn(wood_panel())
        .insert(Node {
            row_gap: px(6),
            ..super::panel_node()
        })
        .with_children(|market| {
            market.spawn((label("", 14.0, ACCENT), LiveText::Price));
            spawn_chart(market);
            market
                .spawn(Node {
                    column_gap: px(10),
                    ..default()
                })
                .with_children(|row| {
                    for (title, mode) in
                        [("Kaufen", TradeMode::Buy), ("Verkaufen", TradeMode::Sell)]
                    {
                        row.spawn(button(title, GameAction::SetTradeMode(mode)))
                            .insert(Node {
                                flex_grow: 1.0,
                                flex_basis: px(0),
                                ..super::buttons::button_node()
                            });
                    }
                });
            market.spawn((label("", 12.0, MUTED), LiveText::TradeAmount));
            spawn_slider(market);
            market.spawn(button("Handel abschließen", GameAction::ConfirmTrade));
        });
}

fn spawn_chart(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            Node {
                height: px(126),
                min_height: px(126),
                width: percent(100),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(super::CHART_BACKGROUND),
        ))
        .with_children(|chart| {
            for y in [25, 50, 75] {
                chart.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: percent(y),
                        width: percent(100),
                        height: px(1),
                        ..default()
                    },
                    BackgroundColor(TILE),
                    Pickable::IGNORE,
                ));
            }
            // Fester Vergleichswert trotz automatischer Y-Skalierung des Charts.
            chart
                .spawn((
                    PriceReference,
                    Node {
                        position_type: PositionType::Absolute,
                        width: percent(100),
                        height: px(1),
                        ..default()
                    },
                    BackgroundColor(ACCENT.with_alpha(0.5)),
                    Pickable::IGNORE,
                ))
                .with_child((
                    label("1.000", 10.0, ACCENT),
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(3),
                        top: px(-12),
                        ..default()
                    },
                ));
            // Beide Teile bleiben bestehen; nur Höhe, Position und Farbe ändern sich.
            for index in 0..CHART_CANDLES {
                for wick in [true, false] {
                    chart.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            ..default()
                        },
                        BackgroundColor(ACCENT),
                        UiTransform::from_translation(Val2::new(percent(-50), px(0))),
                        CandlePart { index, wick },
                        Pickable::IGNORE,
                    ));
                }
            }
            chart.spawn((
                label(format!("{CANDLE_SECONDS:.0}s / Kerze"), 10.0, MUTED),
                Node {
                    position_type: PositionType::Absolute,
                    right: px(4),
                    bottom: px(2),
                    ..default()
                },
            ));
        });
}

fn spawn_slider(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            Node {
                width: percent(100),
                height: px(18),
                min_height: px(18),
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            Slider {
                track_click: TrackClick::Snap,
                ..default()
            },
            TradeSlider,
            SliderRange::new(0.0, 100.0),
            SliderValue(TRADE_START_AMOUNT as f32),
            SliderStep(1.0),
            observe(
                |event: On<ValueChange<f32>>, mut commands: Commands, mut game: ResMut<Game>| {
                    let value = if event.value.is_finite() {
                        event.value.round().clamp(0.0, 100.0)
                    } else {
                        0.0
                    };
                    game.market.trade_percent = value as u32;
                    game.market.trade_amount = game.percent_trade_amount();
                    // Headless-Widgets melden den Wunschwert; wir schreiben ihn explizit zurück.
                    commands.entity(event.source).insert(SliderValue(value));
                },
            ),
        ))
        .with_children(|slider| {
            slider.spawn((
                Node {
                    width: percent(100),
                    height: px(4),
                    ..default()
                },
                BackgroundColor(TILE),
                Pickable::IGNORE,
            ));
            slider
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0),
                        right: px(16),
                        top: px(1),
                        bottom: px(1),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_child((
                    SliderThumb,
                    TradeThumb,
                    Node {
                        position_type: PositionType::Absolute,
                        width: px(16),
                        height: px(16),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(ACCENT),
                ));
        });
}

/// Der Slider misst Prozente, nicht Kontoeinheiten. Damit bleibt der Griff beim
/// Produzieren/Handeln stehen, während sich der abgeleitete Einsatz aktualisiert.
pub(super) fn refresh_slider(
    mut commands: Commands,
    mut game: ResMut<Game>,
    sliders: Query<(Entity, &SliderValue), With<TradeSlider>>,
    mut thumbs: Query<&mut Node, With<TradeThumb>>,
) {
    let amount = game.percent_trade_amount();
    if game.market.trade_amount != amount {
        game.market.trade_amount = amount;
    }
    let value = game.market.trade_percent as f32;
    for (entity, current) in &sliders {
        if current.0 != value {
            commands.entity(entity).insert(SliderValue(value));
        }
    }
    for mut node in &mut thumbs {
        let left = percent(value);
        if node.left != left {
            node.left = left;
        }
    }
}

pub(super) fn refresh_chart(
    game: Res<Game>,
    mut parts: Query<(&CandlePart, &mut Node, &mut BackgroundColor)>,
    mut reference: Query<&mut Node, (With<PriceReference>, Without<CandlePart>)>,
    mut previous: Local<Option<(u32, u64)>>,
) {
    let revision = (game.generation, game.market.revision);
    if *previous == Some(revision) {
        return;
    }
    *previous = Some(revision);
    let candles: Vec<_> = game.market.visible_candles().collect();
    let low = candles.iter().map(|c| c.low).fold(1.0, f64::min);
    let high = candles.iter().map(|c| c.high).fold(1.0, f64::max);
    let padding = ((high - low) * 0.15).max(0.02);
    let bottom = low - padding;
    let span = high - low + 2.0 * padding;
    let y = |price: f64| ((1.0 - (price - bottom) / span) * 100.0) as f32;
    for mut node in &mut reference {
        node.top = percent(y(1.0));
    }
    for (part, mut node, mut color) in &mut parts {
        let Some(candle) = candles.get(part.index) else {
            node.display = Display::None;
            continue;
        };
        node.display = Display::Flex;
        // Neue Kerzen laufen von rechts hinein, alte verschwinden links.
        let column = CHART_CANDLES - candles.len() + part.index;
        let x = (column as f32 + 0.5) / CHART_CANDLES as f32 * 100.0;
        let (upper, lower) = if part.wick {
            (candle.high, candle.low)
        } else {
            (candle.open.max(candle.close), candle.open.min(candle.close))
        };
        // Die -50%-Translation bezieht sich auf die eigene Breite: Docht und
        // Körper teilen sich so trotz unterschiedlicher Breite dieselbe Mitte.
        node.left = percent(x);
        node.top = percent(y(upper));
        node.height = percent((y(lower) - y(upper)).max(1.5));
        node.width = if part.wick { px(1) } else { percent(2.1) };
        color.0 = if candle.close >= candle.open {
            super::GAIN
        } else {
            super::LOSS
        };
    }
}
