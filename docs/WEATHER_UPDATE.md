# Wetter, Flugsteuerung und Online-Ergebnisse

Dies ist der weiterentwickelte Quellstand. Für diesen Balancing-/UI-/Asset-Schritt
werden keine neuen Windows-, WASM- oder Docker-Auslieferungen gebaut. Vorhandene
Archive und die öffentliche Website erhalten die Änderungen erst beim nächsten
explizit angeforderten Build und Deployment.

## Gemeinsame Simulation

Alle Stellschrauben stehen in `src/balance.rs`; die Regeln in `src/game/`.
Die Simulation läuft weiter mit 10 Hz. Pausen halten Tageszeit, Produktion,
Markt und Raketenlebenszeit an. Große Testschritte werden auf denselben Takt geteilt.

| Zustand | Solarausbeute | Zufallsstärke des Kurses |
|---|---:|---:|
| Tag, freie Sonne | 100 % | ×0,55 |
| Tag, verdeckte Sonne | 30 % | ×1,20 |
| Nacht | 10 % | ×2,20 |

Phasenlängen je Modus: **Leicht 50/50 s, Normal 45/45 s, Schwer 40/40 s**.
Für Normal dauert ein voller Tag inklusive Nacht 90 Sekunden.
Der Start ist tagsüber. Ganzzahlige Konten bleiben erhalten: 10 % eines
Level-1-Panels werden angespart und nach fünf Sekunden als ganze Einheit
gutgeschrieben. Ein kompletter wolkenfreier Normal-Zyklus liefert 90 + 9 = 99 Energie
je Level-1-Panel. Tagesvorräte und Energie-/Geldtausch werden nachts wichtiger.

Das Wetter verändert ausschließlich die **Unruhe**, nicht die Kursrichtung oder
einen vorgegebenen Tages-/Nachtpreis. Die bisherige feste Erwartungsverschiebung
wurde entfernt: Sonnenaufgang erzeugt keinen systematischen Abwärtsdruck.
Tagsüber bleiben Zufallsbewegungen kleiner und länger in einer Richtung
(Momentum 0,82); nachts sind sie größer und drehen schneller (Momentum 0,30).
Sowohl die Höhe als auch die Wahrscheinlichkeit von Nachrichten-Sprüngen skalieren
mit der Unruhe. Der Übergang nähert sich pro Sekunde um 15 % an; die Kurszahl
springt beim Phasenwechsel nicht durch eine neue Skalierung plötzlich um.
Bestehende Rückkehr um 1, Gebühren und Preisgrenzen bleiben erhalten.

**Wolken erscheinen nicht täglich.** Die ersten drei vollständigen Tag-/Nacht-
Zyklen sind garantiert geschützt (Normal: 270 Sekunden Spielzeit). Danach besteht pro
freigegebenem Tag 15 % Wahrscheinlichkeit für eine Wolke, im Mittel also ein
Wolkentag unter etwa 6,7 freigegebenen Tagen. Der Zeitpunkt innerhalb des Tages ist
weiter zufällig; die Wahrscheinlichkeit wird zeitanteilig aus einer Hazardrate
berechnet. Nach dem Abschuss beginnen erneut drei volle Zyklen Schutzzeit.
Eine erschienene Wolke bleibt bis zu ihrer Zerstörung erhalten; nachts ist sie
verborgen und am nächsten Morgen wieder da. Pausen verbrauchen keine Schutzzeit.

Desktop meldet die echte Überdeckung der Sonnenmitte, Browser nach der
dreisekündigen Ankunft des Wolken-Overlays.

## Darstellungen und Raketen

Desktop-Sonne und -Mond durchlaufen pro Phase den Bildschirm von links nach rechts.
Die Wolke ist ein weiteres, verschiebbares Fenster und kehrt mit 55 Pixeln/s zur
Sonne zurück. Sonne und Wolke verwenden transparente Bildassets im realistischen Rasterstil des Mondes.
Linux bevorzugt weiterhin XWayland; globale Cursorposition kommt über X11, unter
Windows über User32. Native Wayland-Systeme ohne absolute Fenster-/Cursorposition
haben weiterhin die bekannte Einschränkung der Desktop-Fenstermechanik.

