# Code-Audit Klappe, 04.12.2026, Stand 035b9872

## Urteil
Das Repo ist wartbar. Die Schichten halten: Jeder Baustein hängt nur von denen ab, die `ARCHITECTURE.md` erlaubt, das Fenster spricht nur mit Sitzung und Assistent, und Dateien schreibt nur die Ablage. Alle zehn Funde des 22. Audits sind behoben. In den 36 PRs seitdem (Assistent, Video, Tastenübersicht, Vorlagen mit Spuren) ist dasselbe Muster an neuen Stellen zurückgekehrt: Eine Angabe wird ein zweites Mal von Hand geschrieben, statt die vorhandene zu lesen. Betroffen sind die Auswahllisten für den Assistenten (Fund 2), die Taste jedes Befehls (Fund 3), welche Auswahl eine Beschriftung tragen darf (Fund 5) und das Verschieben einer Marke, das sechsmal gebaut ist (Fund 1). Dazu stehen wieder Dateien knapp unter der Längengrenze, darunter die Kopfzeile und die Liste der Planänderungen, die fast jeder PR ändert (Fund 6).

## Kennzahlen
| | letztes Audit | jetzt |
|---|---|---|
| Quelldateien | 929 (davon 409 Tests) | 1002 (davon rund 443 Tests) |
| Einträge in der Bestandsliste | 22 | 21 |
| größte Datei (Zeilen) | 847 (`store/tests/store.rs`); im Programmcode 795 (`model/src/plan.rs`); `app/src/bridge.rs` ist ausgenommen und hatte 1822 | 841 (`services/tests/plan_edit.rs`, in der Bestandsliste); im Programmcode 786 (`services/src/plan_edit.rs`); `bridge.rs` hat 1897 |
| längste Funktion (Zeilen) | 125 (Testhilfe `plan` in `store/tests/store.rs`), im Programmcode 119 (`plan_edit.rs` `apply`) | 125 (dieselbe Testhilfe), im Programmcode 116 (`plan_edit.rs` `apply`) |

## Funde

### 1. Eine Marke samt ihren Biegepunkten verschieben, das steht in der Sitzung sechsmal
Kopieren im Plan (zweimal), Ablegen einer Vorlage (für Figur und Kamera je eine Funktion), Einsetzen einer Vorlage (für Figur, Kamera und Objekt je eine) und Verschieben eines Wegs verschieben Marken je mit eigenen Hilfsfunktionen. „Mitte des Rahmens um alle Punkte“ steht wortgleich in der Gruppenbearbeitung und bei den Vorlagen.
Was es kostet: Bekommt eine Marke oder Figur einen weiteren Ort, etwa den Blickpunkt (D-64, als Nächstes geplant), muss er an sechs Stellen in drei Dateien mitwandern. Fehlt eine, verlieren Kopie oder Vorlage ihn still.
Vorschlag: Das Modell bekommt „Punkt verschoben um“ und „Marke verschoben um“ für Figuren- und Kameramarken sowie „Mitte des Rahmens“; alle Stellen rufen das.
Aufwand klein. Risiko gering (`services/tests/templates.rs`, `services/tests/plan_edit.rs`).
Beleg: `crates/services/src/plan_edit/group.rs:203`, `:264`, `:316`, `:396`, `crates/services/src/project_edit/templates.rs:272`, `:276`, `:284`, `:292`, `:438`, `:452`, `:457`, `:465`, `crates/services/src/plan_edit/moving/ways.rs:170`.

