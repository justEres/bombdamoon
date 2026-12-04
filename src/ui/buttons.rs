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

pub(super) fn button(title: impl Into<String>, action: GameAction) -> impl Bundle {
    (surface(action), children![label(title, 13.0, super::TEXT)])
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
        GameAction::Select(_) => game.act(button.0),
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
) {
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
            GameAction::Select(_) | GameAction::Restart | GameAction::ConfigureRun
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
            GameAction::Upgrade { .. } => (super::BUY_BUTTON, false),
            _ => (TILE, false),
        };
        let color = if matches!(button.0, GameAction::Select(_)) {
            Color::NONE
        } else if !enabled {
            super::DISABLED
        } else if pressed {
            super::PRESSED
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
        } else if selected {
            BorderColor::all(ACCENT)
        } else {
            super::wood_border()
        };
        if *border != target_border {
            *border = target_border;
        }
    }
}