Desktop-Raketen folgen mit 140 Pixeln/s der Maus, rotieren in Flugrichtung und
ignorieren alle Ziele außer sichtbarem Mond oder vorhandener Tageswolke. Ihre
Skalierung ist `clamp(1 + (Ladung−1)×0,06, 1, 2)`. Das Mindestmaß bleibt das
64×128-Sprite; transparente Fensterränder berücksichtigen die Rotation. Nach
15 Sekunden ohne Treffer verfällt die Ladung. Eine Wolke wird mit beliebiger
positiver Ladung sofort zerstört; der Mond verliert weiterhin zehn HP pro U235.

Browser: unveränderte logische Fabrik plus eine 84-Pixel-Himmelsleiste, insgesamt
1000×834. CSS/UiScale passen die Darstellung an die verfügbare Breite an. Sonne
und Mond laufen als Marquee, die Wolke erscheint rechts oben. Raketen fliegen
automatisch zum gültigen Ziel und treffen immer. Ihr maximal fünf Sekunden langer
Flug wird vor einer Phasengrenze verkürzt. Treffer werden in der Simulation vor
dem Wetterwechsel aufgelöst, damit auch ausgelassene Renderframes kein Ziel verlieren.

## Fortlaufende Chargen

Zentrifuge und Reaktor besitzen einen Automatik-Schalter. Ist er eingeschaltet,
startet bei ausreichenden Vorräten sofort eine Charge; fehlen sie, wartet das
Gebäude. Beim Chargenende wird die nächste vollständig bezahlt und gestartet.
Ausschalten verhindert den nächsten Start, beendet aber nicht den bezahlten Zyklus.

Upgrades sind während einer Charge möglich. Beim Start gespeicherte `batch_level`
und `batch_duration` bestimmen Ertrag und Laufzeit dieser Charge. Die nächste
übernimmt neue Produktions-/Effizienz- und Tempo-/Laufzeitwerte. So verändert ein
Upgrade keine bereits bezahlte Charge rückwirkend.

## Leaderboard

Axum liefert statische Webdateien, HTTP-gzip, Windows-Download und eine API aus.
SQLite liegt im persistenten Docker-Volume; Port 48763 → 8080 bleibt bestehen.
Eine gemeinsame Tabelle enthält Browser/Desktop und alle Schwierigkeiten; Checkboxen blenden Kategorien aus. Nach dem Sieg folgt
freiwillig ein Namensformular auf der Website. Offline ist kein Eintrag möglich,
das Spiel selbst bleibt spielbar. Die Desktop-Adresse ist konfigurierbar.

Einmalige Partie-Tokens binden Plattform, Schwierigkeit und Regelversion; der
Server prüft Namen, Dauer, Online-Zeit und doppelte Einträge. Er verifiziert nicht
die komplette Spielsimulation. Die Prototyp-Bestenliste ist deshalb kein
manipulationssicherer Wettbewerb. API und Grenzen: [server/README.md](../server/README.md).

## Prüfung und offene Auslieferung

```sh
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --manifest-path server/Cargo.toml
node --test server/tests/leaderboard.test.mjs
```

Tests decken Tag/Nacht/Wolkenausbeute, Phasengrenzen ohne Renderframes, Treffer-
und Verfallsregeln, Ressourcenabbuchung, fortlaufende Chargen, Upgrades, UI,
Plattformfenster, Sortierung, Persistenz und HTTP-Auslieferung ab. Der Referenzbot
prüft weiterhin einen vollständigen Sieg ohne geschenkte Ressourcen, mit zwei
Reaktorladungen. Die aktualisierte Kalibrierung und 768 gemessene Partien stehen in
[BALANCING_RESULTS.md](BALANCING_RESULTS.md); die Marktanalyse in
[MARKET_ANALYSIS.md](MARKET_ANALYSIS.md). Das reale Fensterverhalten muss auf echtem Windows und Touch-Eingaben müssen
auf einem Mobilgerät geprüft werden; Cross-Compilation und native Tests ersetzen
diese Plattformprüfung nicht.
