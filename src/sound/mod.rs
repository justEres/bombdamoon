//! Audio-Plugin: ein durchgehender Musik-Loop und kurzlebige Effekte.
//! Beide Kanäle bleiben bei Pause, Moduswechsel und Neustart separat einstellbar.
mod assets;
mod playback;
#[cfg(test)]
mod tests;

use bevy::prelude::*;

pub(crate) const DEFAULT_SOUND_VOLUME: f32 = 0.25;
pub(crate) const DEFAULT_MUSIC_VOLUME: f32 = 0.25;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SoundChannel {
    Effects,
    Music,
}

impl SoundChannel {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Effects => "Sounds",
            Self::Music => "Musik",
        }
    }
}

#[derive(Resource)]
pub(crate) struct SoundSettings {
    /// Reglerpositionen 0–1, unabhängig vom eigentlichen Spielstand.
    pub volume: f32,
    pub music_volume: f32,
}

impl Default for SoundSettings {
    fn default() -> Self {
        Self {
            volume: DEFAULT_SOUND_VOLUME,
            music_volume: DEFAULT_MUSIC_VOLUME,
        }
    }
}

impl SoundSettings {
    pub(crate) fn level(&self, channel: SoundChannel) -> f32 {
        match channel {
            SoundChannel::Effects => self.volume,
            SoundChannel::Music => self.music_volume,
        }
    }

    pub(crate) fn set_level(&mut self, channel: SoundChannel, value: f32) {
        let value = if value.is_finite() {
            value.clamp(0.0, 1.0)
        } else {
            0.0
        };
        match channel {
            SoundChannel::Effects => self.volume = value,
            SoundChannel::Music => self.music_volume = value,
        }
    }

    /// Quadratische Kurve für feinere leise Einstellungen. 0 bedeutet echte Stille.
    pub(crate) fn channel_gain(&self, channel: SoundChannel) -> f32 {
        self.level(channel).clamp(0.0, 1.0).powi(2)
    }

    #[cfg(test)]
    pub(crate) fn gain(&self) -> f32 {
        self.channel_gain(SoundChannel::Effects)
    }
}

pub(crate) struct GameSoundPlugin;

impl Plugin for GameSoundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<assets::GameSounds>()
            .init_resource::<SoundSettings>()
            .add_systems(Startup, playback::start_music)
            .add_systems(Update, playback::pause_music)
            .add_systems(PostUpdate, (playback::play_pending, playback::sync_volume));
    }
}
