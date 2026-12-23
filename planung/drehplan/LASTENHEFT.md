# Lastenheft: Drehplan

Stand: 2026-12-06. Datenmodell: [`../DATENMODELL.md`](../DATENMODELL.md) (Drehplanversion,
Drehtag, Streifen; Reihenfolge Schritt 4). Vorbild im Verhalten: Yamdu (DATENMODELL, Anhang A,
und der öffentliche Changelog von Yamdu); nichts davon übernommen außer dem Verhalten.

## 1. Zweck

Szenen auf Drehtage verteilen, in Versionen vergleichen und daraus ablesen, wer und was an
welchem Tag gebraucht wird. Quelle für Dispo und Kalender (später).

## 2. Anforderungen

| Nr | Anforderung | Stufe |
|---|---|---|
| DP-01 | Beliebig viele Drehplanversionen mit Namen; höchstens eine ist aktiv. Die erste wird aktiv; wird die aktive gelöscht, ist keine aktiv. Dispo und Berichte nehmen die aktive. | 1 |
| DP-02 | Drehtage in Reihenfolge, je mit Datum (frei, auch leer), Unit (1 bis 255, F-04) und Art (Drehtag, drehfrei, Reisetag); nur Drehtage sind nummeriert und zählen im Day out of Days als Arbeit. | 1 |
| DP-03 | Streifen je Drehtag in Drehreihenfolge: Szene und freie Zeilen (Umzug, Pause, Umbau, Kostümwechsel, Banner), diese mit Notiz, Dauer und „nicht drucken“; das Projekt merkt sich freie Zeilen als Vorlagen. Eine Szene steht je Version höchstens einmal. | 1 |
| DP-04 | Ungeplant: die Einträge des Registers (Szenen und Content Items), die in der Version auf keinem Tag stehen, in der Folge des Registers; Szenen, die nicht mehr im Buch stehen, gekennzeichnet. | 1 |
| DP-05 | Tagessummen: Zahl der Szenen, Länge in Achtelseiten, Vorstopp, geplante Drehdauer; die Zeit der freien Zeilen zählt in die Drehdauer und steht zusätzlich da. | 1 |
| DP-06 | Day out of Days je Figur: Start (SW), Arbeit (W), Ende (WF), Start und Ende an einem Tag (SWF), Halten (H) zwischen zwei Arbeitstagen, außer an Tagen ohne Szene; dazu Arbeitstage, Haltetage, erster und letzter Tag. Gezählt werden Kalendertage: zwei Units am selben Datum sind ein Tag, die Daten stehen in ihrer Folge, ein Tag ohne Datum an seinem Platz im Plan. Figuren der Szene: sprechende aus dem Buch und die stummen des Szenenblatts. | 1 |
| DP-07 | Stripboard im Fenster: Streifen ziehen, zwischen Tagen und in die Ungeplanten; Farbe nach Innen/Außen und Tag/Nacht; Cast-Nummern statt Namen. | 2 |
| DP-08 | Versionen nebeneinander vergleichen (Yamdu: nicht aktive Pläne neben dem aktiven). | 2 |
| DP-09 | Day out of Days auch je Drehort und je Element-Kategorie; Ausgabe als PDF, ODS, XLSX, CSV wie die Berichte (DB-61). | 2 |
| DP-10 | Warnung, wenn eine Szene auf einen Tag fällt, an dem eine feste Besetzung gesperrt ist (Yamdu: Sperrzeiten, auch nur stundenweise). | 3 |
| DP-11 | Kalender mit Drehtagen und ICS-Ausgabe. | 3 |

Stufe 1 ist der Kern ohne Oberfläche: Datei, Prüfung, Rechnung, Bearbeitung in der Sitzung
(`ScheduleEdit`, je ein Rückgängig-Schritt) und die Ansichten `Session::schedule_list` und `schedule`. Länge der Szenen
aus dem letzten Seitenumbruch. Zu Stufe 2 und 3 siehe Abschnitt 4.

## 3. Ablage und Bausteine

- `drehplan/<id>.toml`, eine Datei je Version (FORMAT.md). Fehlt der Ordner, hat das Projekt
  keinen Drehplan. Die aktive Version steht einmal, in `projekt.toml`: zwei Stände, die
  verschiedene aktivieren, sind ein Konflikt dieser Datei.
- Rechnen (ungeplante Szenen, Tagessummen, Day out of Days) im Baustein `planung/`
  (DATENMODELL §6, F-09), ohne Dateien und ohne Oberfläche.

## 4. Fragen an den Eigentümer

Beantwortet durch D-74 (`DESIGN.md`, `AUSBAU.md` Teil 2).

| Nr | Frage | Antwort |
|---|---|---|
| DP-F1 | Darf eine Szene auf mehrere Drehtage geteilt werden (Teil 1, Teil 2)? | Ja, als N-06 (Stufe 2); bis dahin einmal je Version. |
| DP-F2 | Day out of Days: zwischen zwei Arbeitstagen immer „Halten“, oder ab einer Zahl freier Tage „Drop“ und „Pickup“? | Immer Halten (N-24), mit den Standardzeichen SW, W, WF, SWF, H und Legende. |
| DP-F3 | Drehphasen mit Namen (Yamdu), oder reicht die Unit? | Phasen ja (N-12). |
| DP-F4 | Datum je Drehtag von Hand, oder aus erstem Drehtag, Arbeitstagen der Woche und Feiertagen gerechnet? | Gerechnet aus dem Kalender (N-12, N-17), von Hand änderbar. |
| DP-F5 | Stripboard waagrecht (Streifen als Spalten, klassisch) oder senkrecht als Liste? | Senkrecht als Liste von oben nach unten (D-79). |
| DP-F6 | Sperrzeiten der Darsteller in der Besetzung erfassen (DP-10)? | Ja, in `kontakte.toml`; der Plan zeigt nur „nicht verfügbar“ (N-51). |

## 5. Abgleich mit Yamdu

Bereiche im Changelog von Yamdu und wo Klappe steht:

| Bereich | Klappe |
|---|---|
| Script & Breakdown, Cast, Crew, Costumes, Makeup & Hair | vorhanden (Drehbuch, Breakdown mit Looks, Besetzung, Team) |
| Locations & Sets | vorhanden (Spielort → Drehort, Stellprobe) |
| Files & Documents | begonnen (Material, Abzug) |
| Shooting schedule | dieses Lastenheft |
| Call sheets | Dispo, nach dem Drehplan (Reihenfolge Schritt 5) |
| Calendar | DP-11 |
| Production design (Day out of Days je Kategorie) | DP-09 |
| Budgeting, Financing, Time cards, Travel, Distribution, API | nicht geplant |
