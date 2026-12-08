# Code-Audit Klappe, 08.12.2026, Stand 2f7968f1

Vier Prüfer haben das Repo aufgeteilt:
- das Fenster in QML (`crates/app/qml` mit Tests, 392 Dateien)
- das Fenster in Rust mit dem Assistenten (`crates/app/src`, `crates/mcp`, 114 Dateien)
- die Sitzung (`crates/services`, 286 Dateien)
- den Rest (485 Dateien und 10 Skripte)

Ihre Funde sind zusammengeführt, Doppeltes ist gestrichen, und sie sind nach Nutzen je Aufwand geordnet. Fast alle Funde haben Tests, auf die sich ein Umbau stützen kann; wo nicht, steht es beim Fund.

## Urteil
Das Repo ist wartbar, die Schichten halten: Jede `Cargo.toml` stimmt mit `ARCHITECTURE.md`, nur die Ablage schreibt Dateien, nur der Server-Baustein spricht mit dem Server. Es steht etwas schlechter da als beim letzten Audit: Keiner der zehn Funde von damals ist behoben, weil noch keiner gewählt war, und drei sind gewachsen (der leere Wert „kein Projekt“, die Seitenliste im Bauskript, die Umrechnung der Textstellen). Die neuen Teile (Abgleich mit Nextcloud, Fade In und OSF, Formatprüfung, vier Berichte) haben Tests, bauen aber oft ein zweites Mal, was es schon gab, mit leicht anderer Regel; am deutlichsten fehlt den drei Dateiformaten des Drehbuchs eine gemeinsame Liste, wie sie Pläne und Berichte haben.

## Kennzahlen
| | letztes Audit | jetzt |
|---|---|---|
| Quelldateien | 1112 und 10 Skripte | 1289, Skripte eingeschlossen (neu vor allem Abgleich, Fade In und OSF, Formatprüfung, Berichte) |
| Einträge in der Bestandsliste | 20 | 21 (neu: `bridge/start.rs` `fresh`, 89 Zeilen) |
| größte Datei (Zeilen) | 838 (`store/tests/store.rs`, Bestandsliste); Programmcode 749; `bridge.rs` (ausgenommen) 2014 | 838 (dieselbe); Programmcode 755 (`ScreenplayView.qml`), Rust 749 (`script/src/pages/block.rs`, `export/src/jpeg.rs`); `bridge.rs` (ausgenommen) 2150 |
| längste Funktion (Zeilen) | 124 (Testhilfe); Programmcode 100 (`error_text`, Bestandsliste) | 124 (dieselbe Testhilfe); Programmcode 102 (`error_text`, Bestandsliste); ohne Bestandsliste 80 (`export/src/layout.rs` `item_prims`, genau an der Grenze) |

## Funde

### 1. Jedes Dateiformat des Drehbuchs hat seine eigene, kopierte Kette vom Lesen bis zum Menü
Das Drehbuch lässt sich als Final Draft (FDX), Fade In und Open Screenplay (OSF) speichern und einlesen. Für Pläne gibt es eine Liste aller Ausgabeformate, für Berichte auch. Alle Oberflächen lesen diese Listen. Beim Drehbuch fehlt so eine Liste. Darum hat jedes Format seine eigene Kette:
- In `script/` eine eigene Liste dessen, was die Datei nicht fassen kann, mit fast denselben Feldern.
- In der Sitzung je eine Funktion zum Schreiben und eine für den Satz „Nicht in der Datei: …“.
- In der Kommandozeile je ein Befehl mit zwei fast gleichen Funktionen, dreimal dieselben 20 Zeilen.
- Im Fenster je ein Aufruf, eine eigene Endung (in Rust und noch einmal in QML), eine Meldung „gespeichert“, ein Dialog, ein Paletten- und ein Menüeintrag.

