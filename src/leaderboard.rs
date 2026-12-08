//! Verbindung zwischen einer Partie und der Website. Es werden nur Start und
//! Endzeit übertragen. Der Name wird erst im freiwillig geöffneten Webformular
//! eingegeben. Netzwerkzugriffe blockieren weder Simulation noch UI.
use crate::{app_state::AppState, balance::Difficulty, game::Game};
use bevy::prelude::*;

pub(crate) struct LeaderboardPlugin;
impl Plugin for LeaderboardPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RunConnection>()
            .add_systems(Update, sync_run);
    }
}

fn difficulty_id(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Easy => "easy",
        Difficulty::Normal => "normal",
        Difficulty::Hard => "hard",
    }
}

#[derive(Resource, Default)]
struct RunConnection {
    generation: Option<u32>,
    started: bool,
    finished: bool,
    #[cfg(not(target_arch = "wasm32"))]
    native: native::Connection,
}

fn sync_run(
    mut connection: ResMut<RunConnection>,
    mut game: ResMut<Game>,
    state: Res<State<AppState>>,
) {
    if connection.generation != Some(game.generation) {
        *connection = RunConnection {
            generation: Some(game.generation),
            ..default()
        };
    }
    if !connection.started && game.started && *state.get() == AppState::Playing {
        connection.started = true;
        let difficulty = difficulty_id(game.difficulty);
        #[cfg(not(target_arch = "wasm32"))]
        connection.native.start(difficulty);
        #[cfg(target_arch = "wasm32")]
        browser::event(
            "bombdamoon:run-start",
            &format!("{{\"difficulty\":\"{difficulty}\"}}"),
        );
    }
    #[cfg(not(target_arch = "wasm32"))]
    connection.native.poll();
    if !connection.finished && *state.get() == AppState::Won {
        connection.finished = true;
        #[cfg(target_arch = "wasm32")]
        browser::event(
            "bombdamoon:run-finish",
            &format!(
                "{{\"elapsed_ms\":{}}}",
                (game.elapsed_seconds * 1000.).round() as u64
            ),
        );
    }
    if game.leaderboard_requested {
        game.leaderboard_requested = false;
        #[cfg(not(target_arch = "wasm32"))]
        match connection.native.open(
            game.elapsed_seconds,
            game.difficulty,
            *state.get() == AppState::Won,
        ) {
            Ok(()) => game
                .notify("Bestenliste im Browser geöffnet; dort kannst du deinen Namen eintragen."),
            Err(message) => game.notify(message),
        }
        #[cfg(target_arch = "wasm32")]
        browser::event("bombdamoon:leaderboard-open", "{}");
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen(
        inline_js = "export function bombdamoonEvent(name, detail) { window.dispatchEvent(new CustomEvent(name, { detail: JSON.parse(detail) })); }"
    )]
    extern "C" {
        #[wasm_bindgen(js_name=bombdamoonEvent)]
        fn send_event(name: &str, detail: &str);
    }
    pub(super) fn event(name: &str, detail: &str) {
        send_event(name, detail);
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::*;
    use std::{
        sync::{Mutex, mpsc},
        time::Duration,
    };
    const DEFAULT_ORIGIN: &str = "https://bombdamoon.hectorbogdan.com";
    #[derive(Default)]
    pub(super) struct Connection {
        token: Option<String>,
        receiver: Option<Mutex<mpsc::Receiver<Result<String, String>>>>,
        error: Option<String>,
    }
    #[derive(serde::Deserialize)]
    struct StartedRun {
        run_token: String,
    }
    fn origin() -> url::Url {
        let candidate =
            std::env::var("BOMBDAMOON_SERVER_URL").unwrap_or_else(|_| DEFAULT_ORIGIN.into());
        url::Url::parse(&candidate)
            .ok()
            .filter(|url| {
                matches!(url.scheme(), "http" | "https")
                    && url.host_str().is_some()
                    && url.username().is_empty()
                    && url.password().is_none()
            })
            .unwrap_or_else(|| url::Url::parse(DEFAULT_ORIGIN).unwrap())
    }
    impl Connection {
        pub(super) fn start(&mut self, difficulty: &'static str) {
            let endpoint = origin().join("/api/runs").unwrap();
            let (sender, receiver) = mpsc::channel();
            self.receiver = Some(Mutex::new(receiver));
            std::thread::spawn(move || {
                let result = (|| -> Result<String, String> {
                    let config = ureq::Agent::config_builder()
                        .timeout_global(Some(Duration::from_secs(8)))
                        .build();
                    let agent: ureq::Agent = config.into();
                    let response = agent
                        .post(endpoint.as_str())
                        .send_json(
                            serde_json::json!({"platform":"desktop","difficulty":difficulty}),
                        )
                        .map_err(|error| format!("Bestenliste nicht erreichbar: {error}"))?
                        .body_mut()
                        .read_json::<StartedRun>()
                        .map_err(|error| format!("Bestenlisten-Antwort ungültig: {error}"))?;
                    if response.run_token.len() > 256 || response.run_token.is_empty() {
                        return Err("Bestenlisten-Token ungültig.".into());
                    }
                    Ok(response.run_token)
                })();
                let _ = sender.send(result);
            });
        }
        pub(super) fn poll(&mut self) {
            let result = self
                .receiver
                .as_ref()
                .and_then(|r| r.lock().ok()?.try_recv().ok());
            if let Some(result) = result {
                self.receiver = None;
                match result {
                    Ok(token) => self.token = Some(token),
                    Err(error) => self.error = Some(error),
                }
            }
        }
        pub(super) fn open(
            &self,
            seconds: f64,
            difficulty: Difficulty,
            won: bool,
        ) -> Result<(), String> {
            let mut url = origin();
            if won {
                let token = self.token.as_ref().ok_or_else(|| {
                    self.error.clone().unwrap_or_else(|| {
                        "Bestenliste verbindet noch. Bitte gleich erneut versuchen.".into()
                    })
                })?;
                url.query_pairs_mut()
                    .append_pair("run_token", token)
                    .append_pair(
                        "elapsed_ms",
                        &((seconds * 1000.).round() as u64).to_string(),
                    )
                    .append_pair("difficulty", difficulty_id(difficulty))
                    .append_pair("platform", "desktop");
            }
            url.set_fragment(Some("leaderboard"));
            webbrowser::open(url.as_str())
                .map_err(|_| "Der Browser konnte nicht geöffnet werden.".into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn protocol_uses_stable_difficulty_keys() {
        assert_eq!(
            Difficulty::ALL.map(difficulty_id),
            ["easy", "normal", "hard"]
        );
    }
}
