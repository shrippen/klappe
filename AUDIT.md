# Code-Audit Klappe, 22.12.2026, Stand 3cccf6e5

Vier Prüfer haben das Repo aufgeteilt:
- das Fenster in QML mit Tests (445 Dateien)
- das Fenster in Rust mit dem Assistenten (115 Dateien, dazu 9 in C++)
- die Sitzung, also die Programmlogik unter dem Fenster (323 Dateien)
- den Rest (544 Dateien, Skripte eingeschlossen)

Ihre Funde sind zusammengeführt, Doppeltes ist gestrichen, geordnet nach Nutzen je Aufwand. Die Prüfer haben nur gelesen. Die Funde 1 und 2 sind zusätzlich mit einem Test nachgestellt.

## Urteil
Das Repo ist wartbar und steht besser da als beim letzten Audit: Alle zehn Funde vom 08.12. sind behoben, drei davon bis auf einen Rest. Die Bausteine rufen einander so auf, wie `ARCHITECTURE.md` es festlegt. Neue Module (Drehplan, Rollenprofil, Drehorte, Einsortieren) bauen aber wieder nach, was es schon gibt. Zwei Funde sind Fehler, die ein Benutzer merkt.

## Kennzahlen
| | letztes Audit | jetzt |
|---|---|---|
| Quelldateien | 1289 | 1435 (gleich gezählt, ohne die Kopie von Kante und ohne `bridge.rs`) |
| Einträge in der Bestandsliste | 21 | 20 |
| größte Datei (Zeilen) | 838 (`store/tests/store.rs`, Bestandsliste); `bridge.rs` (ausgenommen) 2150 | 841 (dieselbe); Programmcode 789 (`script/src/assist.rs`, mit rund 300 Zeilen Tests); `bridge.rs` (ausgenommen) 2395 |
| längste Funktion (Zeilen) | 124 (Testhilfe); Programmcode 102 (`error_text`) | 124 (dieselbe Testhilfe); Programmcode 109 (`error_text`, eine Zeile je Fehler) |

## Funde
Der Eigentümer hat am 22.12.2026 alle zehn zum Beheben gewählt. Zwei Versionen des Drehplans dürfen nicht gleich heißen; Datei- und Ordnernamen tragen die gezählte Nummer nicht; ist die Kennung des Rechners unbrauchbar, legen beide Programme eine neue an und sagen es.

### 1. Ohne Szenennummern findet ein Teil von Klappe die Szenen im Drehbuch nicht
Trägt ein Szenenkopf keine Nummer, zählt die Szenenkarte keine Einsätze einer Figur, ein neuer Plan bekommt die sprechenden Figuren nicht gestellt, und ein geänderter Szenenkopf kommt nicht im Buch an. Berichte und Besetzung kennen dieselben Figuren trotzdem. Die ersten beiden Folgen sind nachgestellt: Ohne Nummern fiel die Zahl der Einsätze im Beispiel von 1 auf 0, und der neue Plan blieb leer. Die dritte ist am Code gelesen.

Es gibt zwei Wege, eine Szene im Text zu finden. Der neuere merkt sich, welche Szene des Projekts welche im Buch ist; Berichte, Besetzung und Statistik nutzen ihn. Der ältere sucht nur nach der Nummer. Tragen zwei Köpfe dieselbe Nummer, nimmt er den ersten.

Betroffen sind Bücher, die noch nicht in Klappe gespeichert wurden, und Projekte mit gesperrten, aber nie vergebenen Nummern. Bei automatischer Nummerierung vergibt das Speichern die Nummern.

Vorschlag: Der ältere Weg entfällt, alle Stellen fragen den neueren. Aufwand mittel. Risiko gering bis mittel; Tests gibt es, die Fälle ohne Nummern kommen zuerst dazu.

Beleg: alter Weg `crates/services/src/script_refs.rs:159`, `:173`, `:232`, `:248`, `:261`, benutzt in `session/uses.rs:20`, `:49`, `:70`, `session/scene.rs:363`, `:451`; neuer Weg `session/scene_book.rs:81`.
- Behoben: #645

### 2. In sechs Formularen geht Getipptes verloren, wenn sich das Projekt ändert
Person, Figur, Element, Drehort im Projektdialog, Spielort und Szene füllen ihre Felder neu, sobald sich irgendwo im Projekt etwas ändert: durch Rückgängig, den Assistenten oder den Abgleich. Was noch nicht übernommen ist, ist dann weg. Nachgestellt bei der Person: Eine getippte Telefonnummer wurde durch die alte ersetzt, als sich eine andere Person änderte. Die übrigen fünf sind gleich gebaut.

