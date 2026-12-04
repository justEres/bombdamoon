# Bomb da moon

Kleines Factory Game mit Bevy. Desktop und Browser verwenden dieselben
Spielregeln, dieselbe UI und dieselben eingebetteten Assets.

Leicht/Normal/Schwer werden vor der Partie im Startmenü gewählt. Normal ist auf
etwa 12–15 Minuten ausgelegt. [Balancing und Rechnungen](docs/BALANCING.md) sowie
[simulierte Durchläufe](docs/BALANCING_RESULTS.md) dokumentieren die Werte.
Im Pausenmenü führt „Neue Partie einrichten“ zurück zur Moduswahl.
Kauf- und Verkaufskurs enthalten die im Startmenü angegebene Handelsgebühr.
Der Handelsregler wählt einen festen Prozentanteil des aktuellen Geld-/Stromkontos.
Sein Griff bleibt bei Produktion und nach Transaktionen stehen; der ganzzahlige
Einsatz wird aus dem aktuellen Konto neu berechnet, auch beim Bestätigungsklick.
Im Start-/Pausenmenü lässt sich die Mondgröße von 50–200 % ändern. Mond,
Explosion und Desktop-Fenster skalieren gemeinsam; neue Partien behalten den Wert.
Nach dem letzten Treffer erscheint nach Ende der Explosion ein Endbildschirm
mit Spielzeit (ohne Pausen), Schwierigkeit und Rückkehr zur Einrichtung einer
neuen Partie. Die Uhr stoppt direkt beim entscheidenden Einschlag.

## Desktop

`cargo run` startet die Linux-Version. `./scripts/build-windows.sh` erzeugt den
Windows-Release einschließlich UPX-Kompression in `dist/windows/`.
Mond und Rakete bewegen sich hier als eigene Fenster. Windows-Releases starten
ohne zusätzliche Konsole; Debug-Builds behalten die Konsole für Logs.
Windows verwendet dafür DX12 mit DirectComposition (`Visual`) und explizitem
Alpha-Modus; normale HWND-Swapchains unterstützen die Fenstertransparenz nicht.

## Browser

Einmalig die Build-Werkzeuge installieren:

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
```

Release bauen und lokal bereitstellen:

```sh
./scripts/build-web.sh
python3 -m http.server 8080 --directory dist/web
```

Danach `http://localhost:8080` öffnen und „Spiel öffnen“ anklicken. Dieser echte
Klick erlaubt dem Browser die Audioausgabe. Im Startmenü lässt sich vor dem
Spielstart Sounds und Musik getrennt einstellen. Zur Entwicklung mit automatischem Neubau:

```sh
env -u NO_COLOR trunk serve web/index.html --port 8080
```

Den **gesamten Inhalt** von `dist/web/` auf einen statischen Webserver kopieren.
HTML, JavaScript und WASM gehören zusammen; nicht per `file://` öffnen.
Relative URLs erlauben auch Hosting in einem Unterverzeichnis.
Es ist kein Spielserver erforderlich. Der Browser braucht WebGL2 und JavaScript.
Für die Veröffentlichung sollte der Webserver WASM mit gzip oder Brotli
übertragen; das reduziert den Download. UPX gehört nur zum nativen Build.

Die Spielfläche bleibt bei 1000 × 750 logischen Pixeln. Kleine Bildschirme können
die Seite scrollen; ein eigenes mobiles Layout ist bisher nicht implementiert.
Im Browser erscheinen Mond und Rakete erst beim Abschuss über der Fabrik,
inklusive kurzer Trefferanzeige. Dekorationen blockieren keine Buttons.
Hintergrund-Tabs werden vom Browser gedrosselt; dies ist keine Offline-Simulation.

## Wo ändere ich was?

- `src/balance.rs`: Startwerte, Preise, Produktionsraten und Multiplikatoren.
- `src/game/`: Spielstand, Aktionen, Produktion und Strommarkt.
- `src/ui/`: eigener Bereich pro Modul; `layout.rs` setzt sie zusammen.
- `src/desktop/`: transparente, bewegliche Betriebssystemfenster.
- `src/browser/`: Fluganimation innerhalb der gemeinsamen UI-Kamera.
- `src/visual_assets.rs`: gemeinsame Bild-Handles für Währungen und Mond;
  `moon-sheet.png` enthält fünf HP-Stufen von links nach rechts.
- `src/effects/`: HP-Frame und 17-frame Explosion, derzeit 20 FPS (0,85 s).
  Jeder Einschlag startet die Animation neu, auch der letzte Treffer beim Sieg.
- `src/sound/`: Ogg/Vorbis-Dateizuordnung, ein Musik-Loop und selbst aufräumende
  Effekte. Im Pausenmenü hält die Musik an und läuft beim Fortsetzen an derselben
  Stelle weiter; im Startmenü und auf dem Endbildschirm bleibt sie aktiv.
- `src/ui/menu.rs`: Start/Pause, Lautstärkeregler und Testton. Esc oder der
  Pause-Button halten Produktion, Stromkurs und Raketenflug an.
  Zwei getrennte Regler, Standard jeweils 25 %, mit quadratischer Kurve für
  feine leise Einstellungen. Änderungen wirken sofort; neue Fabriken behalten
  beide Werte und setzen die laufende Musik nicht zurück.
