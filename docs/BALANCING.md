# Balancing: Bomb da moon

## Ziel und Vorgehen

Normal soll den Prototyp in etwa **12–15 Minuten aktiver Spielzeit** zeigen:
Solarwirtschaft → Uranabbau → Chargen veredeln → Atomstrom als Investition →
mehrere Raketen und alle Mondstufen. Pausen zählen nicht dazu. Das ist ein
Ziel für einen nachvollziehbaren Referenz-Spielweg, keine erzwungene Mindestzeit.
Bessere Entscheidungen dürfen schneller sein; reines Warten darf kein Pflichtteil sein.

Das Konzept wurde **vor der Umsetzung** festgehalten und anschließend anhand
der tatsächlichen Rust-Spielregeln kalibriert. Die Tabellen zeigen die Endfassung;
der Messabschnitt dokumentiert die überprüften Spielwege. Zufall, Bedienpausen
und andere Strategien bleiben Unterschiede, die weitere Spieltests brauchen.

## Was bisher schief lief

- `Preis *= 1 + Zufall` hat keinen Bezugspunkt. Selbst symmetrischer Zufall
  hat eine negative mittlere logarithmische Rendite (`log(1+x) < x`), kann also
  lange abwärts laufen. Eine Untergrenze repariert keinen ausgewogenen Markt.
- Vier neue Solarpanels kosteten so viel wie ein Upgrade von Stufe 1 auf 2,
  lieferten aber vier statt einer zusätzlichen Produktionseinheit. Das machte
  frühe Upgrades wirtschaftlich unattraktiv.
- Minen-Upgrades erhöhten den Energiebedarf von 1 auf 4, 8, 12, 16/s, aber
  die Förderung nur auf 2, 3, 4, 5/s. Das bestrafte die Investition.
- Ohne durchgerechneten U235-Bedarf konnte der Reaktor Siegmaterial verbrennen,
  ohne dass klar war, wann sich der Umweg lohnt.

## Markt: längere Trends mit zufälligen Gegenbewegungen und Sprüngen

Der langfristige Bezugspunkt bleibt 1. Zusätzlich zum langsamen, gedämpften
Trend gibt es jetzt einen kurzlebigen Zufallstrend und unregelmäßige Nachrichtenstöße.
Dadurch steigt/fällt der Kurs innerhalb einer Marktphase häufig in Gegenrichtung,
anstatt nahezu eine Sinuswelle abzulaufen. Pro Sekunde:

```text
omega = pi / 180
v += -omega² * x - 2 * 0.004 * v + uniform(-0.00065, +0.00065)
x += v
short_v = 0.65 * short_v + uniform(-0.009, +0.009)
short_x += short_v - 0.035 * short_x
mit 4 % Wahrscheinlichkeit: short_x += uniform(-0.065, +0.065)
Spotpreis = clamp(1 + Amplitude * (x + short_x + uniform(-0.001, +0.001)), 0.45, 1.65)
```

Alle Parameter stehen in `src/balance.rs`. Nachrichten haben beide Vorzeichen,
keinen Zeitplan und erlauben auch längere ruhige Strecken. Der Starttrend erhält
zufällige Richtung und Betrag `omega * 0.20`. Die charakteristische langsame
Halbwelle bleibt 180 Sekunden; kurzfristige Gegenbewegungen können den Kurs
schon früher wieder über/unter 1 bringen.

Aktuelle Messung: 128 Seeds × 2 Stunden, Normal, 921.600 Kursticks.
Durchschnittspreis **0,9986**, 5.–95. Preisperzentil **0,704–1,299**.
Mit ±0,025 Hysterese: Phasenmedian **125 s**, Mittel **129,1 s**,
10.–90. Perzentil **14–249 s**. Die kürzeren Phasen sind jetzt ausdrücklich
gewünschte Gegenbewegungen; die Messzone steuert den Kurs nicht.
Ein Seed macht einen Lauf reproduzierbar; neue Partien erhalten neue Seeds.

Der Kaufkurs ist `Spot * (1 + Gebühr)`, der Verkaufskurs
`Spot * (1 - Gebühr)`. Beide werden in der Handelsvorschau ausgewiesen. Dadurch
ist ein niedriger Kurs gut zum Kaufen, ein hoher gut zum Verkaufen; sofortiges
Hin-und-her-Tauschen druckt kein Geld. Nur die erhaltene Währung wird abgerundet.

## Normal: Stückkosten der Endfassung

Start: **360 Geld**, keine anderen Ressourcen. 12 Slots, 5 Stufen.
Mond: **200 HP**, 10 Schaden je U235 → **20 U235** für den Sieg.
Fünf Raketen zu je 4 U235 zeigen die fünf HP-Stufen besonders gut; andere
Ladungen bleiben erlaubt.

