//! Gebäude-Sprites und ihre Idle-/Betriebsanimation.
//! Ressourcen bleiben dagegen die eingebetteten 16-Pixel-Icons.
use super::{TEXT, text::label};
use crate::{
    balance::*,
    game::{Building, BuildingKind},
    visual_assets::GameImages,
};
use bevy::prelude::*;

/// Bauvorschauen zeigen immer den Idle-Frame; konkrete Gebäude erhalten ihren Slot.
pub(super) fn building(
    parent: &mut ChildSpawnerCommands,
    kind: BuildingKind,
    images: &GameImages,
    slot: Option<usize>,
) {
    parent.spawn((
        sprite(slot, Some(kind)),
        ImageNode {
            rect: Some(frame_rect(0)),
            ..ImageNode::new(images.building(kind))
        },
        Node {
            width: px(32),
            height: px(32),
            flex_shrink: 0.,
            ..default()
        },
        Pickable::IGNORE,
    ));
}

/// Nur der Bildausschnitt wechselt. Keine neuen Entities oder Asset-Ladevorgänge
/// pro Animationsframe. Der Slot bindet das Bild an das wirkliche Gebäude.
#[derive(Component)]
pub(super) struct BuildingSprite {
    slot: Option<usize>,
    kind: Option<BuildingKind>,
    elapsed: f32,
    active: bool,
    generation: u32,
}

pub(super) fn sprite(slot: Option<usize>, kind: Option<BuildingKind>) -> BuildingSprite {
    BuildingSprite {
        slot,
        kind,
        elapsed: 0.,
        active: false,
        generation: 0,
    }
}

/// Nur die passende Art im Wiesen-Bildstapel anzeigen; Menübilder brauchen
/// diesen Filter nicht, weil ihr Platz nicht während der Lebenszeit wechselt.
#[derive(Component)]
pub(super) struct OnlyKind(pub BuildingKind);

const BUILDING_FPS: f32 = 6.0;
fn frame_rect(frame: usize) -> Rect {
    Rect::new(frame as f32 * 128., 0., (frame + 1) as f32 * 128., 128.)
}

fn frame(elapsed: f32, active: bool) -> usize {
    if active {
        1 + (elapsed * BUILDING_FPS) as usize % 3
    } else {
        0
    }
}

/// Solar läuft stets: Frame 1 (Index 0) bleibt ausschließlich die Vorschau.
/// Die Endpunkte werden beim Richtungswechsel nicht doppelt gezeigt.
fn solar_frame(elapsed: f32) -> usize {
    [1, 2, 3, 2][(elapsed * BUILDING_FPS) as usize % 4]
}

