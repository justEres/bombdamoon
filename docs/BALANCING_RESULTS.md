# Gemessene Spielwege

Erzeugt mit `cargo test balance_report -- --ignored --nocapture`.
32 Seeds je Fall (seed × 7919), feste 0,1-s-Simulation, Bedienentscheidungen alle 5 s.
Keine geschenkten Ressourcen; Bau, Upgrades, Brennstoff, Handel und Raketen über GameAction.
Browser-Autopilot trifft nach maximal 5 s durch Game.step.
Wolken überdecken nach 3 s die Sonne, bleiben bis zum Abschuss und kehren nach jeder Nacht zurück.

| Modus | Strategie | Wolke | Min. | Median | Max. | Siege | Wolkenschüsse Ø | Schatten s Ø | Rückkehrtage Σ |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| Leicht | Reaktor | abschießen | 9.83 | 10.92 | 11.08 | 32/32 | 0.38 | 3.3 | 1 |
| Leicht | Reaktor | ignorieren | 9.83 | 10.92 | 11.42 | 32/32 | 0.00 | 37.7 | 20 |
| Leicht | Solar | abschießen | 9.25 | 9.25 | 10.92 | 32/32 | 0.34 | 2.5 | 2 |
| Leicht | Solar | ignorieren | 9.25 | 9.25 | 9.50 | 32/32 | 0.00 | 25.0 | 12 |
| Normal | Reaktor | abschießen | 12.83 | 12.83 | 14.42 | 32/32 | 0.59 | 10.1 | 4 |
| Normal | Reaktor | ignorieren | 12.83 | 12.83 | 14.50 | 32/32 | 0.00 | 95.2 | 57 |
| Normal | Solar | abschießen | 11.33 | 11.50 | 13.50 | 32/32 | 0.56 | 4.1 | 1 |
| Normal | Solar | ignorieren | 11.33 | 11.50 | 18.83 | 32/32 | 0.00 | 93.2 | 56 |
| Schwer | Reaktor | abschießen | 15.67 | 18.08 | 26.17 | 32/32 | 0.81 | 98.0 | 81 |
| Schwer | Reaktor | ignorieren | 15.67 | 17.62 | 29.25 | 32/32 | 0.00 | 235.7 | 179 |
| Schwer | Solar | abschießen | 15.42 | 16.75 | 22.08 | 32/32 | 0.91 | 30.5 | 26 |
| Schwer | Solar | ignorieren | 15.42 | 18.25 | 39.83 | 32/32 | 0.00 | 383.7 | 298 |

## Vergleich gleich langer Tag-/Nachtphasen auf Normal

Alle übrigen Regeln und derselbe Controller bleiben gleich. 32 Seeds je Fall.

| Modus | Strategie | Wolke | Min. | Median | Max. | Siege | Wolkenschüsse Ø | Schatten s Ø | Rückkehrtage Σ |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| Normal (30 s) | Reaktor | abschießen | 12.58 | 12.83 | 15.92 | 32/32 | 0.84 | 30.0 | 31 |
| Normal (30 s) | Reaktor | ignorieren | 12.58 | 13.00 | 17.58 | 32/32 | 0.00 | 153.2 | 151 |
| Normal (30 s) | Solar | abschießen | 11.00 | 11.58 | 13.00 | 32/32 | 0.88 | 4.6 | 3 |
| Normal (30 s) | Solar | ignorieren | 11.58 | 11.83 | 32.58 | 32/32 | 0.00 | 225.4 | 228 |
| Normal (45 s) | Reaktor | abschießen | 12.83 | 12.83 | 14.42 | 32/32 | 0.59 | 10.1 | 4 |
| Normal (45 s) | Reaktor | ignorieren | 12.83 | 12.83 | 14.50 | 32/32 | 0.00 | 95.2 | 57 |
| Normal (45 s) | Solar | abschießen | 11.33 | 11.50 | 13.50 | 32/32 | 0.56 | 4.1 | 1 |
| Normal (45 s) | Solar | ignorieren | 11.33 | 11.50 | 18.83 | 32/32 | 0.00 | 93.2 | 56 |
| Normal (60 s) | Reaktor | abschießen | 13.08 | 13.08 | 14.00 | 32/32 | 0.47 | 2.4 | 0 |
| Normal (60 s) | Reaktor | ignorieren | 13.08 | 13.08 | 13.42 | 32/32 | 0.00 | 52.2 | 19 |
| Normal (60 s) | Solar | abschießen | 11.08 | 11.83 | 13.08 | 32/32 | 0.31 | 3.2 | 1 |
| Normal (60 s) | Solar | ignorieren | 11.08 | 11.83 | 16.00 | 32/32 | 0.00 | 37.4 | 14 |

Zwei bezahlte Reaktorladungen je Kernroute; Solar lässt nur Reaktorbau und dessen Laufzeit-Upgrade aus. Sechs Panels, Mine Stufe 2 und Zentrifuge Stufe 3 bilden den gemeinsamen Plan. Die letzten Solar-Upgrades sind optional, falls der Sieg früher eintritt. Kein zukünftiger Kurs ist bekannt; alle 5 s wird nur Energie oberhalb der Betriebsreserve verkauft.

## Beispiel: Normal, Seed 7919, Reaktor, Wolken abschießen

```text
0s: Build(Solar)
0s: Build(Solar)
0s: Build(Solar)
0s: Build(Mine)
20s: Build(Solar)
35s: Build(Solar)
50s: Upgrade { secondary: false }
100s: Build(Solar)
120s: Build(Centrifuge)
200s: Build(Reactor)
200s: Veredelung gestartet
230s: Upgrade { secondary: false }
245s: Reaktorladung 1
245s: Veredelung gestartet
265s: Upgrade { secondary: false }
285s: Upgrade { secondary: false }
295s: Upgrade { secondary: true }
300s: Veredelung gestartet
305s: Upgrade { secondary: true }
310s: Upgrade { secondary: false }
320s: Reaktorladung 2
340s: Rakete 1 (4 U235)
380s: Veredelung gestartet
440s: Veredelung gestartet
495s: Rakete 2 (4 U235)
505s: Veredelung gestartet
560s: bezahlter Wolkenschuss
570s: Veredelung gestartet
585s: Rakete 4 (4 U235)
630s: Veredelung gestartet
675s: Rakete 5 (4 U235)
695s: Veredelung gestartet
760s: Veredelung gestartet
765s: Rakete 6 (4 U235)
Sieg nach 770.0 Sekunden
```
