//! Ein Modul pro Bildschirmbereich. Layout-Funktionen erzeugen Entities einmal;
//! Update-Systeme ändern danach nur Texte, Farben und Diagrammpositionen.
mod building_icons;
mod building_plot;
mod buttons;
mod hud;
mod inspector;
mod layout;
mod market;
mod meadow;
mod menu;
mod pixel_icons;
#[cfg(test)]
mod tests;
pub(crate) mod text;
mod theme;

use crate::game::Game;
use bevy::prelude::*;

use theme::*;

pub struct GameUiPlugin;

/// Die Browser-Fluganimation nutzt dieselbe Kamera wie die restliche UI.
#[derive(Component)]
pub(crate) struct GameUiCamera;

impl Plugin for GameUiPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<crate::effects::MoonEffectsPlugin>() {
            app.add_plugins(crate::effects::MoonEffectsPlugin);
        }
        app.init_resource::<crate::visual_assets::GameImages>();
        app.init_resource::<crate::sound::SoundSettings>();
        text::install_font(app);
        app.insert_resource(ClearColor(BACKGROUND))
            .add_systems(Startup, layout::setup)
            .add_systems(PostStartup, menu::setup)
            .add_systems(
                PostUpdate,
                pixel_icons::resize
                    .after(bevy::ui::UiSystems::Propagate)
                    .before(bevy::ui::UiSystems::Layout),
            )
            .add_systems(
                Update,
                (
                    menu::handle_escape,
                    menu::refresh.after(crate::effects::MoonEffectsSet),
                    menu::refresh_slider_values,
                )
                    .chain(),
            )
            .add_systems(
                Update,
                // Erst das Menü ersetzen und Commands anwenden; danach dürfen
                // Text-/Button-Systeme nur noch die neuen Entities sehen.
                (
                    inspector::refresh,
                    market::refresh_slider,
                    text::refresh,
                    meadow::refresh,
                    building_icons::animate,
                    building_plot::refresh,
                    market::refresh_chart,
                    buttons::update_appearance,
                )
                    .chain(),
            );
    }
}

/// Gemeinsamer Panel-Stil; der Inhalt bleibt in der Funktion des jeweiligen Bereichs.
fn panel_node() -> Node {
    Node {
        min_width: px(0),
        min_height: px(0),
        padding: UiRect::all(px(14)),
        flex_direction: FlexDirection::Column,
        row_gap: px(8),
        border: UiRect::all(px(3)),
        border_radius: BorderRadius::all(px(5)),
        ..default()
    }
}

/// Alle Holzflächen nutzen dieselbe Lichtkante, statt einzelne Farben zu kopieren.
fn wood_panel() -> impl Bundle {
    (panel_node(), BackgroundColor(PANEL), wood_border())
}

fn slot_label(game: &Game, index: usize) -> String {
    match game.slots[index] {
        None => String::new(),
        Some(building) => {
            use crate::game::BuildingKind;
            let status = if building.batch_active {
                format!(
                    "Noch {:.1}s",
                    (building.cycle_seconds() - building.progress).max(0.0)
                )
            } else {
                match building.kind {
                    BuildingKind::Solar => "Produziert".into(),
                    BuildingKind::Mine if building.enabled => "Betrieb an".into(),
                    BuildingKind::Mine => "Gestoppt".into(),
                    _ => "Startbereit".into(),
                }
            };
            let upgrades = match building.kind {
                BuildingKind::Centrifuge => format!(
                    "Effizienz {}\nTempo {}",
                    building.level, building.secondary_level
                ),
                BuildingKind::Reactor => format!(
                    "Produktion {}\nLaufzeit {}",
                    building.level, building.secondary_level
                ),
                _ => format!("Stufe {}", building.level),
            };
            if building.kind == BuildingKind::Solar {
                format!("{}\n{}", upgrades, status)
            } else if building.has_secondary_upgrade() {
                upgrades
            } else {
                format!("{}\n{}", upgrades, status)
            }
        }
    }
}