Beim Einlesen wortet das Fenster die Zeile „Nicht übernommen: …“ je Format selbst; so legt es `ARCHITECTURE.md` heute fest, die Liste würde auch das ersetzen. Das Einlesen wählt das Format über verschachtelte Abfragen der Endung und steht damit genau an der Grenze der Verzweigungen.

**Was es kostet:** Ein viertes Format (Celtx, Highland) braucht rund zehn Stellen in vier Bausteinen, mehr als `ARCHITECTURE.md` nennt. Ein neuer Grund für „geht verloren“ trifft jedes Format einzeln.

**Vorschlag:** Eine Liste „Drehbuchformat“ in der Sitzung, gebaut wie die der Planformate, mit Endung, Lesen, Schreiben und der Verlustzeile. Fenster und Kommandozeile haben dann je einen Aufruf mit dem Format als Wert.

**Aufwand:** mittel (zwei bis drei PRs). **Risiko:** gering; Hin- und Rückweg jedes Formats sind getestet. Die drei Befehle der Kommandozeile haben noch keinen Test, der kommt zuerst.

**Beleg:**
- `crates/services/src/session/file.rs:17`–`:22`, `:290`–`:331`
- `crates/services/src/session/script_fdx.rs:11`, `:35`
- `crates/services/src/session/script_fadein.rs:17`, `:27`, `:50`, `:55`, `:59`
- `crates/script/src/fdx.rs:44`, `crates/script/src/fadein_write.rs:223`
- `crates/cli/src/main.rs:210`, `:223`, `:235`, `crates/cli/src/script.rs:99`–`:163`
- `crates/app/src/bridge.rs:1512`, `:1519`, `:1526`, `crates/app/src/bridge/export.rs:28`–`:30`, `:409`–`:431`
- `crates/app/qml/HeaderCommands.qml:224`, `:245`, `:266`, `crates/app/qml/ScriptImport.qml:19`–`:30`, `:127`–`:134`
- Vorbild `crates/services/src/report.rs:73`–`:104`; `ARCHITECTURE.md:170`

### 2. Der Fade-In-Leser und -Schreiber kopieren die Hilfen von Final Draft, statt sie zu teilen
Beide Formate sind XML mit einem Absatz je Drehbuchelement. Fade In kam später und hat diese Hilfen Wort für Wort übernommen:
- den Figurennamen in Name und Zusatz zerlegen (`ANNA (V.O.)`)
- Leerzeilen im Dialog entfernen
- die Klammern einer Regieanweisung lösen
- das Ende eines Redeblocks finden
- die Namen der Titelfelder, obwohl es dafür schon eine Liste gibt

Andere Teile leiht Fade In unter dem Namen von Final Draft aus: Der Lesefehler trägt für alle Formate diesen Namen, und die Texte „geht verloren“ von Fade In stehen in den Übersetzungen unter Final Draft. Den Figurennamen zerlegen damit drei Stellen. Der Fountain-Leser tut es anders als die beiden XML-Leser: Er nimmt jede Klammergruppe am Ende als Zusatz, die XML-Leser nur die letzte.

**Was es kostet:** Eine Korrektur am Figurennamen, an den Titelfeldern oder an Dialogzeilen erreicht nur das Format, an dem gerade gearbeitet wird.

**Vorschlag:** Die gemeinsamen Hilfen kommen in eine Datei „Drehbuch aus Absätzen“ neben `xml.rs`. Der Lesefehler bekommt einen neutralen Namen, und die Titelfelder kommen aus der vorhandenen Liste.

**Aufwand:** klein. **Risiko:** gering (`fadein_read_tests.rs`, `fadein_write_tests.rs`, `fdx_tests.rs`).

**Beleg:** `crates/script/src/fdx_read.rs:15`–`:17`, `:121`, `:142`, `:148`, `:189`; `crates/script/src/fadein_read.rs:56`–`:58`, `:104`–`:116`, `:445`, `:465`, `:471`, `:554`–`:562`; `crates/script/src/fdx_write.rs:15`, `:354`; `crates/script/src/fadein_write.rs:12`–`:14`, `:37`–`:57`, `:578`; `TITLE_KEYS`, `FdxError`; `crates/script/src/xml.rs:13`; `crates/script/src/parse.rs:599`.