### 2. Was der Assistent über die Änderungen erfährt, ist eine zweite Liste von Hand, und die Tests bewachen sie nur in eine Richtung
Der Assistent (MCP) bekommt Plan- und Projektänderungen als selbst geschriebenen Text. Darin stehen Farben, Drinnen/Draußen, Nummerierung, Abteilungen, Kategorien und Status noch einmal, obwohl das Modell sie als vollständige Listen hat; ebenso was eine Lampe oder ein Objekt ändern kann und wie schnell eine Figur geht. Die Tests prüfen nur, ob jeder Wert im Text gültig ist, nicht, ob jeder gültige Wert dort steht. `ARCHITECTURE.md` verlangt das Gegenteil.
Was es kostet: Eine neue Abteilung (laut `ARCHITECTURE.md` nur ein Eintrag im Modell) oder eine neue Lampenänderung kommt beim Assistenten nicht an, und kein Test meldet das.
Vorschlag: Die Werte im Text aus den Listen des Modells erzeugen; für die inneren Wahlmöglichkeiten prüft ein Test beide Richtungen.
Aufwand klein. Risiko gering (`mcp/src/plan_edits.rs`, `project_edits/tests.rs`).
Beleg: `crates/mcp/src/project_edits.rs:17`, `:21`, `crates/mcp/src/plan_edits.rs:41`, `:45`, `:75`, `:173`, `:229`, `crates/mcp/src/project_edits/tests.rs:172`, `crates/model/src/team.rs:34`, `crates/model/src/breakdown.rs:29`, `:84`, `crates/model/src/project.rs:166`, `crates/services/src/light_edit.rs:11`, `crates/services/src/plan_edit/object.rs:15`, `ARCHITECTURE.md:90`, `:105`.

