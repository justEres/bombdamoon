//! Lebensdauer und Mischpult: Musik einmal starten, Effekte nach Ende entfernen.
use super::{SoundChannel, SoundSettings, assets::GameSounds};
use crate::app_state::AppState;
use crate::game::Game;
use bevy::{audio::Volume, prelude::*};

const MAX_SIMULTANEOUS_SOUNDS: usize = 24;

#[derive(Component)]
pub(super) struct BackgroundMusic;
#[derive(Component)]
pub(super) struct GameSound;
#[derive(Component)]
pub(super) struct AudioChannel(pub SoundChannel);

/// Pause hält den Decoder an derselben Stelle an. Einstellungen auch für noch
/// ladende Player setzen, damit spät geladene Musik nicht kurz hörbar startet.
pub(super) fn pause_music(
    state: Option<Res<State<AppState>>>,
    mut music: Query<(&mut PlaybackSettings, Option<&AudioSink>), With<BackgroundMusic>>,
) {
    let paused = state.is_some_and(|state| *state.get() == AppState::Paused);
    for (mut playback, sink) in &mut music {
        if playback.paused != paused {
            playback.paused = paused;
        }
        if let Some(sink) = sink {
            if paused && !sink.is_paused() {
                sink.pause();
            }
            if !paused && sink.is_paused() {
                sink.play();
            }
        }
    }
}

pub(super) fn start_music(
    mut commands: Commands,
    sounds: Res<GameSounds>,
    settings: Res<SoundSettings>,
) {
    // Startup läuft genau einmal. Neue Fabriken/Moduswechsel erzeugen keinen
    // zweiten Player und setzen den laufenden Song nicht auf den Anfang zurück.
    commands.spawn((
        BackgroundMusic,
        AudioChannel(SoundChannel::Music),
        AudioPlayer::new(sounds.music.clone()),
        PlaybackSettings::LOOP
            .with_volume(Volume::Linear(settings.channel_gain(SoundChannel::Music))),
    ));
}

pub(super) fn play_pending(
    mut commands: Commands,
    mut game: ResMut<Game>,
    sounds: Res<GameSounds>,
    settings: Res<SoundSettings>,
    playing: Query<Entity, With<GameSound>>,
) {
    if game.pending_sounds.is_empty() {
        return;
    }
    let mut free = MAX_SIMULTANEOUS_SOUNDS.saturating_sub(playing.iter().count());
    for cue in game.pending_sounds.drain(..) {
        // Auch ohne freies Audiogerät keine unbegrenzte Warteschlange aufbauen.
        if free == 0 {
            continue;
        }
        free -= 1;
        commands.spawn((
            GameSound,
            AudioChannel(SoundChannel::Effects),
            AudioPlayer::new(sounds.effect(cue)),
            PlaybackSettings::DESPAWN
                .with_volume(Volume::Linear(settings.channel_gain(SoundChannel::Effects))),
        ));
    }
}

/// GlobalVolume wirkt nur beim Start. Laufende Musik/Explosionen deshalb direkt
/// am jeweiligen Sink ändern; stummgeschaltete Musik läuft mit 0 weiter.
pub(super) fn sync_volume(
    settings: Res<SoundSettings>,
    mut sinks: Query<(&AudioChannel, &mut AudioSink)>,
) {
    for (channel, mut sink) in &mut sinks {
        if settings.is_changed() || sink.is_added() {
            sink.set_volume(Volume::Linear(settings.channel_gain(channel.0)));
        }
    }
}