### 3. Die Umrechnung der Textstellen zwischen Fenster und Drehbuch steht jetzt an sechs Stellen statt an einer
Das ist Fund 10 des letzten Audits, und er ist gewachsen. Drei Bausteine zählen Textstellen verschieden:
- das Textfeld des Fensters, in dem ein Emoji zwei Stellen belegt
- der Drehbuchbaustein, für den es ein Zeichen ist
- der Assistent, der nach Bytes zählt (bis zu vier je Zeichen)

Bei Emojis und seltenen Zeichen weichen diese Zählungen also voneinander ab. `ARCHITECTURE.md` legt fest, dass nur der Abschnitt „Units“ in `shown.rs` umrechnet. Seit dem letzten Audit kamen dazu:
- zwei Kopien für „Rede mit Enter teilen“, eine davon Wort für Wort gleich
- eine Umrechnung von Bytes in Zeichen für die Formatprüfung

Suche und Assistent rechnen weiter selbst.

**Was es kostet:** Ein Fehler bei solchen Zeichen muss an sechs Stellen in zwei Bausteinen behoben werden. Wer die Regel in `ARCHITECTURE.md` liest, findet davon nur eine.

**Vorschlag:** Alle Umrechnungen kommen in den Abschnitt „Units“. Der Assistent liefert Zeichenpositionen, die Brücke rechnet bei der Übergabe um.

**Aufwand:** klein. **Risiko:** gering (`drehbuch/tests.rs`, Lint-Tests mit Emoji, `mcp/src/script_edit/tests.rs`).

**Beleg:** `crates/app/src/bridge/drehbuch/shown.rs:247`, `:258`, `:271`; `crates/app/src/bridge/drehbuch.rs:66`, `:80`, `:103`, `:108`, `:147`; `crates/app/src/bridge/search.rs:45`, `:55`; `crates/app/src/bridge/search/lint.rs:20`–`:27`; `crates/mcp/src/script_edit.rs:55`, `:90`; `ARCHITECTURE.md:165`.

### 4. Zeilenenden werden an 13 Stellen neu vereinheitlicht, mit abweichender Regel
Windows- und alte Mac-Zeilenenden werden zu einfachen Zeilenumbrüchen gemacht. Das tun nacheinander:
- die Ablage beim Lesen des Buchs
- der Puffer des Terminals
- fast jede Funktion in `script/` und in der Sitzung, die Text liest

Seit dem letzten Audit kamen drei Kopien dazu, alle aus der Formatprüfung. Die Regeln weichen ab: Die Ablage und das XML-Lesen entfernen auch das unsichtbare Kennzeichen am Dateianfang (Byte-Order-Mark), die anderen Stellen nicht; das XML-Lesen wandelt nur Windows-Enden um.

**Was es kostet:** Zeile und Spalte einer Stelle beziehen sich auf den jeweils eigenen, vereinheitlichten Text. Eine Korrektur der Regel, etwa für den Unicode-Zeilentrenner, erreicht nur eine Kopie. Dann passen die Zeilen von Formatprüfung, Korrektur, PDF und Sides nicht mehr zusammen.

**Vorschlag:** Die Ablage liefert das Buch schon vereinheitlicht, wie heute. Die Funktionen in `script/` und in der Sitzung verlassen sich darauf und vereinheitlichen nicht noch einmal. Für Text, der nicht aus der Ablage kommt (eingelesene Fremddateien, das Terminal), gibt es eine Funktion in `script/`; das Terminal erreicht sie über die Sitzung. Die Ablage darf `script/` nicht benutzen (`ARCHITECTURE.md`), darum bleibt ihre Stelle eine zweite, und ein Test prüft beide gegeneinander. So bleibt jede Schicht, wie sie ist.