| Gebäude | Baupreis | Grundproduktion / Charge | Ressourceneinsatz |
|---|---:|---|---|
| Solar | 80 | 1 Energie/s × Stufe, immer aktiv | keiner |
| Uranmine | 100 | 1 U238/s × Stufe, Start/Stop | 1 Energie/s × Stufe |
| Zentrifuge | 260 | 1 U235 × Effizienzstufe pro 45 s | 100 Energie + 120 U238 einmalig |
| Atomkraftwerk | 360 | 12 Energie/s × Stufe für 60 s | 40 U238 + 1 U235 einmalig |

Seltenes U235 aus der Mine bleibt ein Bonus (0,01 % je Betriebssekunde),
niemals Voraussetzung für einen funktionierenden Spielweg.

### Upgrades und Slots

Zusätzliche Primär-Upgrades von 1→2, 2→3, 3→4, 4→5 kosten den jeweiligen
Baupreis mal **1,00 / 1,50 / 2,25 / 3,25**, auf ganze Geldbeträge aufgerundet.
Bei Solar: 80 / 120 / 180 / 260. Gesamtkosten Stufe 5: 720 für 5 Energie/s.
Ein neues Panel ist anfangs günstiger als hohe Stufen, Upgrades sparen Slots.

Sekundär-Upgrades kosten 65 % dieser Beträge. Zentrifugenzeit jeweils ×0,8;
Reaktorlaufzeit jeweils ×1,2. Die erste Tempo-Investition spart 9 Sekunden pro
Charge, die erste Laufzeit-Investition bringt 144 zusätzliche Energie je Brennstoff.
Primär-Upgrades bleiben während einer bezahlten Charge gesperrt: Eine bereits
bezahlte Charge darf durch ein Last-Minute-Upgrade nicht nachträglich wachsen.

Abriss erstattet 50 % des tatsächlich bezahlten Geldes, keine Brennstoffe.

### Wirtschaftliche Rechnung

- Solar Stufe 1 amortisiert sich bei Spot 1 und 2 % Verkaufsgebühr in
  `80 / 0,98 = 81,63 s` verkaufter Produktion.
- Mine 1→2 verdoppelt Durchsatz und Strombedarf. Energie je U238 bleibt exakt 1;
  das Upgrade ist eine Investition in Geschwindigkeit und Platz, keine Effizienzstrafe.
- Eine Zentrifugencharge kostet wirtschaftlich 220 Energieeinheiten:
  100 direkt und 120 zur Uranförderung. Je U235: Stufe 1 = 220, Stufe 2 = 110,
  Stufe 3 = 73,33. Die Mine ist oft der Engpass, nicht die 45 Sekunden Chargenzeit.
- Ein Reaktor verbraucht auf Zentrifugenstufe 1 wirtschaftlich 260 Energie
  (220 für U235 + 40 für U238) und erzeugt 720. Überschuss: **460 Energie**
  pro Charge vor Baukosten. Bei Zentrifugenstufe 3: nur 113,33 Einsatz, also 606,67
  Überschuss. Das macht frühe Veredelung sinnvoll und Kernkraft später attraktiv.
- Reaktor Stufe 1 + Laufzeit 2: 864 Energie/Charge. Das 234-Geld-Upgrade
  (360 × 0,65) amortisiert sich bei Spot 1 nach etwa 1,66 zusätzlichen Chargen.
- Sieg ohne Reaktor: bei Veredelung Stufe 3 mindestens 7 Chargen = 840 U238
  und 700 direkte Energie, mit 21 erzeugtem U235. Zwei Reaktorladungen brauchen
  insgesamt mindestens 22 U235; acht Chargen liefern 24 und erlauben den Umweg.
- 1.040 U238 für acht Chargen plus zwei Reaktorladungen bedeuten mit einer
  Mine Stufe 2 mindestens 520 aktive Fördersekunden. Bootstrap, anfängliche
  Stufe 1, Chargenende und Flug verlängern diesen theoretischen Mindestbedarf. Der tatsächliche Spielweg mit
  anfänglich kleinen Veredelungsstufen wird deshalb separat gemessen.

### Referenz-Spielweg für die Messung

Mit drei Solarpanels + einer Mine bleiben 20 Geld und netto 2 Energie/s.
Zuerst zwei weitere Solarpanels finanzieren, die Mine auf Stufe 2 bringen und
ein sechstes Panel bauen. Dann die Zentrifuge und den Reaktor finanzieren und nutzen.
Anschließend Veredelung Stufe 2 kaufen.
Danach Veredelung Stufe 3 und zweite Upgrade-Achsen zeigen. Energieüberschüsse
verkaufen, aber einen Vorrat für die nächste Charge behalten. Keine Kurs-Voraussicht,
keine Rare-Drops voraussetzen, keine geschenkten Ressourcen im Messlauf.

## Schwierigkeitsgrade: Parameter der Endfassung

| Modus | Startgeld | Baupreise | Upgradepreise | Veredelungszeit | Marktamplitude | Gebühr je Richtung |
|---|---:|---:|---:|---:|---:|---:|
| Leicht | 420 | ×0,65 | ×0,65 | ×0,80 | ×1,20 | 0 % |
| Normal | 360 | ×1,00 | ×1,00 | ×1,00 | ×1,00 | 2 % |
| Schwer | 300 | ×1,45 | ×1,65 | ×1,25 | ×0,80 | 8 % |

