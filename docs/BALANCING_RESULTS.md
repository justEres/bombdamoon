# Gemessene Spielwege

Erzeugt mit `cargo test balance_report -- --ignored --nocapture`.
32 Seeds je Modus, feste 0,1-s-Simulation, Bedienentscheidungen alle 5 s.
Keine geschenkten Ressourcen, alle Käufe über GameAction.
Referenz-Script: `src/game/balance_report.rs`.

| Modus | Strategie | Min. | Median | Max. | Siege | kompletter Ausbauplan |
|---|---|---:|---:|---:|---:|---:|
| Leicht | mit Reaktor | 11.22 | 11.22 | 12.22 | 32/32 | 32/32 |
| Leicht | ohne Reaktor | 9.55 | 9.55 | 10.55 | 32/32 | 32/32 |
| Normal | mit Reaktor | 14.13 | 14.30 | 15.30 | 32/32 | 32/32 |
| Normal | ohne Reaktor | 12.47 | 12.63 | 13.72 | 32/32 | 32/32 |
| Schwer | mit Reaktor | 16.63 | 17.84 | 18.72 | 32/32 | 32/32 |
| Schwer | ohne Reaktor | 17.38 | 18.05 | 19.22 | 32/32 | 24/32 |

Alle Reaktor-Spielwege verbrauchen tatsächlich zwei bezahlte Brennstoffladungen.
Ohne-Reaktor-Spielwege lassen Bau und Laufzeit-Upgrade des Reaktors aus; alle anderen
Schritte sind gleich. Ein unvollständiger Ausbauplan bei bereits erreichtem Sieg
ist kein verlorener Lauf. Diese Wege sind Referenzen, kein Beweis für eine optimale Strategie.

## Markt: tatsächliche Rust-Regeln

128 Seeds × 7.200 Sekunden, 921600 Kursticks.

- Mittlerer Spotkurs: 0.9986.
- 5.–95. Preisperzentil: 0.704–1.299.
- Phasenmedian: 125 Sekunden; Mittel: 129.1 Sekunden.
- 10.–90. Phasenperzentil: 14–249 Sekunden.

Phasen werden nur für die Messung mit ±0,025 Hysterese gezählt.
Unvollständige Anfangs-/Endphasen werden nicht in die Phasenlängen aufgenommen.
Diese Auswertung greift nicht in die Kursgenerierung ein.

## Beispiel: Normal, Seed 7919, mit Reaktor

```text
0s: Build(Solar)
0s: Build(Solar)
0s: Build(Solar)
0s: Build(Mine)
45s: Build(Solar)
80s: Build(Solar)
110s: Upgrade { secondary: false }
130s: Build(Solar)
185s: Build(Centrifuge)
205s: Veredelung gestartet
250s: Veredelung gestartet
295s: Veredelung gestartet
340s: Veredelung gestartet
385s: Veredelung gestartet
415s: Build(Reactor)
415s: Reaktorladung 1
435s: Veredelung gestartet
475s: Reaktorladung 2
480s: Upgrade { secondary: false }
480s: Upgrade { secondary: false }
480s: Rakete 1 (4 U235)
490s: Upgrade { secondary: false }
500s: Upgrade { secondary: true }
515s: Veredelung gestartet
535s: Upgrade { secondary: true }
535s: Upgrade { secondary: false }
575s: Veredelung gestartet
615s: Rakete 2 (4 U235)
635s: Veredelung gestartet
675s: Rakete 3 (4 U235)
695s: Veredelung gestartet
735s: Rakete 4 (4 U235)
755s: Veredelung gestartet
815s: Veredelung gestartet
855s: Rakete 5 (4 U235)
Sieg nach 858.0 Sekunden
```
