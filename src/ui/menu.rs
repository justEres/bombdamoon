//! Start- und Pausenmenü über dem Spiel. Ein gemeinsames Panel, dieselben
//! Lautstärkeeinstellungen für Desktop/Browser und keine Neuerstellung pro Frame.
use super::{ACCENT, GameUiCamera, MUTED, TEXT, TILE, buttons::button, text::label};
use crate::{
    app_state::AppState,
    balance::Difficulty,
    effects::MoonSettings,
    game::{Game, GameAction},
    sound::{SoundChannel, SoundSettings},
};
use bevy::{
    prelude::*,
    ui_widgets::{
        Slider, SliderRange, SliderStep, SliderThumb, SliderValue, TrackClick, ValueChange, observe,
    },
};

#[derive(Component)]
pub(super) enum MenuPart {
    Layer,
    SettingsContent,
    ResultContent,
    VolumeThumb(SoundChannel),
    MoonThumb,
    DifficultyChoices,
    ConfigureButton,
}

#[derive(Component)]
pub(super) enum MenuText {
    Title,
    Resume,
    Volume(SoundChannel),
    MoonSize,
    EndTime,
    EndDifficulty,
    Difficulty,
}

#[derive(Component)]
pub(super) struct VolumeSlider(pub SoundChannel);

#[derive(Component)]
pub(super) struct MoonSizeSlider;

pub(super) fn setup(
    mut commands: Commands,
    camera: Single<Entity, With<GameUiCamera>>,
    settings: Res<SoundSettings>,
    moon: Res<MoonSettings>,
) {
    commands
        .spawn((
            MenuPart::Layer,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
            UiTargetCamera(*camera),
            GlobalZIndex(2000),
            BackgroundColor(Color::srgba(0.06, 0.04, 0.025, 0.85)),
        ))
        .with_children(|overlay| {
            overlay
                .spawn(super::wood_panel())
                .insert(Node {
                    width: px(380),
                    padding: UiRect::all(px(24)),
                    row_gap: px(10),
                    ..super::panel_node()
                })
                .with_children(|panel| {
                    panel
                        .spawn((
                            MenuPart::SettingsContent,
                            Node {
                                flex_direction: FlexDirection::Column,
                                row_gap: px(10),
                                width: percent(100),
                                ..default()
                            },
                        ))
                        .with_children(|panel| {
                            spawn_header(panel);
                            spawn_difficulty(panel);
                            spawn_volume_control(panel, SoundChannel::Effects, settings.volume);
                            spawn_volume_control(panel, SoundChannel::Music, settings.music_volume);
                            spawn_moon_control(panel, moon.scale());
                            spawn_actions(panel);
                        });
                    spawn_results(panel);
                });
        });
}

fn spawn_results(panel: &mut ChildSpawnerCommands) {
    panel
        .spawn((
            MenuPart::ResultContent,
            Node {
                display: Display::None,
                flex_direction: FlexDirection::Column,
                row_gap: px(16),
                width: percent(100),
                ..default()
            },
        ))
        .with_children(|result| {
            result.spawn(label("MOND GESPRENGT!", 26.0, ACCENT));
            result.spawn(label("Fabrikauftrag abgeschlossen.", 14.0, MUTED));
            result.spawn((label("", 20.0, TEXT), MenuText::EndTime));
            result.spawn((label("", 18.0, TEXT), MenuText::EndDifficulty));
            result.spawn(button(
                "Bestenliste / Namen eintragen",
                GameAction::OpenLeaderboard,
            ));
            result.spawn(button("Neue Partie einrichten", GameAction::ConfigureRun));
        });
}

fn spawn_header(panel: &mut ChildSpawnerCommands) {
    panel.spawn((label("", 26.0, ACCENT), MenuText::Title));
    panel.spawn(label(
        if cfg!(target_arch="wasm32") {
            "Tagsüber Solarstrom, nachts handeln.\nRaketen treffen automatisch: nachts Mond, tags Wolke."
        } else {
            "Tagsüber Solarstrom, nachts handeln.\nRaketen folgen der Maus: nachts Mond, tags Wolke."
        },
        14.0,
        MUTED,
    ));
}

