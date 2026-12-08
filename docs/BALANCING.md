# Balancing: Bomb da moon

## Ziel und Messmethode

Normal soll einen nachvollziehbaren Fabrikaufbau in etwa **12–15 Minuten aktiver
Spielzeit** ermöglichen; Leicht etwa 9–12, Schwer etwa 18–22 Minuten. Das sind
Orientierungen für Spielwege, keine erzwungenen Mindestzeiten oder Garantien für
jeden Seed. Solarwirtschaft, Uranabbau, Veredelung, optionale Kernkraft und mehrere
Mondtreffer sollen zusammen einen verständlichen Ablauf bilden.

Die aktuelle Messung benutzt `Game::step` mit echten 0,1-s-Schritten und
`GameAction` für alle Käufe, Upgrades, Brennstoffe, Verkäufe und Raketen. Es gibt
keine geschenkten Ressourcen und keine direkten Test-Treffer. Der tatsächliche
Browser-Autopilot benötigt bis zu fünf Sekunden bis zum Ziel. Ein Desktop-Spieler
muss zusätzlich selbst treffen; dessen Trefferrate wird hier nicht behauptet.

Je 32 Seeds werden für 3 Schwierigkeiten × 2 Wirtschaftsrouten × 2
Wolkenentscheidungen gemessen: **384 Partien**. Weitere 384 Partien vergleichen
Normal mit 30, 45 und 60 Sekunden je Phase. Die 45-s-Referenz ist dabei bewusst
noch einmal enthalten. Der vollständige Bericht mit Minima, Medianen, Maxima,
bezahlten Wolkenschüssen und tatsächlichen Schattenzeiten steht in
[BALANCING_RESULTS.md](BALANCING_RESULTS.md).

## Was geändert wurde und weshalb

Der alte Referenzspieler ließ die Mine endlos laufen, schaltete Chargen manuell
und meldete nie eine tatsächlich bedeckte Sonne. Seine Wetter-Messung war deshalb
zu optimistisch; selbst dieser Stand benötigte auf Normal ungefähr 19,85 Minuten
mit Reaktor und 27,50 Minuten ohne Reaktor. Die historischen sonnigen Werte von
14,30/12,63 Minuten gelten nicht für das neue Wetter.

Ein Panel produziert jetzt **2 Energie/s je Stufe bei freier Sonne** statt 1.
Mit gleich langen Tagen und Nächten und 10 % Nachtproduktion ergibt das ohne
Wolken im Mittel `2 × (1 + 0,1) / 2 = 1,1 Energie/s`, zuvor nur 0,55.
Der Start kostet unverändert `3 × 80 + 100 = 340`: Mit 360 Startgeld bleiben nach
drei Panels und einer Mine 20 Geld. Am Tag liefern die Panels 6 Energie/s, die
Mine verbraucht 1; nachts liefern sie zusammen 0,6. Ein Vorrat und gelegentliches
Abschalten der Mine sind deshalb wirtschaftliche Entscheidungen.

Die Referenz hält einen Uranvorrat für zwei Veredelungen und die noch geplanten
Reaktorladungen. Ist bereits genug Uran für eine Veredelung da und weniger als
120 Energie vorhanden, pausiert sie die Mine. Ohne dieses Verhalten verbrennt
eine dauernd laufende Mine bei anhaltender Bewölkung den knappen Strom, obwohl
bereits reichlich ungenutztes Uran im Lager liegt. Im ersten Messlauf scheiterten
deshalb auf Schwer 4/32 Reaktor- und 9/32 Solarwege mit ignorierter Wolke an der
60-Minuten-Messgrenze. Mit dem Vorratsverhalten gewinnen alle Fälle. Dieses
Verhalten ist ein Beispiel für nachvollziehbare Bedienung, kein versteckter Bonus.

## Stückkosten und Erträge auf Normal

Start: **360 Geld**, keine Energie oder Isotope. 12 Bauplätze, maximal 5 Stufen.
Der Mond hat 200 HP; 1 U235 verursacht 10 Schaden: **20 U235** müssen den Mond
erreichen. Wolkenschüsse und Reaktorbrennstoff kommen zusätzlich dazu.

| Gebäude | Baupreis | Leistung auf Stufe 1 | Kosten je Betrieb/Charge |
|---|---:|---|---|
| Solar | 80 | 2 Energie/s Tag, 0,2 nachts, 0,6 unter Wolke | keine |
| Mine | 100 | 1 U238/s | 1 Energie/s |
| Zentrifuge | 260 | 1 U235 pro 45 s | 100 Energie + 120 U238 |
| Reaktor | 360 | 12 Energie/s für 60 s = 720 Energie | 40 U238 + 1 U235 |