- `assets/`: Schrift, Bilder und Sounds; bei jedem Build eingebettet, auch in WASM.
- `web/`: HTML-Hülle und Ladeanzeige, keine duplizierte Spiellogik.

`cargo test` prüft Spielregeln und UI-Verhalten ohne GPU/Fenstersystem.
`BUILD_JOBS` kann bei den Build-Skripten die automatisch gewählte CPU-Anzahl ersetzen.

## Audio vorbereiten

Die unveränderten Master liegen in `source-assets/audio/`, außerhalb des
gebündelten Ordners. Nach Änderungen dort einmal ausführen:

```sh
./scripts/prepare-audio.sh
```

FFmpeg erzeugt `assets/sounds/*.ogg`: Musik in Stereo mit Vorbis-Qualität 4,
Effekte mit Qualität 3. Die Musik wird auf **16 Takte bei 90 BPM** geschnitten
(42⅔ Sekunden / 1.881.600 Stereo-Frames bei 44,1 kHz). Der exportierte Nachklang
wird an den Anfang zurückgemischt, statt als Lücke zwischen Wiederholungen zu
bleiben. Keine zusätzlichen Fades oder Normalisierung; der Master bleibt original.
Für eine neue Komposition können `MUSIC_BPM` und `MUSIC_BARS` beim Skriptaufruf
gesetzt werden. Danach das Spiel neu bauen. FFmpeg wird
nur zur Asset-Vorbereitung benötigt, nicht auf dem Rechner der Spieler.
Die bisherigen 8,53 MB Audio belegen komprimiert etwa 0,75 MB, davon 0,62 MB Musik.
Nur die komprimierten Dateien werden in EXE/ELF/WASM eingebettet.

Die HUD-Icons verwenden Nearest-Filterung. Im Desktop werden 16×16 bei 100 %
Anzeige zu 32×32; bei anderen DPI-Faktoren wird eine ganze physische Skalierung
gewählt. Im Browser bleiben sie bei festen 32×32 Layoutpixeln. Flex-Layout darf
sie nicht zusammendrücken; ihre Positionen werden pixelgerundet.

| Datei | Verwendung |
|---|---|
| `Bombdamoon.ogg` | Hintergrundmusik, ein endloser Loop |
| `select.ogg` | Bauplatz, Handelsmodus, Schwierigkeit und Raketenladung auswählen |
| `solar panel.ogg` | Solarpanel bauen |
| `place.ogg` | übrige Gebäude bauen |
| `upgrade.ogg` | Upgrade kaufen |
| `centrifuge.ogg` | Zentrifugencharge starten |
| `shutdown.ogg` | Mine stoppen / Reaktorladung endet |
| `sfx_sound_nagger2.ogg` | Hinweis: Veredelung fertig oder seltenes U235 gefunden |
| `tear.ogg` | Gebäude abreißen |
| `verkaufen.ogg` | Handel bestätigen |
| `boom.ogg` | Raketeneinschlag |
| `buttons.ogg` | Pause/Fortsetzen, Raketenstart und Maschinenstart ohne eigenen Sound |

Der Windows-Build prüft weiterhin die Grenze von **20.000.000 Bytes** für die
mit UPX gepackte EXE einschließlich aller eingebetteten Assets.
Gemessener Stand mit Musik: **12.748.288 Bytes (12,75 MB)**, Reserve **7,25 MB**.
Die ungepackte Vergleichs-EXE hat 70,09 MB; verschickt wird `bombdamoon.exe`.


## Synology: Browser-Spiel und Windows-Download als Docker-Image

```sh
./scripts/build-docker.sh
```

Das Skript baut Windows und WASM parallel und erstellt ein `linux/amd64`-Image
mit NGINX sowie ein komprimiertes Import-Archiv in `dist/docker/`.
`SKIP_BUILDS=1 ./scripts/build-docker.sh` verpackt vorhandene Builds.
Alle Assets und die Windows-EXE liegen im Image; das NAS benötigt keinen Compiler.

`dist/docker/bombdamoon-web-amd64.tar.gz` im Synology Container Manager als
Image importieren und den NAS-Port **48763** auf Container-Port **8080** abbilden.
Alternativ die mitgelieferte `compose.yaml` als Projekt verwenden.
Das Spiel läuft unter `http://NAS-IP:48763`; die Startseite bietet den
Windows-Download an (`/downloads/bombdamoon.exe`). Cloudflare-Tunnel-Origin:
`http://NAS-IP:48763`. Bei einem separat laufenden Tunnel-Container ist
`localhost` dessen eigener Container; dort NAS-IP oder ein gemeinsames Docker-Netz nutzen.

Das Archiv ist mit gzip komprimiert. Zusätzlich werden HTML/JS/WASM mit
vorberechneter HTTP-gzip-Kompression ausgeliefert; der aktuelle WASM-Download
sinkt dadurch von **48,24 auf 11,77 MB**. Die EXE bleibt bereits mit UPX gepackt.
Ausführliche Import-/Startanleitung: [docker/README.md](docker/README.md).
