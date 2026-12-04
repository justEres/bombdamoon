//! Alle Dateien aus assets/ werden beim Kompilieren in die Executable eingebettet.
//! Beispiel: asset_server.load("buildings/solar.png") lädt assets/buildings/solar.png.
//! Nach Asset-Änderungen neu bauen; auf dem Zielrechner ist kein Asset-Ordner nötig.
//! PNG ist bereits aktiviert; für weitere Dateiformate ggf. passende Loader ergänzen.
use bevy::prelude::*;
use bevy_embedded_assets::{EmbeddedAssetPlugin, PluginMode};

pub struct BundledAssetsPlugin;

impl Plugin for BundledAssetsPlugin {
    fn build(&self, app: &mut App) {
        // Vor DefaultPlugins/AssetPlugin registrieren: normale Asset-Pfade lesen
        // anschließend aus dem eingebetteten Speicher statt vom Dateisystem.
        app.add_plugins(EmbeddedAssetPlugin {
            mode: PluginMode::ReplaceDefault,
        });
    }
}

/// Nur für einmalige Initialisierung: Dieser Reader liest bereits eingebettete
/// Bytes aus dem Speicher. Im normalen Gameplay weiter AssetServer::load nutzen.
pub(crate) fn read_bytes(world: &World, path: &str) -> Vec<u8> {
    let server = world.resource::<AssetServer>();
    let source = server
        .get_source(bevy::asset::io::AssetSourceId::Default)
        .expect("Eingebettete Asset-Quelle muss registriert sein");
    bevy::tasks::block_on(async {
        let mut reader = source
            .reader()
            .read(std::path::Path::new(path))
            .await
            .expect("Fest eingebettetes Asset muss vorhanden sein");
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await.unwrap();
        bytes
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::AssetPlugin;

    #[test]
    fn default_source_reads_bundled_file_without_an_asset_directory() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            BundledAssetsPlugin,
            AssetPlugin {
                file_path: "__kein_asset_ordner__".into(),
                ..default()
            },
        ));
        let bytes = read_bytes(app.world(), "fonts/LiberationSans-Regular.ttf");
        assert_eq!(
            bytes,
            include_bytes!("../assets/fonts/LiberationSans-Regular.ttf")
        );
    }
}