**Aufwand:** klein. **Risiko:** gering (Tests in `script/` und `services/`).

**Beleg:** `crates/store/src/files.rs:207`–`:211`; `crates/tui/src/buffer.rs:24`; `crates/script/src/lint.rs:74`, `lint_fix.rs:21`, `xml.rs:170`, `pages/locked.rs:69`, `title.rs:112`, `parse.rs:92`, `:135`; `crates/services/src/lint_text.rs:50`, `session/versions.rs:234`, `script_pages.rs:263`–`:265`, `sides.rs:25`.

### 5. Die Tageszeit eines Szenenkopfs wird an zwei Stellen gelesen, nach verschiedenen Regeln
Die Formatprüfung fragt den Drehbuchbaustein. Der kennt drei Striche (`-`, `–`, `—`) und nimmt den letzten im Kopf. Statistik und Figurenliste lesen selbst. Sie kennen nur zwei Striche und prüfen den Gedankenstrich zuerst. Zwei Beispiele:
- „INT. HAUS — NACHT“ hat für die Formatprüfung eine Tageszeit, in der Statistik aber nicht.
- Bei „INT. A – B - NACHT“ liest die Statistik „B - NACHT“, der Drehbuchbaustein „NACHT“.

**Was es kostet:** Eine neue Schreibweise muss an beiden Stellen nachgezogen werden. Fehlt sie an einer, zählen Bericht und Prüfung verschieden.

**Vorschlag:** Statistik und Figurenliste fragen den Drehbuchbaustein.

**Aufwand:** klein. **Risiko:** gering (Tests in `uses.rs`, `tests/statistics.rs`). Die Statistik zählt danach in den genannten Fällen anders; das ist eine Korrektur, kein reiner Umbau, und braucht darum einen eigenen Test vorab.

**Beleg:** `crates/services/src/session/uses.rs:10`, `:130`–`:139`; `crates/services/src/session/statistics.rs:299`; `crates/script/src/assist.rs:49`, `:104`–`:117` (`heading_time`); `crates/script/src/lint.rs:323`.

### 6. Die Nummer einer Szene, deren Kopf keine trägt, ist je nach Ausgabe verschieden
Ein Buch hat keine Nummern im Text, solange die Nummerierung nicht gesperrt oder das Buch gerade eingelesen ist. Dann ist die Nummer im Szenenregister leer. Drei Stellen zählen in diesem Fall selbst die Position, jede mit eigenem Code:
- das Drehbuch-PDF
- die Sides
- der Notizen-Bericht

Fünf andere Berichte zeigen die leere Nummer: Elemente, Revisionen, Statistik, Dialog und Szenen. Dieselbe Szene heißt also im Notizen-Bericht „3“ und im Elemente-Bericht gar nicht.

**Was es kostet:** Soll eine Szene ohne Nummer anders heißen, etwa „(3)“, sind drei Zählungen und fünf Berichte zu finden.

**Vorschlag:** eine Funktion „Nummer der Szene, wie gedruckt“ in der Sitzung, die PDF, Sides und alle Berichte nutzen.

**Aufwand:** klein. **Risiko:** gering (`note_report.rs`, `element_report.rs`, `sides.rs`, `script_pages.rs`). Fünf Berichte zeigen danach eine Nummer, wo heute keine steht; auch das ist eine Korrektur mit eigenem Test.

**Beleg:** `crates/services/src/session/notes.rs:41`–`:52`; `crates/services/src/sides.rs:88`–`:108`; `crates/services/src/script_pages.rs:401`–`:404`; leer: `crates/services/src/book.rs:552`, `session/element_report.rs:58`, `session/revision_report.rs:65`, `session/statistics.rs:410`.

