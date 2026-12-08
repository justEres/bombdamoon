//! Kompakte Ressourcenzeile: vier Icons mit Kontostand, darunter das Mond-Ziel.
use super::{
    ACCENT, MUTED, TILE,
    text::{LiveText, label},
    wood_panel,
};
use crate::visual_assets::GameImages;
use bevy::prelude::*;

pub(super) fn spawn(parent: &mut ChildSpawnerCommands, images: &GameImages) {
    parent
        .spawn(wood_panel())
        .insert(Node {
            padding: UiRect::axes(px(10), px(8)),
            row_gap: px(5),
            ..super::panel_node()
        })
        .with_children(|hud| {
            // Wetter teilt sich die vorhandene Kopfzeile mit dem Titel;
            // Ressourcen und Markt behalten dadurch ihre festen Höhen.
            hud.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            })
            .with_children(|header| {
                header.spawn(label("RESSOURCEN", 11.0, ACCENT));
                header.spawn((label("", 10.0, ACCENT), LiveText::Weather));
            });
            hud.spawn(Node {
                display: Display::Grid,
                grid_template_columns: RepeatedGridTrack::flex(4, 1.0),
                column_gap: px(6),
                ..default()
            })
            .with_children(|grid| {
                for (kind, title, image) in [
                    (LiveText::Money, "Geld", images.money.clone()),
                    (LiveText::Energy, "Strom", images.energy.clone()),
                    (LiveText::U238, "U238", images.u238.clone()),
                    (LiveText::U235, "U235", images.u235.clone()),
                ] {
                    grid.spawn((
                        Node {
                            padding: UiRect::axes(px(5), px(2)),
                            column_gap: px(6),
                            align_items: AlignItems::Center,
                            min_width: px(0),
                            ..default()
                        },
                        BackgroundColor(TILE),
                    ))
                    .with_children(|cell| {
                        cell.spawn((
                            ImageNode::new(image),
                            super::pixel_icons::PixelIcon,
                            // Auch die Position auf ganze physische Pixel runden.
                            bevy::ui::LayoutConfig { use_rounding: true },
                            Node {
                                width: px(32),
                                height: px(32),
                                flex_shrink: 0.0,
                                ..default()
                            },
                            Pickable::IGNORE,
                        ));
                        cell.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            ..default()
                        })
                        .with_children(|value| {
                            value.spawn(label(title, 10.0, MUTED));
                            value.spawn((label("", 15.0, super::TEXT), kind));
                        });
                    });
                }
            });
            hud.spawn((label("", 11.0, ACCENT), LiveText::Mission));
        });
}
