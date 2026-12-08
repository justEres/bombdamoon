// Windows-Releases starten ohne zusätzliche Konsole; Debug-Builds behalten Logs.
#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod app_state;
mod balance;
#[cfg(any(target_arch = "wasm32", test))]
mod browser;
mod bundled_assets;
#[cfg(not(target_arch = "wasm32"))]
mod desktop;
mod effects;
mod game;
mod leaderboard;
mod sound;
mod ui;
mod visual_assets;

use app_state::AppStatePlugin;
use bevy::{
    prelude::*,
    window::{EnabledButtons, ExitCondition, PresentMode},
    winit::{UpdateMode, WinitSettings},
};
use bundled_assets::BundledAssetsPlugin;
use game::GameplayPlugin;
use ui::GameUiPlugin;

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    run_game();
}

// Die WASM-Initialisierung lädt nur das Modul. Der HTML-Startbutton ruft danach
// synchron start_game() auf, damit Browser den AudioContext erlauben.
#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn start_game() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static STARTED: AtomicBool = AtomicBool::new(false);
    if !STARTED.swap(true, Ordering::Relaxed) {
        run_game();
    }
}

fn run_game() {
    #[cfg(not(target_arch = "wasm32"))]
    desktop::configure_platform();
    // Gleichmäßiger 60-Hz-Heartbeat auch ohne Fokus. UI/Eingaben laufen in Update,
    // Produktionsregeln separat mit 10 Hz in FixedUpdate.
    #[cfg(not(target_arch = "wasm32"))]
    let mode = UpdateMode::reactive_low_power(std::time::Duration::from_secs_f64(1.0 / 60.0));
    // Im Browser taktet requestAnimationFrame die Darstellung.
    #[cfg(target_arch = "wasm32")]
    let mode = UpdateMode::Continuous;
    let mut app = App::new();
    app
        // Muss vor DefaultPlugins stehen: Auch normale asset_server.load("...")
        // Aufrufe lesen aus der Executable, nicht aus einem externen assets-Ordner.
        .add_plugins(BundledAssetsPlugin)
        .insert_resource(WinitSettings {
            focused_mode: mode,
            unfocused_mode: mode,
        })
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Bomb da moon".into(),
                #[cfg(not(target_arch = "wasm32"))]
                resolution: (1000, 750).into(),
                #[cfg(target_arch = "wasm32")]
                resolution: (1000, 834).into(),
                resizable: false,
                // Verdeckte FIFO-Swapchains bremsten unter XWayland die gesamte
                // App auf 1 FPS. Alle Fenster präsentieren deshalb ohne VSync-Wait.
                #[cfg(not(target_arch = "wasm32"))]
                present_mode: PresentMode::AutoNoVsync,
                #[cfg(target_arch = "wasm32")]
                present_mode: PresentMode::AutoVsync,
                enabled_buttons: EnabledButtons {
                    maximize: false,
                    ..default()
                },
                #[cfg(target_arch = "wasm32")]
                canvas: Some("#bombdamoon".into()),
                ..default()
            }),
            exit_condition: ExitCondition::OnPrimaryClosed,
            ..default()
        }))
        .add_plugins((
            AppStatePlugin,
            GameplayPlugin,
            sound::GameSoundPlugin,
            GameUiPlugin,
            leaderboard::LeaderboardPlugin,
        ))
        .insert_state(app_state::AppState::MainMenu)
        .insert_resource(game::Game::new(
            balance::Difficulty::Normal,
            game::Game::fresh_seed(),
        ));
    #[cfg(not(target_arch = "wasm32"))]
    app.add_plugins(desktop::DesktopPlugin);
    #[cfg(target_arch = "wasm32")]
    app.add_plugins(browser::BrowserFlightPlugin);
    app.run();
}
