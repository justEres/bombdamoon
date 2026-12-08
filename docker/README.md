# Bomb da moon auf Synology (Intel/AMD)

Das Image enthält einen **Rust-Webserver**, Browser-Spiel, alle Assets und die
Windows-EXE. Der gleiche Server liefert Dateien und die Leaderboard-API aus.
Die Bestenliste unterscheidet Browser/Desktop und die drei Schwierigkeitsgrade.
NGINX wird nicht mehr benötigt. Das NAS braucht keinen Rust-Compiler.

## Import und Start im Container Manager

1. Das neu gebaute `bombdamoon-web-amd64.tar.gz` auf das NAS kopieren.
2. **Container Manager → Abbild/Image → Aktion → Importieren → Aus Datei**.
   Das Archiv auswählen. Falls deine DSM-Version nur `.tar` akzeptiert,
   vorher die gzip-Kompression entpacken; der Inhalt bleibt ein Docker-Image-Archiv.
3. Den bisherigen Container stoppen und durch einen Container mit dem neuen
   Image ersetzen; ein Image-Import allein aktualisiert keinen laufenden Container.
   Nach dem Import die mitgelieferte `compose.yaml` als Container-Manager-Projekt
   verwenden. Sie verbindet NAS-Port **48763** mit Container-Port **8080** und
   legt das persistente Volume `leaderboard` für `/data` an.
4. `http://NAS-IP:48763` öffnen. Windows-Download auf der Startseite und direkt
   unter `http://NAS-IP:48763/downloads/bombdamoon.exe`.

Alternativ per SSH im Verzeichnis mit Archiv und `compose.yaml`:

```sh
sudo docker load -i bombdamoon-web-amd64.tar.gz
sudo docker compose up -d
```

Bei manuellem Container-Start ebenfalls ein **beschreibbares Volume auf `/data`**
einbinden. Der Start legt nur `/data/leaderboard` an und setzt dort die Rechte
für `PUID:PGID` (Standard `10001:10001`). Der Server selbst läuft anschließend
mit diesen IDs; der NAS-Ordner wird nicht rekursiv umgeschrieben. Sonst gehen Scores beim Neuerstellen
verloren bzw. die SQLite-Datei kann nicht angelegt werden. Mit Compose wird das
benannte Volume automatisch passend erstellt. Bei Image-Updates dieses Volume
beibehalten; `docker compose down -v` würde die Bestenliste löschen.

Port 48763 war beim ersten Erstellen lokal frei; bei einem NAS-Konflikt nur den
linken Port in `48763:8080` ändern. Für ein einfaches konsistentes Backup den
Container anhalten und das gesamte `/data`-Volume sichern (SQLite verwendet WAL).

## Cloudflare Tunnel und Desktop-Anbindung

Der bestehende öffentliche Host ist `https://bombdamoon.hectorbogdan.com`.
Als HTTP-Service `http://NAS-IP:48763` eintragen, wenn der Tunnel das NAS über
sein LAN erreicht. Läuft `cloudflared` direkt auf dem NAS als Prozess, geht auch
`http://localhost:48763`. Innerhalb eines separaten cloudflared-Containers zeigt
`localhost` auf diesen Container; dort die NAS-IP verwenden oder beide Container
in dasselbe Docker-Netz aufnehmen und `http://bombdamoon:8080` nutzen.

Die Spiel-Dateien, API und Ergebnisformulare liegen unter derselben öffentlichen
Origin; zusätzliche API-Ports oder CORS-Freigaben werden nicht benötigt. Der
Desktop registriert eine Online-Partie bei diesem Server und öffnet nach dem
Sieg die Website zur freiwilligen Namenseingabe. Ohne Verbindung bleibt das
Spiel nutzbar, die Partie kann dann nicht in die Online-Liste eingetragen werden.
Der Server prüft Tokens, Zeitgrenzen und Mehrfacheinträge; er verifiziert nicht
die vollständige Client-Simulation. Details: [Server-README](../server/README.md).