fn spawn_actions(panel: &mut ChildSpawnerCommands) {
    panel.spawn(button("Sound testen", GameAction::PlayTestSound));
    panel
        .spawn(button("", GameAction::TogglePause))
        .with_child((label("", 17.0, TEXT), MenuText::Resume));
    panel
        .spawn(button("Neue Partie einrichten", GameAction::ConfigureRun))
        .insert(MenuPart::ConfigureButton);
    panel.spawn(label(
        "Esc öffnet oder schließt die Pause.\nSounds und Musik lassen sich getrennt stummschalten.",
        12.0,
        MUTED,
    ));
}

/// Modus nur vor dem Start wählen; eine laufende Wirtschaft behält ihre Regeln.
fn spawn_difficulty(panel: &mut ChildSpawnerCommands) {
    panel
        .spawn((
            MenuPart::DifficultyChoices,
            Node {
                column_gap: px(6),
                ..default()
            },
        ))
        .with_children(|row| {
            for difficulty in Difficulty::ALL {
                row.spawn(button(
                    difficulty.name(),
                    GameAction::ChooseDifficulty(difficulty),
                ))
                .insert(Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    ..super::buttons::button_node()
                });
            }
        });
    panel.spawn((label("", 12.0, MUTED), MenuText::Difficulty));
}

/// Audio und Himmelsobjekt-Größe teilen die Optik, besitzen aber unabhängige Observer.
fn spawn_volume_control(panel: &mut ChildSpawnerCommands, channel: SoundChannel, volume: f32) {
    panel.spawn((label("", 16.0, TEXT), MenuText::Volume(channel)));
    panel
        .spawn((
            VolumeSlider(channel),
            slider_node(),
            Slider {
                track_click: TrackClick::Snap,
                ..default()
            },
            SliderRange::new(0.0, 100.0),
            SliderStep(1.0),
            SliderValue(volume * 100.0),
            observe(
                move |event: On<ValueChange<f32>>,
                      mut settings: ResMut<SoundSettings>,
                      mut commands: Commands| {
                    settings.set_level(channel, event.value / 100.0);
                    let value = (settings.level(channel) * 100.0).round();
                    commands.entity(event.source).insert(SliderValue(value));
                },
            ),
        ))
        .with_children(|slider| spawn_track(slider, MenuPart::VolumeThumb(channel)));
}

fn spawn_moon_control(panel: &mut ChildSpawnerCommands, scale: f32) {
    panel.spawn((label("", 16.0, TEXT), MenuText::MoonSize));
    panel
        .spawn((
            MoonSizeSlider,
            slider_node(),
            Slider {
                track_click: TrackClick::Snap,
                ..default()
            },
            SliderRange::new(50.0, 200.0),
            SliderStep(5.0),
            SliderValue(scale * 100.0),
            observe(
                |event: On<ValueChange<f32>>,
                 mut settings: ResMut<MoonSettings>,
                 mut commands: Commands| {
                    settings.set_percent(event.value);
                    commands
                        .entity(event.source)
                        .insert(SliderValue((settings.scale() * 100.0).round()));
                },
            ),
        ))
        .with_children(|slider| spawn_track(slider, MenuPart::MoonThumb));
}

