//! Die zwölf Bauplätze: Sockel und Gebäude liegen in einem gemeinsamen Bildstapel.
use super::{
    buttons::{ActionButton, button, handle_action},
    text::{LiveText, label},
};
use crate::{
    balance::SLOT_COUNT,
    game::{Game, GameAction},
};
use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui_widgets::{Button, observe},
};

#[derive(Component)]
pub(super) struct SlotControl(usize);
#[derive(Component)]
pub(super) struct SlotInfo(usize);

pub(super) fn spawn(parent: &mut ChildSpawnerCommands, images: &crate::visual_assets::GameImages) {
    parent
        .spawn((
            Node {
                flex_grow: 1.0,
                min_height: px(0),
                padding: UiRect::all(px(20)),
                display: Display::Grid,
                grid_template_columns: RepeatedGridTrack::flex(3, 1.0),
                grid_template_rows: RepeatedGridTrack::flex(4, 1.0),
                column_gap: px(16),
                row_gap: px(16),
                border: UiRect::all(px(3)),
                border_radius: BorderRadius::all(px(5)),
                ..default()
            },
            BackgroundColor(super::GRASS),
            super::wood_border(),
        ))
        .with_children(|grid| {
            for index in 0..SLOT_COUNT {
                grid.spawn((
                    Button,
                    Hovered::default(),
                    ActionButton(GameAction::Select(index)),
                    Node {
                        min_width: px(0),
                        min_height: px(0),
                        padding: UiRect::ZERO,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border: UiRect::ZERO,
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    BorderColor::all(Color::NONE),
                    observe(handle_action),
                ))
                .with_children(|slot| {
                    super::building_plot::spawn(slot, index, images);
                    slot.spawn((
                        SlotInfo(index),
                        Node {
                            display: Display::None,
                            position_type: PositionType::Absolute,
                            top: px(0),
                            left: px(0),
                            padding: UiRect::axes(px(4), px(2)),
                            border_radius: BorderRadius::all(px(3)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.12, 0.08, 0.04, 0.85)),
                        ZIndex(4),
                        label("", 10., super::TEXT),
                        TextLayout::justify(Justify::Center),
                        LiveText::Slot(index),
                    ));
                    // Kind-Button: PointerClick wird vom Bevy-Widget abgefangen;
                    // Activate ist nicht propagierend. Der Bauplatz wird nicht doppelt aktiviert.
                    slot.spawn(button("", GameAction::Operate(index)))
                        .insert((
                            SlotControl(index),
                            ZIndex(4),
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(12),
                                right: px(12),
                                bottom: px(0),
                                min_height: px(24),
                                padding: UiRect::axes(px(4), px(2)),
                                border: UiRect::all(px(2)),
                                border_radius: BorderRadius::all(px(4)),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                        ))
                        .with_child((label("", 12.0, super::TEXT), LiveText::SlotControl(index)));
                });
            }
        });
}

pub(super) fn refresh(
    game: Res<Game>,
    mut controls: Query<(&SlotControl, &mut Node), Without<SlotInfo>>,
    mut labels: Query<(&SlotInfo, &mut Node), Without<SlotControl>>,
) {
    if !game.is_changed() {
        return;
    }
    for (info, mut node) in &mut labels {
        let display = if game.slots[info.0].is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    for (control, mut node) in &mut controls {
        node.display =
            if game.slots[control.0].is_some_and(|b| b.kind != crate::game::BuildingKind::Solar) {
                Display::Flex
            } else {
                Display::None
            };
    }
}