Look, Drehort-Steckbrief und Rollenprofil behalten Getipptes, jedes nach einer eigenen Regel.

Vorschlag: Der gemeinsame Rahmen der Formulare entscheidet, wann neu gefüllt wird, nach der Regel des Drehort-Steckbriefs. Aufwand mittel. Risiko mittel; jedes Formular bekommt zuerst einen Test.

Beleg: Rahmen `crates/app/qml/EditorPane.qml:91`; `PersonEditor.qml:37`, `CharacterEditor.qml:70`, `ElementEditor.qml:60`, `LocationEditor.qml:64`, `PlaceEditor.qml:82`, `SceneEditor.qml:61`; eigene Regeln `LookEditor.qml:58`, `LocationProfile.qml:38`, `RoleProfileEditor.qml:86`.
- Behoben: #635

### 3. Sechs Auswahllisten sind im Fenster von Hand getippt
Rollengröße, Geschlecht, Art des Drehorts, Optik eines Objektivs sowie Ebene und Art eines Set-Feldes stehen im Fenster noch einmal, obwohl die Datentypen diese Listen haben. Ein neuer Wert fehlt dann still. Trägt ein Projekt ihn schon, zeigt der Drehort „Keine Angabe“; bei Rollengröße, Geschlecht und Optik bleibt das Feld leer. Eine Liste weicht schon ab: Eigene Set-Felder dürfen auch „Auswahl“ sein, das Fenster bietet das nicht an.

Vorschlag: Das Fenster bekommt die Listen geliefert, wie bei Berichten und Formatprüfungen. Aufwand klein. Risiko gering, Tests vorhanden.

Beleg: `crates/app/qml/RoleProfileEditor.qml:27`, `:28`, `LocationProfile.qml:14`, `SetLenses.qml:18`, `SetTemplate.qml:26`, `:27`; vorhanden in `crates/model/src/role_profile.rs:20`, `:48`, `crates/model/src/project.rs:260`, `crates/datenblatt/src/model.rs:315`, `template.rs:56`, `:106`.
- Behoben: #637

### 4. Ein neues Feld an Figur oder Drehort ändert bis zu 28 Dateien
Für eine Szene gibt es einen leeren Ausgangswert; wer eine anlegt, nennt nur, was zählt. Für Figur, Drehort und Kamera fehlt er. Das Rollenprofil brauchte deshalb 30 gleiche Zeilen „kein Profil“ in 28 Dateien, fast alle in Tests. Im Review verschwindet darin die eigentliche Änderung.

Vorschlag: Die drei bekommen einen leeren Ausgangswert, Tests nennen nur noch, was sie prüfen. Der Programmcode nennt weiter alle Felder, damit keines vergessen wird. Aufwand klein bis mittel, mechanisch. Risiko gering, beim Bauen fällt jede vergessene Stelle auf.

Beleg: `crates/model/src/project.rs:106`, `:219`, `crates/model/src/camera.rs:8`; Vorbild `project.rs:276`; Beispiele `crates/export/tests/common/mod.rs:17`, `crates/store/tests/store.rs:234`, `crates/stellprobe/tests/picture.rs:21`.
- Behoben: #648

### 5. Die Brücke zum Fenster kopiert drei kleine Abläufe
Die Brücke ist der Teil, der Klicks im Fenster an die Programmlogik weitergibt.

- Das Ende eines Dateiexports (schreiben, melden, Ordner merken) steht sechsmal da. Beim Export von Objekten und Vorlagen fehlt ein Schritt: Klappe merkt sich den Ordner nicht.
- „Zahl oder leer“ und „Auswahl oder leer“ aus einem Formular zu lesen gibt es je dreimal.
- „Material holen, sonst Fehler melden“ steht siebenmal.

Jede neue Funktion bringt die nächste Kopie mit. Vorschlag: je eine gemeinsame Funktion. Aufwand klein. Risiko gering, Tests vorhanden.

Beleg: Export `crates/app/src/bridge/export.rs:73`, `:415`, `:483`, `:540`, `:583`, abweichend `bridge/library.rs:126`; Lesen `bridge/material.rs:21`, `bridge/team.rs:15`, `:30`, `:44`, `:58`, `bridge/location_profile.rs:16`; Material `bridge/material.rs:69`, `:99`, `:264`, `bridge/material_sort.rs:44`, `:108`, `bridge/offload.rs:153`, `:209`.
- Behoben: #640