### 7. Das Fenster tippt die Listen der Berichte und der Formatprüfungen selbst, obwohl die Sitzung sie hat
Die Sitzung führt die zehn Berichte als Liste und gibt sie dem Fenster in den Projektdaten mit. Das Fenster liest diese Liste nicht. Je Bericht hat es von Hand:
- einen Befehl mit Text und Namen
- einen Kurznamen
- einen Eintrag in der Palette
- einen Menüeintrag

Die Regel „Revisionen nur mit gesperrter Fassung“ steht in der Sitzung und noch einmal im Fenster.

Bei den fünf Formatprüfungen ist es ebenso, an fünf Stellen:
- im Modell als Schalter, mit einer Zuordnung von Namen zu Schalter
- in `script/` als eigene Aufzählung
- in der Sitzung als Zuordnung zu Texten, in anderer Schreibweise
- im Fenster als getippte Liste
- in den Übersetzungstexten unter zwei verschiedenen Namensreihen

`ARCHITECTURE.md` verlangt: Die Namen einer Auswahlliste stehen einmal, und die Oberflächen bekommen die Liste von dort.

**Was es kostet:** Ein neuer Bericht braucht vier Stellen im Fenster, eine neue Prüfung rund acht in vier Bausteinen. Fehlt eine Stelle, fehlt der Eintrag still im Menü oder im Projektdialog.

**Vorschlag:** Das Fenster baut Berichtsbefehle und Menü aus der Liste, die es schon bekommt, und die Sitzung gibt je Bericht „möglich ja/nein“ mit. Die Formatprüfungen werden eine Liste im Modell, die alle Stellen lesen; der Abschnitt „wo Neues hingehört“ in `ARCHITECTURE.md` bekommt eine Zeile dafür.

**Aufwand:** klein bis mittel. **Risiko:** gering (`tst_appheadermenus.qml`, `tst_formatchecks.qml`, `services/tests/reports.rs`, `lint_tests.rs`).

**Beleg:**
- `crates/app/qml/ReportCommands.qml:11`–`:25`, `:30`–`:114` (`:103` die Fassungsregel)
- `crates/app/qml/AppHeader.qml:204`–`:214`, `crates/app/qml/HeaderCommands.qml:315`
- `crates/services/src/views/overview.rs:282`, `crates/services/src/report.rs:31`, `:46`, `crates/services/src/session/revision_report.rs:31`
- `crates/model/src/format_checks.rs:8`–`:27`, `:44`–`:50`
- `crates/script/src/lint.rs:29`–`:41`, `:104`–`:118`
- `crates/services/src/lint_text.rs:96`–`:104`
- `crates/app/qml/FormatChecksForm.qml:23`
- `ARCHITECTURE.md:132`

### 8. Was nie abgeglichen wird, steht an drei Stellen mit zwei Regeln
Der Entscheider des Abgleichs (`abgleich/`) lässt `.git`, `.abgleich`, Konfliktkopien und eine Liste des Aufrufers aus. Zwei Stellen lassen aber schon vorher jeden Namen weg, der mit einem Punkt beginnt:
- die Ablage beim Lesen der eigenen Dateien
- die Sitzung beim Auflisten des Servers

Die Regel des Entscheiders für `.git` und `.abgleich` greift deshalb nie. Seine Liste zusätzlicher Ausnahmen geben alle drei Aufrufe leer mit; gefüllt wird sie nur in einem Test.

**Was es kostet:** Wer ändert, was abgeglichen wird, ändert eine der drei Stellen und sieht keine Wirkung. Oder es gilt auf einer Seite anders als auf der anderen, und der Abgleich hält Dateien für gelöscht. Die Beschreibung im Entscheider stimmt nicht mit dem, was wirkt.

**Vorschlag:** Die Regel „wird nie abgeglichen“ steht einmal in `abgleich/`. Ablage und Server-Liste liefern alles, und die leere Liste entfällt.

**Aufwand:** klein. **Risiko:** gering (`abgleich/src/tests.rs`, `store/tests/abgleich.rs`, `services/tests/abgleich.rs` mit eigenem WebDAV-Server).

