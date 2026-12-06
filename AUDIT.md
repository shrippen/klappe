# Code-Audit Klappe, 06.12.2026, Stand dee63a9c

Vier Prüfer: das Fenster in QML (`crates/app/qml` mit Tests, 281 Dateien), das Fenster in Rust mit
dem Assistenten (`crates/app/src`, `crates/mcp`, 109 Dateien), die Sitzung (`crates/services`, 267
Dateien) und der Rest (455 Dateien und 10 Skripte). Die Funde sind zusammengeführt und nach Nutzen
je Aufwand geordnet. Alle sind klein im Aufwand (Fund 1 klein bis mittel) und haben Tests.

## Urteil
Das Repo ist wartbar und steht wie beim letzten Audit gut da. Neun der zehn Funde des 24. Audits
sind behoben (#513 bis #525); offen ist nur ein Rest von Fund 9 (`ScreenplayView.qml` 732 Zeilen).
Die Schichten halten: jede `Cargo.toml` stimmt mit `ARCHITECTURE.md`, Fenster und Assistent hängen
nur an der Sitzung, die Sitzung schreibt keine Dateien selbst. Neu seit dem letzten Audit sind die
Materialverwaltung und der Kartenabzug. Beide bauen einiges ein zweites Mal, was es schon gibt
(Funde 7 und 2), und der Vertrag zwischen Abzug und Klappe ist auf beiden Seiten von Hand
nachgebaut, ohne Test gegeneinander (Fund 2). Im Fenster sichern sich viele Seiten selbst gegen
„kein Projekt offen“ ab, weil der gemeinsame leere Wert unvollständig ist (Fund 1).

## Kennzahlen
| | letztes Audit | jetzt |
|---|---|---|
| Quelldateien | 1102 (rund 480 Tests) | 1112 und 10 Skripte (neu vor allem Abzug, Abzug-Fenster und Materialverwaltung) |
| Einträge in der Bestandsliste | 20 | 20 |
| größte Datei (Zeilen) | 838 (`store/tests/store.rs`, Bestandsliste); Programmcode 772 (`app/src/bridge/draw.rs`); `bridge.rs` (ausgenommen) 1914 | 838 (dieselbe); Programmcode 749 (`script/src/pages/block.rs`, `export/src/jpeg.rs`); `bridge.rs` (ausgenommen) 2014 |
| längste Funktion (Zeilen) | 124 (Testhilfe `plan` in `store/tests/store.rs`); Programmcode 99 (`services/src/error_text.rs`, Bestandsliste) | 124 (dieselbe Testhilfe); Programmcode 100 (`error_text`, Bestandsliste); ohne Bestandsliste 80 (`export/src/layout.rs` `item_prims`), 79 (`app/src/bridge/start.rs` `fresh`) |

## Funde

### 1. Für „kein Projekt offen“ ist der leere Wert der Projektdaten unvollständig, darum sichern sich 44 Stellen selbst ab
`ARCHITECTURE.md` legt fest: Jede Liste, die eine Seite aus den Projektdaten liest, steht im
gemeinsamen leeren Wert für „kein Projekt“. Bei den Auswahllisten ist das so, bei den Projektdaten
stehen nur 9 Listen darin. Darum hängen Seiten an 44 Stellen selbst „oder leer“ an (Personen, Looks,
Elemente, Besetzungen, Fragen …), elf davon bei Listen, die ohnehin im leeren Wert stehen. Den
Baustein „Text nur bei einer Änderung neu lesen“ haben sechs Lesedateien je als Kopie, nur eine
füllt fehlende Listen auf.
Was es kostet: Wer eine neue Liste liest, muss raten, welcher Weg gilt; vergisst er die Absicherung,
bricht die Seite ohne offenes Projekt ab. Eine Änderung am Lesen betrifft sechs Kopien.
Vorschlag: ein gemeinsamer Leser füllt fehlende Listen aus dem leeren Wert auf, alle gelesenen
Listen kommen in den leeren Wert, die 44 Absicherungen entfallen. Aufwand klein bis mittel, Risiko
gering (`tst_projectreads.qml` prüft jede lesende Seite ohne Projekt).
Beleg: `crates/app/qml/ProjectData.js:8`, `:16`; `crates/app/qml/ChoiceData.js:24`; Kopien
`crates/app/qml/TrackData.js:12`, `crates/app/qml/MaterialData.js:15`, `crates/app/qml/ShotData.js:9`,
`crates/app/qml/LayerData.js:10`; Absicherungen z. B. `crates/app/qml/TeamList.qml:29`, `:35`,
`crates/app/qml/SceneSheet.qml:31`–`:33`, `crates/app/qml/BreakdownView.qml:40`, `:41`,
`crates/app/qml/CastingView.qml:27`, `:28`, `crates/app/qml/HeaderCommands.qml:237`–`:241`,
`crates/app/qml/ProjectDialog.qml:34`, `:36`; Regel `ARCHITECTURE.md:147`.

### 2. Den Vertrag zwischen Kartenabzug und Klappe schreiben beide Programme je selbst, und kein Test prüft beide gegeneinander
Abzug schreibt nach jedem Lauf einen Bericht ins Projekt und eine Geräte-Id in den
Konfigurationsordner; Klappe liest beides, um neue Läufe als Material einzulesen. Den
Konfigurationsordner rechnen Abzug, Abzug-Fenster und Ablage je selbst aus, die Endung halbfertiger
Kopien steht dreimal, die Felder eines Laufs sind auf beiden Seiten eigens beschrieben, und Klappes
Test schreibt den Bericht von Hand.
Was es kostet: Ändert sich eine Seite (ein anderer Konfigurationsordner im Flatpak, ein
umbenanntes Feld), findet Klappe still keine Läufe mehr; kein Test meldet es.
Vorschlag: das Fenster nimmt den Konfigurationsordner von Abzug; ein Musterbericht in `testdata/`
wird von Abzugs Test geschrieben und von einem Test der Ablage gelesen; die Endung steht in Abzug
einmal. Aufwand klein, Risiko gering.
Beleg: `crates/abzug/src/device.rs:15`, `crates/abzug-fenster/src/settings.rs:45`,
`crates/store/src/material.rs:99`, `:107`; `crates/abzug/src/report.rs:17`, `crates/abzug/src/copy.rs:17`,
`crates/store/src/material.rs:38`; `crates/abzug/src/report.rs:63`,
`crates/store/src/material/offload.rs:41`; `crates/services/tests/offload.rs:67`.

### 3. Die Startwerte des Fensters stehen eine Zeile unter der Längengrenze, und jeder neue Wert verlängert sie
Beim Start setzt eine Funktion jeden der 59 Werte, die Seiten lesen, einzeln. Sie hat 79 Zeilen
(Grenze 80), seit dem letzten Audit sechs mehr; `ARCHITECTURE.md` verlangt dort eine Zeile je neuem
Wert. Die Werkzeugkette für Qt verlangt die Werte einzeln; die Liste ist eine flache Tabelle wie `bridge.rs`.
Was es kostet: Der nächste PR, der dem Fenster einen Wert gibt, scheitert an der Strukturprüfung und
teilt die Liste dann, wie es gerade passt. Dasselbe droht `view.rs` `show` (65 Zeilen).
Vorschlag: die Funktion jetzt mit Begründung in die Bestandsliste aufnehmen (oder wie `bridge.rs`
ausnehmen) und in `ARCHITECTURE.md` vermerken. Aufwand klein, Risiko keins.
Beleg: `crates/app/src/bridge/start.rs:57`, `:58`–`:136`, `ARCHITECTURE.md:103`, `:146`.

### 4. Jede neue Fensterseite braucht eine Zeile im Bauskript, die nirgends genannt ist
Das Bauskript zählt alle 147 QML-Seiten und 10 Skripte von Hand auf. Von 94 Änderungen seit
November haben 86 nur eine Seite ergänzt oder entfernt. „Where new things go“ nennt den Schritt
nicht.
Was es kostet: Eine vergessene Seite fällt nur in einem Controller-Test und in den Bildern auf;
fast jeder PR am Fenster ändert diese Datei mit.
Vorschlag: das Bauskript liest Seiten und Skripte selbst aus `qml/` (auch beim Abzug-Fenster).
Aufwand klein, Risiko gering (`main_compiles.qml`).
Beleg: `crates/app/build.rs:5`–`:153`, `:158`–`:169`, `crates/app/tests/controller/main_compiles.qml:5`,
`crates/abzug-fenster/build.rs:5`, `ARCHITECTURE.md:161`.

### 5. Ob ein Name schon vergeben ist, prüfen fünf Listen je selbst, mit drei verschiedenen Fehlern
Fassungen, gespeicherte Ansichten, Breakdown-Elemente, Looks und Pläne prüfen je mit eigenem Code
(ohne Groß-/Kleinschreibung). Plan und Fassung melden „Name vergeben“, Element und Look nur
„ungültiger Wert“; die Fassung prüft „leer“ selbst statt mit `name_of`.
Was es kostet: Soll „gleicher Name“ mehr umfassen (ß gegen SS), sind fünf Stellen zu ändern; der
Benutzer liest für denselben Fehler verschiedene Meldungen.
Vorschlag: eine Funktion „gleicher Name“ und ein Fehler „Name vergeben“ neben `name_of`. Aufwand
klein, Risiko gering.
Beleg: `crates/services/src/versions.rs:20`, `:25`, `crates/services/src/project_edit/views.rs:18`,
`crates/services/src/project_edit/breakdown.rs:264`, `:270`,
`crates/services/src/project_edit/breakdown/looks.rs:43`, `:49`,
`crates/services/src/project_edit/plans.rs:232`, `:234`, `crates/services/src/project_edit.rs:494`.

### 6. Die Tasten des Plans stehen ein zweites Mal als Liste in der Shot-Datei
Damit Shotliste und Shot-Felder die Plantasten (Entf, F2, Enter, R, G, Strg+D) zurückhalten, führt
`ShotData.js` eine eigene Liste, von Hand gleich gehalten mit `PlanKeys.qml` und `PlanArea.qml`.
`ARCHITECTURE.md` nennt für eine neue Plantaste nur `PlanKeys.qml`; Umschalt-Tasten fehlen.
Was es kostet: Eine neue Plantaste erreicht den Plan auch aus der Shotliste, solange niemand an die
zweite Liste denkt; kein Test bemerkt es.
Vorschlag: `PlanKeys.qml` nennt seine Tasten einmal und Shotliste und Felder lesen sie dort, oder
Plantasten wirken nur, solange der Plan die Tastatur hat. Aufwand klein, Risiko gering.
Beleg: `crates/app/qml/ShotData.js:37`–`:43`, `crates/app/qml/PlanKeys.qml:56`–`:85`,
`crates/app/qml/PlanArea.qml:467`, `:505`, `crates/app/qml/ShotTable.qml:294`,
`crates/app/qml/ShotFields.qml:20`, `ARCHITECTURE.md:148`.

### 7. Die Materialverwaltung baut nach, was es schon gibt
Szenen und Shots mit Nummern entstehen beim Öffnen dreimal; wie eine Shotnummer gebaut ist
(„4.2“), schreibt die Shotliste an fünf Stellen, und das Auflösen der Klappe zerlegt sie mit eigenem
Zeichen. Dazu: eine eigene Schleife für neue Kennungen statt `free_random_id`; „alle Kataloge lesen“
zweimal fast gleich; die Zahl der Vorschläge nimmt die eingebaute Rollenliste statt `roles()`; die
Rolle „Ausschuss“ steht als getippte Kennung an drei Stellen.
Was es kostet: Ändert sich, welche Shots zählen oder wie eine Nummer aussieht, löst die Klappe still
falsch auf; mit der eigenen Rollenliste (D-68 M2) zählt die Quellenliste weiter falsch.
Vorschlag: eine Liste „Szenen und Shots mit Nummern“ für alle drei, die Nummernregel neben ihrem
Bau, `free_random_id`, „alle Kataloge laden“, überall `roles()`, eine Konstante für „Ausschuss“.
Aufwand klein, Risiko gering (`tests/material.rs`, `tests/offload.rs`).
Beleg: `crates/services/src/material.rs:58`–`:60`, `:72`, `:99`, `:137`, `:292`, `:312`,
`crates/services/src/material/resolve.rs:10`, `:25`, `:56`, `crates/services/src/material/listing.rs:32`,
`crates/services/src/material/view.rs:31`, `:157`, `crates/services/src/material/rows.rs:71`,
`crates/services/src/shot_edit.rs:129`, `:156`, `:312`, `:315`, `:320`, `crates/model/src/register.rs:161`,
`crates/material/src/suggest.rs:227`, `crates/material/standard.yaml:14`.

### 8. Zahlen mit Dezimalkomma werden an vier Stellen auf drei Arten geschrieben
Plan-Beschriftung (Fenster) und Bildrate (Sitzung, neu mit dem Material) runden, schneiden Nullen
ab und tauschen den Punkt je selbst; die QML-Seiten haben eine dritte Fassung; die Statistik setzt
„Deutsch heißt Komma“ fest, statt den Katalog zu fragen.
Was es kostet: Eine Änderung der Zahlendarstellung (Tausenderpunkt, dritte Sprache) muss alle
Stellen kennen, sonst zeigt das Fenster dieselbe Zahl je nach Ort verschieden.
Vorschlag: eine Funktion „Zahl in der Sprache“ in der Sitzung, die alle nutzen. Aufwand klein,
Risiko gering.
Beleg: `crates/app/src/tools/text.rs:13`–`:20`, `crates/services/src/material/view.rs:433`–`:440`,
`crates/app/qml/Texts.qml:20`, `:30`, `crates/services/src/catalog.rs:98`,
`crates/services/src/session/statistics.rs:28`, `:388`.

### 9. XML-Text wird an drei Stellen abgesichert, jede mit eigener Regel
Tabellen und SVG, Final Draft (FDX) und die ASC-MHL-Historie des Abzugs machen Sonderzeichen je
selbst unschädlich; FDX und MHL haben fast denselben Leser für Zeichenverweise. Die Regeln weichen ab
(U+FFFE/U+FFFF, Wagenrücklauf, `&#X…;`). Beim 23. Audit wurde schon einmal nur eine Kopie korrigiert.
Was es kostet: Eine Korrektur erreicht nur eine Kopie; eine Ausgabe kann ungültige Dateien schreiben.
Vorschlag: ein kleiner Baustein ganz unten wie `zip/` für Absichern, Zeichenverweise und „erlaubtes
XML-Zeichen“, den `export/`, `script/` und `abzug/` nutzen. Dass `abzug/` ihn nutzt, ändert „Layers“
und braucht deine Bestätigung. Aufwand klein, Risiko gering.
Beleg: `crates/export/src/sheet.rs:48`, `:58`, `crates/script/src/xml.rs:150`, `:160`, `:357`,
`crates/abzug/src/mhl.rs:62`, `:78`, `:121`.

### 10. Die Umrechnung der Textstellen zwischen Fenster und Drehbuch steht an vier Stellen statt an einer
Das Textfeld zählt Positionen in UTF-16-Einheiten, das Drehbuchmodul in Zeichen (verschieden bei
Emojis und seltenen Zeichen). `ARCHITECTURE.md` legt die Umrechnung in „Units“ fest; Suche,
Vorschläge und das Drehbuch-Werkzeug des Assistenten rechnen selbst.
Was es kostet: Ein Fehler bei Zeichen außerhalb der Grundebene ist an vier Stellen in zwei
Bausteinen zu beheben.
Vorschlag: beide Richtungen und die Zeilenanfänge in „Units“, Suche und Vorschläge rufen sie; der
Assistent liefert Zeichenpositionen, die Brücke rechnet bei der Übergabe um. Aufwand klein, Risiko
gering.
Beleg: `crates/app/src/bridge/drehbuch/shown.rs:247`, `:257`, `:270`, `crates/app/src/bridge/search.rs:23`,
`:36`, `:47`, `crates/app/src/bridge/drehbuch.rs:110`, `crates/mcp/src/script_edit.rs:48`, `:55`, `:90`,
`crates/app/src/bridge/assistant.rs:71`, `ARCHITECTURE.md:154`.

### Beobachtungen ohne Platz unter den Funden
Kleinere Stellen derselben Art, alle mit Tests; Kandidaten für ein späteres Audit:
- Fenster: acht Seiten prüfen vor einem Aufruf, ob das Fenster die Funktion überhaupt hat, nur damit
  die Test-Nachbauten sie weglassen dürfen; fehlt sie wirklich, bleibt ein Bild still leer (`CameraView.qml:21`, `FreeView.qml:28`, `ShotPanel.qml:51` und fünf weitere).
- Fenster: die gezeigte Szene suchen vier Seiten selbst (`AppHeader.qml:82`, `Workspace.qml:49`,
  `PlanArea.qml:88`, `SceneSheet.qml:31`); beim Shot macht es `Main.qml:77` einmal.
- Fenster: `focused` heißt drei Dinge (Fokustaste D-71, Tastatur im Plan, Textfeld im Drehbuch).
- Fenster: Shot-Spalte und Shot-Felder holen dieselben Listen und dieselbe Sendefunktion je selbst
  (`ShotPanel.qml:131`–`:163`, `ShotFields.qml:40`–`:63`).
- Fenster (Rust): leere Eingaben an sieben Stellen von Hand, obwohl es dafür eine eigene Datei gibt
  (`bridge/material.rs:19`, `:33`, `bridge/team.rs:28`, `:43`, `bridge/breakdown.rs:64`, `:196`, `:306`).
- Fenster (Rust): „Material holen, sonst Fehler melden“ fünfmal (`bridge/material.rs:48`, `:67`, `:97`, `:246`,
  `bridge/offload.rs:135`, `:191`).
- Sitzung: `session/views.rs` liefert Übersicht, Kamerabilder und neun Tooltips zugleich;
  `ARCHITECTURE.md:138` schickt zu `views/hint.rs`.
- Sitzung: acht Funktionen werden nach außen angeboten, die keine Oberfläche nutzt (`lib.rs:66`, `:71`, `:105`,
  `:148`–`:151`).
- Sitzung: `plan_edit/marks.rs` wächst (634 → 691) und hat vier Aufgaben.
- Drehbuch: CONT'D/WEITER/FORTS. dreimal (`script/src/pages.rs:67`, `pages/block.rs:482`, `assist.rs:47`).
- Terminal: rückt Drehbuchzeilen nach eigenen Zahlen ein statt nach `PageKind::margin`
  (`tui/src/fountain.rs:9`, `tui/src/layout.rs:126`).
- Ausgabe: `export/src/layout.rs` (732 Zeilen, 51 Änderungen) hat drei Aufgaben; die Legende trennt
  sich an einer Naht (`:526`–`:731`).

- Den Winkel zwischen zwei Blickrichtungen rechnen drei Stellen selbst (`stellprobe/src/seen.rs:36`,
  `stellprobe/src/movement.rs:114`, `services/src/plan_edit/gaze.rs:85`).
- Datenblatt: der Kommentar nennt `EXPORT_SCHEMA`, gilt aber `TAKE_SCHEMA` = 3, und die CI prüft die 3
  von Hand (`datenblatt/src/model.rs:38`, `datenblatt/src/export/take_yaml.rs:24`,
  `scripts/check-take-yaml.py:38`).
- `store/src/lib.rs` (551 Zeilen, 83 Änderungen) hält auch die Sicherung, die sich an einer Naht trennt
  (`:405`–`:480`).
- Ausgabedialog: getippte Zahlen liest er als einzige Stelle selbst, ungültig wird still 0
  (`app/qml/ExportDialog.qml:193`).
- `Materials::recordings` und `Materials::roles` rufen nur Tests (`services/src/material.rs:90`, `:175`).

## Seit dem letzten Audit
- Behoben: Fund 1 Dateidialoge (#514), Fund 2 Blicke mit den Marken (`Timing` mit `Gazes`), Fund 3
  eine Ankunftsrechnung (`arrival_s`), Fund 4 Routine nach einer Änderung (#520), Fund 5 eigene
  Auswahllisten (#519), Fund 6 Regeln der Sitzung im Fenster (#517), Fund 7 `name_of`, Fund 8 Escape im
  Plan (1681688f), Fund 10 ZIP und CRC einmal in `zip/`.
- Fund 9 (Dateien an der Längengrenze): `PlanArea.qml` 698 → 600, `draw.rs` 772 → 659,
  `templates.rs` 749 → 549, `model/project.rs` 265, `tst_versions.qml` und `tst_shotpanel.qml` geteilt;
  offen: `ScreenplayView.qml` 732.
- Weiter offen aus früheren Audits: die Kommandozeile liest Auswahlwerte auf zwei Arten mit
  englischen Meldungen (3./14. Audit); die Sitzung prüft Bibliotheksobjekte weniger als die Ablage
  (7./8. Audit); 2,6 m Raumhöhe in Modell und Formular (7. Audit); „Punkt in Fläche“ zweimal (8. Audit);
  `/*` und `*/` noch einmal in `flow.rs` (14. Audit); `free_look` schaltet und fragt zugleich, die
  Farbmischung im Kamerabild zweimal (10. Audit); der Sprung zur Drehbuchzeile sucht selbst (17. Audit);
  die halbe Sekunde des Blickwechsels zweimal; Startwert des Zeichenstils zweimal; Zeitleiste mit
  zweiter Auswahl.
- Bestandsliste: unverändert 20 Einträge. `error_text` wuchs um eine Zeile (Materialfehler) und bleibt
  eine flache Liste; die Decoder im Export, `plan/key.rs` `key`, `field.rs` `name`, `check.rs` `check`
  und die großen Testdateien sind in Ordnung, wie sie sind. Neu nahe an 80 Zeilen: `bridge/start.rs`
  `fresh` (79, Fund 3), `bridge/draw.rs` `drag` (76), `export/src/vfx_sheet.rs` und `export/src/table.rs`
  `sheets` (je 77).