### 6. Welche Dateien ein Projekt hat und wie kleine gelesen werden, steht in der Ablage mehrfach
Die Projektdateien stehen dreimal untereinander, zweimal alle zehn, einmal acht (Elemente und Looks haben mehrere Dateien und stehen dort gesondert). Fehlt eine neue Datei in der Liste zum Einlesen, bemerkt Klappe Änderungen von außen daran nicht, und kein Test meldet es. Dazu lesen, schreiben und prüfen die Materialdateien je selbst, und die Regel „keine Kennung doppelt“ steht viermal.

Vorschlag: eine Liste der Dateien, eine der Ordner, und gemeinsame Funktionen neben den vorhandenen. Aufwand klein. Risiko gering, Tests vorhanden.

Beleg: `crates/store/src/disk.rs:57`, `:74`, `:88`, `:115`, `:129`; Hilfe `files.rs:206`; Kopien `material.rs:66`, `:142`, `:155`, `material/offload.rs:73`, `:102`, `:129`, `material/arrange.rs:380`, `:392`; Kennungen `breakdown.rs:71`, `:87`, `team.rs:91`, `places.rs:69`.
- Behoben: #639

### 7. „Dieser Name ist schon vergeben“ ist mehrfach gebaut, der Drehplan prüft gar nicht
Bei Plan und Fassung liest der Benutzer „Name vergeben“, bei Element und Look nur, dass der Wert ungültig ist. Zwei Versionen des Drehplans dürfen gleich heißen und sind dann in der Liste nicht zu unterscheiden.

Vorschlag: eine Prüfung mit einer Meldung. Gespeicherte Ansichten bleiben, wie sie sind: Dort ersetzt ein gleicher Name die alte Ansicht, und das ist gewollt. Aufwand klein. Risiko gering, Tests vorhanden.

Beleg: `crates/services/src/versions.rs:20`; `project_edit/plans.rs:227`, `project_edit/breakdown.rs:297`, `:328`, `project_edit/breakdown/looks.rs:42`; Ansichten `project_edit/views.rs:15`; ohne Prüfung `project_edit/schedule.rs:152`, `:285`.
- Behoben: #638

### 8. Listen ruhig nachführen ist dreimal gebaut
Ändert sich das Projekt, sollen Zeilen auf dem Schirm dieselben bleiben, damit ein Klick nicht verloren geht. VFX-Liste, Set-Daten und Drehplan haben dafür je eine eigene Fassung. Eine Korrektur erreicht nur eine davon.

Vorschlag: eine gemeinsame Funktion mit eigenem Test. Aufwand klein. Risiko gering.

Beleg: `crates/app/qml/VfxRows.js:10`, `SetData.js:44`, `ScheduleData.js:42`.
- Behoben: #636

### 9. Dieselbe Szene ohne Nummer heißt je nach Ansicht anders
PDF, Rollenauszüge und Berichte zählen eine Szene ohne Nummer nach ihrem Platz im Buch. Szenenliste, Auszug, Drehansicht, Plantitel und Material zeigen dort nichts. Zwei Ansichten haben eine eigene Regel: Das Treatment überspringt gestrichene Szenen und nennt danach eine kleinere Zahl. „Gehe zu“ zählt nur, wenn im ganzen Buch keine Nummer steht; sonst zeigt es statt der Zahl den Szenenkopf.

Vorschlag: Überall gilt die gedruckte Nummer, roh bleibt sie nur in Eingabefeldern. Aufwand mittel. Risiko mittel, sichtbare Texte ändern sich. Datei- und Ordnernamen bleiben, wie sie sind.

Beleg: Regel `crates/services/src/scene_number.rs:21`; roh `session/views.rs:42`, `session/uses.rs:32`, `session/breakdown.rs:43`, `session/shooting.rs:44`, `session/scene.rs:67`, `material/view.rs:170`; eigene Zählung `session/treatment.rs:91`, `session/goto.rs:81`, `:97`.
- Behoben: #646

### 10. Datenblatt und Sucher führen Gerätedateien je selbst zusammen
Jedes Handy schreibt eine eigene Datei, beim Lesen werden alle zusammengeführt. Dateiname, Prüfungen, Fehler und die Regel, welcher von zwei gleich alten Einträgen gewinnt, stehen in beiden Bausteinen. Geplant sind weitere solche Dateien für Material und Licht; jede bekäme die nächste Kopie.

Vorschlag: Das Gemeinsame kommt in den vorhandenen Baustein `unterwegs/`, am besten vor dem nächsten Modul. Aufwand mittel. Risiko gering bis mittel; beide Seiten haben Tests, Klappe Companion muss die neue Fassung übernehmen.