**Beleg:** `crates/abgleich/src/lib.rs:24`; `crates/abgleich/src/plan.rs:12`, `:151`, `:270`–`:283`; `crates/store/src/abgleich.rs:26`, `:135`; `crates/services/src/abgleich/server.rs:6`, `:49`; `crates/services/src/abgleich.rs:104`, `:151`, `:170`; `crates/services/src/abgleich/resolve.rs:31`.

### 9. Ordner und Adressen auf dem Server rechnen vier Bausteine je selbst
- **Ordnerbaum:** Den Ordnerbaum des Servers geht der Server-Baustein ab; das nutzt nur Klappe Companion. Die Sitzung hat für den Abgleich einen zweiten Rundgang nach demselben Muster (er holt keine Inhalte und merkt sich ausgelassene Namen), mit derselben Hilfe zum Zusammensetzen von Pfaden, diese Zeichen für Zeichen gleich.
- **Pfade:** Die Ordnerwahl im Fenster setzt Pfade selbst zusammen („Ordner in Ordner“, „eine Ebene hoch“).
- **Gespeicherte Adresse:** Wie ein Serverordner im gespeicherten Zustand steht, regeln Sitzung und `abgleich/` je zur Hälfte.
- **Sonderzeichen:** Sonderzeichen in einer Adresse (geschrieben als `%20` und ähnlich) entschlüsseln vier Stellen von Hand; der Server-Baustein nutzt dafür eine Bibliothek.
- **Kontoname:** Den angezeigten Kontonamen zerlegt das Fenster selbst aus der Adresse.

**Was es kostet:** Ändert sich die Regel für Pfade oder für die gespeicherte Adresse, findet die Sitzung still keine Verknüpfung mehr, oder Companion und Klappe weichen voneinander ab.

**Vorschlag:**
- Der Server-Baustein bekommt „Ordnerbaum auflisten“, auf dem sein heutiger Rundgang aufbaut.
- `abgleich/` bekommt „Adresse aus Konto und Ordner“ und „Ordner unter dieser Adresse“.
- Die Ordnerliste der Sitzung nennt zu jedem Ordner den fertigen Pfad.
- Das Konto liefert seinen Anzeigenamen.

**Aufwand:** klein bis mittel (zwei PRs). **Risiko:** gering (`remote/src/tests.rs`, `services/tests/abgleich.rs`, `tst_syncfolderdialog.qml`).

**Beleg:** `crates/remote/src/tree.rs:24`–`:65` (`fetch_tree`, `join`), `percent_encoding`; `crates/services/src/abgleich/server.rs:9`, `:37`–`:64`; `crates/services/src/abgleich.rs:118`–`:128`, `:191`–`:196`, `:242`–`:264`; `crates/abgleich/src/state.rs:148`, `:166`–`:190`; `crates/app/qml/SyncData.js:25`–`:33`, `crates/app/qml/SyncFolderDialog.qml:57`, `:65`, `:70`, `:134`; `crates/app/src/fileurl.rs:56`–`:70`, `crates/abzug-fenster/src/fileurl.rs:21`; `crates/app/src/sync.rs:175`–`:181`.

### 10. Die Karte der Formatprüfung ist eine Kopie der Suchkarte
Die neue Karte „Formfehler“ übernimmt die Suchkarte fast Zeile für Zeile:
- den Rahmen
- die Kopfzeile mit Zähler, Pfeilen und Schließen, je mit Tooltip
- das Springen mit Umlauf am Ende
- das Übernehmen einer Änderung

Dass immer nur eine der beiden Karten offen ist und welche ausweicht, regelt die Drehbuchseite von Hand in beide Richtungen. Sie wuchs dadurch von 732 auf 755 Zeilen, die Grenze liegt bei 800. Das ist der Rest von Fund 9 des vorletzten Audits.

