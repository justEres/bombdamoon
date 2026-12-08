//! Nur das grobe Fensterlayout: links Wiese, rechts HUD / Markt / Auswahlmenü.
//! Zum Gestalten eines Bereichs dessen Modul öffnen, nicht diese Funktion erweitern.
use super::{
    MUTED,
    buttons::{VictoryButton, button},
    text::{LiveText, label},
};
use crate::game::GameAction;
use bevy::prelude::*;

pub(super) fn setup(mut commands: Commands, images: Res<crate::visual_assets::GameImages>) {
    let camera = commands.spawn((Camera2d, super::GameUiCamera)).id();
    commands
        .spawn((
            Node {
                display: Display::Grid,
                width: percent(100),
                height: percent(100),
                padding: UiRect {
                    top: px(if cfg!(target_arch = "wasm32") {
                        100
                    } else {
                        16
                    }),
                    ..UiRect::all(px(16))
                },
                column_gap: px(16),
                grid_template_columns: RepeatedGridTrack::flex(2, 1.0),
                grid_template_rows: RepeatedGridTrack::flex(1, 1.0),
                ..default()
            },
            UiTargetCamera(camera),
        ))
        .with_children(|root| {
            root.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(10),
                min_height: px(0),
                ..default()
            })
            .with_children(|left| {
                super::meadow::spawn(left, &images);
                left.spawn((
                    Node {
                        padding: UiRect::all(px(10)),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(8),
                        min_height: px(92),
                        border: UiRect::all(px(3)),
                        ..default()
                    },
                    BackgroundColor(super::PANEL),
                    super::wood_border(),
                ))
                .with_children(|footer| {
                    footer
                        .spawn(Node {
                            column_gap: px(6),
                            align_items: AlignItems::Stretch,
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn(button("", GameAction::TogglePause))
                                .insert(footer_button_node())
                                .with_children(|b| {
                                    b.spawn((label("", 13.0, super::TEXT), LiveText::Pause));
                                });
                            spawn_rocket_action(row, "+1", GameAction::LoadOne, &images);
                            spawn_rocket_action(row, "Alle", GameAction::LoadAll, &images);
                            spawn_rocket_action(row, "Entladen", GameAction::Unload, &images);
                            spawn_rocket_action(row, "Start!", GameAction::Launch, &images);
                        });
                    footer.spawn((label("", 12.0, MUTED), LiveText::Notice));
                    footer
                        .spawn(button("Neue Fabrik starten", GameAction::Restart))
                        .insert(VictoryButton);
                });
            });
            root.spawn(Node {
                display: Display::Grid,
                min_height: px(0),
                min_width: px(0),
                grid_template_rows: vec![
                    GridTrack::px(96.0),
                    GridTrack::px(330.0),
                    GridTrack::flex(1.0),
                ],
                row_gap: px(12),
                ..default()
            })
            .with_children(|right| {
                super::hud::spawn(right, &images);
                super::market::spawn(right);
                super::inspector::spawn(right);
            });
        });
}

/// Alle fünf Aktionen bleiben in einer Zeile und im bestehenden 92px-Footer.
/// Die Ressourcen-Icons behalten 16px; das Raketenbild zeigt nur einen Sheetframe.
fn footer_button_node() -> Node {
    Node {
        column_gap: px(4),
        padding: UiRect::axes(px(6), px(2)),
        flex_shrink: 0.,
        ..super::buttons::button_node()
    }
}

fn spawn_rocket_action(
    parent: &mut ChildSpawnerCommands,
    title: &str,
    action: GameAction,
    images: &crate::visual_assets::GameImages,
) {
    parent
        .spawn(button(title, action))
        .insert(footer_button_node())
        .with_children(|b| {
            let launch = matches!(action, GameAction::Launch);
            let image = if launch {
                ImageNode {
                    rect: Some(Rect::new(0., 0., 64., 128.)),
                    ..ImageNode::new(images.rocket.clone())
                }
            } else {
                ImageNode::new(images.u235.clone())
            };
            b.spawn((
                image,
                Node {
                    width: px(16),
                    height: px(if launch { 32 } else { 16 }),
                    flex_shrink: 0.,
                    ..default()
                },
                Pickable::IGNORE,
            ));
        });
}