Beleg: `crates/datenblatt/src/export/device.rs:20`, `:30`, `:64`, `merge.rs:21`, `:114`, `rules/trash.rs:73`; `crates/sucher/src/io.rs:9`, `:24`, `merge.rs:12`, `:39`, `edit.rs:91`.
- Behoben: #641

## Beobachtungen ohne Platz unter den zehn
- **Geräte-Kennung:** Ist die Datei mit der Kennung des Rechners unbrauchbar, bricht der Kartenabzug ab, Klappe legt still eine neue an (`crates/abzug/src/device.rs:38`, `crates/store/src/unterwegs.rs:75`). Ordner, Endung und Berichtsname kennen beide Programme je selbst.
- **Drehplan-Seite:** Das Ziehen mit der Maus ließe sich in eine eigene Datei legen (`crates/app/qml/DrehplanView.qml:331`).
- **Kopfzeile:** Ein neuer Befehl, der das Fenster braucht, ändert drei Dateien (`AppHeader.qml`, `HeaderCommands.qml`, `Main.qml`).
- **Einzelaufrufe:** Das Fenster hat für fast jede Projektänderung einen eigenen Aufruf, Assistent und Drehplan nutzen einen gemeinsamen. Umstellen wäre groß (43 Aufrufe).
- **Abgleich im Fenster:** Die Prüfung „Projekt inzwischen gewechselt“ steht fünfmal da (`crates/app/src/bridge/abgleich.rs:201`, `:262`, `:436`, `abgleich/login.rs:139`, `:199`).
- **Berichte:** Welche Tabelle zu welchem Bericht gehört, steht an zwei Stellen (`crates/services/src/session/report.rs:226`).
- **Vergessene Bearbeitung:** Jede Art von Änderung wird an zwei Stellen ihrer Funktion zugeordnet. Fehlt eine neue an der zweiten, passiert nichts, ohne Meldung (`crates/services/src/plan_edit.rs:178`, `project_edit.rs:242`).
- **XML:** Sonderzeichen werden an drei Stellen verschieden behandelt (`crates/export/src/sheet.rs:48`, `crates/script/src/xml.rs:150`, `crates/mhl/src/xml.rs:5`).
- **Datum einer Fassung:** Es wird in Weltzeit berechnet; kurz nach Mitternacht steht dort der Vortag (`crates/services/src/versions.rs:40`).
- **Dateinamen:** `bridge/script.rs` enthält Szenen und Figuren, das Drehbuch liegt in `bridge/drehbuch.rs`.

## Seit dem letzten Audit
Die Funde vom 08.12.:

| Fund | Stand |
|---|---|
| 1 Dateiformate des Drehbuchs | behoben: #591, #593 |
| 2 Hilfen für Final Draft und Fade In | behoben: #586 |
| 3 Umrechnung der Textstellen | behoben: #584 |
| 4 Zeilenenden | behoben: #594; das Terminal hat noch eine eigene Kopie (`crates/tui/src/buffer.rs:24`) |
| 5 Tageszeit | behoben: #590 |
| 6 Szenennummer | für PDF und Berichte behoben: #592; Rest ist Fund 9 |
| 7 Berichte und Formatprüfungen | behoben: #596, #599 |
| 8 Was nie abgeglichen wird | behoben: #595 |
| 9 Ordner und Adressen auf dem Server | behoben: #598, #600; kleiner Rest (`crates/services/src/abgleich.rs:127`, `:236`) |
| 10 Trefferkarte | behoben: #585 |

Vom 06.12. sind weiter offen:
- der leere Wert „kein Projekt“ (Absicherungen in 64 statt 56 Zeilen, `crates/app/qml/ProjectData.js:8`)
- die Startwerte des Fensters (92 Zeilen, `crates/app/src/bridge/start.rs:58`)
- die Seitenliste im Bauskript (183 statt 154 Seiten, `crates/app/build.rs`)
- Name vergeben (jetzt Fund 7)
- die Plantasten (`crates/app/qml/ShotData.js:39`, `PlanKeys.qml:56`)
- Material baut Szenenlisten nach (`crates/services/src/material/resolve.rs:24`, `listing.rs:32`, `view.rs:163`)
- das Dezimalkomma (`crates/services/src/session/statistics.rs:700`)
- XML und die Absprachen mit dem Kartenabzug (oben)

Abgelehnt und nicht neu gemeldet: Fund 5 des 12. Audits (Kopieren über einen gemeinsamen Ablauf).