fn slider_node() -> Node {
    Node {
        width: percent(100),
        height: px(24),
        min_height: px(24),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

fn spawn_track(slider: &mut ChildSpawnerCommands, thumb: MenuPart) {
    slider.spawn((
        Node {
            width: percent(100),
            height: px(5),
            ..default()
        },
        BackgroundColor(TILE),
        Pickable::IGNORE,
    ));
    slider
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(20),
                top: px(2),
                bottom: px(2),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child((
            thumb,
            SliderThumb,
            Node {
                position_type: PositionType::Absolute,
                width: px(20),
                height: px(20),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(ACCENT),
        ));
}

pub(super) fn handle_escape(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    state: Res<State<AppState>>,
    mut next: ResMut<NextState<AppState>>,
    mut game: ResMut<Game>,
) {
    if !keys.is_some_and(|keys| keys.just_pressed(KeyCode::Escape)) {
        return;
    }
    let target = match state.get() {
        AppState::Playing => AppState::Paused,
        AppState::Paused => AppState::Playing,
        _ => return,
    };
    game.act(GameAction::TogglePause);
    next.set(target);
}

pub(super) fn refresh(
    state: Res<State<AppState>>,
    settings: Res<SoundSettings>,
    game: Res<Game>,
    moon: Res<MoonSettings>,
    impact: Res<crate::effects::ImpactAnimation>,
    mut parts: Query<(&MenuPart, &mut Node)>,
    mut labels: Query<(&MenuText, &mut Text)>,
) {
    let won = *state.get() == AppState::Won;
    // Letzte Explosion erst zu Ende zeigen, dann das Ergebnis darüberlegen.
    let open =
        matches!(state.get(), AppState::MainMenu | AppState::Paused) || (won && !impact.active());
    for (part, mut node) in &mut parts {
        match part {
            MenuPart::Layer => {
                let display = if open { Display::Flex } else { Display::None };
                if node.display != display {
                    node.display = display;
                }
            }
            MenuPart::SettingsContent | MenuPart::ResultContent => {
                let visible = matches!(part, MenuPart::ResultContent) == won;
                let display = if visible {
                    Display::Flex
                } else {
                    Display::None
                };
                if node.display != display {
                    node.display = display;
                }
            }
            MenuPart::MoonThumb => {
                let left = percent(((moon.scale() * 100.0).round() - 50.0) / 150.0 * 100.0);
                if node.left != left {
                    node.left = left;
                }
            }
            MenuPart::VolumeThumb(channel) => {
                let left = percent(settings.level(*channel) * 100.0);
                if node.left != left {
                    node.left = left;
                }
            }
            MenuPart::DifficultyChoices | MenuPart::ConfigureButton => {
                let visible = match part {
                    MenuPart::DifficultyChoices => *state.get() == AppState::MainMenu,
                    _ => *state.get() == AppState::Paused,
                };
                let display = if visible {
                    Display::Flex
                } else {
                    Display::None
                };
                if node.display != display {
                    node.display = display;
                }
            }
        }
    }
    for (kind, mut text) in &mut labels {
        let value = match kind {
            MenuText::Title => {
                if *state.get() == AppState::MainMenu {
                    "BOMB DA MOON".into()
                } else {
                    "PAUSE".into()
                }
            }
            MenuText::Resume => {
                if *state.get() == AppState::MainMenu {
                    "Spiel starten".into()
                } else {
                    "Fortsetzen".into()
                }
            }
            MenuText::Volume(channel) => format!(
                "{}-Lautstärke: {:.0} %",
                channel.label(),
                settings.level(*channel) * 100.0
            ),
            MenuText::MoonSize => format!("Himmelsobjekt-Größe: {:.0} %", moon.scale() * 100.0),
            MenuText::EndTime => {
                let ticks = (game.elapsed_seconds * 10.0).round() as u64;
                format!(
                    "Spielzeit: {:02}:{:02},{}",
                    ticks / 600,
                    ticks / 10 % 60,
                    ticks % 10
                )
            }
            MenuText::EndDifficulty => format!("Schwierigkeit: {}", game.difficulty.name()),
            MenuText::Difficulty => {
                let balance = game.difficulty.balance();
                format!(
                    "{}: {} Startgeld · Bau {} % · Upgrades {} %\nHandelsgebühr {:.0} % je Richtung",
                    game.difficulty.name(),
                    balance.start_money,
                    balance.build_percent,
                    balance.upgrade_percent,
                    balance.market_fee * 100.0
                )
            }
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}

/// Nur Widget-Werte synchronisieren; Text/Geometrie bleiben in refresh().
pub(super) fn refresh_slider_values(
    settings: Res<SoundSettings>,
    moon: Res<MoonSettings>,
    sliders: Query<(Entity, &VolumeSlider, &SliderValue)>,
    moon_sliders: Query<(Entity, &SliderValue), With<MoonSizeSlider>>,
    mut commands: Commands,
) {
    for (entity, value) in &moon_sliders {
        let target = (moon.scale() * 100.0).round();
        if value.0 != target {
            commands.entity(entity).insert(SliderValue(target));
        }
    }
    for (entity, slider, value) in &sliders {
        let target = settings.level(slider.0) * 100.0;
        if value.0 != target {
            commands.entity(entity).insert(SliderValue(target));
        }
    }
}