Alle Modi pendeln um denselben Referenzpreis 1. „Schlechterer Markt“ heißt
weniger günstige Extremkurse **und** schlechtere An-/Verkaufskonditionen,
nicht nur ein niedrigerer Preis, der den Energieeinkauf sogar erleichtern würde.
Gebäudefunktion, 20-U235-Siegziel und manuelle Chargen bleiben gleich.
Schwierigkeit wird vor einer neuen Fabrik gewählt und während einer laufenden
Partie gesperrt; eine neue Partie behält die gewählte Schwierigkeit und Lautstärke.


## Ergebnis der Kalibrierung

Der erste Entwurf mit 160 U238 und 140 Energie je Charge erreichte mit einem
funktionsfähigen Solarstart einen Normal-Median von 16,97 Minuten. Eine bloße
Senkung des Uranbedarfs auf 120 half kaum: Häufigere Chargen banden den Strom,
und Investitionen blieben liegen (16,30 Minuten). **120 U238 + 100 Energie**
entspannen beide Engpässe. Der Reaktor wird vor der ersten Effizienz-Investition
gebaut, damit seine erste Stromladung den anschließenden Ausbau finanzieren kann.

Die Endfassung ist mit den wirklichen Rust-Regeln über **192 vollständige
Partien** gemessen (3 Modi × 2 Spielwege × 32 Seeds), nicht mit einer getrennten
Kopie der Wirtschaft. Den automatisch erzeugten Detailbericht einschließlich
Seed-7919-Aktionsfolge enthält [BALANCING_RESULTS.md](BALANCING_RESULTS.md).

| Modus | Median mit Reaktor und beiden Upgrade-Achsen | Median direkter Solarweg |
|---|---:|---:|
| Leicht | 11,22 Minuten | 9,55 Minuten |
| Normal | 14,30 Minuten | 12,63 Minuten |
| Schwer | 17,84 Minuten | 18,05 Minuten |

Alle 192 Partien erreichen den Sieg. Normal mit Reaktor reicht in dieser
Stichprobe von **14,13 bis 15,30 Minuten**. 12–15 Minuten ist damit ein
plausibler Präsentationsrahmen, keine garantierte Zeit jedes Menschen oder Seeds.
Kein Weg nutzt zukünftige Kurse; überschüssiger Strom wird alle fünf Sekunden
verkauft. Geübtes Timing, andere Ausbaupläne und seltene Funde dürfen schneller sein.

Der Reaktor ist eine **Entscheidung**, kein Pflichtkauf: Auf Normal kann ein
konzentrierter Raketenweg etwas schneller sein. Kernkraft zeigt dafür den großen
Strom-/Geldschub und beide zusätzlichen Upgrade-Achsen. Unter den teureren
Schwer-Konditionen lohnt der Ausbauumweg in dieser Referenz bereits zeitlich.
Eine Aussage „alle Strategien sind optimal ausbalanciert“ wäre ohne menschliche
Spieltests nicht belastbar. Die Messung schafft eine nachvollziehbare Ausgangsbasis.

### Alle normalen Upgrade-Kosten

| Gebäude | 1→2 | 2→3 | 3→4 | 4→5 | Gesamtausgabe bis Stufe 5 inklusive Bau |
|---|---:|---:|---:|---:|---:|
| Solar | 80 | 120 | 180 | 260 | 720 |
| Mine | 100 | 150 | 225 | 325 | 900 |
| Zentrifuge, Effizienz | 260 | 390 | 585 | 845 | 2.340 |
| Reaktor, Produktion | 360 | 540 | 810 | 1.170 | 3.240 |
| Zentrifuge, Tempo | 169 | 254 | 381 | 550 | separate Upgrade-Achse |
| Reaktor, Laufzeit | 234 | 351 | 527 | 761 | separate Upgrade-Achse |

Hohe Stufen sind Alternativen bei Platzmangel, keine Pflicht zum Sieg.
Die Kernroute belegt neun der zwölf Slots: sechs Solarpanels, eine Mine,
eine Zentrifuge und einen Reaktor. Drei Slots bleiben für eigene Entscheidungen.
Ein fehlgeplanter Start ohne Solar kann über den kostenlosen Abriss mit
50 % Geldrückzahlung korrigiert werden; Brennstoff wird dabei nicht erstattet.

## Erneut prüfen

```sh
cargo test
cargo test balance_report -- --ignored --nocapture
```

Der erste Befehl prüft unter anderem Gebühren/Rundung, Modus-Sperren,
Chargen-Upgrades, Kurs-Reproduzierbarkeit und Rückkehr über/unter 1 sowie
acht Normal-Referenzläufe mit schnellerem Leicht- und langsamerem Schwer-Lauf.
Der zweite erzeugt den ausführlichen Bericht mit allen 192 Partien und einer
zusätzlichen 128×2-Stunden-Marktauswertung neu.
Alle Balancingwerte und Modusfaktoren stehen in `src/balance.rs`.
