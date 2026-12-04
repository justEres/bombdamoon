//! Kontextmenü unten rechts: leerer Bauplatz -> Bauen, Gebäude -> Upgrades.
//! Nur eine geänderte Auswahl/Upgrade-Stufe baut dieses kleine Menü neu auf.
//! Kontostände und Chargenfortschritt benötigen keinen Neuaufbau.
use super::{
    ACCENT, MUTED,
    buttons::button,
    text::{LiveText, label},
    wood_panel,
};
use crate::{
    balance::*,
    game::{Building, BuildingKind, Game, GameAction},
    visual_assets::GameImages,
};
use bevy::prelude::*;

#[derive(Component)]
pub(super) struct InspectorRoot;

type MenuKey = (
    Difficulty,
    Option<usize>,
    Option<(BuildingKind, u32, u32, bool)>,
);

pub(super) fn spawn(parent: &mut ChildSpawnerCommands) {
    parent.spawn((wood_panel(), InspectorRoot)).insert(Node {
        padding: UiRect::all(px(10)),
        row_gap: px(5),
        ..super::panel_node()
    });
}

pub(super) fn refresh(
    mut commands: Commands,
    game: Res<Game>,
    images: Res<GameImages>,
    root: Single<Entity, With<InspectorRoot>>,
    mut previous: Local<Option<MenuKey>>,
) {
    let key = (
        game.difficulty,
        game.selected,
        game.selected_building()
            .map(|b| (b.kind, b.level, b.secondary_level, b.enabled)),
    );
    if previous.as_ref() == Some(&key) {
        return;
    }
    *previous = Some(key);
    commands.entity(*root).despawn_children().with_children(|menu| {
        match game.selected {
            None => {
                menu.spawn(label("BAUEN & VERBESSERN", 14.0, ACCENT));
                menu.spawn(label("Wähle links einen Bauplatz aus.", 18.0, super::TEXT));
                menu.spawn(label("Solarpanel -> Uranmine -> Zentrifuge\nStrom verkaufen finanziert weitere Gebäude.", 14.0, MUTED));
            }
            Some(index) if game.slots[index].is_none() => spawn_build_menu(menu, index, &game, &images),
            Some(index) => spawn_upgrade_menu(menu, index, &game, &images),
        }
    });
}

/// Vier kompakte Icon-Karten; der gesamte Kartenbereich ist der Kaufbutton.
fn spawn_build_menu(
    menu: &mut ChildSpawnerCommands,
    index: usize,
    game: &Game,
    images: &GameImages,
) {
    menu.spawn(label(
        format!("BAUPLATZ {} / BAUMENÜ", index + 1),
        14.,
        ACCENT,
    ));
    menu.spawn(Node {
        display: Display::Grid,
        grid_template_columns: RepeatedGridTrack::flex(2, 1.),
        column_gap: px(6),
        row_gap: px(6),
        ..default()
    })
    .with_children(|grid| {
        for kind in BuildingKind::ALL {
            grid.spawn(super::buttons::surface(GameAction::Build(kind)))
                .insert(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Start,
                    row_gap: px(2),
                    padding: UiRect::all(px(5)),
                    min_width: px(0),
                    ..super::buttons::button_node()
                })
                .with_children(|card| {
                    card.spawn(super::building_icons::row()).with_children(|r| {
                        super::building_icons::building(r, kind, images, None);
                        r.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            ..default()
                        })
                        .with_children(|details| {
                            details.spawn(label(kind.name(), 12., super::TEXT));
                            details
                                .spawn(super::building_icons::row())
                                .with_children(|price| {
                                    super::building_icons::amount(
                                        price,
                                        game.build_cost(kind).to_string(),
                                        &images.money,
                                    )
                                });
                        });
                    });
                    super::building_icons::recipe(
                        card,
                        Building::new_for(kind, game.difficulty),
                        images,
                    );
                });
        }
    });
}

fn spawn_upgrade_menu(
    menu: &mut ChildSpawnerCommands,
    index: usize,
    game: &Game,
    images: &GameImages,
) {
    let building = game.slots[index].unwrap();
    menu.spawn(super::building_icons::row())
        .with_children(|header| {
            super::building_icons::building(header, building.kind, images, Some(index));
            header.spawn(label(building.kind.name(), 14., ACCENT));
        });
    super::building_icons::recipe(menu, building, images);
    menu.spawn((label("", 11.0, MUTED), LiveText::SelectionStatus));

    let primary_name = if building.kind == BuildingKind::Centrifuge {
        "Effizienz"
    } else {
        "Produktion"
    };
    spawn_upgrade_button(
        menu,
        primary_name,
        building.level,
        building.upgrade_cost(false),
        false,
        building.batch_active,
        images,
    );
    if building.has_secondary_upgrade() {
        let name = if building.kind == BuildingKind::Centrifuge {
            "Tempo"
        } else {
            "Laufzeit"
        };
        spawn_upgrade_button(
            menu,
            name,
            building.secondary_level,
            building.upgrade_cost(true),
            true,
            building.batch_active,
            images,
        );
    }
    menu.spawn(Node {
        column_gap: px(8),
        ..default()
    })
    .with_children(|row| {
        if building.kind != BuildingKind::Solar {
            row.spawn(button(
                if building.batch_active {
                    "Läuft"
                } else if building.kind == BuildingKind::Mine && building.enabled {
                    "Stop"
                } else {
                    "Start"
                },
                GameAction::ToggleBuilding,
            ));
        }
        row.spawn(button(
            format!("Abriss (+{:.0})", building.demolition_refund()),
            GameAction::Demolish,
        ));
    });
}

fn spawn_upgrade_button(
    menu: &mut ChildSpawnerCommands,
    name: &str,
    level: u32,
    cost: Option<u64>,
    secondary: bool,
    batch_active: bool,
    images: &GameImages,
) {
    let title = if batch_active {
        format!("{name}: nach Chargenende")
    } else {
        cost.map_or_else(
            || format!("{name}: Maximum ({MAX_LEVEL})"),
            |value| format!("{name} {} → {}  |  {value}", level, level + 1),
        )
    };
    menu.spawn(button(title, GameAction::Upgrade { secondary }))
        .with_children(|b| {
            if cost.is_some() {
                b.spawn((
                    ImageNode::new(images.money.clone()),
                    Node {
                        width: px(16),
                        height: px(16),
                        margin: UiRect::left(px(4)),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
            }
        });
}
