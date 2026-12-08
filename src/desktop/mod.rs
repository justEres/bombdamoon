//! Echte transparente Desktop-Fenster, angelehnt an ~/coding/window-test.
//! Linux: XWayland erlaubt absolute Fensterpositionen; natives Wayland nicht.
#[cfg(target_os = "windows")]
mod icon;
mod motion;
mod pointer;
#[cfg(test)]
mod tests;
mod windows;

use crate::game::Game;
use bevy::prelude::*;

pub struct DesktopPlugin;

impl Plugin for DesktopPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<crate::effects::MoonEffectsPlugin>() {
            app.add_plugins(crate::effects::MoonEffectsPlugin);
        }
        let native_pointer = app.is_plugin_added::<bevy::winit::WinitPlugin>();
        app.insert_resource(pointer::DesktopPointer {
            enabled: native_pointer,
            ..default()
        })
        .init_resource::<crate::visual_assets::GameImages>()
        .init_resource::<motion::DesktopMotion>()
        .add_systems(
            Update,
            (
                windows::spawn_sky,
                windows::sync_rocket,
                windows::promote_windows,
                pointer::sample,
                motion::drag_windows,
                motion::move_windows,
                windows::refresh_sky,
                motion::rotate_rocket,
                refresh_labels,
            )
                .chain()
                .before(crate::effects::MoonEffectsSet),
        );
        #[cfg(target_os = "windows")]
        app.add_systems(Update, icon::set_icon);
        #[cfg(target_os = "linux")]
        app.add_systems(
            Update,
            pointer::sync_input_shape.after(windows::refresh_sky),
        );
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Companion {
    Sky,
    Rocket,
    Cloud,
}

#[derive(Component)]
struct CompanionLabel;

fn refresh_labels(game: Res<Game>, mut labels: Query<&mut Text, With<CompanionLabel>>) {
    let value = if game.mission.moon_health <= 0. {
        "MOND\nZERSPRENGT!".into()
    } else {
        format!(
            "MOND\n{:.0} / {:.0} HP",
            game.mission.moon_health,
            crate::balance::MOON_MAX_HEALTH
        )
    };
    for mut text in &mut labels {
        if text.0 != value {
            text.0.clone_from(&value);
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
