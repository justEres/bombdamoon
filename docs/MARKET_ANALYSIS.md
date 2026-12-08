# Strommarkt: lange Sitzungen und neue Zeitskala

Die Auswertung benutzt die tatsächlichen Rust-Klassen `Market` und `Weather`,
keinen getrennten Python-Nachbau. Gemessen wurden 64 Seeds über je zwei Stunden,
insgesamt 128 Stunden. Sechs vollständige Verläufe sind als CSV und Diagramm
vorhanden. Die Wolke wird in diesem Markt-Stresstest absichtlich nicht entfernt;
das misst auch dauerhaft bewölkte Tage. Wirtschaftliche Partien mit bezahltem
Wolkenabschuss stehen separat in [BALANCING_RESULTS.md](BALANCING_RESULTS.md).

## Entscheidung

Der Kurs aktualisiert sich jetzt alle **0,5 Sekunden**, eine Kerze dauert
**3 Sekunden**; 40 sichtbare Kerzen zeigen zwei Minuten. Das reagiert schneller,
ohne die Simulationsfrequenz oder die Gebäude-Uhren zu beschleunigen.

Die vorherige Feder-Gleichung wurde durch einen zufälligen, zeitlich korrelierten
Trend mit sanfter Rückkehr um 1 ersetzt. Richtung und Dauer sind damit nicht
mehr an eine charakteristische Schwingungsperiode gebunden. Kurzfristige
Gegenbewegungen und Nachrichten-Sprünge bleiben unabhängig davon erhalten.

Tag, Nacht und Bewölkung verändern nur die Zufallsstärke, niemals einen
vorgeschriebenen Zielpreis für die Tagesphase. Größere Kurse sind zum Verkaufen,
kleinere zum Kaufen gut. Sofortiger Hin-und-her-Tausch bleibt durch Gebühren und
Ganzzahlrundung verlustbehaftet; die Tests prüfen das für alle Schwierigkeiten.

## Messergebnis des gesamten Verlaufs

| Messgröße | Vorher | Jetzt |
|---|---:|---:|
| mittlerer Kurs | 1,0000 | 1,0016 |
| 5.–95. Preisperzentil | 0,505–1,492 | 0,677–1,326 |
| Messpunkte unmittelbar an den Preisgrenzen | 4,94 % | 0,37 % |
| sichtbare Kerzen-Richtungswechsel pro Minute | 4,31 | 6,98 |
| längste gemessene gleichgerichtete Kerzenserie | 135 s | 69 s |
| Median einer Hoch-/Tiefphase um Kurs 1 (±0,05) | 137 s | 70 s |
| Anteil steigender Tagesticks | 50,1 % | 49,8 % |
| Anteil steigender Nachtticks | 49,8 % | 49,7 % |

Die Vorher-Konfiguration umfasst 30-s-Phasen, 1-s-Ticks und 5-s-Kerzen, die neue
45-s-Normalphasen, 0,5-s-Ticks und 3-s-Kerzen. Es ist ein Vergleich der vollständigen
Konfigurationen, keine isolierte Kausalanalyse einzelner Parameter. Der Verlauf
wird nirgends anhand dieser Statistik zurechtgerückt.

Richtungswechsel ignorieren nahezu unveränderte Kerzen (Differenz ≤ 0,004).
Phasen um Kurs 1 werden nur für die Messung mit ±0,05 Hysterese gezählt; die
Preisgenerierung kennt diese Zone nicht. „An der Grenze“ bedeutet maximal
0,005 Abstand zu 0,45 beziehungsweise 1,65. Die Grenzen bleiben Fangnetze,
keine regelmäßigen Kursziele. Statistische Nähe zu 50 % garantiert keine
abwechselnden Gewinne und Verluste in jeder einzelnen Sitzung.

## Ist die Nacht wirklich unruhiger?

In den sechs exportierten Verläufen beträgt die mittlere absolute Bewegung
pro Spielsekunde bei freier Sonne **0,0060**, bei Bewölkung **0,0088** und
nachts **0,0137**. Die Nacht bewegt sich damit etwa **2,27-mal** so stark wie ein
klarer Tag. Die Eingangsstärken 0,55 / 1,20 / 2,20 sind Parameter des Zufalls,
nicht eine versprochene lineare Rendite oder eine sofortige Preisskalierung.
Das Nacht-Momentum ist kleiner: Bewegungen können schneller ihre Richtung ändern.

Die Nacht-/Tag-Gesamtrate des Stresstests liegt nur bei 1,63, weil dessen Wolke
bis zum Ende bleibt und die meisten späteren Tage bewölkt sind. Dieser Unterschied
wird hier ausdrücklich ausgewiesen, statt bewölkte und klare Tage zu verwechseln.

## Visuelle Prüfung

- [Sechs vollständige Zwei-Stunden-Sitzungen](analysis/market-sessions.png)
- [Vorher/Nachher und neue Kerzen im Detail](analysis/market-before-after.png)
- Vektorversionen: [Sitzungen](analysis/market-sessions.svg),
  [Vergleich](analysis/market-before-after.svg)

Die Gesamtansichten zeigen unterschiedlich lange Trends, Gegenbewegungen,
ruhige Strecken und plötzliche Sprünge. Es gibt weiterhin größere Auf- und
Abwärtsphasen; reine Tick-Zufallszahlen ohne zusammenhängende Bewegungen wären
für einen Strommarkt ebenso wenig interessant. Die neue Abstimmung erreicht
mehr lokale Wechsel und deutlich weniger künstlich flache Limitphasen.

## Erneut messen

```sh
BOMBDAMOON_RESEARCH_LABEL=after cargo test --locked market_research -- --ignored --nocapture
python3 scripts/plot-market.py
```

Das Testwerkzeug schreibt CSV/JSON unter `docs/analysis/`. Das Plot-Skript benutzt
Matplotlib und verändert keine Spielregeln. Die archivierten `before`-Dateien
zeigen den damaligen Quellstand und werden nicht vom aktuellen Modell neu erzeugt.
