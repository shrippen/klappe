# Code-Audit Klappe, 05.12.2026, Stand 7dab3bd4

Zwei Prüfer: einer für das Fenster (`crates/app`, rund 570 Dateien), einer für den Rest. Die Funde
sind zusammengeführt und nach Nutzen je Aufwand geordnet.

## Urteil
Das Repo ist wartbar und steht besser da als beim letzten Audit. Alle zehn Funde des 23. Audits
sind behoben (#479 bis #493). Die Bestandsliste ist um einen Eintrag kürzer, und die Schichten
halten: Fenster, Kommandozeile, Terminal und Assistent hängen nur an der Sitzung, die neue
Datenblatt-Crate an nichts im Repo. Neu ist zweierlei. Beim Blickpunkt (D-64) schreibt jede
Änderung selbst aus, was mit Marken und Blicken in der Zeit geschieht (Funde 2 und 3). Im Fenster
ist ein bekannter Fehler an dreizehn Stellen von Hand umgangen und an fünf Dialogen nicht; dort tritt
er wieder auf (Fund 1).

## Kennzahlen
| | letztes Audit | jetzt |
|---|---|---|
| Quelldateien | 1002 (rund 443 Tests) | 1102 (rund 480 Tests; neu vor allem die Datenblatt-Crate mit 48 Dateien) |
| Einträge in der Bestandsliste | 21 | 20 |
| größte Datei (Zeilen) | 841 (`services/tests/plan_edit.rs`); Programmcode 786 (`services/src/plan_edit.rs`) | 838 (`store/tests/store.rs`, in der Bestandsliste); Programmcode 772 (`app/src/bridge/draw.rs`); `bridge.rs` (ausgenommen) 1914 |
| längste Funktion (Zeilen) | 125 (Testhilfe `plan` in `store/tests/store.rs`), Programmcode 116 (`plan_edit.rs` `apply`) | 124 (dieselbe Testhilfe), Programmcode 99 (`services/src/error_text.rs` `error_text`, flache Liste der Bestandsliste) |

## Funde

### 1. Nach fünf Dateidialogen wirken die Tastenkürzel nicht mehr, weil die Umgehung eines Fehlers dort fehlt
Nach einem Dialog zum Speichern oder Öffnen kommt die Tastatur nicht von selbst ins Fenster zurück
(QA-Fund Q1-19). Dreizehn Stellen holen sie deshalb selbst zurück, in fünf verschiedenen
Schreibweisen. Fünf tun es nicht: das Bild eines Shots (Shot-Leiste und Kontextmenü), Ersetzen und
Einfügen eines Bildes im Plan und das Verschieben des Projektordners. Dort tritt der Fehler wieder auf.
Was es kostet: Jeder neue Dialog muss die Umgehung kennen und abschreiben; kein Test erkennt einen
Dialog ohne sie. Vorschlag: ein eigener Datei- und Ordnerdialog des Fensters, der die Tastatur
beim Schließen zurückholt, und alle 18 Stellen auf ihn umstellen. Aufwand klein, Risiko gering
(Tests vorhanden). Beleg: mit Umgehung `crates/app/qml/Main.qml:322`, `:330`, `:337`, `:347`,
`:354`, `:417`, `:423`, `crates/app/qml/ScriptImport.qml:72`, `crates/app/qml/ExportDialog.qml:345`,
`:357`, `:364`, `crates/app/qml/ScriptPdfDialog.qml:104`, `crates/app/qml/ScriptFdxDialog.qml:37`;
ohne `crates/app/qml/ShotPanel.qml:191`, `crates/app/qml/PlanContextMenu.qml:272`,
`crates/app/qml/ImageCard.qml:66`, `crates/app/qml/PlanArea.qml:223`,
`crates/app/qml/ProjectFolderForm.qml:158`.

### 2. Verschiebt eine Änderung Marken einer Figur in der Zeit, schiebt sie die Blicke an fünf Stellen von Hand nach
Ändert sich die Pause, die Ankunft oder das Tempo einer Marke, wird sie in der Zeitleiste gezogen,
kopiert oder als neuer Anfang eingefügt, verschiebt jede Stelle erst die Marken und ruft danach
selbst eine von drei Funktionen, die die Blicke (D-64) verschieben. Die Hilfe für die Zeiten einer
Spur (`Timing`) kennt nur die Marken. Was es kostet: Eine neue Änderung dieser Art, etwa „Zeit
einfügen“, muss an den zweiten Schritt denken; sonst bleiben Blicke still an der alten Zeit und
gehören zur falschen Marke, ohne dass ein Test es meldet. Vorschlag: eine Funktion verschiebt die
Marken ab einer Stelle samt Blicken, `Timing` nimmt die Blicke mit, alle fünf Stellen rufen nur
sie. Aufwand klein, Risiko gering. Beleg: `crates/services/src/plan_edit/marks.rs:167`, `:175`,
`:264`, `:280`, `:291`, `:451`, `:454`, `crates/services/src/plan_edit/group.rs:459`, `:472`,
`crates/services/src/plan_edit/moving/ways.rs:212`, `:255`, `crates/services/src/session/retime.rs:186`,
`:199`, `:237`.

### 3. Wann eine neue Marke erreicht ist, rechnen sechs Stellen je selbst aus
Die Regel lautet: Ankunft an der Marke davor, plus deren Pause, plus Weg durch Gehtempo. Sie steht
beim Setzen und Kopieren von Figuren- und Objektmarken, beim Einfügen eines neuen ersten Punkts und
beim Ändern des Tempos. Fünf Stellen nehmen die gerade Strecke und das feste Gehtempo, die
Tempoänderung die Länge des gebogenen Wegs. Was es kostet: Soll eine neue Marke einmal das Tempo
der Figur übernehmen oder den Bogen mitrechnen, sind sechs Stellen in fünf Dateien zu ändern.
Vorschlag: neben `Pace` eine Funktion „Ankunft nach dem Weg von Marke zu Ort“, die alle sechs
rufen. Aufwand klein, Risiko gering. Beleg: `crates/services/src/plan_edit/add.rs:69`,
`crates/services/src/plan_edit/props.rs:109`, `crates/services/src/plan_edit/group.rs:457`,
`:462`, `:513`, `:515`, `crates/services/src/plan_edit/moving/ways.rs:248`,
`crates/services/src/plan_edit/marks.rs:441`.

### 4. Was nach einer Änderung geschieht, steht in der Brücke fünfmal, in abweichenden Fassungen
Nach jeder Änderung meldet die Brücke einen Fehler in der Statuszeile oder verwirft eine alte
Meldung und zeichnet neu. Die gemeinsame Funktion dafür nutzen 28 Stellen; sie steht aber in der
Datei für das Öffnen von Projekten. Vier Stellen (Planänderung, Shot-Feld, Shotliste, Antwort auf
eine Frage zum Buch) schreiben es selbst; drei davon zeichnen nach einem Fehler nicht neu. Was es
kostet: Etwas Neues nach jeder Änderung braucht fünf Stellen, und welche Fassung richtig ist, sieht
man nicht. Vorschlag: die Funktion zu den allgemeinen Abläufen der Brücke ziehen, die vier Stellen
rufen sie. Aufwand klein, Risiko gering. Beleg: `crates/app/src/bridge/project.rs:1`, `:323`,
`crates/app/src/bridge/draw.rs:666`, `crates/app/src/bridge/shots.rs:33`, `:142`,
`crates/app/src/bridge/book.rs:15`.

### 5. Formulare führen eigene Auswahllisten, obwohl das Modell sie hat
`ARCHITECTURE.md` legt fest, dass die Namen einer Auswahl einmal beim Typ stehen. Trotzdem
schreiben Formulare selbst: Drinnen/Draußen des Drehorts (dazu eine Übersetzung in der Brücke, die
jeden unbekannten Wert still zu „drinnen“ macht), Seite und Scharnier einer Tür, Sprache und
Szenennummerierung des Drehbuchs, die Kategorien eines Looks (eine Regel, nach der die Sitzung
prüft). Was es kostet: Ein neuer Wert im Modell erscheint im Formular nicht, und die Brücke macht
ihn still zu einem anderen. Vorschlag: die Listen über die vorhandene gemeinsame Stelle
(`choicesJson` bzw. `projectJson`) aus Modell und Sitzung, Namen ohne Restfall. Aufwand klein,
Risiko gering. Beleg: `crates/app/qml/LocationEditor.qml:36`, `:46`, `:50`, `:103`,
`crates/app/src/bridge/script.rs:243`, `crates/model/src/project.rs:260`,
`crates/app/qml/OpeningCard.qml:28`, `:29`, `crates/model/src/project.rs:520`, `:535`,
`crates/app/qml/ScriptSetupForm.qml:27`, `:29`, `crates/model/src/script_setup.rs:5`, `:123`,
`crates/app/qml/LookEditor.qml:15`, `crates/services/src/project_edit/breakdown/looks.rs:10`,
`crates/app/qml/ChoiceData.js:8`.

### 6. Zwei Regeln der Sitzung baut das Fenster nach, eine mit anderem Ergebnis
Die Personenliste im Team ordnet nach Abteilung und Name, die gedruckte Kontaktliste ebenso, aber
mit anderem Vergleich: im Fenster steht „Özdemir“ vor „Zander“, auf dem Papier dahinter. Die
Sprache des Seitenlayouts ohne eigene Wahl steht in Sitzung und Brücke. Was es kostet: Wer
Reihenfolge oder Sprachregel ändert, muss die zweite Stelle kennen; die Reihenfolge weicht schon
ab. Vorschlag: die Sitzung liefert die Personen geordnet und die geltende Sprache mit. Aufwand
klein, Risiko gering. Beleg: `crates/app/qml/TeamList.qml:35`, `:45`,
`crates/services/src/session/report.rs:254`, `:267`, `crates/app/src/overview.rs:31`,
`crates/services/src/script_pages.rs:132`.

### 7. „Name ohne Leerzeichen am Rand, nicht leer“ prüfen die Projektänderungen fünfmal
Figuren, Personen, Breakdown-Elemente, Planumbenennung und gespeicherte Ansichten prüfen je mit
eigenem Code und melden denselben Fehler. Was es kostet: Eine Änderung der Regel braucht fünf
Stellen; eine vergessene nimmt Namen an, die die anderen ablehnen. Vorschlag: eine Funktion
`name_of` in `project_edit.rs`. Aufwand klein, Risiko keins. Beleg:
`crates/services/src/project_edit.rs:493`, `crates/services/src/project_edit/team.rs:115`,
`crates/services/src/project_edit/breakdown.rs:274`, `crates/services/src/project_edit/plans.rs:137`,
`crates/services/src/project_edit/views.rs:14`.

### 8. Escape im Plan ist über sieben Tastenbelegungen verteilt
Escape bricht der Reihe nach Ziehen, vorbereiteten Klick, Maßstab, Messen, Fläche, Auswahl und
Werkzeug ab; jede Stufe ist eine eigene Belegung mit einer Bedingung, die die anderen ausschließt,
dazu eine Sammelbedingung mit derselben Reihenfolge. Sind zwei zugleich aktiv, wirkt bei Qt keine.
Was es kostet: Ein neuer Zustand mit eigenem Escape muss an drei Stellen eingetragen werden.
Vorschlag: eine einzige Belegung, deren Funktion die Reihenfolge einmal durchgeht. Aufwand klein,
Risiko gering. Beleg: `crates/app/qml/PlanArea.qml:497`, `:504`, `:514`, `:526`, `:539`, `:552`,
`:557`, `:561`.

### 9. Wieder stehen Dateien knapp unter der Längengrenze, darunter die am häufigsten geänderte
`app/src/bridge/draw.rs` 772 (seit dem letzten Audit +49, 35 Änderungen seit November; Werkzeugwahl,
Ziehen, Auswahlrahmen, getippte Maße, Raster), `PlanArea.qml` 698 (103 Änderungen seit November,
die meisten aller Dateien), `ScreenplayView.qml` 732, `services/src/project_edit/templates.rs` 749
(+109, alle für den Blickpunkt; drei Aufgaben: einsetzen, ablegen, Blickziele umrechnen),
`model/src/project.rs` 749 (Projekt, Figur, Drehort samt allen Teilen des Sets), Testdateien
`tst_versions.qml` 725 und `tst_shotpanel.qml` 707. Was es kostet: Der nächste PR an einer dieser
Stellen scheitert an der Strukturprüfung und wird dann geteilt, wie es gerade passt. Vorschlag je
eine Naht: aus `draw.rs` Auswahlrahmen/Lasso und Raster/Einrasten; aus `PlanArea.qml` die
Tastenbelegungen (mit Fund 8); aus `templates.rs` das Umrechnen der Blickziele und die Tests; aus
`project.rs` die Teile des Sets nach `model/src/set.rs`; die Testdateien nach Themen;
`ARCHITECTURE.md` wird angepasst. Aufwand klein je Schritt, Risiko keins. Beleg:
`crates/app/src/bridge/draw.rs:97`, `:451`, `:511`, `crates/app/qml/PlanArea.qml:459`,
`crates/services/src/project_edit/templates.rs:127`, `:391`, `:637`,
`crates/model/src/project.rs:197`, `:640`, `ARCHITECTURE.md:114`.

### 10. Den ZIP-Schreiber gibt es zweimal, die CRC-Prüfsumme auch
Die Datenblatt-Crate hat eine fast wörtliche Kopie des ZIP-Schreibers der Ausgabe und eine eigene
CRC-32, die die Ausgabe schon für PNG hat. Die Kopie ist gewollt: Das Datenblatt darf von nichts im
Repo abhängen, weil Klappe Companion es allein einbindet. Was es kostet: Eine Korrektur am
ZIP-Format erreicht nur eine Kopie; bei der XML-Absicherung ist das schon einmal passiert (23.
Audit, Fund 4). Vorschlag: ein kleiner Baustein ganz unten (wie `imagehead/`) mit ZIP und CRC, den
Ausgabe und Datenblatt nutzen und die Companion mitbekommt; ob das die Einbindung der Companion
wert ist, entscheidest du, sonst bleibt es eine bekannte Abweichung in `ARCHITECTURE.md`. Aufwand
klein, Risiko gering. Beleg: `crates/datenblatt/src/export/zip.rs:1`, `:132`,
`crates/export/src/zip.rs:1`, `crates/export/src/png_write.rs:83`, `ARCHITECTURE.md:32`.

### Beobachtungen ohne Platz unter den Funden
- „Die geöffnete Szene“ suchen Kopfzeile, Arbeitsfläche, Plan und Szenenblatt je selbst in der
  Projektübersicht, mit eigener Absicherung; beim Shot ist das Muster seit dem letzten Audit
  behoben (`crates/app/qml/AppHeader.qml:81`, `crates/app/qml/Workspace.qml:43`,
  `crates/app/qml/PlanArea.qml:89`, `crates/app/qml/SceneSheet.qml:31`, `crates/app/qml/Main.qml:74`).
- Den Startwert des Zeichenstils halten Werkzeugleiste und Brücke je selbst
  (`crates/app/qml/PlanTools.qml:110`, `crates/app/src/tools.rs:47`).
- Die halbe Sekunde, in der eine Figur sich zum Blick dreht, steht in Stellprobe und Sitzung
  (`crates/stellprobe/src/gaze.rs:10`, `crates/services/src/plan_edit/gaze.rs:13`).
- Der Kopf der Datenblatt-Crate sagt, ihr Textkatalog liege in der Sitzung; dort steht keiner ihrer
  Schlüssel (`crates/datenblatt/src/lib.rs:1`, `ARCHITECTURE.md:153`).
- Die Versionsnummer der Datenblatt-Ausgabe steht in Rust und im Prüfskript der CI je von Hand
  (`crates/datenblatt/src/model.rs:37`, `scripts/check-take-yaml.py:26`).
- Bibliotheksobjekte prüfen Sitzung und Ablage unterschiedlich weit (Rest von 7. Audit, Fund 3;
  `crates/store/src/library.rs:108`, `:119`, `:128`, `crates/services/src/project_edit/library.rs:132`).

## Seit dem letzten Audit
Behoben aus dem 23. Audit, alle zehn am Code nachgeprüft: Fund 1 (#481, Marken über das Modell
verschoben, jetzt auch `Gaze::shifted`), Fund 2 (#487, Wertelisten des Assistenten aus dem Modell),
Fund 3 (#479, Taste aus dem Kürzel), Fund 4 (#482, SVG mit der Absicherung der Tabellen), Fund 5
(#483, `can_label` und `track_of` aus der Sitzung), Fund 6 (#491, #492, #493, Dateien geteilt;
`ScreenplayView.qml` steht mit 732 noch nah an der Grenze, siehe Fund 9), Fund 7 (#489,
`ShotData.js`, `LayerData.js`), Fund 8 (#490, `file_stem`, `output_folder`), Fund 9 (#488,
Seitenrahmen aus `sheet_writer.rs`), Fund 10 (#486, `typed_plan.rs`).

Weiter offen:
- 3. Audit Fund 1 (Rest) und 14. Audit Fund 4: Die Kommandozeile liest Auswahlwerte auf zwei Arten
  mit englischen Meldungen (`crates/cli/src/main.rs:471`, `:477`, `:483`,
  `crates/cli/src/settings.rs:186`, `:209`).
- 5. Audit Fund 4 (`plan_edit/group.rs` `copy`, in der Bestandsliste) und 10. Audit Fund 4 (Rest):
  nicht neu geprüft.
- 7. Audit Fund 3 und 8. Audit Fund 2: Bibliotheksobjekte, siehe Beobachtungen.
- 7. Audit Fund 5: Raumhöhe 2,6 m in Formular und Modell (`crates/app/qml/LocationEditor.qml:18`,
  `crates/model/src/project.rs:290`).
- 8. Audit Fund 5: „Punkt in Fläche“ zweimal (`crates/stellprobe/src/hit.rs:110`,
  `crates/model/src/library.rs:147`).
- 10. Audit Fund 1: `free_look` schaltet die 3D-Ansicht und fragt sie zugleich ab
  (`crates/app/src/bridge/free.rs:89`).
- 10. Audit Fund 3 (Rest): Farbmischung im Kamerabild und in der Ausgabe
  (`crates/app/src/plan/picture.rs:60`, `crates/export/src/style.rs:269`); ob beide noch dasselbe
  rechnen, ist nicht neu geprüft.
- 14. Audit Fund 2 (Rest): `/*` und `*/` zweimal im Drehbuchmodul (`crates/script/src/flow.rs:226`,
  `crates/script/src/parse.rs:22`).
- 17. Audit Fund 8 (Rest): Den Sprung vom Plan zur Drehbuchzeile baut die Brücke selbst
  (`crates/app/src/bridge/jump.rs:33`).
- Beobachtungen des 22. und 23. Audits: Zeitleiste mit zweiter Auswahl (`crates/app/qml/Timeline.qml:59`),
  Wörter der Plan-Etiketten im Fenster (`crates/app/src/plan/height.rs:36`), unbekannter Shot bei
  `--shot` still übergangen (`crates/app/src/bridge/start.rs:24`), „Lasso“ heißt „Strg gehalten“
  (`crates/app/src/bridge.rs:68`), Dezimalzeichen auf mehrere Arten (`crates/app/src/tools/text.rs:13`,
  `crates/app/qml/Texts.qml:20`, `:30`), Terminal mit getrennten Werten für Modus und Formulare
  (`crates/tui/src/app.rs:129`, `:159`) und kopierten Texten (`crates/tui/src/i18n.rs:120`),
  Katalogtest der Kommandozeile liest nur `main.rs` (`crates/cli/tests/export.rs:454`), drei Regeln
  für internationale Wörter (`crates/cli/src/settings.rs:103`,
  `crates/services/src/session/script_pages.rs:280`), Assistent setzt die Ansicht zweimal zurück
  und schreibt „Done.“ zweimal (`crates/mcp/src/project.rs:30`, `crates/mcp/src/edit.rs:13`, `:92`,
  `crates/mcp/src/tools.rs:15`), Titelblatt-Formular des Terminals entfernt Leerzeilen selbst
  (`crates/tui/src/app/title.rs:107`), Besetzung und Team in zwei Zeilen von `ARCHITECTURE.md`
  (`ARCHITECTURE.md:128`, `:140`).

Abgelehnt und nicht neu gemeldet: 12. Audit Fund 5.

Bestandsliste: `plan_edit.rs` `apply` ist verschwunden (#492). Die Decoder und Packer im Export,
`imagehead` `jpeg_frame`, `model/src/team.rs` `name`, `field.rs` `name`, `error_text` und
`script/src/write.rs` `render` sind dichte Rechenwege nach Spezifikation oder flache Listen und in
Ordnung, wie sie sind (`error_text` 98 → 99 Zeilen, `plan/key.rs` `key` 19 → 20). Die Testdateien
`store/tests/store.rs` (838) und `services/tests/plan_edit.rs` (802, vorher 841) trennen sich nach
Art der Tests. An der Grenze von 80 Zeilen stehen `export/layout.rs` `item_prims` (80),
`export/style.rs` `plain_cases` (79), `project_edit/templates.rs` `save` (79, Fund 9),
`export/layout.rs` `compose` (78) und `script/src/change.rs` `write_lines` (78). `bridge.rs` ist zu
Recht ausgenommen (1897 → 1914 Zeilen).
