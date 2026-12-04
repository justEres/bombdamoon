use bevy::prelude::*;

/// Playing simuliert die Fabrik; MainMenu/Paused stoppen Produktion, Kurs und Flug.
/// Won hält den Endstand fest, bis der Spieler einen Neustart auslöst.
#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppState {
    MainMenu,
    #[default]
    Playing,
    Paused,
    Won,
}

pub struct AppStatePlugin;

impl Plugin for AppStatePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>();
    }
}