pub(super) fn animate(
    game: Res<crate::game::Game>,
    images: Res<GameImages>,
    time: Res<Time>,
    state: Res<State<crate::app_state::AppState>>,
    mut sprites: Query<(
        &mut BuildingSprite,
        &mut ImageNode,
        &mut Node,
        Option<&OnlyKind>,
    )>,
) {
    for (mut sprite, mut image, mut node, only) in &mut sprites {
        let building = sprite.slot.and_then(|slot| game.slots[slot]);
        let kind = if sprite.slot.is_some() {
            building.map(|b| b.kind)
        } else {
            sprite.kind
        };
        let handle = kind
            .filter(|kind| only.is_none_or(|only| only.0 == *kind))
            .map(|kind| images.building(kind));
        let display = if handle.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        let Some(handle) = handle else {
            continue;
        };
        let active = building.is_some_and(|b| match b.kind {
            BuildingKind::Mine => b.enabled,
            BuildingKind::Centrifuge | BuildingKind::Reactor => b.batch_active,
            BuildingKind::Solar => true,
        });
        if sprite.kind != kind || sprite.generation != game.generation || !active {
            sprite.elapsed = 0.;
        } else if active && sprite.active && *state.get() == crate::app_state::AppState::Playing {
            sprite.elapsed += time.delta_secs();
        }
        sprite.kind = kind;
        sprite.generation = game.generation;
        sprite.active = active;
        let index = if active && kind == Some(BuildingKind::Solar) {
            solar_frame(sprite.elapsed)
        } else {
            frame(sprite.elapsed, active)
        };
        let rect = Some(frame_rect(index));
        if image.image != handle {
            image.image = handle;
        }
        if image.rect != rect {
            image.rect = rect;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn solar_moves_back_and_forth_without_showing_the_menu_frame() {
        let actual: Vec<_> = (0..12)
            .map(|i| solar_frame(i as f32 / BUILDING_FPS))
            .collect();
        assert_eq!(actual, [1, 2, 3, 2, 1, 2, 3, 2, 1, 2, 3, 2]);
    }

    #[test]
    fn idle_is_first_frame_and_running_cycles_only_the_other_three() {
        for i in 0..60 {
            assert_eq!(frame(i as f32 / BUILDING_FPS, false), 0);
            let index = frame(i as f32 / BUILDING_FPS, true);
            assert_eq!(index, 1 + i % 3);
            assert!(frame_rect(index).max.x <= 512.);
        }
    }
}

/// Native Auflösung: die kleinen Rezept-Icons werden nicht auf krumme Größen skaliert.
pub(super) fn amount(
    parent: &mut ChildSpawnerCommands,
    value: impl Into<String>,
    image: &Handle<Image>,
) {
    parent.spawn(label(value, 12.0, TEXT));
    parent.spawn((
        ImageNode::new(image.clone()),
        Node {
            width: px(16),
            height: px(16),
            flex_shrink: 0.0,
            ..default()
        },
        Pickable::IGNORE,
    ));
}

pub(super) fn row() -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: px(3),
        flex_wrap: FlexWrap::Wrap,
        ..default()
    }
}

/// Gleiche Rezeptdarstellung für Bauvorschau und Upgrade-Menü; Zahlen stammen
/// direkt aus den Simulationskonstanten und der tatsächlich gewählten Stufe.
pub(super) fn recipe(parent: &mut ChildSpawnerCommands, b: Building, images: &GameImages) {
    let level = u64::from(b.level);
    parent.spawn(row()).with_children(|r| match b.kind {
        BuildingKind::Solar => {
            // Das Rezept bleibt bestehen; nur der Betrag folgt Tag/Nacht/Wolke.
            r.spawn((
                label("", 12., TEXT),
                super::text::LiveText::SolarOutput(b.level),
            ));
            r.spawn((
                ImageNode::new(images.energy.clone()),
                Node {
                    width: px(16),
                    height: px(16),
                    flex_shrink: 0.,
                    ..default()
                },
                Pickable::IGNORE,
            ));
            r.spawn(label("/s", 12., TEXT));
            r.spawn((
                label("", 11., super::MUTED),
                super::text::LiveText::SolarEfficiency,
            ));
        }
        BuildingKind::Mine => {
            amount(r, b.mine_energy_per_second().to_string(), &images.energy);
            r.spawn(label("→", 12., TEXT));
            amount(r, (MINE_U238_PER_SECOND * level).to_string(), &images.u238);
            r.spawn(label("/s", 12., TEXT));
        }
        BuildingKind::Centrifuge => {
            amount(r, CENTRIFUGE_ENERGY_COST.to_string(), &images.energy);
            r.spawn(label("+", 12., TEXT));
            amount(r, CENTRIFUGE_U238_COST.to_string(), &images.u238);
        }
        BuildingKind::Reactor => {
            amount(r, REACTOR_U238_COST.to_string(), &images.u238);
            r.spawn(label("+", 12., TEXT));
            amount(r, REACTOR_U235_COST.to_string(), &images.u235);
        }
    });
    if matches!(b.kind, BuildingKind::Centrifuge | BuildingKind::Reactor) {
        parent.spawn(row()).with_children(|r| {
            r.spawn(label("→", 12., TEXT));
            if b.kind == BuildingKind::Centrifuge {
                amount(
                    r,
                    (CENTRIFUGE_U235_OUTPUT * level).to_string(),
                    &images.u235,
                );
                r.spawn(label(format!("in {:.1}s", b.cycle_seconds()), 12., TEXT));
            } else {
                amount(
                    r,
                    (REACTOR_ENERGY_PER_SECOND * level).to_string(),
                    &images.energy,
                );
                r.spawn(label(format!("/s · {:.1}s", b.cycle_seconds()), 12., TEXT));
            }
        });
    }
    if b.kind == BuildingKind::Mine {
        parent.spawn(row()).with_children(|r| {
            amount(r, format!("{:.3}%", MINE_RARE_CHANCE * 100.), &images.u235);
            r.spawn(label("/s", 11., super::MUTED));
        });
    }
}

