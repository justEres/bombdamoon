//! Wiederverwendbarer Button: Optik, Eingabe und Spielbefehl sind getrennt.
//! Activate kommt genau einmal beim vollständigen Klick (Drücken + Loslassen).
use super::{ACCENT, TILE, text::label};
use crate::{
    app_state::AppState,
    game::{Game, GameAction},
};
use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui::{InteractionDisabled, Pressed},
    ui_widgets::{Activate, Button, observe},
};

#[derive(Component)]
pub(super) struct VictoryButton;

#[derive(Component)]
pub(super) struct ActionButton(pub GameAction);

#[derive(Component)]
pub(super) struct ActionCaption(GameAction);

pub(super) fn button(title: impl Into<String>, action: GameAction) -> impl Bundle {
    (
        surface(action),
        children![(label(title, 13.0, super::TEXT), ActionCaption(action))],
    )
}

/// Icon-Karten bekommen ihren eigenen Inhalt, ohne einen leeren Textknoten.
pub(super) fn surface(action: GameAction) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        ActionButton(action),
        button_node(),
        BackgroundColor(TILE),
        super::wood_border(),
        observe(handle_action),
    )
}

/// Bereiche können einzelne Layoutwerte überschreiben und die Button-Optik behalten.
pub(super) fn button_node() -> Node {
    Node {
        min_height: px(30),
        padding: UiRect::axes(px(8), px(5)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border: UiRect::all(px(2)),
        border_radius: BorderRadius::all(px(5)),
        ..default()
    }
}

pub(super) fn handle_action(
    event: On<Activate>,
    buttons: Query<&ActionButton>,
    mut game: ResMut<Game>,
    state: Res<State<AppState>>,
    mut next: ResMut<NextState<AppState>>,
) {
    let Ok(button) = buttons.get(event.entity) else {
        return;
    };
    match button.0 {
        GameAction::TogglePause if *state.get() != AppState::Won => {
            if *state.get() == AppState::MainMenu {
                game.started = true;
            }
            game.act(GameAction::TogglePause);
            next.set(if *state.get() == AppState::Playing {
                AppState::Paused
            } else {
                AppState::Playing
            });
        }
        GameAction::Restart => {
            game.act(GameAction::Restart);
            game.started = true;
            next.set(AppState::Playing);
        }
        GameAction::ConfigureRun => {
            game.act(GameAction::ConfigureRun);
            next.set(AppState::MainMenu);
        }
        GameAction::ChooseDifficulty(_) if *state.get() == AppState::MainMenu => game.act(button.0),
        GameAction::ChooseDifficulty(_) => {}
        GameAction::Select(_) | GameAction::OpenLeaderboard => game.act(button.0),
        _ if *state.get() != AppState::Won => game.act(button.0),
        _ => {}
    }
}

// Query-Alias hält die Systemsignatur lesbar, ohne zusätzliche Abstraktionsschicht.
type ButtonAppearance<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static ActionButton,
        &'static Hovered,
        Has<Pressed>,
        Has<InteractionDisabled>,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
>;

pub(super) fn update_appearance(
    mut commands: Commands,
    game: Res<Game>,
    state: Res<State<AppState>>,
    mut buttons: ButtonAppearance,
    mut victory: Query<&mut Node, With<VictoryButton>>,
    mut captions: Query<(&ActionCaption, &mut Text)>,
) {
    for (caption, mut text) in &mut captions {
        let title = match caption.0 {
            GameAction::Launch => Some(
                if game.mission.flight_remaining > 0.0 {
                    "Im Flug"
                } else if game.weather.is_night() {
                    "Mond!"
                } else if game.weather.cloud_present {
                    "Wolke!"
                } else {
                    "Kein Ziel"
                }
                .to_string(),
            ),
            GameAction::ToggleBuilding => game
                .selected_building()
                .map(|b| super::text::operation_caption(&b)),
            _ => None,
        };
        if let Some(title) = title
            && text.0 != title
        {
            text.0 = title;
        }
    }
    for mut node in &mut victory {
        let display = if *state.get() == AppState::Won {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    for (entity, button, hovered, pressed, disabled, mut background, mut border) in &mut buttons {
        let allowed_after_win = matches!(
            button.0,
            GameAction::Select(_)
                | GameAction::Restart
                | GameAction::ConfigureRun
                | GameAction::OpenLeaderboard
        );
        let enabled = game.can_afford_action(button.0)
            && (!matches!(button.0, GameAction::ChooseDifficulty(_))
                || *state.get() == AppState::MainMenu)
            && (*state.get() != AppState::Won || allowed_after_win);
        if enabled && disabled {
            commands.entity(entity).remove::<InteractionDisabled>();
        }
        if !enabled && !disabled {
            commands.entity(entity).insert(InteractionDisabled);
        }

        let (base, selected) = match button.0 {
            GameAction::ChooseDifficulty(difficulty) => (TILE, game.difficulty == difficulty),
            GameAction::Select(index) => (Color::NONE, game.selected == Some(index)),
            GameAction::SetTradeMode(mode) => (
                match mode {
                    crate::game::market::TradeMode::Buy => super::BUY_BUTTON,
                    crate::game::market::TradeMode::Sell => super::SELL_BUTTON,
                },
                game.market.trade_mode == mode,
            ),
            GameAction::LoadOne => (LOAD_ONE, false),
            GameAction::LoadAll => (LOAD_ALL, false),
            GameAction::Unload => (UNLOAD, false),
            GameAction::Launch => (LAUNCH, false),
            GameAction::Upgrade { .. } => (super::BUY_BUTTON, false),
            GameAction::ToggleBuilding => operation_style(game.selected_building()),
            GameAction::Operate(index) => operation_style(game.slots[index]),
            _ => (TILE, false),
        };
        let color = if matches!(button.0, GameAction::Select(_)) {
            Color::NONE
        } else if !enabled {
            if is_rocket_action(button.0) {
                base.darker(0.13)
            } else {
                super::DISABLED
            }
        } else if pressed {
            if is_rocket_action(button.0) {
                base.darker(0.06)
            } else {
                super::PRESSED
            }
        } else if hovered.get() {
            base.lighter(0.07)
        } else {
            base
        };
        if background.0 != color {
            background.0 = color;
        }
        let target_border = if matches!(button.0, GameAction::Select(_)) {
            BorderColor::all(Color::NONE)
        } else if selected || (enabled && matches!(button.0, GameAction::Launch)) {
            BorderColor::all(ACCENT)
        } else {
            super::wood_border()
        };
        if *border != target_border {
            *border = target_border;
        }
    }
}

fn operation_style(building: Option<crate::game::Building>) -> (Color, bool) {
    let enabled = building.is_some_and(|b| b.enabled);
    let automation = building.is_some_and(|b| b.has_secondary_upgrade());
    (
        if automation && enabled {
            super::BUY_BUTTON
        } else {
            TILE
        },
        enabled,
    )
}

// Eigene Farbfamilien machen Laden, Rückgabe und Abschuss schon beim Blick
// auf den Footer unterscheidbar. Deaktivierte Aktionen behalten gedämpft ihre Farbe.
const LOAD_ONE: Color = Color::srgb(0.46, 0.32, 0.12);
const LOAD_ALL: Color = Color::srgb(0.56, 0.36, 0.10);
const UNLOAD: Color = Color::srgb(0.22, 0.34, 0.43);
const LAUNCH: Color = Color::srgb(0.65, 0.23, 0.10);
fn is_rocket_action(action: GameAction) -> bool {
    matches!(
        action,
        GameAction::LoadOne | GameAction::LoadAll | GameAction::Unload | GameAction::Launch
    )
}
