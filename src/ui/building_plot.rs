//! Bildstapel der Wiese: Sockel zuerst, danach das Gebäude. Alle Spritesheets
//! verwenden 128×128-Frames. Maße und Versätze stehen bewusst zentral hier.
use super::building_icons;
use crate::{
    game::{BuildingKind, Game},
    visual_assets::GameImages,
};
use bevy::prelude::*;

const FRAME_SIZE: f32 = 128.0;
// Native 128×128: der Sockel ersetzt die gesamte alte Kachel.
const PLOT_SIZE: f32 = 128.0;

#[derive(Component)]
pub(super) struct Socket(usize);

/// Frame 0 enthält das Plus, Frames 1–5 die Produktions-/Effizienzstufe.
/// Tempo/Laufzeit verändern den Sockel nicht und stehen zusätzlich als Text da.
fn socket_rect(level: u32) -> Rect {
    let level = level.min(crate::balance::MAX_LEVEL) as f32;
    Rect::new(
        level * FRAME_SIZE,
        0.,
        (level + 1.) * FRAME_SIZE,
        FRAME_SIZE,
    )
}

/// Die vordere Standkante liegt damit für alle Gebäude auf Quellpixel Y=100,
/// mit Abstand zum vorderen Sockelrand (Y=112). Das Asset selbst bleibt unverändert.
fn building_offset(kind: BuildingKind) -> f32 {
    (match kind {
        BuildingKind::Mine => -20.,
        BuildingKind::Centrifuge => -4.,
        BuildingKind::Reactor => -16.,
        BuildingKind::Solar => 10.,
    }) * PLOT_SIZE
        / FRAME_SIZE
}

pub(super) fn spawn(parent: &mut ChildSpawnerCommands, index: usize, images: &GameImages) {
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(0),
                width: px(PLOT_SIZE),
                height: px(PLOT_SIZE),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|stack| {
            stack.spawn((
                Socket(index),
                ImageNode {
                    rect: Some(socket_rect(0)),
                    ..ImageNode::new(images.socket.clone())
                },
                Node {
                    position_type: PositionType::Absolute,
                    width: px(PLOT_SIZE),
                    height: px(PLOT_SIZE),
                    ..default()
                },
                ZIndex(0),
                Pickable::IGNORE,
            ));
            // Je ein Bild pro Art erlaubt feste, verständliche Versätze und erhält
            // die vorhandene Animation. Sichtbar ist immer nur das belegte Gebäude.
            for kind in BuildingKind::ALL {
                stack.spawn((
                    building_icons::sprite(Some(index), Some(kind)),
                    ImageNode::default(),
                    Node {
                        display: Display::None,
                        position_type: PositionType::Absolute,
                        left: px(0),
                        top: px(building_offset(kind)),
                        width: px(PLOT_SIZE),
                        height: px(PLOT_SIZE),
                        ..default()
                    },
                    building_icons::OnlyKind(kind),
                    ZIndex(1),
                    Pickable::IGNORE,
                ));
            }
        });
}

pub(super) fn refresh(game: Res<Game>, mut sockets: Query<(&Socket, &mut ImageNode)>) {
    if !game.is_changed() {
        return;
    }
    for (slot, mut image) in &mut sockets {
        let rect = Some(socket_rect(game.slots[slot.0].map_or(0, |b| b.level)));
        if image.rect != rect {
            image.rect = rect;
        }
        // Auswahl markiert nur das Sockelbild, nie ein Rechteck auf der Wiese.
        let tint = if game.selected == Some(slot.0) {
            Color::srgb(1.0, 0.86, 0.58)
        } else {
            Color::WHITE
        };
        if image.color != tint {
            image.color = tint;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn socket_frames_cover_empty_and_all_five_levels() {
        for level in 0..=5 {
            let rect = socket_rect(level);
            assert_eq!(rect.min.x, level as f32 * 128.);
            assert_eq!(rect.width(), 128.);
            assert!(rect.max.x <= 768.);
        }
    }
    #[test]
    fn socket_tracks_primary_level_and_returns_to_plus_after_demolition() {
        use crate::{
            app_state::AppStatePlugin,
            game::{Building, GameplayPlugin},
        };
        use bevy::{ecs::system::RunSystemOnce, state::app::StatesPlugin};
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            StatesPlugin,
            AppStatePlugin,
            GameplayPlugin,
            crate::ui::GameUiPlugin,
        ));
        app.update();
        let mut query = app.world_mut().query::<(Entity, &Socket)>();
        let entity = query
            .iter(app.world())
            .find_map(|(id, s)| (s.0 == 0).then_some(id))
            .unwrap();
        assert_eq!(
            app.world().get::<ImageNode>(entity).unwrap().rect,
            Some(socket_rect(0))
        );
        for kind in BuildingKind::ALL {
            for level in 1..=5 {
                let mut building = Building::new(kind);
                building.level = level;
                building.secondary_level = 5;
                app.world_mut().resource_mut::<Game>().slots[0] = Some(building);
                app.world_mut().run_system_once(refresh).unwrap();
                assert_eq!(
                    app.world().get::<ImageNode>(entity).unwrap().rect,
                    Some(socket_rect(level))
                );
            }
        }
        app.world_mut().resource_mut::<Game>().slots[0] = None;
        app.world_mut().run_system_once(refresh).unwrap();
        assert_eq!(
            app.world().get::<ImageNode>(entity).unwrap().rect,
            Some(socket_rect(0))
        );
    }
}