### 3. Die Taste jedes Befehls steht zweimal: einmal die, die wirkt, und einmal die, die angezeigt wird
33 Befehle tragen ihre Taste einmal als Tastenkürzel, das wirkt, und einmal als Text für Befehlspalette und Tastenübersicht, etwa „Strg+N“ in zwei aufeinanderfolgenden Zeilen. Bei neun weiteren nennt die Palette eine Taste, die anderswo gebunden ist („S“ für einen neuen Shot wirkt in der Shot-Leiste). Die neue Tastenübersicht (F1, #475) sagt von sich, keine Taste werde ein zweites Mal aufgeschrieben, liest aber genau diese zweite Angabe.
Was es kostet: Wer eine Taste ändert, muss die zweite Zeile mitändern; sonst zeigen Palette und Übersicht still die alte, und kein Test vergleicht beide.
Vorschlag: Ein Befehl leitet den angezeigten Namen aus seinem Tastenkürzel ab; eine eigene Anzeige bleibt nur, wo die Taste anderswo wirkt. Ein Test prüft, dass jeder Befehl mit Kürzel es auch zeigt.
Aufwand klein. Risiko gering (`tst_keysoverview.qml`, `tst_appheader_palette.qml`).
Beleg: `crates/app/qml/CommandAction.qml:11`, `crates/app/qml/AppHeader.qml:294`, `:295`, `crates/app/qml/NavCommands.qml:62`, `:63`, `crates/app/qml/PlayCommands.qml:34`, `:35`, `crates/app/qml/ShotCommands.qml:51`, `crates/app/qml/ShotPanel.qml:225`, `crates/app/qml/KeysOverview.qml:8`, `:26`.

### 4. Die Ausgabe hat zwei Funktionen, die Text für XML sicher machen, und sie weichen schon voneinander ab
Die Tabellen (ODS, XLSX) lassen Steuerzeichen weg, die XML nicht erlaubt; die SVG-Ausgabe nicht. Eine Notiz mit einem eingefügten Steuerzeichen ergibt eine SVG-Datei, die ein Browser ablehnt.
Was es kostet: Eine Korrektur an einer Stelle erreicht die andere nicht; genau das ist schon passiert.
Vorschlag: Die SVG-Ausgabe ruft die Funktion der Tabellen.
Aufwand klein. Risiko gering (`export/tests`).
Beleg: `crates/export/src/sheet.rs:48`, `crates/export/src/svg.rs:168`, `:213`.

### 5. Was die Auswahl ist und was sie darf, legt das Fenster in eigenen Listen fest, neben denen der Sitzung
Welche Auswahl eine Beschriftung tragen kann, steht im Fenster und in der Sitzung je als eigene Liste; #458 musste beide erweitern, während die übrigen Einträge desselben Kontextmenüs die Sitzung fragen. Zu welchem Element ein angefasster Punkt gehört, bestimmen im Fenster zwei Listen mit einem Restfall „nichts“, obwohl die Sitzung eine Regel ohne Restfall hat. „Die eine gewählte Kamera“ schreibt das Fenster an fünf Stellen selbst (Rest von Fund 5 des 10. Audits, um zwei Stellen gewachsen).
Was es kostet: Jede neue Elementart muss in Fenster und Sitzung gleich eingetragen werden; eine vergessene Stelle bietet einen Befehl an, den die Sitzung ablehnt, und der Restfall verhindert, dass der Compiler sie meldet.
Vorschlag: Die Auswahl des Fensters bekommt „die gewählte Kamera“ und „das Element“ (über die Regel der Sitzung); ob eine Beschriftung möglich ist, fragt das Menü die Sitzung.
Aufwand klein. Risiko gering (Tests in `object.rs`, `arm.rs`, `selection/tests.rs`, `bridge/selection.rs`).
Beleg: `crates/app/src/object.rs:109`, `crates/app/src/bridge/notes.rs:48`, `crates/app/src/bridge/selection.rs:23`, `:97`, `:114`, `crates/services/src/plan_edit/bound.rs:52`, `crates/app/src/arm.rs:47`, `crates/app/src/selection/grips.rs:8`, `crates/services/src/session/timeline.rs:28`, `crates/app/src/bridge/view.rs:294`, `:313`, `crates/app/src/bridge/shots.rs:99`, `crates/app/src/bridge/free.rs:92`, `crates/app/src/bridge/export.rs:236`, `crates/app/src/bridge/picture.rs:94`, `crates/app/src/camera.rs:70`.

### 6. Wieder stehen Dateien knapp unter der Längengrenze, darunter die zwei, die fast jeder PR ändert
- Liste der Planänderungen `services/src/plan_edit.rs` (786; die Aufzählung allein 360 Zeilen, dazu `apply` mit 116 aus der Bestandsliste) und Anzeigedaten `services/src/views.rs` (765, in 11 Commits von 704 gewachsen).
- Kopfzeile `AppHeader.qml` (778): Kopfleiste, Menüs und Sammelstelle aller rund zwanzig Befehlsgruppen der Palette.
- Drehbuchansicht `ScreenplayView.qml` (757), Shot-Leiste `ShotPanel.qml` (749), Zeichenwerkzeuge `app/src/tools.rs` (746).
- Terminal `tui/src/app.rs` (749) und `tui/src/ui.rs` (718).
- Testdateien `tst_projectdialog.qml` (752), `tst_shotlist.qml` (732); der Test `every_key_reads_back` hat genau 80 Zeilen.
Was es kostet: Der nächste PR an einer dieser Stellen scheitert an der Strukturprüfung und wird dann getrennt, wie es gerade passt, nicht nach Aufgaben.
Vorschlag, je eine Naht: Die Aufzählung der Planänderungen bekommt eine eigene Datei, `apply` wird nach Bereichen geteilt (die Tests des Assistenten lesen die Aufzählung aus dieser Datei und ziehen mit). `views.rs` wird nach Bereichen geteilt wie schon Aufschlüsselung, Drehbuch und Team. Die Befehlsgruppen ziehen aus der Kopfzeile in eine eigene Datei, die Kopfzeile und Palette lesen; die Karte des Shots wird eine eigene Datei; das Schreiben von Zahlen mit Einheit zieht aus `tools.rs` aus; Testdateien werden nach Themen geteilt. `ARCHITECTURE.md` wird dabei angepasst.
Aufwand klein je Schritt (reines Verschieben). Risiko keins (Tests vorhanden).
Beleg: `crates/services/src/plan_edit.rs:61`, `:548`, `crates/services/src/views.rs:1`, `crates/mcp/src/plan_edits.rs:101`, `crates/app/qml/AppHeader.qml:82`, `:289`, `:733`, `crates/app/qml/ShotPanel.qml:272`, `crates/app/src/tools.rs:477`, `crates/tui/src/app.rs:1`, `crates/tui/src/ui.rs:1`, `crates/app/src/plan/key.rs:367`, `ARCHITECTURE.md:109`.

### 7. Seiten des Fensters lesen die Shotliste und den Zustand der Ebenen je selbst aus
Für Projektübersicht, Auswahllisten und Spuren gibt es je eine gemeinsame Stelle, die einmal je Änderung liest und einen festen Wert für „kein Projekt“ hat (`ARCHITECTURE.md`). Die Shotliste dagegen wird an vier Stellen gelesen, drei suchen dabei den gewählten Shot selbst heraus, den das Hauptfenster schon hat (neu geschrieben auch in #471 und #473). Gesperrte Ebenen werden viermal gelesen, sichtbare und blasse je zweimal, jedes Mal mit eigener Absicherung für „kein Projekt“.
Was es kostet: Ändert sich die Shotzeile oder was „der gewählte Shot“ heißt, sind drei Seiten nachzuziehen; eine neue Seite, die die Absicherung vergisst, bricht ohne Projekt ab.
Vorschlag: `ShotData.js` und `LayerData.js` nach dem Muster von `ProjectData.js`; den gewählten Shot reicht das Hauptfenster weiter; die Regel in `ARCHITECTURE.md` nennt beide.
Aufwand klein. Risiko gering (`tst_shotcommands.qml`, `tst_exportdialog.qml`, `tst_shotpanel.qml`, `tst_timeline.qml`).
Beleg: `crates/app/qml/Main.qml:72`, `:73`, `crates/app/qml/ShotPanel.qml:44`, `crates/app/qml/ShotCommands.qml:37`, `crates/app/qml/ExportDialog.qml:80`, `crates/app/qml/LayerPopover.qml:18`, `crates/app/qml/PlanContextMenu.qml:46`, `crates/app/qml/PlanLocks.qml:21`, `crates/app/qml/Timeline.qml:54`, `crates/app/qml/ProjectData.js:9`, `ARCHITECTURE.md:113`.

### 8. Den vorgeschlagenen Dateinamen einer Ausgabe bauen vier Stellen mit drei Regeln
Für Plan-Ausgaben bildet die Sitzung den Namen und ersetzt Leerzeichen, „/“, „·“ und „–“. Für Berichte und das Drehbuch-PDF baut die Brücke ihn selbst und ersetzt nur Leerzeichen und „/“. Den Namen der Final-Draft-Datei (#454) bildet der Dialog, indem er „.pdf“ durch „.fdx“ tauscht. Außerdem merken sich Ausgabe-, PDF- und FDX-Dialog je einen eigenen „letzten Ordner“; das FDX bietet nicht den Ordner an, in den man gerade das PDF gelegt hat.
Was es kostet: Ein weiteres Drehbuchformat braucht einen weiteren kopierten Dialog mit eigenem Namenstrick; ein Titel mit „·“ ergibt als Plan einen anderen Dateinamen als als Drehbuch.
Vorschlag: Die Sitzung nennt jeden angebotenen Dateinamen nach einer Regel, wie `ExportFormat::file_name` es für Pläne tut. Ob die Dialoge sich einen gemeinsamen Ordner merken, entscheidest du, denn das ändert das Verhalten.
Aufwand klein. Risiko gering (`tst_exportdialog.qml`, `tst_scriptfdx.qml`, Tests in `bridge/export.rs`).
Beleg: `crates/app/src/bridge/export.rs:346`, `:354`, `:438`, `:443`, `:476`, `crates/services/src/export_format.rs:107`, `crates/app/qml/ExportDialog.qml:43`, `:164`, `crates/app/qml/ScriptPdfDialog.qml:28`, `:49`, `crates/app/qml/ScriptFdxDialog.qml:15`, `:29`, `ARCHITECTURE.md:125`.

### 9. Rahmen, Rand und Titel eines Druckblatts baut jedes Blatt selbst
Bisher eine Beobachtung, jetzt stehen die drei Funktionen an der Grenze: Shotliste 80 Zeilen, VFX-Blatt 78, Kamerablätter 70. Jede rechnet Rand, Breite und Platz unter dem Titel selbst aus und setzt den Titel „Plan · Blatt“ mit eigenem Trenner zusammen. Ist die Seite zu klein, melden Shotliste und Kamerablätter einen Fehler, das VFX-Blatt lässt sich still weg.
Was es kostet: Ein neues Blatt kopiert den Rahmen ein viertes Mal; eine Änderung am Titel braucht drei Stellen; die Shotliste bekommt keine Zeile mehr, ohne vorher getrennt zu werden.
Vorschlag: Der vorhandene Blattschreiber liefert auch Seitenrahmen und Titel samt der Prüfung „Seite zu klein“, alle drei Blätter rufen ihn.
Aufwand klein bis mittel. Risiko gering (`export/tests/export.rs`, `vfx_sheet_tests.rs`, `title_tests.rs`).
Beleg: `crates/export/src/table.rs:83`, `:85`, `:98`, `:103`, `:267`, `crates/export/src/vfx_sheet.rs:50`, `:62`, `:70`, `:74`, `:142`, `crates/export/src/camera_pages.rs:38`, `:44`, `:69`, `:80`.

### 10. Eine Wand mit getippter Länge und ein Raum mit getippter Größe rechnen ihre Ecken im Fenster aus
`ARCHITECTURE.md` sagt: Geometrie gehört in die Stellprobe, nie in eine Oberfläche; auch der Kopf von `tools.rs` verspricht „keine Geometrie außer den zwei Punkten einer Geste“. Für die getippte Wand rechnet das Fenster trotzdem Richtung und Endpunkt aus, für den getippten Raum die Gegenecke.
Was es kostet: Soll der Assistent einmal eine Wand „3 m in diese Richtung“ ziehen oder sollen getippte Maße dem Raster folgen, muss das ein zweites Mal gebaut werden.
Vorschlag: Die Sitzung bekommt „Wand ab Punkt in Richtung mit Länge“ und „Raum ab Ecke mit Breite und Tiefe“; das Fenster reicht nur die Zahl weiter.
Aufwand klein. Risiko gering (`tools/tests.rs` prüft beides).
Beleg: `crates/app/src/tools.rs:1`, `:233`, `:239`, `:254`, `crates/app/src/bridge/draw.rs:322`, `ARCHITECTURE.md:83`.

### Beobachtungen ohne Platz unter den Funden
- Ob jeder Text der Kommandozeile im Katalog steht, prüft ein Test nur in `main.rs`; die vier Katalogtexte der Einstellungen (#465) und Fassungen sieht er nicht (`crates/cli/tests/export.rs:453`, `crates/cli/src/settings.rs:108`, `crates/cli/src/versions.rs:112`).
- „Name ohne Leerzeichen am Rand, nicht leer“ steht in den Projektänderungen dreimal (`crates/services/src/project_edit.rs:493`, `project_edit/team.rs:115`, `project_edit/breakdown.rs:274`).
- Die Regel „internationale Wörter nur bei deutschem Projekt“ steht an drei Stellen mit drei Verhalten: Fenster sperrt, Sitzung setzt still zurück, Kommandozeile lehnt ab (`crates/cli/src/settings.rs:104`, `crates/services/src/session/script_pages.rs:282`, `crates/app/qml/ScriptSetupForm.qml:85`).
- Beim Assistenten baut `edit_project` das Zurücksetzen der Ansicht nach einer Ablehnung ein zweites Mal, statt `on_view` zu rufen; „Done.“ steht zweimal (`crates/mcp/src/project.rs:30`, `crates/mcp/src/edit.rs:94`, `crates/mcp/src/tools.rs:15`).
- Das Titelblatt-Formular des Terminals entfernt Leerzeilen selbst, obwohl das Drehbuchmodul es beim Schreiben tut (`crates/tui/src/app/title.rs:107`, `crates/script/src/title.rs:18`).
- Die Zeitleiste hält die Marke, die die Pfeile verschieben, als zweite Auswahl neben der des Plans und gleicht beide nur für Figurenmarken ab (`crates/app/qml/Timeline.qml:59`, `:150`, `crates/app/src/bridge/retime.rs:46`).
- Die Wörter der Plan-Etiketten (Dezimalzeichen, Einheit, „sitzt“, „liegt“) stellt das Fenster selbst zusammen, neben denselben Wörtern für den Druck (`crates/app/src/plan/height.rs:36`, `crates/services/src/catalog.rs:97`).
- Ein unbekannter Shot bei `klappe --shot` wird still übergangen (`crates/app/src/bridge/start.rs:24`).
- `ARCHITECTURE.md` hat für Besetzung und Team zwei Zeilen, nur die erste nennt die Teile des Fensters; die Datei hat 147 Zeilen, der Skill nennt rund 120 als Obergrenze (`ARCHITECTURE.md:118`, `:130`).

## Seit dem letzten Audit
Behoben aus dem 22. Audit, alle zehn am Code nachgeprüft: Fund 1 (#444), Fund 2 (#448, #450), Fund 3 (#446), Fund 4 (#442), Fund 5 (#445), Fund 6 (#443), Fund 7 (#447), Fund 8 (#441), Fund 9 (#448), Fund 10 (#449). Die Beobachtung zum Test der Rückgängig-Texte ist ebenfalls behoben; die zu den Druckblättern steht jetzt als Fund 9 oben.

Weiter offen (nachgeprüft, wo nicht anders gesagt):
- 3. Audit Fund 1, Rest, und 14. Audit Fund 4: Die Kommandozeile liest Auswahlwerte auf drei Arten, mit englischen Meldungen; durch `settings.rs` sind es mehr geworden (`crates/cli/src/main.rs:471`, `:477`, `:483`, `crates/cli/src/settings.rs:190`, `:212`).
- 5. Audit Fund 4 (`plan_edit/group.rs`) und 10. Audit Fund 4, Rest: ohne neue Prüfung.
- 7. Audit Fund 3 und 8. Audit Fund 2: Nur die Marken wurden zusammengeführt; Bibliothekseinträge und Öffnungen prüfen Ablage und Sitzung je für sich (`crates/store/src/library.rs:108`, `crates/services/src/project_edit/library.rs:132`, `crates/store/src/checks.rs:198`, `crates/services/src/plan_edit/check.rs:221`).
- 7. Audit Fund 5: Raumhöhe 2,6 m in Formular und Modell (`crates/app/qml/LocationEditor.qml:18`, `crates/model/src/project.rs:280`).
- 8. Audit Fund 5: „Punkt in Fläche“ zweimal (`crates/stellprobe/src/hit.rs:110`, `crates/model/src/library.rs:147`).
- 10. Audit Fund 1: eine Funktion schaltet die 3D-Ansicht und fragt sie zugleich ab (`crates/app/src/bridge/free.rs:89`).
- 10. Audit Fund 3, Rest: Farbmischung eines Bildpunkts in Kamerabild und Ausgabe (`crates/app/src/plan/picture.rs:16`, `crates/export/src/style.rs:264`).
- 10. Audit Fund 5: jetzt Teil von Fund 5 oben.
- 14. Audit Fund 2, Rest: `crates/script/src/flow.rs:226` legt `/*` und `*/` noch einmal an.
- 17. Audit Fund 8, Rest: den Weg vom Plan zur Drehbuchzeile baut die Brücke selbst (`crates/app/src/bridge/jump.rs:33`).
- Beobachtungen des 22. Audits: Das Terminal hält Modus und Formular als zwei Werte (`crates/tui/src/app.rs:75`, `:130`) und kopiert gut 60 Texte beim Start (`crates/tui/src/i18n.rs:120`, 69 Zeilen); „Lasso-Auswahl“ meldet „Strg gehalten“ (`crates/app/src/bridge.rs:68`, `crates/app/src/bridge/draw.rs:208`); Dezimalzeichen werden auf mehrere Arten eingesetzt (`crates/app/src/tools.rs:477`, `crates/app/qml/Texts.qml:18`).

Abgelehnt und nicht neu gemeldet: 12. Audit Fund 5.

Bestandsliste: Die Decoder und Packer im Export, `imagehead` `jpeg_frame`, `plan/key.rs` `key`, `error_text`, `field.rs` `name`, `model/src/team.rs` `name` und `script/src/write.rs` `render` sind dichte Rechenwege nach Spezifikation oder flache Listen und in Ordnung, wie sie sind. `plan_edit.rs` `apply` (116 Zeilen) trennt sich nach Bereichen (Fund 6). `store/tests/store.rs` (837) und `services/tests/plan_edit.rs` (841) trennen sich nach Art der Tests. Genau an der Grenze von 80 Zeilen stehen `plan_edit/check.rs` `check`, `export/table.rs` `sheets` (Fund 9) und `export/layout.rs` `item_prims`. `bridge.rs` ist zu Recht ausgenommen und von 1822 auf 1897 Zeilen gewachsen.
