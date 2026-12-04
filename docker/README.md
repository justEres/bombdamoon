# Bomb da moon auf Synology (Intel/AMD)

Das Image enthält das Browser-Spiel, alle Assets und die eigenständig lauffähige
Windows-EXE. Das NAS braucht keinen Rust-Compiler und keinen Internetzugang zum
Starten des importierten Images.

## Import und Start im Container Manager

1. `bombdamoon-web-amd64.tar.gz` auf das NAS kopieren.
2. **Container Manager → Abbild/Image → Aktion → Importieren → Aus Datei**.
   Das Archiv auswählen. Falls deine DSM-Version nur `.tar` akzeptiert,
   vorher die gzip-Kompression entpacken; der Inhalt bleibt ein Docker-Image-Archiv.
3. Image `bombdamoon:web-amd64` starten. TCP-Port **48763 auf dem NAS** auf
   **8080 im Container** abbilden. Automatischen Neustart einschalten.
   Keine Ordner oder Volumes müssen eingebunden werden.
4. `http://NAS-IP:48763` öffnen. Der Windows-Download steht auf der Startseite
   und direkt unter `http://NAS-IP:48763/downloads/bombdamoon.exe` bereit.

Alternativ per SSH im Verzeichnis mit Archiv und `compose.yaml`:

```sh
sudo docker load -i bombdamoon-web-amd64.tar.gz
sudo docker compose up -d
```

Die Compose-Datei kann nach dem Image-Import auch als Container-Manager-Projekt
verwendet werden. Port 48763 war beim Erstellen lokal frei; bei einem Konflikt
auf dem NAS nur den linken Port in `48763:8080` ändern.

## Cloudflare Tunnel

Als HTTP-Service `http://NAS-IP:48763` eintragen, wenn der Tunnel das NAS über
sein LAN erreicht. Läuft `cloudflared` direkt auf dem NAS als Prozess, geht auch
`http://localhost:48763`. Innerhalb eines separaten cloudflared-Containers zeigt
`localhost` auf diesen Container; dort die NAS-IP verwenden oder beide Container
in dasselbe Docker-Netz aufnehmen und `http://bombdamoon:8080` nutzen.

WASM/JavaScript/HTML werden mit vorberechneter gzip-Kompression ausgeliefert.
Der Client erhält WASM mit `Content-Type: application/wasm`; der Windows-Download
ist bereits mit UPX komprimiert. TLS übernimmt der Tunnel. Spielstände werden
aktuell nicht auf dem NAS gespeichert; das Spiel läuft im jeweiligen Browser.

## Erneut bauen

Im Projektverzeichnis `./scripts/build-docker.sh` ausführen. Es baut Windows und
WASM parallel und erzeugt danach Image, `.tar.gz`, Compose-Datei und SHA256-Prüfsumme
in `dist/docker`. `SKIP_BUILDS=1` verwendet bereits gebaute Artefakte.

Dokumentation: [Docker-Image laden](https://docs.docker.com/reference/cli/docker/image/load/),
[Synology-Image-Import](https://kb.synology.com/en-us/DSM/help/ContainerManager/docker_image?version=7),
[NGINX gzip_static](https://nginx.org/en/docs/http/ngx_http_gzip_static_module.html).
