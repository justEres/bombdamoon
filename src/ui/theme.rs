//! Warme Holzpalette: Hier lassen sich alle UI-Farben gemeinsam abstimmen.
//! Helle Oberkanten und dunkle Unterkanten geben den Flächen einen Planken-Look.
use bevy::prelude::*;

pub(super) const BACKGROUND: Color = Color::srgb(0.19, 0.12, 0.075);
pub(super) const PANEL: Color = Color::srgb(0.32, 0.205, 0.125);
pub(super) const TILE: Color = Color::srgb(0.43, 0.285, 0.17);
pub(super) const WOOD_EDGE_LIGHT: Color = Color::srgb(0.57, 0.39, 0.235);
pub(super) const WOOD_EDGE_DARK: Color = Color::srgb(0.205, 0.125, 0.065);
pub(super) const ACCENT: Color = Color::srgb(1.0, 0.80, 0.27);
pub(super) const TEXT: Color = Color::srgb(1.0, 0.95, 0.82);
pub(super) const MUTED: Color = Color::srgb(0.85, 0.75, 0.60);
pub(super) const GRASS: Color = Color::srgb(0.43, 0.54, 0.33);
pub(super) const DISABLED: Color = Color::srgb(0.255, 0.18, 0.12);
pub(super) const PRESSED: Color = Color::srgb(0.61, 0.40, 0.20);
pub(super) const CHART_BACKGROUND: Color = Color::srgb(0.16, 0.105, 0.065);
pub(super) const GAIN: Color = Color::srgb(0.60, 0.80, 0.36);
pub(super) const LOSS: Color = Color::srgb(0.92, 0.40, 0.25);
pub(super) const BUY_BUTTON: Color = Color::srgb(0.20, 0.40, 0.20);
pub(super) const SELL_BUTTON: Color = Color::srgb(0.55, 0.20, 0.16);

pub(super) fn wood_border() -> BorderColor {
    BorderColor {
        top: WOOD_EDGE_LIGHT,
        left: WOOD_EDGE_LIGHT,
        bottom: WOOD_EDGE_DARK,
        right: WOOD_EDGE_DARK,
    }
}
