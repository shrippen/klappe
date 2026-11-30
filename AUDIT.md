# Code-Audit Klappe, 30.11.2026, Stand da72481e

## Urteil
Das Repo ist wartbar: Die Schichten halten, die Abhängigkeiten stimmen mit `ARCHITECTURE.md` überein, und von den zehn Funden des 21. Audits sind acht ganz behoben, zwei zum Teil. In den 30 PRs seitdem (Projektdialog, Drehorte im Freien, VFX-Liste, Kamerablick, Drohne) ist ein Muster zurückgekehrt: Eine Regel wird an der Stelle neu geschrieben, an der sie gebraucht wird, statt die vorhandene zu rufen. So prüfen vier Stellen auf eigene Art, ob zwei Szenennummern gleich sind (Fund 1, die Kommandozeile weicht schon ab), drei Wege, was eine Kameramarke darf (Fund 3), und drei Bausteine, ob ein Schuss VFX verlangt (Fund 4). Dazu stehen so viele Dateien knapp unter der Längengrenze, dass der nächste PR an der Planfläche, am Drehbuch oder an der Karte der Auswahl an der CI scheitern kann (Fund 2).

## Kennzahlen
| | letztes Audit | jetzt |
|---|---|---|
| Quelldateien | 880 (davon 381 Tests) | 929 (davon 409 Tests) |
| Einträge in der Bestandsliste | 23 | 22 |
| größte Datei (Zeilen) | 883 (`export/src/jpeg.rs`) | 847 (`store/tests/store.rs`, in der Bestandsliste); im Programmcode 795 (`model/src/plan.rs`); `app/src/bridge.rs` ist ausgenommen und hat 1822 |
| längste Funktion (Zeilen) | 125 (Testhilfe `plan` in `store/tests/store.rs`), im Programmcode 119 (`plan_edit.rs` `apply`) | unverändert |

## Funde