Solar und Mine skalieren ihre Produktion linear mit der Primärstufe; die Mine
auch ihren Energiebedarf. Die Zentrifuge liefert ihre Primärstufe an U235 je
Charge, der Reaktor skaliert seine Energieproduktion entsprechend. Seltenes
Minen-U235 (0,01 % je Betriebssekunde) bleibt ein Bonus, keine Voraussetzung.

Primär-Upgrades kosten den Grundbaupreis × 1,00 / 1,50 / 2,25 / 3,25, jeweils
zusätzlich. Sekundär-Upgrades kosten davon 65 %. Zentrifugentempo wird je Stufe
mit 0,8 multipliziert; Reaktorlaufzeit mit 1,2. Eine bereits bezahlte Charge
behält beim Upgrade ihre ursprünglichen Werte; die nächste nutzt das Upgrade.
Ausschalten beendet keine bezahlte Charge, verhindert aber die nächste Zahlung.
Abriss erstattet 50 % des tatsächlich investierten Geldes, keine Brennstoffe.

| Investition | Wirtschaftliche Rechnung ohne Wartezeit und Kursrisiko |
|---|---|
| Solar Stufe 1 | `80 / (1,1 × 0,98) = 74,21 s` Amortisation bei Spot 1, gleich langen klaren Phasen |
| Mine 1→2 | doppeltes Uran und doppelter Strombedarf; weiter 1 Energie je U238 |
| Veredelung | einschließlich Förderung 220 Energie je Charge; 220 / 110 / 73,33 je U235 auf Stufe 1 / 2 / 3 |
| Reaktor Stufe 1 | 720 Ertrag minus 260 Brennstoffäquivalent bei Veredelung 1 = 460 Energie vor Baukosten |
| Reaktor bei Veredelung 3 | 720 minus `(40 + 220/3)` = 606,67 Energie vor Baukosten |
| Reaktor Laufzeit 1→2 | 234 Geld für zusätzliche 144 Energie je Charge; bei Spot 1 ungefähr 1,66 Chargen bis zur Amortisation |

Hohe Upgrades sparen Bauplätze; sie sind keine Siegpflicht. Sechs Panels, eine
Mine, eine Zentrifuge und optional ein Reaktor belegen acht beziehungsweise neun
der zwölf Plätze. Die Referenz baut zunächst Solar aus, bringt die Mine auf Stufe 2,
baut Zentrifuge und gegebenenfalls Reaktor und erreicht Veredelung Stufe 3.
Die Reaktorroute bezahlt tatsächlich zwei Brennstoffladungen und zeigt beide
sekundären Upgrade-Achsen. Alle fünf Sekunden wird Energie oberhalb der Reserve
verkauft. Der Controller kennt keine zukünftigen Kurse.

## Wolken: eine echte Kostenentscheidung

Nach drei vollständigen geschützten Tag-/Nachtzyklen können tagsüber Wolken
entstehen (15 % Wahrscheinlichkeit pro ungeschütztem Tag). Eine Wolke erreicht
nach ungefähr drei Sekunden die Sonne und bleibt bis zum Abschuss. Nachts ist
sie verborgen; am nächsten Tag kehrt dieselbe Wolke zurück. Die Simulation bildet
dies ausdrücklich ab. Ein Abschuss kostet **1 U235** und gewährt erneut drei
vollständige geschützte Zyklen. Ein Abschuss erzeugt keinen Mondschaden.

Bei sechs Panels Stufe 1 kostet der Schatten tagsüber `6 × 2 × 0,7 = 8,4`
Energie/s. Auf Veredelungsstufe 3 kostet ein Ersatz-U235 rechnerisch 73,33 Energie,
also etwa **8,73 s tatsächlich vermiedenen Tagesschatten**, zusätzlich zur
Chargenwartezeit und zum Raketenflug. Auf Stufe 1 sind es 26,19 s. Das ist eine
Opportunitätsrechnung, kein sofortiger Geldgewinn: Die Fabrik braucht zuerst die
Ressourcen für die Ersatzcharge. Drei geschützte Normalzyklen dauern 270 s und
enthalten insgesamt 135 s Tageszeit. Selbst nur 90 s vermiedener Tagesschatten
entsprechen bei sechs Panels 756 Energie. Nachts spart ein Wolkenschuss keine
Solarenergie; kurz vor dem Sieg kann das U235 im Mond sinnvoller sein.

