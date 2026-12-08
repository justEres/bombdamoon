# Bomb da moon: Rust-Webserver und Leaderboard

Der kleine `server/`-Crate ist bewusst vom Bevy-Spiel getrennt. Axum liefert
WASM/HTML/JS und `/downloads/bombdamoon.exe` aus und bietet dieselbe Origin für
die Bestenliste. SQLite speichert Einträge dauerhaft mit **Browser/Desktop**,
Schwierigkeit und Regelversion `weather-v1`. Standardmäßig stehen alle Plattformen
und Schwierigkeiten in einer gemeinsamen, nach Spielzeit sortierten Tabelle.

## Lokal entwickeln, ohne Spiel-/Windows-/WASM-Build

```sh
cargo test --manifest-path server/Cargo.toml
node --test server/tests/leaderboard.test.mjs
PUBLIC_DIR=dist/web DATABASE_PATH=server/data/leaderboard.sqlite3 \
  BIND_ADDR=127.0.0.1:8080 cargo run --manifest-path server/Cargo.toml
```

Für die aktuelle Website braucht `dist/web` später einen neuen WASM/Trunk-Build.
Nur Dateien in `web/` zu ändern aktualisiert kein bereits gebautes `dist/web`.
Das Backend kann unabhängig davon mit Tests geprüft werden.

## API

`POST /api/runs` mit `{"platform":"browser","difficulty":"normal"}`
gibt `{"run_token":"32-Zeichen-Hex-Token"}` zurück (HTTP 201).
Erlaubte Werte: `browser|desktop` und `easy|normal|hard`.

`POST /api/leaderboard` mit
`{"run_token":"...","name":"Jürgen","elapsed_ms":854300}`
verbraucht den Partie-Token atomar und gibt den gespeicherten Eintrag zurück.
Name: 2–24 Zeichen, Unicode-Buchstaben/Ziffern und Leerzeichen/Punkt/Unterstrich/
Bindestrich. Spielzeit: 1 Sekunde bis 6 Stunden. Eine Partie gilt 24 Stunden;
Spielzeit darf Online-Zeit seit Beginn plus 5 Sekunden Netzwerktoleranz nicht
überschreiten. Pausierte Spielzeit kann kleiner als Online-Zeit sein.

`GET /api/leaderboard` liefert standardmäßig alle Plattformen/Schwierigkeiten in
einer gemeinsamen Liste, aufsteigend nach Spielzeit. Die Antwort lautet
`{"entries":[...],"total":145,"offset":0,"limit":100}`. Bei Gleichstand entscheidet
die Eintragsreihenfolge. Pro Seite stehen bis zu 100 Einträge; über `offset=100`
werden die nächsten geladen. Die Website bietet dafür „Weitere Einträge anzeigen“.
So sind alle Ergebnisse zugänglich, nicht nur eine feste Top-50-Auswahl.

Optionale Filter unterstützen CSV-Listen, z.B.
`?platform=browser,desktop&difficulty=normal,hard`. Ein einzelner Wert bleibt
abwärtskompatibel; fehlende Parameter zeigen alle Kategorien, ein leerer Parameter
(z.B. `platform=`) keine. Filter werden **vor** der Seitenauswahl angewandt.
`limit` kann 1–100 betragen. Auf der Website sind alle fünf Checkboxen anfangs
aktiv; das Entfernen eines Hakens blendet diese Kategorie aus. Die Ergebnis-
Namenseingabe verändert die ausgewählten Filter nicht.

Ein Eintrag enthält
`id,name,platform,difficulty,elapsed_ms,submitted_at,ruleset`.
`submitted_at` ist ein Unix-Zeitstempel in Millisekunden. `/healthz` liefert `ok`.

### Spiel-Anbindung

- Browser: Das Spiel sendet `CustomEvent("bombdamoon:run-start", {detail:
  {difficulty:"normal"}})` beim tatsächlichen Beginn einer neuen Partie und
  `bombdamoon:run-finish` mit `{elapsed_ms:...}` beim Sieg. `web/leaderboard.js`
  registriert den Token und zeigt erst nach dem Abschluss das Namensformular.
  Ein Neustart verwirft die vorherige Anmeldung und ausstehende Antworten.
- Desktop: Online-Partie beim Start registrieren. Nach dem Sieg die Website
  öffnen: `https://bombdamoon.hectorbogdan.com/?run_token=...&elapsed_ms=...&difficulty=normal&platform=desktop#leaderboard`.
  Das Namensformular erkennt Desktop; Plattform/Schwierigkeit werden auf dem
  Server aus dem Token gelesen. JavaScript entfernt die Query-Daten sofort aus
  der Adresszeile; `Referrer-Policy: no-referrer` schützt Weiterverweise.
- Offline-Partien bleiben spielbar, erhalten aber keinen nachträglichen
  Online-Token. Keine Namen werden ohne ausdrückliches Absenden veröffentlicht.

### Grenzen der Ergebnisprüfung

Tokens verhindern doppelte Einträge, binden Version/Schwierigkeit und verhindern
zeitlich unmögliche Werte. Der Server simuliert die Partie **nicht** autoritativ:
Ein veränderter Desktop- oder Browser-Client kann Sieg und Spielzeit vortäuschen.
Auch die Plattform ist eine Client-Angabe beim Start. Dies ist eine Bestenliste
für den Prototyp, kein manipulationssicherer Wettbewerb. Für Letzteres müsste
man Spielaktionen auf dem Server verifizieren oder die Simulation dort führen.
Ändern sich die Regeln wesentlich, `RULESET` in `src/model.rs` erhöhen; alte
Einträge bleiben gespeichert, werden in der neuen Liste aber nicht vermischt.

## Speicher und Betrieb

- `BIND_ADDR`: standardmäßig `0.0.0.0:8080`.
- `PUBLIC_DIR`: statische Dateien, standardmäßig `public`.
- `DATABASE_PATH`: standardmäßig `data/leaderboard.sqlite3`.
- SQLite nutzt WAL; auf Synology ist das gesamte `/data` ein persistentes Volume.
  Für ein einfaches konsistentes Backup Container anhalten und Volume sichern.
- Image-Healthcheck: `/app/bombdamoon-server --health-check` prüft `/healthz`.
- Vorberechnete `.gz`-Dateien werden per Accept-Encoding ausgehandelt, WASM
  erhält `application/wasm`. Downloads bekommen `Content-Disposition: attachment`.
- API-/HTML-Antworten haben `Cache-Control: no-store`; Fehler verraten keine
  Datenbankdetails. JSON-Eingaben sind auf 4 KiB begrenzt. Es werden höchstens
  10.000 gleichzeitig offene Online-Partien gespeichert; abgelaufene Tokens
  werden beim nächsten Start entfernt.

Primärdokumentation: [Axum Router](https://docs.rs/axum/latest/axum/struct.Router.html),
[Tower ServeDir / vorab komprimierte Dateien](https://docs.rs/tower-http/latest/tower_http/services/struct.ServeDir.html),
[Rusqlite-Transaktionen](https://docs.rs/rusqlite/latest/rusqlite/struct.Transaction.html).


Der Container-Entrypoint bereitet `/data/leaderboard` für `PUID:PGID` vor und
startet erst danach den unprivilegierten Server. Damit funktionieren auch
root-eigene bestehende Volumes und normale NAS-Bind-Mounts. Details und ACL-Fälle:
[docker/README.md](../docker/README.md#nas-ordner-und-schreibrechte).
