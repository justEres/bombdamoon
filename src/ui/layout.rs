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
                padding: UiRect::all(px(16)),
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
                            column_gap: px(8),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn(button("", GameAction::TogglePause))
                                .with_children(|b| {
                                    b.spawn((label("", 13.0, super::TEXT), LiveText::Pause));
                                });
                            row.spawn(button("+1 U235", GameAction::LoadOne));
                            row.spawn(button("Alle laden", GameAction::LoadAll));
                            row.spawn(button("Entladen", GameAction::Unload));
                            row.spawn(button("Start!", GameAction::Launch));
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