#[cfg(test)]
mod integration_tests {
    use super::*;
    use crate::{
        app_state::{AppState, AppStatePlugin},
        game::{Game, GameplayPlugin},
    };
    use bevy::{ecs::system::RunSystemOnce, state::app::StatesPlugin};

    #[test]
    fn real_building_state_controls_animation_and_pause_preserves_frame() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            StatesPlugin,
            AppStatePlugin,
            GameplayPlugin,
            crate::ui::GameUiPlugin,
        ));
        app.update();
        for (index, kind) in [
            BuildingKind::Mine,
            BuildingKind::Centrifuge,
            BuildingKind::Reactor,
            BuildingKind::Solar,
        ]
        .into_iter()
        .enumerate()
        {
            app.world_mut().resource_mut::<Game>().slots[index] = Some(Building::new(kind));
        }
        app.world_mut().run_system_once(animate).unwrap();
        let frames = |app: &mut App| {
            let mut query = app
                .world_mut()
                .query::<(&BuildingSprite, &ImageNode, &Node)>();
            query
                .iter(app.world())
                .filter(|(s, _, n)| s.slot.is_some_and(|i| i < 4) && n.display != Display::None)
                .map(|(_, i, _)| i.rect.unwrap().min.x as u32)
                .collect::<Vec<_>>()
        };
        assert_eq!(frames(&mut app), vec![0, 0, 0, 128]);
        {
            let mut game = app.world_mut().resource_mut::<Game>();
            for b in game.slots.iter_mut().take(3).flatten() {
                b.enabled = true;
                b.batch_active = b.kind != BuildingKind::Mine;
            }
        }
        app.world_mut().run_system_once(animate).unwrap();
        assert_eq!(frames(&mut app), vec![128, 128, 128, 128]);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(0.2));
        app.world_mut().run_system_once(animate).unwrap();
        assert_eq!(frames(&mut app), vec![256, 256, 256, 256]);
        app.insert_state(AppState::Paused);
        app.world_mut().run_system_once(animate).unwrap();
        assert_eq!(frames(&mut app), vec![256, 256, 256, 256]);
        {
            let mut game = app.world_mut().resource_mut::<Game>();
            for b in game.slots.iter_mut().take(3).flatten() {
                b.enabled = false;
            }
        }
        // Automatik AUS stoppt nur den nächsten Start. Die bereits bezahlte
        // Zentrifugen-/Reaktorcharge bleibt sichtbar aktiv; die Mine stoppt sofort.
        app.world_mut().run_system_once(animate).unwrap();
        assert_eq!(frames(&mut app), vec![0, 256, 256, 256]);
        {
            let mut game = app.world_mut().resource_mut::<Game>();
            for b in game.slots.iter_mut().take(3).flatten() {
                b.batch_active = false;
            }
        }
        app.world_mut().run_system_once(animate).unwrap();
        assert_eq!(frames(&mut app), vec![0, 0, 0, 256]);
    }
}