WASM/JavaScript/HTML werden mit vorberechneter gzip-Kompression ausgeliefert.
Der Client erhält WASM mit `Content-Type: application/wasm`; der Windows-Download
ist bereits mit UPX komprimiert. TLS übernimmt der Tunnel. Spielstände laufen
weiterhin im Client; nur die Bestenliste wird auf dem NAS gespeichert.

## Erneut bauen

Die Auslieferung enthält das Wetter-/Automatik-Update und die Leaderboard-Anbindung.
Für eine spätere Aktualisierung:

```sh
./scripts/build-docker.sh
```

Das baut Windows und WASM parallel und anschließend nur den kleinen `server/`-
Crate innerhalb des Docker-Multi-Stage-Builds. Image, `.tar.gz`, Compose-Datei und
SHA256-Prüfsumme landen in `dist/docker`. `SKIP_BUILDS=1` verwendet vorhandene
Spiel-Artefakte, kompiliert aber weiterhin das neue Backend im Docker-Builder.
Damit keine alten Spiel-Versionen verteilt werden, bei Codeänderungen beide
Spiel-Artefakte erneut bauen. `RUST_IMAGE` und `RUNTIME_IMAGE` erlauben eigene
Builder-/Runtime-Basisimages; Standard sind Rust/Bookworm und Debian Bookworm slim.

Dokumentation: [Docker-Image laden](https://docs.docker.com/reference/cli/docker/image/load/),
[Synology-Image-Import](https://kb.synology.com/en-us/DSM/help/ContainerManager/docker_image?version=7).

## Leaderboard gemeinsam online testen

1. Altes Image importieren allein reicht nicht: bisherigen Container stoppen und
   mit dem neuen Image sowie der neuen Compose-Datei neu erstellen.
2. `https://bombdamoon.hectorbogdan.com/api/leaderboard?platform=browser&difficulty=normal`
   muss JSON mit `entries` zurückgeben. Eine HTML-404-Seite bedeutet, dass noch
   der bisherige Server läuft.
3. Website neu laden. Windows-EXE über den Link dieser neuen Website laden.
   Für beide Versionen die Partie erst nach dem Server-Update starten, damit
   jeweils beim Spielbeginn ein Online-Token registriert werden kann.
4. Eine Partie beenden, Namen absenden und passenden Filter Browser/Desktop und
   Leicht/Normal/Schwer wählen. Die Endzeit muss dem Endscreen entsprechen.
5. NAS-Container neu starten: der Eintrag bleibt erhalten. Das `/data`-Volume
   bei Updates behalten; die lokalen Prüfeinträge aus der Entwicklung sind nicht
   im ausgelieferten Image enthalten.


## NAS-Ordner und Schreibrechte

`/data` muss **lesen/schreiben** gemountet sein. Die Startvorbereitung läuft kurz
als root und wechselt danach auf `PUID:PGID`. Im Synology-Dialog daher keinen
festen Container-Benutzer setzen, der die Vorbereitung verhindert. Nur das eigene
Unterverzeichnis `leaderboard` und die zugehörigen SQLite-Dateien erhalten neue
Besitzer; der übergeordnete NAS-Ordner und andere Dateien bleiben unverändert.

Falls die NAS-ACL eine bestimmte Benutzer-ID voraussetzt, `PUID` und `PGID` auf
`id -u NASBENUTZER` und `id -g NASBENUTZER` einstellen. In Compose geht das per
`.env`, beispielsweise `PUID=1026` / `PGID=100` (Werte am NAS prüfen).
Andere Container können andere Benutzerkennungen haben; deren Schreibzugriff
bedeutet nicht automatisch Zugriff für UID 10001.

Alte Konfigurationen mit `/data/leaderboard.sqlite3` werden auf das Unterverzeichnis
umgestellt. Vorhandene DB-/WAL-/SHM-Dateien werden einmalig übernommen, die Originale
bleiben als Sicherung erhalten. Vor dem Imagewechsel den bisherigen Container stoppen.