**Was es kostet:** Eine Änderung am Blättern oder an der Kopfzeile (Tastatur, Barrierefreiheit) muss beide Karten treffen. Eine dritte Karte dieser Art schiebt die Drehbuchseite über die Grenze.

**Vorschlag:** ein Baustein „Trefferkarte“ mit Rahmen, Kopfzeile, Blättern und Platzwahl, den Suche und Formatprüfung nur füllen.

**Aufwand:** klein bis mittel. **Risiko:** gering (`tst_screenplaysearch.qml`, `controller/script_lint.qml`, `controller/script_search.qml`).

**Beleg:** `crates/app/qml/ScriptLint.qml:93`–`:139`, `:155`–`:213`; `crates/app/qml/ScriptSearch.qml:79`–`:102`, `:124`–`:195`; `crates/app/qml/ScreenplayView.qml:287`–`:297`, `:593`–`:629`.

### Beobachtungen ohne Platz unter den Funden
- **Berichte:** Welcher Bericht welche Tabelle baut, ist auf zwei Weichen verteilt. Eine davon hat einen Zweig „alles andere“, der still eine leere Tabelle liefert (`services/src/session/report.rs:103`–`:110`, `:153`–`:159`). Das Trennzeichen „, “ steht dreimal.
- **Statistik:** Sie zählt die Repliken je Figur zweimal mit fast gleicher Schleife (`statistics.rs:252`–`:258`, `:358`–`:367`). Der Dialogbericht trennt sich bei `dialogue_table` (`:483`) als eigene Datei.
- **Abgleich, kleine Prüfungen:**
  - „Serverdatei eines Schritts“ steht sechsmal.
  - „Datei noch wie geplant“ steht dreimal.
  - „Löschen mit Versionsmarke“ steht zweimal.
  - Den Zustand nach dem Hochladen holen zwei Stellen auf zwei Wegen.
  
  Belege: `services/src/abgleich/job.rs`, `resolve.rs`.
- **Abgleich, Namen:** Deutsch und Englisch stehen gemischt (`Konflikt` neben `ConflictKind`, `Lauf` neben `run`, `ziel` neben `path`). `SyncProblem` wird angeboten, aber nicht genutzt.
- **Abgleich, Lauf:** Ob ein Lauf hier etwas geändert hat, rechnet das Fenster selbst und zählt Löschungen auf dem Server mit (`app/src/sync.rs:136`–`:140`).
- **Abgleich, Brücke:** Ein fehlendes Passwort wird je nach Knopf anders gemeldet. Der Text „Schlüsselspeicher hat abgelehnt“ steht zweimal (`app/src/bridge/abgleich.rs:73`–`:84`, `:387`–`:394`). „Projekt inzwischen gewechselt“ steht fünfmal von Hand.
- **Leere Eingaben:** „Kennung oder keine“ und „Zahl oder keine“ liest die Brücke an acht Stellen selbst, obwohl `typed.rs` dafür da ist.
- **`drehbuch.rs` in der Brücke:** Die Datei hat sechs Aufgaben auf 652 Zeilen. Die Formatprüfung liegt unter `search/`, ihr Schalter in `drehbuch.rs`.
- **Tasten:**
  - Die Tastenfunktion des Drehbuchs steht bei Verzweigungen und Verschachtelung genau an der Grenze der Strukturprüfung (`ScriptKeys.qml` `pressed`, 15 und 4).
  - Die Escape-Taste des Plans steht bei den Verzweigungen an der Grenze (`PlanKeys.qml` `escapeStep`, 15).
  - Die nächste Taste im Drehbuch braucht eine Tabelle „Taste → Handlung“.
- **Zustandsnamen des Abgleichs:** Sie stehen in Rust als Konstanten, in QML fünfmal von Hand.
- **Figurennamen:** Die Formatprüfung vergleicht `O’BRIEN` und `O'BRIEN` als gleich, der Rest von Klappe nicht. Eine Angleichung ändert das Verhalten.
- **Fehlertexte:** `error_text.rs` `problem_text` hat einen Zweig „alles andere ergibt leeren Text“, gegen den eigenen Kommentar „no catch-all“ (`:74`, `:116`–`:122`).
- **Testserver:** Der WebDAV-Testserver der Sitzung kopiert Zertifikate und das Lesen einer Anfrage aus den Tests von `remote/`.

