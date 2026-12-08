# Generierte Himmelsbilder

Erstellt mit dem integrierten **Imagegen-Tool**, nicht mit einer separaten API
oder einem CLI-Fallback. `assets/moon-sheet.png` war ausschließlich Stilreferenz;
der vorhandene Mond und seine fünf HP-Stufen wurden nicht verändert.

| Asset | Finale Datei | Eingebettete Auflösung | Unveränderter Master |
|---|---|---|---|
| Sonne | `assets/sun.png` | 128×128 RGBA | `source-assets/sky/sun-master.png` |
| Wolke | `assets/cloud.png` | 128×64 RGBA | `source-assets/sky/cloud-master.png` |

Die ausdrücklich gewünschte Verkleinerung erfolgte mit Lanczos-Resampling unter
Erhalt der erzeugten Transparenz. Zusammen belegen die fertigen PNGs rund 36 KB.
Nur diese kleinen Dateien werden eingebettet; die Master bleiben außerhalb von
`assets/`. Das Spiel lädt sie wie den Mond mit Nearest-Filterung.

## Sonne: verwendeter Prompt

Use case: stylized-concept. Asset type: single Sun sprite for a small factory game. Reference image is ONLY a style reference: the existing five-frame moon sheet, with realistic photographic lunar texture reduced into a small raster sprite. Do not copy or change that moon. Generate exactly one centered isolated Sun, face-on circular astrophotographic orange-gold photosphere with mottled realistic solar granulation, subtle bright limb and very restrained translucent corona. Natural photographic surface detail, not drawn pixel art, no face, no cartoon sun rays, no square backdrop, no scene, no text. Square canvas, disk occupies 82 percent of width, fully inside frame with margin and a genuine transparent alpha background including outside the faint corona. It will be downscaled to a 128x128 PNG, so use strong readable silhouette and restrained detail matching a realistic low-resolution Moon sprite.

## Wolke: verwendeter Prompt

Use case: photorealistic-natural. Asset type: one cloud sprite for a small factory game, companion to the reference moon spritesheet. Reference is ONLY a style reference for photographic texture reduced to small raster graphics; do not generate or alter a moon. Generate one isolated realistic compact fluffy cumulus cloud viewed from the side, naturally lit white and warm pale gray lobes, shaded gray underside, soft volumetric photographic texture, no landscape, no sky, no rain, no sun, no faces, no lettering. Genuine transparent alpha background and softly antialiased outer edge with no opaque white rectangle. Wide 2:1 canvas composition, centered cloud fills 84 percent of width and 76 percent of height, all edges entirely within frame. Intended final game asset 128x64 PNG after downscaling, readable full silhouette, natural cutout rather than cartoon or vector icon.
