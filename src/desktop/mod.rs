//! Echte transparente Desktop-Fenster, angelehnt an ~/coding/window-test.
//! Linux: XWayland erlaubt absolute Fensterpositionen; natives Wayland nicht.
mod motion;
#[cfg(test)]
mod tests;
mod windows;

use crate::{app_state::AppState, game::Game};
use bevy::prelude::*;

pub struct DesktopPlugin;

impl Plugin for DesktopPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<crate::effects::MoonEffectsPlugin>() {
            app.add_plugins(crate::effects::MoonEffectsPlugin);
        }
        app.init_resource::<crate::visual_assets::GameImages>()
            .init_resource::<motion::DesktopMotion>()
            .add_systems(
                Update,
                (
                    windows::spawn_moon,
                    windows::sync_rocket,
                    windows::promote_windows,
                    motion::drag_windows,
                    motion::move_windows,
                    motion::rotate_rocket,
                    refresh_labels,
                )
                    .chain(),
            );
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Companion {
    Moon,
    Rocket,
}

#[derive(Component)]
struct CompanionLabel(Companion);

fn refresh_labels(
    game: Res<Game>,
    state: Res<State<AppState>>,
    mut labels: Query<(&CompanionLabel, &mut Text)>,
) {
    for (kind, mut text) in &mut labels {
        let value = match kind.0 {
            Companion::Moon => {
                if game.mission.moon_health <= 0.0 {
                    "MOND\nZERSPRENGT!".into()
                } else {
                    format!(
                        "MOND\n{:.0} / {:.0} HP",
                        game.mission.moon_health,
                        crate::balance::MOON_MAX_HEALTH
                    )
                }
            }
            Companion::Rocket => {
                if game.mission.flight_remaining > 0.0 {
                    format!("RAKETE\nIm Flug\n{:.1}s", game.mission.flight_remaining)
                } else if *state.get() == AppState::Won {
                    "ZIEL\nZERSTÖRT".into()
                } else {
                    format!("RAKETE\n{} U235\nBereit", game.mission.cargo)
                }
            }
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}

/// Unbedingt VOR App::new aufrufen: Dann gibt es noch keine Bevy-Workerthreads,
/// die parallel auf die Prozessumgebung zugreifen könnten.
pub fn configure_platform() {
    #[cfg(target_os = "windows")]
    {
        // WGPU 30: HWND-Swapchains unterstützen nur Opaque. DirectComposition
        // (Visual) + DX12 umgeht zusätzlich die Windows/Vulkan-Treiberprobleme.
        // Quelle: https://github.com/bevyengine/bevy/issues/25366
        // SAFETY: Aufruf ausschließlich vor App::new und allen Bevy-Workerthreads.
        unsafe {
            std::env::set_var("WGPU_BACKEND", "dx12");
            std::env::set_var("WGPU_DX12_PRESENTATION_SYSTEM", "visual");
        }
    }
    #[cfg(target_os = "linux")]
    {
        let wayland = ["WAYLAND_DISPLAY", "WAYLAND_SOCKET"]
            .iter()
            .any(|name| std::env::var(name).is_ok_and(|value| !value.is_empty()));
        let xwayland = std::env::var("DISPLAY").is_ok_and(|value| !value.is_empty());
        let native = std::env::var_os("BOMBDA_NATIVE_WAYLAND").is_some_and(|v| v == "1");
        if wayland && xwayland && !native {
            // SAFETY: Nur einmal vor dem Start aller Bevy-/Winit-Threads.
            unsafe {
                std::env::remove_var("WAYLAND_DISPLAY");
                std::env::remove_var("WAYLAND_SOCKET");
            }
            eprintln!("Bomb da moon: XWayland für bewegte Desktop-Fenster aktiviert.");
        } else if wayland {
            eprintln!(
                "Bomb da moon: Natives Wayland kann Fenster nicht frei positionieren. Für bewegte Fenster X11/XWayland verwenden."
            );
        }
    }
}