## Seit dem letzten Audit
Der Eigentümer hat aus dem Audit vom 06.12. noch keine Funde zum Beheben gewählt. Stand:
- **Fund 1** (leerer Wert „kein Projekt“, 44 Absicherungen): offen, leicht schlimmer. `SyncData.js` ist ein siebter Leser mit eigener Regel, `SyncHeldDialog.qml` baut seinen leeren Wert selbst.
- **Fund 2** (Vertrag Abzug–Klappe): offen, unverändert. Der Konfigurationsordner wird dreimal ausgerechnet, `.abzug-teil` steht dreimal, und der Test schreibt den Bericht von Hand. Neu hängt auch der Abgleich an demselben Konfigurationsordner.
- **Fund 3** (Startwerte des Fensters): teilweise. Die Funktion steht seit e8697c3e mit 89 Zeilen in der Bestandsliste. Weil ein Eintrag nur schrumpfen darf, muss jeder neue Fensterwert ihn wieder anheben. Vorschlag: sie wie die große Brückendatei von der Prüfung ausnehmen und das in `ARCHITECTURE.md` begründen (`bridge/start.rs` `fresh`).
- **Fund 4** (Seitenliste im Bauskript): offen, gewachsen auf 154 Seiten und 11 Skripte, acht neue Zeilen.
- **Fund 5** (Name vergeben, fünfmal): offen, unverändert.
- **Fund 6** (Plantasten doppelt): offen, unverändert.
- **Fund 7** (Material baut nach): offen, unverändert.
- **Fund 8** (Dezimalkomma): offen, unverändert, keine neue Kopie.
- **Fund 9** (XML dreimal abgesichert): offen, nicht schlimmer. Fade In und OSF gehen durch `script/src/xml.rs`. Neu nutzt der Server-Baustein eine XML-Bibliothek (`quick-xml`); damit gäbe es einen zweiten Weg zu einer gemeinsamen Stelle.
- **Fund 10** (Umrechnung der Textstellen): schlimmer, jetzt Fund 3.
- **Ältere Beobachtungen:** weiter offen, unter anderem:
  - Seiten prüfen per `typeof` auf Funktionen.
  - Vier Seiten suchen die gezeigte Szene selbst.
  - CONT'D/WEITER/FORTS. an drei Stellen.
  - Der Winkel zwischen zwei Blickrichtungen dreimal.
- **Bestandsliste:** 21 Einträge (neu `fresh`).
  - `error_text` wuchs auf 102 Zeilen und bleibt eine flache Liste. Ihr Teil `problem_text` sollte ohne „alles andere“ auskommen.
  - In Ordnung, wie sie sind: die Decoder (`inflate.rs` `dynamic`, `jpeg.rs`, `font.rs`, `imagehead`, `png.rs`), `plan/key.rs` `key`, `field.rs` `name`, `check.rs` `check`, `team.rs` `name`, `write.rs` `render` und `store/tests/store.rs`.
  - An einer Naht trennbar: `export/src/scan.rs` `scan` (Kanten sammeln / Zeile füllen), `export/src/deflate.rs` `block` (Häufigkeiten / Block schreiben) und `plan_edit/group.rs` `copy` (vier Zweige als eigene `copy_*`).
  - Nahe an der Grenze:
    - `export/src/layout.rs` `item_prims` (80)
    - `project_edit/templates.rs` `save` (79)
    - `session/notes.rs` `note_table` (73)
    - `script/src/fadein_read_tests.rs` (796 Zeilen)
    - `abgleich/src/tests.rs` (789 Zeilen)
    - `ScreenplayView.qml` (755 Zeilen)
