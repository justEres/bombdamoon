//! Gemeinsame Bild-Handles für HUD, Browser und Desktop. Einmal laden, danach
//! nur Handles klonen; alle Pfade lesen aus dem eingebetteten Asset-Bundle.
use bevy::{
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
};

#[derive(Resource)]
pub(crate) struct GameImages {
    pub money: Handle<Image>,
    pub energy: Handle<Image>,
    pub u238: Handle<Image>,
    pub u235: Handle<Image>,
    pub moon: Handle<Image>,
    pub sun: Handle<Image>,
    pub cloud: Handle<Image>,
    pub explosion: Handle<Image>,
    pub rocket: Handle<Image>,
    pub mine: Handle<Image>,
    pub centrifuge: Handle<Image>,
    pub reactor: Handle<Image>,
    pub socket: Handle<Image>,
    pub solar: Handle<Image>,
}

impl FromWorld for GameImages {
    fn from_world(world: &mut World) -> Self {
        // Headless-Tests benötigen keine GPU-Bilder und erhalten leere Handles.
        let load = |path: &'static str| {
            world
                .get_resource::<AssetServer>()
                .map(|server| {
                    server
                        .load_builder()
                        .with_settings(|settings: &mut ImageLoaderSettings| {
                            settings.sampler = ImageSampler::nearest();
                        })
                        .load(path)
                })
                .unwrap_or_default()
        };
        Self {
            money: load("icons/money_16.png"),
            energy: load("icons/elec_16.png"),
            u238: load("icons/U238_16.png"),
            u235: load("icons/U235_16.png"),
            moon: load("moon-sheet.png"),
            sun: load("sun.png"),
            cloud: load("cloud.png"),
            explosion: load("explosion.png"),
            rocket: load("rocket.png"),
            mine: load("uranium-mine.png"),
            centrifuge: load("centrifuge.png"),
            reactor: load("reactor.png"),
            socket: load("socket.png"),
            solar: load("solar.png"),
        }
    }
}

/// Der erste 100×100-Frame; das gemeinsame Effekt-Plugin aktualisiert den Ausschnitt.
pub(crate) fn moon_image(images: &GameImages) -> ImageNode {
    ImageNode {
        rect: Some(Rect::new(0.0, 0.0, 100.0, 100.0)),
        ..ImageNode::new(images.moon.clone())
    }
}

impl GameImages {
    pub(crate) fn building(&self, kind: crate::game::BuildingKind) -> Handle<Image> {
        use crate::game::BuildingKind::*;
        match kind {
            Solar => self.solar.clone(),
            Mine => self.mine.clone(),
            Centrifuge => self.centrifuge.clone(),
            Reactor => self.reactor.clone(),
        }
    }
}