### 1. Ob zwei Szenennummern gleich sind, prüfen vier Stellen auf eigene Art, und die Kommandozeile weicht schon ab
Das Drehbuchmodul hat die Regel: Groß- und Kleinschreibung zählen nicht, „12a“ ist „12A“ (#412). Die Sitzung schreibt sie an zwei Stellen selbst nach und gibt sie den Oberflächen nicht weiter. Die Kommandozeile vergleicht deshalb Buchstabe für Buchstabe: `export --scene 12a` findet die Szene „12A“ nicht.
Was es kostet: Ändert sich, was als gleiche Nummer gilt (Leerzeichen, A-Nummern), sind drei Stellen in zwei Bausteinen nachzuziehen, und kein Test bemerkt die vergessene.
Vorschlag: Die Sitzung bietet „Szene mit dieser Nummer“ an; alle Stellen rufen die Regel des Drehbuchmoduls.
Aufwand klein. Risiko gering (Tests `services/tests/scene_case.rs`, `cli/tests/export.rs`; einer für eine Nummer in Kleinbuchstaben auf der Kommandozeile fehlt).
Beleg: `crates/script/src/numbering.rs:14`, `crates/services/src/session/scene.rs:327`, `crates/services/src/project_edit.rs:468`, `crates/cli/src/main.rs:423`, `crates/services/src/lib.rs:129`.

### 2. Viele Dateien und zwei Funktionen stehen an der Längengrenze, gerade dort, wo am meisten gearbeitet wird
Die Startwerte des Fensters zählen alle rund 75 Felder einzeln auf und haben genau 80 Zeilen; jeder neue angezeigte Wert braucht dort eine Zeile (Rest von Fund 7 des letzten Audits). Knapp unter 800 Zeilen stehen:
- die drei Dateien, die jedes neue Plan-Element ändert: Modell `model/src/plan.rs` (795), Prüfung beim Laden `store/src/lib.rs` (781), Anzeigeliste `stellprobe/src/display.rs` (769);
- drei Rust-Dateien des Fensters, je zur Hälfte Tests: `manage.rs` (766), `plan.rs` (750), `selection.rs` (747);
- sieben Testdateien: `stellprobe/src/display/tests.rs` (800), `script/src/shown_tests.rs` (799), `export/tests/export.rs` (795), `script/src/fdx_tests.rs` (794), `tst_screenplayview.qml` (794), `tst_appheader.qml` (784), `tst_workspace_columns.qml` (776).
Dazu die Funktion `drag` in `bridge/draw.rs` mit 79 Zeilen.
Was es kostet: Der nächste PR an einer dieser Stellen scheitert an der Strukturprüfung und wird dann getrennt, wie es gerade passt, nicht nach Aufgaben. Zuletzt geschah das mit #433.
Vorschlag, je eine Naht: Die Felder der Zeichenwerkzeuge bekommen einen eigenen Zustand mit eigenem Startwert, wie die 3D-Ansicht schon. Im Modell kommen Kamera, Kamerawagen und Lampe in eine eigene Datei. In der Ablage kommen die Prüfungen der Sets und des Registers in eine eigene Datei. In der Anzeigeliste werden Zeichnungen und Figuren je eine Datei. Die eingebauten Tests der Fenster-Dateien wandern in eigene Testdateien, die Testdateien werden nach Themen geteilt. In `drag` kommt die Wahl zwischen Rahmen, Vorschau und Übernahme in eine eigene Funktion. `ARCHITECTURE.md` („Where new things go“) wird dabei angepasst.
Aufwand klein je Schritt, mehrere kleine PRs (reines Verschieben). Risiko keins (Tests vorhanden).
Beleg: `crates/app/src/bridge/start.rs:59`, `crates/app/src/bridge/state.rs:62`, `crates/model/src/plan.rs:347`, `:397`, `:495`, `crates/store/src/lib.rs:515`, `:707`, `crates/stellprobe/src/display.rs:239`, `:423`, `crates/app/src/manage.rs:299`, `crates/app/src/plan.rs:297`, `crates/app/src/selection.rs:293`, `crates/app/src/bridge/draw.rs:184`, `ARCHITECTURE.md:97`, `:105`.

### 3. Was eine Kameramarke darf, prüfen drei Wege je für sich, mit verschiedenen Ergebnissen
Eine Vorlage prüft jede Marke ganz (Ort höchstens 1000 m vom Ursprung, Höhe nach Kamerawagen, Neigung, Objektiv). Eine Änderung im Plan verlangt für den Ort nur eine endliche Zahl und prüft die Höhe an zwei Stellen nacheinander. Beim Laden prüft niemand die Kameramarken; die Sitzung muss deshalb zu hohe Marken dulden, die schon im Projekt stehen. Folge: Eine Figur lässt sich auf 5000 m ziehen, und wer den Plan danach als Vorlage ablegt, bekommt „Wert ungültig“. Dasselbe Muster ist für Öffnungen (7. Audit Fund 3) und Bibliothekseinträge (8. Audit Fund 2) gemeldet und offen.
Was es kostet: Jedes neue Feld oder jede neue Grenze einer Marke muss an drei Stellen in zwei Bausteinen gleich eingetragen werden. `ARCHITECTURE.md` nennt nur die Prüfung beim Laden, und gerade die fehlt für Kameras.
Vorschlag: Die zusammengesetzten Prüfungen (Punkt, Marke, Kameramarke, Öffnung, Bibliothekseintrag) stehen einmal im Modell neben den Grenzen; Laden, Vorlagen und Sitzung rufen sie.
Aufwand mittel. Risiko gering (`store/tests/templates.rs`, `services/tests/plan_edit.rs`).
Beleg: `crates/store/src/template.rs:80`, `:86`, `:97`, `crates/store/src/lib.rs:566`, `crates/services/src/plan_edit/check.rs:127`, `:242`, `crates/services/src/plan_edit/marks.rs:359`, `crates/services/src/project_edit/templates.rs:234`, `crates/model/src/limits.rs:1`, `ARCHITECTURE.md:97`.

### 4. Ob ein Schuss VFX verlangt, entscheiden drei Bausteine je selbst
Die Regel lautet: ein Effekt, oder ein Punkt, der auf der gültigen Checkliste steht. Sie steht in der Stellprobe (Kennzeichen im Plan), im Export (VFX-Blatt, Spalten der Shotliste) und in der Sitzung (Punkte der Karte). Der Export hängt schon an der Stellprobe und könnte ihre Regel nutzen.
Was es kostet: Ändert sich, wann ein Schuss als VFX-Schuss gilt (etwa nur mit offenen Punkten), zeigen Plan, Druck und Karte ohne Meldung Verschiedenes.
Vorschlag: Die VFX-Angaben im Modell bekommen „verlangt VFX bei dieser Liste“ und „benötigte Punkte dieser Liste“; alle drei Stellen rufen das.
Aufwand klein. Risiko gering (`vfx_sheet_tests.rs`, `vfx_tag_tests.rs`, `display/tests/camera_aids.rs`).
Beleg: `crates/stellprobe/src/display/cameras.rs:143`, `:165`, `crates/export/src/shots.rs:192`, `:200`, `crates/services/src/session/shots.rs:74`, `crates/model/src/vfx.rs:5`.

### 5. Jede Änderung an einer Einstellung sucht sie selbst und entscheidet selbst, ob die gesperrte Kamera-Ebene sie verbietet
Zwölf Funktionen der Sitzung suchen den Schuss je mit eigenem Block. Neun lehnen ab, solange die Kamera-Ebene gesperrt ist; das Ändern eines Felds und die beiden VFX-Häkchen nicht. Der Kommentar beim Bild sagt „wie jede Änderung einer Einstellung“, das stimmt also nicht.
Was es kostet: Jede neue Änderung an einem Schuss entscheidet neu, ob die Sperre gilt, und niemand merkt die Abweichung.
Vorschlag: eine gemeinsame Funktion, die den Schuss holt, die Sperre nach einer festen Regel prüft und den Schritt merkt. Welche Regel gilt (Sperre für alle Änderungen am Schuss oder nur für die im Plan sichtbaren), entscheidet der Eigentümer.
Aufwand klein. Risiko gering (`services/tests/shots.rs`, `vfx.rs`, `shot_still.rs`).
Beleg: `crates/services/src/session/shots.rs:44`, `:161`, `:197`, `:220`, `:404`, `crates/services/src/session/vfx.rs:68`, `:91`, `:120`, `crates/services/src/shot_edit.rs:232`, `:280`.

### 6. Ein Schuss wird an 13 Stellen Feld für Feld gebaut
Der Schuss hat 19 Felder und keinen Startwert. Die Sitzung baut einen neuen mit allen Feldern, zwölf Testhilfen in vier Bausteinen tun dasselbe.
Was es kostet: Jedes neue Feld am Schuss sind mindestens 13 Änderungen, die `ARCHITECTURE.md` („New field on a card“) nicht nennt; beim VFX-Feld waren es neun Dateien.
Vorschlag: Das Modell bekommt einen Schuss mit Startwerten (das, was die Sitzung heute anlegt); alle Stellen nennen nur, was abweicht.
Aufwand klein. Risiko keins (bis auf eine Stelle nur Tests).
Beleg: `crates/model/src/shot.rs:16`, `crates/services/src/shot_edit.rs:195`, `crates/store/tests/store.rs:97`, `crates/export/tests/shots.rs:105`, `crates/stellprobe/src/display/tests.rs:477`, `ARCHITECTURE.md:101`.

### 7. Welche Vorschläge eine Drehbuchzeile bekommt und was danach folgt, regeln Fenster und Terminal je selbst
Unverändert seit der Beobachtung des letzten Audits. Beide bestimmen aus der Art der Zeile, ob ein Ort, eine Figur oder nichts vorgeschlagen wird, und beide legen fest, welches Element nach einem gewählten Vorschlag folgt. Die Bausteine liegen im Drehbuchmodul, nur die Verknüpfung ist zweimal geschrieben.
Was es kostet: Eine neue Art Vorschlag (etwa für Übergänge) muss in beiden Oberflächen gleich nachgebaut werden; vergessen, schlagen die Editoren still Verschiedenes vor.
Vorschlag: Das Drehbuchmodul liefert aus Zeile und Art die Vorschläge samt dem Element danach; Fenster und Terminal rufen nur das.
Aufwand klein. Risiko gering (`bridge/drehbuch/tests.rs`, `tui/src/tests/flow.rs`, `tst_scriptsuggest.qml`).
Beleg: `crates/app/src/bridge/drehbuch.rs:92`, `:109`, `crates/tui/src/app/compose.rs:38`, `:180`, `:258`.

### 8. Was ein Zeichenwerkzeug kann, steht in der Werkzeugleiste in acht verstreuten Listen
Die 21 Werkzeuge stehen einmal mit Taste und Symbol. Daneben listen weitere Stellen dieselben Namen: welches eine Wahl braucht (zweimal), einen Namen verlangt, aktiv bleibt, zeichnet, eine Innenfläche hat, einen eigenen Tooltip hat, Optionen zeigt, in welchem Modus es steht. Die Planfläche und die Rust-Seite nennen die Namen noch einmal.
Was es kostet: Ein neues Werkzeug braucht Einträge in bis zu acht Listen in zwei Dateien; fehlt einer, bekommt die Form etwa keine Wahl für die Füllung, und weder Compiler noch Test melden es.
Vorschlag: Jeder Eintrag der Werkzeugliste trägt seine Eigenschaften selbst; die übrigen Stellen lesen sie von dort.
Aufwand klein. Risiko gering (`tst_plantools.qml`, `tst_planarea*.qml`).
Beleg: `crates/app/qml/PlanTools.qml:45`, `:60`, `:72`, `:77`, `:113`, `:118`, `:252`, `:427`, `crates/app/qml/PlanArea.qml:439`, `:504`, `crates/app/src/tools.rs:121`, `:144`.

### 9. Eine Datei namens „manage“ hat vier Aufgaben, und die Kacheln der Startseite werden zweimal gebaut
`app/src/manage.rs` liefert die Projektübersicht, liest getippte Maße, führt die zuletzt geöffneten Projekte samt Kacheln und kennt die Ordner im Benutzerverzeichnis. Für die Kacheln entscheidet sie selbst, ob ein Ordner fehlt und wie er heißt; die Sitzung entscheidet dasselbe noch einmal.
Was es kostet: Wer an Kacheln oder Übersicht arbeitet, muss die ganze Datei lesen (sie steht zudem an der Grenze, Fund 2); ändert sich, wann ein Projekt als fehlend gilt, sind zwei Bausteine zu ändern.
Vorschlag: Die Datei nach ihren vier Aufgaben teilen; die Kachel eines Projekts, auch eines fehlenden, liefert nur die Sitzung.
Aufwand klein. Risiko gering (Tests in der Datei).
Beleg: `crates/app/src/manage.rs:41`, `:104`, `:127`, `:166`, `:231`, `:264`, `crates/services/src/start.rs:44`, `:130`.

### 10. Das Terminal ordnet die Szenen des Buchs über den Text der Nummer zu, obwohl die Sitzung das zuverlässig kann
Das Terminal wählt beim Lesen jede Szene einmal in der Sitzung aus, legt Einstellungen und Marken unter der Szenennummer ab und sucht später mit der Nummer aus dem Buch. Die Sitzung sagt ausdrücklich, dass die Nummer dafür nicht reicht (Buch ohne Nummern, doppelte Nummer), und kennt die Zeile jeder Szene im Buch schon. Die Ablage wird an vier Stellen von Hand neu gelesen, nach einer Antwort im Buch-Dialog nicht.
Was es kostet: Jede Änderung daran, wie Buch und Projekt zusammenfinden, muss das Terminal getrennt nachbauen; fehlt es, zeigt es still fremde oder keine Einstellungen.
Vorschlag: Die Sitzung liefert Einstellungen und Zählungen je Szene des Buchs; das Terminal zeigt sie nur.
Aufwand klein bis mittel. Risiko gering (`tui/src/tests.rs`).
Beleg: `crates/tui/src/links.rs:17`, `:43`, `crates/tui/src/app.rs:189`, `:608`, `crates/tui/src/app/book.rs:102`, `crates/services/src/session/scene_book.rs:1`, `crates/services/src/views.rs:325`.

### Beobachtungen ohne Platz unter den Funden
- Die Namen der Rückgängig-Schritte prüft ein Test, der den Quelltext nach einem Muster durchsucht; vier Schritte, die über Hilfsfunktionen laufen, sieht er nicht (`crates/services/tests/step_texts.rs:46`, `crates/services/src/session/vfx.rs:78`, `crates/services/src/session/shots.rs:206`).
- Das Terminal hält bei jedem Formular Modus und Formular als zwei Werte, die von Hand zusammenpassen müssen (`crates/tui/src/app.rs:77`, `:128`).
- Das Terminal kopiert gut 60 Texte beim Start in eine eigene Ablage, aus einem Grund, den es nicht mehr gibt; die Startfunktion steht bei 69 von 80 Zeilen (`crates/tui/src/i18n.rs:52`, `:199`).
- Kopf, Rand und Kürzen eines Druckblatts baut jedes Blatt selbst (`crates/export/src/table.rs:61`, `crates/export/src/camera_pages.rs:38`, `crates/export/src/vfx_sheet.rs:50`).
- Die Eigenschaft „Lasso-Auswahl“ meldet in Wahrheit „Strg gehalten“ und steuert auch das Verschieben ganzer Wege (`crates/app/src/bridge.rs:68`, `crates/app/src/bridge/draw.rs:207`).
- Dezimalzeichen und Einsetzen von Namen in Texte stehen weiter auf mehrere Arten (`crates/app/src/tools.rs:477`, `crates/app/qml/Texts.qml:8`, `crates/export/src/layout.rs:497`, `crates/services/src/session/statistics.rs:28`).

## Seit dem letzten Audit
Behoben aus dem 21. Audit: Fund 1 (#409), Fund 2 (#418), Fund 3 (#406, #412), Fund 4 (#410, #415), Fund 5 (#413), Fund 6 (#417), Fund 9 (#407), Fund 10 (#408, #411). Fund 7 ist zum Teil behoben (#420; die Startwerte stehen jetzt in Fund 2), Fund 8 für Ansicht des Drehbuchs, Kopfzeile, Planfläche und die Tests von Rasterbild und Bewegung (#405, #414, #419, #421; die übrigen Stellen an der Grenze stehen in Fund 2).

Weiter offen (nachgeprüft, wo nicht anders gesagt):
- 3. Audit Fund 1, Rest: englische Meldungen der Kommandozeile bei falschen Angaben (`crates/cli/src/main.rs:468`, `:474`, `:480`, `:506`, `:512`).
- 5. Audit Fund 4 (`plan_edit/group.rs`) und 10. Audit Fund 4, Rest (`plan_edit/drawings.rs`, `moving/forms.rs`, `display/handles.rs`): ohne neue Prüfung.
- 7. Audit Fund 3 und 8. Audit Fund 2: jetzt Teil von Fund 3 oben.
- 7. Audit Fund 5: Raumhöhe 2,6 m in Formular und Modell (`crates/app/qml/LocationEditor.qml:18`, `crates/model/src/project.rs:280`).
- 8. Audit Fund 5: „Punkt in Fläche“ zweimal (`crates/stellprobe/src/hit.rs:110`, `crates/model/src/library.rs:147`).
- 10. Audit Fund 1: eine Funktion schaltet die 3D-Ansicht und fragt sie zugleich ab (`crates/app/src/bridge/free.rs:89`).
- 10. Audit Fund 3, Rest: Farbmischung eines Bildpunkts in Kamerabild und Ausgabe (`crates/app/src/plan/picture.rs:16`, `crates/export/src/style.rs:21`).
- 10. Audit Fund 5, Teil Fenster: „die eine gewählte Kamera“ viermal (`crates/app/src/bridge/shots.rs:99`, `free.rs:92`, `export.rs:180`, `picture.rs:94`).
- 14. Audit Fund 2, Rest: `crates/script/src/flow.rs:226` legt `/*` und `*/` noch einmal an.
- 14. Audit Fund 4: zwei Papierlisten, die die Kommandozeile mit drei gleichen Einlesefunktionen liest (`crates/model/src/paper.rs:14`, `crates/model/src/script_setup.rs:36`, `crates/cli/src/main.rs:465`).
- 17. Audit Fund 8, Rest: den Weg vom Plan zurück zur Drehbuchzeile baut die Brücke selbst (`crates/app/src/bridge/jump.rs:17`).
- Beobachtung des 21. Audits zu den Vorschlägen beim Tippen: jetzt Fund 7 oben.

Abgelehnt und nicht neu gemeldet: 12. Audit Fund 5.

Bestandsliste: Die Decoder und Packer im Export, `imagehead` `jpeg_frame`, `stellprobe/src/look.rs` `look`, `plan/key.rs` `key`, `error_text`, `field.rs` `name`, `model/src/team.rs` `name` und `script/src/write.rs` `render` sind dichte Rechenwege nach Spezifikation oder flache Listen und in Ordnung, wie sie sind; `error_text` kann kleiner eingetragen werden. `plan_edit.rs` `apply` (119 Zeilen) trennt sich nach Bereichen; `plan_edit.rs` steht bei 777 Zeilen. `store/tests/store.rs` (847) und `services/tests/plan_edit.rs` (841) trennen sich nach Art der Tests. `bridge.rs` ist zu Recht ausgenommen und von 1761 auf 1822 Zeilen gewachsen.