Gemessen werden deshalb zwei klare Randentscheidungen: jede mögliche Wolke
mit einer bezahlten Einzelladung abschießen oder konsequent ignorieren. Eine
situativ kluge Entscheidung kann besser sein. Insbesondere macht ein Schuss
kurz vor dem Sieg den Lauf gelegentlich langsamer. Auf Normal wächst beim
Solarweg das Maximum mit ignorierter Wolke von 13,50 auf 18,83 Minuten, auf
Schwer von 22,08 auf 39,83. Diese langen Läufe sind sichtbar dokumentierte Folgen
der gewählten Strategie; sie gehören nicht zu einer garantierten 15-Minuten-Zusage.

## Schwierigkeiten und Phasenlänge

| Modus | Startgeld | Baupreise | Upgradepreise | Veredelungszeit | Marktamplitude | Gebühr je Richtung | Tag / Nacht |
|---|---:|---:|---:|---:|---:|---:|---|
| Leicht | 420 | ×0,65 | ×0,65 | ×0,80 | ×1,20 | 0 % | 50 / 50 s |
| Normal | 360 | ×1,00 | ×1,00 | ×1,00 | ×1,00 | 2 % | 45 / 45 s |
| Schwer | 300 | ×1,45 | ×1,65 | ×1,55 | ×0,80 | 8 % | 40 / 40 s |

Schwer bekommt bewusst längere Veredelung (69,75 s auf Grundstufe statt 56,25 s
beim früheren Faktor 1,25). Das verschiebt den Reaktor-Median mit Wolkenschüssen
von 16,75 auf 18,08 Minuten. Schneller fokussierte Solarwege bleiben möglich.

Auf Normal erreicht die Reaktorroute mit Wolkenschüssen bei 30 / 45 / 60 s je
Phase die Mediane **12,83 / 12,83 / 13,08 Minuten**, mit Maxima
**15,92 / 14,42 / 14,00 Minuten**. 45 s vermeiden die längeren Wartefenster von
60 s und reduzieren gegenüber 30 s die Häufigkeit geschützter/früher
Wolkengelegenheiten. Außerdem ist die Zielbewegung auf großen Desktopfenstern
fairer: bei ungefähr 4.200 Pixeln Weg braucht der Mond in 30 s etwa 140 px/s,
so schnell wie die Rakete; bei 45 s sind es etwa 93 px/s. Die Browser-Zeiten
belegen keine manuelle Desktop-Trefferrate. Leicht gibt mit 50 s mehr Zeit zum
Zielen, Schwer mit 40 s weniger. Alle drei behalten das gleiche Tag-/Nachtverhältnis.

## Aktuelle Ergebnisse

| Modus | Reaktor, Wolken abschießen | Solar, Wolken abschießen | Reaktor, ignorieren | Solar, ignorieren |
|---|---:|---:|---:|---:|
| Leicht | 10,92 min | 9,25 min | 10,92 min | 9,25 min |
| Normal | 12,83 min | 11,50 min | 12,83 min | 11,50 min |
| Schwer | 18,08 min | 16,75 min | 17,62 min | 18,25 min |

**Alle 384 Partien gewinnen**, ebenso alle Phasenvergleichsfälle. Normal mit
Reaktor und Wolkenabwehr liegt in dieser Stichprobe zwischen 12,83 und 14,42
Minuten. Der Solarweg spart Brennstoff und Baukosten und ist teilweise schneller;
Kernkraft liefert dafür wetterunabhängigen Strom und einen sichtbaren
Investitionsschub. Beide Wege sind spielbar. Die feste Referenz ist kein Beweis
für eine optimale Strategie oder eine genaue menschliche Spielzeit.

## Markt und erneute Prüfung

Der Markt hat Bezugspunkt 1, einen zufälligen geglätteten Trend ohne feste
harmonische Periode und kurzfristige Gegenbewegungen. Wetter steuert die
Schwankungsstärke, keine vorgeschriebene Kursrichtung. Kursticks kommen alle
0,5 s, Kerzen alle 3 s, der Chart zeigt 40 Kerzen. Kauf kostet Spot × (1 + Gebühr),
Verkauf liefert Spot × (1 − Gebühr); die empfangene Währung wird abgerundet.
Die gemessenen Kursreihen und Grafiken liegen in [analysis](analysis/).

```sh
cargo test
cargo test balance_report -- --ignored --nocapture
```

Der reguläre Referenztest prüft je 32 Normal-Seeds mit beiden Wirtschaftsrouten
und beiden Wolkenentscheidungen einschließlich tatsächlichem Schatten,
bezahlten Abschüssen und Rückkehr persistenter Wolken. Der ignorierte Messlauf
erzeugt den vollständigen Spielzeitenbericht neu. Alle Stellschrauben stehen in
`src/balance.rs`; der reproduzierbare Bedienplan in `src/game/balance_report.rs`.
