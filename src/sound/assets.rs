//! Dateizuordnung zentral halten. Nur komprimierte Ogg-Dateien werden geladen;
//! die unveränderten Master liegen in source-assets/audio/ und werden nicht gebündelt.
use crate::game::SoundCue;
use bevy::prelude::*;

pub(super) const MUSIC_PATH: &str = "sounds/Bombdamoon.ogg";

impl SoundCue {
    pub(crate) const ALL: [Self; 11] = [
        Self::Button,
        Self::Select,
        Self::Place,
        Self::Solar,
        Self::Upgrade,
        Self::Centrifuge,
        Self::Shutdown,
        Self::Notify,
        Self::Tear,
        Self::Trade,
        Self::Impact,
    ];

    pub(crate) fn asset_path(self) -> &'static str {
        match self {
            Self::Button => "sounds/buttons.ogg",
            Self::Select => "sounds/select.ogg",
            Self::Place => "sounds/place.ogg",
            Self::Solar => "sounds/solar panel.ogg",
            Self::Upgrade => "sounds/upgrade.ogg",
            Self::Centrifuge => "sounds/centrifuge.ogg",
            Self::Shutdown => "sounds/shutdown.ogg",
            // Kurzer Hinweiston: Charge fertig oder seltenes U235 gefunden.
            Self::Notify => "sounds/sfx_sound_nagger2.ogg",
            Self::Tear => "sounds/tear.ogg",
            Self::Trade => "sounds/verkaufen.ogg",
            Self::Impact => "sounds/boom.ogg",
        }
    }
}

#[derive(Resource)]
pub(super) struct GameSounds {
    effects: Vec<(SoundCue, Handle<AudioSource>)>,
    pub music: Handle<AudioSource>,
}

impl GameSounds {
    pub fn effect(&self, cue: SoundCue) -> Handle<AudioSource> {
        self.effects
            .iter()
            .find(|(kind, _)| *kind == cue)
            .unwrap()
            .1
            .clone()
    }
}

impl FromWorld for GameSounds {
    fn from_world(world: &mut World) -> Self {
        let load = |path| {
            world
                .get_resource::<AssetServer>()
                .map(|server| server.load(path))
                .unwrap_or_default()
        };
        Self {
            effects: SoundCue::ALL
                .into_iter()
                .map(|cue| (cue, load(cue.asset_path())))
                .collect(),
            music: load(MUSIC_PATH),
        }
    }
}
