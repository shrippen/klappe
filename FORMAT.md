# Projektformat

Ein Klappe-Projekt ist ein Ordner aus Textdateien, damit Git es versionieren und vergleichen
kann (NF-03). Umsetzung: `crates/store`; Beispiel: `testdata/beispiel.klappe/`.

```
<name>.klappe/
├── projekt.toml         Formatversion, Titel, Papier, Drehbuchseiten ([script]), Formatprüfung ([format_checks]), Autokorrektur ([autocorrect]), eigene Wörter ([words]), Kopf- und Fußzeile ([page_lines]), gespeicherte Ansichten
├── figuren.toml         Figuren, je ein [[figur]]
├── orte.toml            Spielorte der Szenenköpfe, je ein [[ort]] (optional)
├── bibliothek.toml      eigene Objekte der Bibliothek, je ein [[objekt]] (optional)
├── vorlagen.toml        eigene Vorlagen, je ein [[vorlage]] (optional)
├── drehorte/<id>.toml   ein Drehort samt Set (Wände, Objekte)
├── szenen.toml          Register der Drehinhalte (Szenen, Content Items), je ein [[szene]], in Projektfolge
├── szenen/<id>.json     Stellprobe je Drehinhalt: eigener Drehort, Zeitpunkt der Sonne, Floorplans (Nummer und Kopf stehen im Register)
├── breakdown/elemente.toml  Elemente des Breakdowns, je ein [[element]] (optional)
├── breakdown/looks.toml  Looks der Figuren, je ein [[look]] (optional)
├── breakdown/szenen/<id>.toml  Szenenblatt der Szene <id> (optional)
├── personen.toml        Personen, Besetzung, Cast-Nummern gesperrt (optional)
├── kontakte.toml        Vertrauliches: Kontakt, Angaben und Sperrzeiten je Person, Agenturen, Verteiler (optional)
├── drehplan/<id>.toml   eine Version des Drehplans: Drehtage und Streifen (optional)
├── bilder/<name>.png    Bilder für Hintergründe (PNG, JPEG), vom Nutzer hinzugefügt
├── fotos/<hash>.jpg     Fotos der Drehorte, von Klappe geschrieben (optional)
├── drehbuch.fountain    Drehbuch als Text (optional)
├── nummern.toml         Sperrstand der Szenennummern (optional, DB-33)
├── drehbuch/fassungen.toml  gesperrte Fassungen des Drehbuchs, je ein [[fassung]] (optional, DB-40)
├── drehbuch/fassungen/<id>.fountain  der Buchtext der Fassung <id>, wie er beim Sperren stand
├── unterwegs/<modul>/<gerät>.yaml  Daten vom Set aus Klappe Companion, eine Datei je Gerät (siehe unten)
├── unterwegs/geraete/<gerät>.yaml  Name des Geräts, eine Datei je Gerät, für alle Module (siehe unten)
├── unterwegs/material/<gerät>.yaml  gemeinsames Material des Projekts: LUTs, Rahmen, Falschfarben, Ziele (siehe unten)
├── unterwegs/klecks/lauf-<gerät>.yaml  was ein Lauf von Klecks gerade liest (siehe unten)
├── unterwegs/sucher/<gerät>.yaml  Bilder des Suchers und sein Kameraformat (siehe unten)
├── .sicherung/          Sicherung ungespeicherter Änderungen (optional, siehe unten)
├── .verdraengt/<Zeit>/  von außen geänderte Dateien, die „Überschreiben“ ersetzt oder entfernt hat (optional, siehe unten)
└── .abgleich/           kurzlebige Kopie beim Übernehmen einer Änderung von außen (siehe unten)
```

## Regeln

- **Formatversion:** `format_version` in `projekt.toml` (aktuell 6). Gelesen wird nur die Version
  des Programms, jede andere wird gemeldet. Einzige Umstellung: Ein Ordner der Version 5 wird beim
  Öffnen auf 6 gebracht und gespeichert, samt Sicherung: Der Text `agency` einer Person in
  `personen.toml` wird ein `[[agentur]]` in `kontakte.toml` (gleicher Text, Groß/Klein egal, eine
  Agentur `a1`, `a2`, …; wer schon eine Agentur hat, behält sie). Geschrieben wird `kontakte.toml`,
  dann `personen.toml`, zuletzt `projekt.toml`; nach einem Abbruch setzt das nächste Öffnen fort.
  Ohne Texte ändert sich nur `projekt.toml`. Kommen Texte auch bei Version 6 zurück (nur
  `personen.toml`, etwa durch Abgleich oder Git), gilt der Ordner wie Version 5 als noch
  umzustellen; nennt ein Text eine andere Agentur als die vorhandene, bleibt diese, die genannte
  kommt als `[[agentur]]` dazu, und das Öffnen meldet es. Die Kacheln der Startseite schreiben
  nichts. Kommt bei offenem Projekt nur `personen.toml` in alter Form zurück, wird sie umgestellt
  und wie jede Änderung von außen übernommen, ein abweichender Text auch dann gemeldet; scheitert
  die Umstellung (kaputte `kontakte.toml`, doppelte Id), wird nur das Speichern des ganzen
  Projekts abgelehnt; das Speichern allein des Drehbuchs (TUI) und Schreiber einzelner Dateien
  (Szenennummern, Antworten) gehen weiter, ohne beide Dateien anzufassen. Ein Ordner einer
  anderen Version wird gemeldet und nicht beschrieben. Version 4 und älter wird nicht migriert
  (es gibt kein Release).
- **Register `szenen.toml` (Formatversion 3):** je Drehinhalt ein `[[szene]]` mit `id` (zufällig,
  8 Zeichen aus `a-z2-7`, nie aus der Nummer gebildet, bleibt für immer), `art`, `number`,
  `heading`, `state`, `prints` und `refused`. `art`: `scene` (Standard), `interview`, `statement`,
  `cutaways` (Schnittbilder), `vignette`, `intro` (Einführung), `vlog`; bei einem Content Item
  ist `heading` der Titel. `state`: `in-book` (Standard, nicht geschrieben) oder `not-in-book`
  (aus dem Buch gestrichen, bleibt mit seinen Floorplans). `prints`: Fingerabdrücke der Elemente
  im Buch, je `"<Art>:<Hash>"` (Zahl, Doppelpunkt, 8 Hexziffern), wie `script/` sie bildet; nicht
  geschrieben, solange leer. Die Folge der Einträge ist die Folge im Projekt. Zu jedem Eintrag
  gehört `szenen/<id>.json` (fehlt sie, hat er keinen eigenen Drehort und keinen Plan). Eine Datei ohne
  Eintrag (Absturz beim Speichern, Git-Zusammenführung) lädt: als Eintrag am Ende, ohne Nummer
  und Kopf, `state = "not-in-book"`; das Programm meldet es. `save` schreibt erst die
  Szenen-Dateien, dann `szenen.toml`, dann löscht es Dateien ohne Eintrag. `szenen.toml` lehnt
  unbekannte Schlüssel, unbekannte `art`- und `state`-Werte, ungültige `prints` und `refused`, doppelte
  Ids (auch nur in der Groß-/Kleinschreibung) und Ids, die kein Dateiname sein können, ab;
  `heading` ist eine Zeile. Enthält `szenen.toml` Git-Konfliktmarken (`<<<<<<<` am Zeilenanfang) oder
  `drehbuch.fountain` eine vollständige Konfliktfolge (`<<<<<<<`, `=======`, `>>>>>>>`), lädt
  das Projekt nicht und der Fehler nennt Datei und Zeile. Nummer, Kopf, `state` und `prints`
  folgen dem Buch: Beim Öffnen und Speichern gleicht Klappe die Einträge mit
  `drehbuch.fountain` ab (`script/` `align`, verbunden in `services/`); mit Buch steht die Folge
  im Text, Einträge ohne Szene im Buch (`not-in-book`, offene Fragen, Content Items) folgen
  danach in ihrer Folge. Die `prints` einer Szene des Buchs beginnen mit dem Kopf
  (Art 0); ein Eintrag ohne `prints` kennt noch kein Buch und wird nur zugeordnet, wenn
  Nummer und Kopf beide gleich sind und auf beiden Seiten nur einmal vorkommen, sonst
  gefragt. Eine offene Frage steht nur in der Sitzung. `refused`: Szenen des Buchs, die der
  Eintrag laut Antwort des Nutzers („nicht im Buch“) nicht ist, je 16 Hexziffern über Nummer,
  Kopf und `prints` der Szene; nach ihnen wird nicht wieder gefragt, solange ihr Inhalt
  gleich bleibt. Nicht geschrieben, solange leer; wird geleert, sobald der Eintrag einer
  Szene zugeordnet ist.
- **Breakdown (DB-60, D-22):** `breakdown/elemente.toml` hat je Element ein `[[element]]` mit `id`
  (zufällig, stabil), `category`, `name`, `description` (nur geschrieben, wenn nicht leer) und
  `status`. `category`: `costume`, `makeup`, `construction`, `set-dressing`, `prop`, `graphics`,
  `vehicle`, `animal`, `vfx`, `sfx`, `sound`, `music`, `camera-light`, `stunt`, `other` (in dieser
  Folge); `status`: `open` (Standard), `working`, `ready`. Jede `id` kommt einmal vor und ist nicht
  leer, eine unbekannte `category` oder ein unbekannter `status` lädt nicht. Der Name ist je
  Kategorie einmalig (Groß- und Kleinschreibung zählt nicht), das prüft das Programm beim
  Ändern, nicht Laden. `breakdown/szenen/<id>.toml` ist das Szenenblatt der Szene (oder des Content
  Items) mit dieser Id und hat die Schlüssel `story_day` (Spieltag), `prestop_s` (Vorstopp in
  Sekunden), `planned_min` (geplante Drehdauer in Minuten), `continuity`, `note` (Hinweis für die
  Produktion), `strands` (Strang-Ids aus `projekt.toml`, K-43), `stamp` (Stempel, ein kurzes Wort wie `NEU`, höchstens 20 Zeichen), `elements` (Element-Ids in der Reihenfolge der Szene), `excluded` (Element-Ids
  von Vorschlägen aus dem Set, die der Nutzer ausgeschlossen hat) und `characters` (Figuren-Ids
  ohne Dialog in der Szene: stumme Figuren und Komparsen, eine Figur mit `group` mit ihrer Kopfzahl), `excluded_characters` (Figuren-Ids von Vorschlägen für stumme Figuren, K-68, die der Nutzer ausgeschlossen hat; Löschen der Figur nimmt ihre Id aus allen Blättern) und `marks` (im Text der Szene markierte Stellen, D-23: je Eintrag `element`, die Element-Id, `text`, die markierten Wörter, und `occurrence`, das wievielte Vorkommen dieser Wörter im Text der Szene ab 0, Zeile für Zeile in Lesefolge gezählt; der Fountain-Text bleibt unverändert) und `looks` (Tabelle Figuren-Id → Look-Id: der Look, den die Figur in der Szene trägt); jeder Schlüssel nur
  geschrieben, wenn nicht leer. Die sprechenden Figuren stehen nicht darin, sie folgen aus den
  Figurenzeilen des Buchs. `uses` (K-66) hat je `[[uses]]` ein `element` (Element-Id, die in
  `elements` steht), `count` (ganze Zahl ab 1; fehlt: nicht genannt, nicht 1) und `note` (Hinweis
  zur Verwendung in dieser Szene), beide optional und nur geschrieben, wenn gesetzt; einen Eintrag
  gibt es nur für Elemente mit Angabe. Ein `element`, das nicht in `elements` steht, `count = 0`,
  ein Eintrag ohne `count` und `note` und dasselbe `element` zweimal laden nicht. `breakdown/looks.toml` hat je Look ein `[[look]]` mit `id` (zufällig,
  stabil), `character` (Figuren-Id), `name` und `elements` (Element-Ids, nur Kostüm und
  Maskenbild; nur geschrieben, wenn nicht leer). Jede `id` kommt einmal vor und ist nicht leer,
  sonst lädt die Datei nicht; der Name ist je Figur einmalig (Groß- und Kleinschreibung zählt
  nicht), das prüft das Programm beim Ändern, nicht Laden. Entfernt Klappe eine Figur, entfernt es
  ihre Looks mit; ein Look einer Figur, die es nicht gibt (von außen bearbeitet), oder mit
  Element-Ids ohne Element lädt und bleibt; das Programm bietet ihn nicht an, solange keine Figur
  mit dieser Id entsteht (die Id kommt aus dem Namen: eine neue Figur gleichen Namens bekommt ihn). Ein Objekt eines Sets (`drehorte/<id>.toml`) hat optional `element`,
  die Id des Elements, für das es steht; es erscheint dann im Szenenblatt jeder Szene, die an
  diesem Drehort gedreht wird, als Vorschlag. Beide Dateien und der Ordner sind optional und
  fehlen, solange es nichts gibt: `save` schreibt kein Blatt, das leer ist, und löscht Blätter
  ohne Szene. Ein Blatt ohne Szene lädt nicht (es wird ignoriert); ein Blatt oder Objekt, das
  eine unbekannte Element- oder Figuren-Id nennt, lädt und wirkt nicht (kein Fehler), wie andere
  Verweise ins Leere. Löschen eines Elements nimmt es aus allen Blättern und Objekten. Keine neue Formatversion, ältere Projekte
  laden unverändert.
- **Papier:** `paper` in `projekt.toml`, z. B. `"a4-portrait"`: Größe (`a4`, `a3`, `letter`),
  Bindestrich, Ausrichtung (`portrait`, `landscape`). Das Blatt, auf dem zuletzt ausgegeben wurde;
  der Ausgabedialog beginnt damit. Fehlt der Schlüssel (und er wird bei `a4-landscape` nicht
  geschrieben), gilt A4 quer; ein unbekannter Teil gilt als sein Standard (`a3` ist A3 quer,
  `tabloid` A4 quer), ein Wert, der kein Text ist, lädt nicht. Keine neue Formatversion: ältere
  Fassungen verlieren ihn beim Speichern.
- **Drehbuchseiten:** Tabelle `[script]` in `projekt.toml` (DB-30, DB-31, DN-05, F-01, F-04);
  fehlt sie, gilt alles Folgende als Standard, und sie wird nicht geschrieben. `language`: `de`
  oder `en`, die Sprache des Projekts; beim Anlegen steht dort die Sprache der Oberfläche, fehlt
  das Feld (ältere Projekte), entscheidet sie.
  `words`: `local` (Standard) oder `international`, die Wörter am Seitenumbruch: `local`
  heißt die der Sprache ((WEITER), (FORTS.) im deutschen, (MORE), (CONT'D) im englischen
  Projekt), `international` immer (MORE), (CONT'D). `paper`: `a4` (Standard) oder `letter`, das
  Papier der Seitenzählung und des Drehbuch-PDFs. `contd_after_action` (`true` oder `false`,
  Standard `false`): (CONT'D) auch, wenn dieselbe Figur nach Handlung weiterspricht.
  `scene_continued` (K-40): `on` (Standard, auch wenn das Feld fehlt; dann nicht geschrieben)
  oder `off`: Läuft eine Szene über den Seitenumbruch, steht unten rechts (FORTS.) und oben auf
  der nächsten Seite FORTSETZUNG: mit der Szenennummer (englisch (CONTINUED), CONTINUED:; Wörter
  wie bei `words`). Die Zeilen zählen zur Seite, nicht zur Länge der Szene. Ein unbekannter Wert
  gilt als `on`. Sind die Seiten gesperrt, gilt der Wert der letzten Fassung (`fortsetzung`),
  und jede weitere Fassung übernimmt ihn.
  `line_slack` (K-41): `off` (Standard, dann nicht geschrieben) oder `on`: eine Zeile darf bis zu
  zwei Zeichen über die Breite ihres Elements laufen, damit das letzte Wort eines Absatzes nicht
  allein in einer neuen Zeile steht (nur wenn es samt Leerzeichen so hinpasst). Das gilt nur für
  Elemente, die mit den zwei Zeichen im Textbereich bleiben (Dialog, Klammer, Liedtext); nicht
  für Handlung und Szenenkopf (Szenennummer und Revisionsmarke stehen rechts daneben), Figur,
  Übergang, Zentriert und Dual-Dialog. Gilt für Fenster, PDF und alle Seitenzahlen. Ein
  unbekannter Wert von `language`, `words`, `paper` oder `line_slack` gilt als Standard (wie bei `paper` im
  Plan), ein Wert, der kein Text ist, lädt nicht. Keine neue Formatversion: ältere Fassungen
  verlieren die Tabelle beim Speichern.
  **Szenennummern (DB-33):** `scene_numbering`: `locked` oder `automatic`. Fehlt der
  Schlüssel (Projekte aus der Zeit davor), gilt `locked` und er wird nicht geschrieben; ein
  unbekannter Wert gilt auch als `locked`, damit Klappe nie ungefragt Nummern ändert. Neue
  Projekte schreiben `automatic` ausdrücklich. `first_scene` (Zahl, Standard 1, dann
  nicht geschrieben): die Nummer der ersten Szene bei `automatic`. Das Schlüsselwort ist nicht
  `numbering` der Kopftabelle (das ist das Nummernschema der Shots, LH-76). Die Nummern selbst
  stehen im Fountain-Text (`#12#`) und im Register (`number`); Klappe schreibt sie nur beim
  Speichern in Klappe in den Text, nie beim Öffnen. `automatic`: Szene i hat `first_scene + i`.
  `locked`: Klappe ändert keine Nummer, außer was der Sperrstand
  (`nummern.toml`, unten) für zwei Fälle vorsieht. `automatic` entfernt auch die Köpfe
  `.ENTFÄLLT` / `.OMITTED` (es nummeriert ohnehin neu). Bei `locked` bekommt eine Szene
  ohne Nummer die ihres Vorgängers mit dem nächsten Buchstaben (12, dann 12A, 12B; nach `Z`
  folgt `AA`; Kleinbuchstaben zählen als Großbuchstaben), vor der ersten Nummer `A` und die
  Nummer der nächsten Szene (A1), vor einer Nummer mit Buchstaben `A0`, dann `A0A`; zwischen
  `A1` und `B1` folgt `A1A`. Steht `12A` schon hinter der Stelle, wird es die nächste freie
  Nummer (12B), denn dazwischen sortiert nichts. Eine neue Szene nimmt nie eine Nummer, die im
  Buch schon steht, auch nicht hinter einer Nummer ohne Muster (`I`, `1.1`).
  `12a` und `12A` sind dieselbe Nummer, im Register, im Sperrstand und beim Abgleich der
  Fassungen; stehen beide in `nummern.toml`, hält der erste Eintrag. Zeilen behalten
  ihr `\r` (CRLF), auch die eingefügten Köpfe `.ENTFÄLLT` mit ihrer Leerzeile.
  **Sperrstand (`nummern.toml`):** die Liste aller nummerierten Köpfe des zuletzt von Klappe
  gespeicherten Buchs in Textfolge, je `[[nummer]]` mit `number` und `id` (die Id des
  Registereintrags, der die Szene hielt; bei einem Kopf `.ENTFÄLLT` nicht geschrieben).
  Nur `Session::save` und `save_script` schreiben sie, zuletzt, nach dem Abgleich des Registers,
  auch bei `automatic`; `Session::create` legt sie leer an. Abgleich, Antworten auf Fragen,
  Sicherung und Wiederherstellen schreiben sie nie, und sie gehört der Sitzung, nicht dem
  Projekt: Rückgängig und die Sicherung tragen sie nicht. Fehlt die Datei, gilt „kein
  Sperrstand“; eine kaputte Datei (Git-Konfliktmarken `<<<<<<<`, ein Wert falschen Typs wie
  `number = 5`) lässt das Projekt nicht laden, wie bei `szenen.toml`; die Meldung nennt Pfad und
  Zeile. Bei
  `locked` gilt: (1) Ohne Sperrstand ändert das Speichern keine Nummer (ein Buch aus der Zeit
  davor, Fountain aus anderen Programmen, bleibt Byte für Byte gleich) und legt nur den
  Sperrstand an. Ebenso, wenn der Sperrstand keine Nummer enthält (ein Buch, das nie
  nummeriert war): auch beim zweiten und jedem weiteren Speichern ändert sich nichts, und eine
  neue Szene darin bekommt keine Nummer. Nummeriert wird ein gesperrtes Buch nur nach einem
  Sperrstand mit Nummern. Ein Kopf `.ENTFÄLLT` / `.OMITTED` ohne Nummer bekommt nie eine. (2) Gestrichen ist eine Nummer des Sperrstands, die im Text weder an einer
  Szene noch an einem Kopf `.ENTFÄLLT` steht: ihr Kopf `.ENTFÄLLT #12#` (`.OMITTED #12#` im
  englischen Projekt, ohne Sprache `ENTFÄLLT`) kommt vor die nächste Nummer des Sperrstands, die
  der Text noch hat, sonst ans Ende; er legt keinen Eintrag im Register an und kennt keinen
  Zustand „war im Buch“, der Eintrag der Szene bleibt mit seinen Plänen „nicht im Buch“.
  (3) Ein Kopf ohne Nummer bekommt eine A-Nummer wie oben. (4) Tragen mehrere Szenen
  dieselbe Nummer N, behält sie die Szene, die der Abgleich dem Eintrag zuordnet, den der
  Sperrstand für N nennt; die anderen gelten als eingefügt und bekommen eine A-Nummer. Gibt es
  keine solche Szene, oder ist eine Szene mit N Kandidat einer offenen Frage, bleibt N überall
  stehen und die Statuszeile meldet es. (5) Nach dem Speichern wird der Sperrstand aus Text und
  Register neu gebildet. Folgen: Speichern ändert nichts, wenn es keinen Sperrstand gibt oder
  der Text ihm entspricht; ein von außen eingefügtes zweites `#2#` wird `2A`, sobald die
  Frage beantwortet ist; eine von Hand von 12 auf 13 geschriebene Nummer ergibt `.ENTFÄLLT
  #12#`; ein von Hand gelöschter Kopf `.ENTFÄLLT` kommt beim nächsten Speichern zurück. Die Sperre je Fassung (DB-40) setzt später
  `locked` zusammen mit den Seiten.
- **Formatprüfung (K-23):** Tabelle `[format_checks]` in `projekt.toml`; fehlt sie, solange alle
  fünf Prüfungen an sind, und sie wird dann nicht geschrieben. Die Schlüssel, je `true` (Standard)
  oder `false`: `lowercase_character` (Figur in Kleinschrift), `orphan_parenthetical` (Klammer
  ohne Figur), `double_blank` (doppelte Leerzeile), `edge_space` (Leerzeichen am Rand),
  `heading_without_time` (Szenenkopf ohne Tageszeit). Ein fehlender Schlüssel gilt als `true`;
  ein unbekannter Schlüssel wird überlesen und beim Speichern nicht geschrieben; ein Wert, der
  kein `true` oder `false` ist, lädt nicht. Gilt im Fenster und für `klappe-cli script-check`.
  Keine neue Formatversion: ältere Fassungen kennen die Tabelle nicht und verlieren sie beim
  Speichern.
- **Autokorrektur (K-25):** Tabelle `[autocorrect]` in `projekt.toml`; fehlt sie, solange alle
  fünf Regeln an sind. Die Schlüssel, je `true` (Standard) oder `false`: `quotes` (typografische
  Anführungszeichen), `ellipsis` (`...` zu `…`), `dash` (`--` zu Gedankenstrich), `capitals`
  („DIe“ zu „Die“), `spaces` (keine doppelten Leerzeichen). Ein fehlender Schlüssel gilt als
  `true`, ein unbekannter wird überlesen. Keine neue Formatversion: ältere Fassungen kennen die
  Tabelle nicht und verlieren sie beim Speichern.
- **Eigene Wörter (K-24):** Tabelle `[words]` in `projekt.toml`; fehlt sie, solange keine Liste
  einen Eintrag hat. `prefixes`, `extensions`, `transitions`, `story_days`: Listen von Texten;
  `[[words.times]]` je eigene Tageszeit mit `word` und `light` (`day`, Standard, oder `night`:
  Farbe der Streifen im Drehplan). Eine leere Liste wird nicht geschrieben. Eine Zeile mit
  eigenem Präfix ist ein Szenenkopf wie mit `INT.`; schreibt Klappe selbst Fountain (Import,
  Vorschlag, Alt+H in der TUI), setzt es den `.` davor, damit andere Programme den Kopf lesen. Keine neue
  Formatversion: ältere Fassungen kennen die Tabelle nicht und verlieren sie beim Speichern.
- **Kopf- und Fußzeile (K-38):** Tabelle `[page_lines]` in `projekt.toml`; fehlt sie, solange
  alles Vorgabe ist, und sie wird dann nicht geschrieben. Texte `top_left`, `top_center`,
  `top_right`, `bottom_left`, `bottom_center`, `bottom_right` (Vorgabe leer, nur `top_right`
  `"{page}."`; ein fehlender Schlüssel gilt als Vorgabe, ein leerer Text druckt nichts) und
  `first_page` (`true`/`false`, Standard `false`): die Zeilen auch auf der ersten Seite.
  Platzhalter in den Texten: `{title}` (Titelseite, sonst Projekttitel), `{version}` (letzte
  gesperrte Fassung „Name (Farbe)“, sonst Draft date der Titelseite), `{date}` (Drucktag,
  JJJJ-MM-TT), `{page}` (gedruckte Seitenbezeichnung, `3A`), `{pages}` (Bezeichnung der letzten
  Seite des Buchs: ohne Sperre die Seitenzahl, bei gesperrten Seiten etwa `8` oder `7A`),
  `{scene}` (Nummer der Szene oben auf der Seite). Titel und Draft date der Titelseite stehen
  als eine Zeile ohne Auszeichnungen und Notizen. Anderes in `{…}` bleibt Text. Die Titelseite
  und Sides nutzen die Tabelle nicht. Keine neue Formatversion: ältere Fassungen verlieren sie
  beim Speichern.
- **Ids:** Drehort- und Szenen-Ids sind Dateinamen und müssen mit der `id` in der Datei
  übereinstimmen. Nicht erlaubt: leer, `/`, `\`, `..`, Beginn mit `.`, Ende auf `.` oder Leerzeichen,
  `<>:"|?*`, Steuerzeichen, Windows-Gerätenamen (`con`, `nul`, `com1` …). Ids, die sich nur
  in der Groß-/Kleinschreibung unterscheiden, gelten als gleich.
- **Reihenfolge:** Drehorte werden nach Id sortiert gelesen. Die Reihenfolge der Szenen steht in
  `szenen.toml`, die der Figuren in `figuren.toml`, die der Shots (Schnittfolge) im Floorplan.
- **Shots:** `size` (Einstellungsgröße), `angle` (Perspektive) und `movement` (auch `drone`, `rickshaw`) sind Namen in
  Kleinschreibung mit Bindestrich. `angle`: `eye-level` (Normalsicht), `high` (Aufsicht), `low`
  (Untersicht), `birds-eye` (Vogelperspektive), `worms-eye` (Froschperspektive), `dutch`
  (gekippt). Fehlt `angle`, gilt `eye-level`. Die Drehreihenfolge (Setups gruppiert) steht nicht
  in der Datei; sie ergibt sich aus Kamera, Ort und Objektiv. Ausnahme `setup_of` (LH-77, optional, nur geschrieben,
  wenn gesetzt): die `id` eines anderen Shots desselben Floorplans; der Shot wird im Setup dieses
  Shots gedreht. Die Shots ohne `setup_of` bilden die Setups (nach erstem Shot nummeriert); ein
  Shot mit `setup_of` zieht keinen anderen mit und ändert keine Nummer. Ziel darf kein Shot mit
  `setup_of` sein (keine Ketten) und nicht der Shot selbst. Fehlt das Ziel oder ist es selbst
  zugeordnet, wird der Shot wie ohne `setup_of` berechnet und die Oberfläche weist darauf hin.
  Fehlt `setup_of`, gilt die Berechnung.
- **Kurzname, Storyboard-Bild (LH-110, LH-74):** ein Shot hat optional `short_name` (freier Text
  neben der Nummer, nur geschrieben, wenn nicht leer) und `image` (Pfad relativ zum
  Projektordner, eine Datei in `bilder/`, PNG oder JPEG; nur geschrieben, wenn gesetzt). Die
  Datei wird beim Wählen in `bilder/` kopiert und beim Entfernen des Bildes nicht gelöscht.
  Neue Felder ohne Formatversion: ältere Fassungen verlieren sie beim Speichern.
- **Farbe je Kamera (LH-111):** eine Kamera (`cameras` in `szenen/<id>.json`) hat optional
  `color`, eine der Farben der Figuren (`red`, `orange`, `yellow`, `green`, `cyan`, `blue`,
  `purple`; Kantes Label-Rollen, nie ein Hexwert), nur geschrieben, wenn gesetzt. Fehlt sie,
  gilt die Farbe nach der Stelle der Kamera im Plan (die erste rot, dann orange, gelb, grün,
  cyan, blau, purpur, danach von vorn). Die Nummer eines Shots erscheint in der Farbe seiner
  Kamera; ihr Name steht daneben.
- **Nummernschema und Versionen (LH-76):** `numbering` in `projekt.toml` (nur geschrieben, wenn
  nicht `scene`) wählt, wie neue Shots nummeriert und „Umnummerieren“ rechnet. Ein Shot ist
  eine Version eines anderen, wenn er `version_of` hat (nur geschrieben, wenn gesetzt):
  `{ shot = <id des Basis-Shots im selben Floorplan>, index = n }`, `n` ab 1 (die erste Version
  ist `A`). Ein Basis-Shot hat kein `version_of`; eine Version hat die Kamera ihrer Basis (sie
  entsteht als Kopie; die Kamera einer Version wird nicht einzeln geändert, die der Basis zieht
  ihre Versionen mit). Wird die Basis gelöscht, wird ihre erste Version die neue Basis der
  übrigen. Zeigt `version_of` auf einen Shot, den es nicht gibt oder der selbst
  eine Version ist, zählt der Shot als Basis. `number` ist freier Text und wird nie
  zurückgelesen: er wird beim Anlegen eines Shots oder einer Version und beim Umnummerieren
  aus den Feldern der Shots (Szene, Reihenfolge, Kamera-`label`, Zeitspannen, `version_of`)
  und dem Schema geschrieben; ein Wechsel des Schemas ist deshalb nur Umnummerieren, auch mit
  Versionen. Eine Version heißt Nummer ihrer Basis plus Anhang. Vorhandene Nummern bleiben, bis
  umnummeriert wird; eine neue Nummer zählt die Basis-Shots (der Kamera, der Gruppen) und rückt
  weiter, solange die Nummer vergeben ist.
  - `scene` (Standard): Szene, Punkt, laufende Nummer: `12.3`. Version: Buchstaben dahinter,
    `12.3A`, `12.3B`.
  - `camera`: Szene, Kamerabuchstabe (`label` der Kamera), Punkt, laufende Nummer dieser
    Kamera in der Szene: `12A.3`, `12B.1`. Version: Bindestrich und Buchstaben, `12A.3-B`.
  - `group`: Szene, Punkt, laufende Nummer einer Gruppe gleichzeitig gedrehter Shots, dahinter
    der Kamerabuchstabe: `12.3A`, `12.3B`. Eine Gruppe sind Basis-Shots verschiedener Kameras,
    deren Zeitspannen sich überlappen. Version: Bindestrich und Buchstaben, `12.3A-B`.
  Kein Zeichen hat zwei Bedeutungen: wo Buchstaben Kameras sind, steht vor Versionen ein
  Bindestrich. Eine Szenennummer mit Buchstaben (`12A`) wird unverändert vorangestellt.
- **Achse (LH-40):** `axis` im Floorplan (`szenen/<id>.json`) mit `a` und `b`, den Figur-Ids,
  zwischen denen die 180°-Achse liegt; je Floorplan, weil die Spuren der Figuren dort liegen.
  Fehlt `axis`, gilt die Achse zwischen den ersten zwei Figuren des Floorplans. Wird eine der
  beiden Figuren entfernt, entfällt `axis`.
- **JSON:** eingerückt, Schlüssel in der Feldreihenfolge des Modells, Zeilenumbruch am Ende.
- **Einheiten:** im Feldnamen (`_m`, `_deg`, `_s`, `_mm`, `_k`, `_w`); Ursprung oben links, y nach
  unten.
- **Speichern:** jede Datei wird in eine Temp-Datei (`.<name>.tmp`) im selben Ordner geschrieben
  und dann umbenannt; ein Absturz hinterlässt nie eine halbe Datei (LH-05). Dateien in
  `drehorte/` und `szenen/`, deren Id nicht mehr zum Projekt gehört, werden gelöscht, sonst
  nichts. Ohne Drehbuchtext bleibt eine vorhandene `drehbuch.fountain` unberührt.
- **Sonne (LH-52):** `[site]` im Drehort (optional, nur geschrieben, wenn gesetzt): `latitude_deg`
  (Breitengrad, Nord positiv, −90 bis 90), `longitude_deg` (Längengrad, Ost positiv, −180 bis
  180) und `north_deg` (wie weit Norden im Plan im Uhrzeigersinn von oben liegt: 0 Norden oben,
  90 Norden rechts; Standard 0, beim Bearbeiten auf 0 bis unter 360 gebracht). `sun` in
  `szenen/<id>.json` (optional, nur geschrieben, wenn gesetzt): `year`, `month`, `day`, `hour`,
  `minute` als Uhrzeit auf der Uhr der Crew (Jahr 1900 bis 2100) und `utc_offset_min`
  (Minuten, die die Uhr UTC voraus ist, `120` für MESZ; −840 bis 840; fehlt er, gilt
  Mitteleuropäische Zeit mit EU-Sommerzeit: +01:00, und +02:00 vom letzten Sonntag im März
  01:00 UTC bis zum letzten Sonntag im Oktober 01:00 UTC; als feste Regel ohne Zonendatenbank,
  außerhalb Europas wird der Versatz eingetragen). Der Versatz steht in der Datei, weil
  Zonengrenzen offline keine Regel haben und ein Drehplan die Uhrzeit nennt.
  Die Sonne steht im Plan nur, wenn der Drehort `[site]` und die Szene `sun` hat. Ein Ort
  außerhalb der Erdkugel oder ein Datum, das es nicht gibt, lädt nicht (Meldung mit Id). Keine
  neue Formatversion: beides ist optional, ältere Fassungen verlieren es beim Speichern.
- **Hintergrund:** `[set.background]` im Drehort (Datei relativ zum Projektordner, linke obere
  Ecke `at`, `width_m`, `rotation_deg` im Uhrzeigersinn um `at`, `opacity`). Die Höhe folgt aus
  dem Seitenverhältnis des Bildes. Fehlt der Abschnitt, gibt es keinen Hintergrund.
- **Objekte und Bibliothek (LH-11, LH-12, LH-25):** `[[set.objects]]` im Drehort haben `kind`,
  `label`, Mitte `at`, `width_m`, `depth_m` und `rotation_deg`; dazu `shape`: `rect` oder
  `ellipse` (in `width_m` mal `depth_m` einbeschrieben). Fehlt `shape`, gilt `rect`; ein Rechteck
  schreibt den Schlüssel nicht, ältere Projekte laden und speichern unverändert. Ein `kind`,
  den keine Bibliothek kennt, bleibt ladbar und wird als Rechteck in der eigenen Größe
  gezeichnet. Die eingebaute Bibliothek ist Teil des Programms (`crates/store/library/standard.toml`,
  Namen im Katalog unter `objectKind.<kind>`). `bibliothek.toml` hält die eigenen Objekte des
  Projekts, je ein `[[objekt]]` mit `kind` (eindeutig, auch gegenüber den eingebauten), `label`
  (Name), `width_m`, `depth_m` und `shape`. Dieselbe Struktur hat eine Bibliotheksdatei zum
  Weitergeben (beliebiger Name, `*.toml`). Optional `group` (LH-12): die Gruppe, unter der die
  Auswahlliste den Eintrag zeigt; in der eingebauten Bibliothek ein Schlüssel (`furniture`,
  `build`, `vehicles`, `nature`, `camera`, `crew`, `props`; Namen im Katalog unter
  `objectGroup.<group>`), bei
  eigenen Objekten freier Text. Ohne Gruppe steht ein eigenes Objekt unter „Eigene“; der Schlüssel
  fehlt dann in der Datei. Ein eigener Eintrag lässt sich umbenennen (`label`, `group`) und
  löschen; Objekte im Plan behalten `kind`, Maße, Form und Namen, ihr `kind` ist dann wie ein
  unbekanntes. Eine Datei mit einem unbrauchbaren Eintrag (leerer
  `kind`, Maß nicht in [0,05, 1000] m, doppelter `kind`) wird als Ganzes abgelehnt; die
  `bibliothek.toml` eines Projekts dann beim Öffnen mit Meldung. Ohne eigene Objekte gibt es die
  Datei nicht: `save` löscht sie dann. Keine neue Formatversion: ältere Fassungen kennen `shape`,
  `group` und `bibliothek.toml` nicht und verlieren sie beim Speichern.
- **Bauform (LH-97):** ein Eintrag der Bibliothek (eingebaut oder eigen) hat optional `form`, den
  Namen einer eingebauten Bauform; fehlt der Schlüssel, bleibt das Objekt in 3D ein Prisma seines
  Umrisses. Die Bauformen sind Daten (`crates/store/library/forms.toml`): je `[[form]]` ein `name`
  und je `[[form.box]]` ein Quader `from = [x, y, z]`, `to = [x, y, z]` in Anteilen (0 bis 1) des
  Objekts: x entlang der Breite, y entlang der Tiefe (von der Ecke oben links, vor dem Drehen),
  z von der Unterkante bis zur Oberkante (die Höhe des Objekts). Je Achse `from` kleiner als `to`;
  der Name ist eindeutig. Eine Bibliotheksdatei, deren Eintrag eine unbekannte `form` nennt, wird
  als Ganzes abgelehnt. Welche Bauform ein Objekt im Plan bekommt, folgt aus seinem `kind`
  (eigener Eintrag zuerst, dann eingebaut); `[[set.objects]]` haben kein Feld dafür. Nur
  Rechtecke bekommen eine Bauform, keine Ellipse und keine freie Form. Keine neue
  Formatversion: ältere Fassungen verlieren `form` beim Speichern.
- **Spiegeln (LH-115):** `[[set.objects]]` haben optional `mirrored` (`true`: links und rechts
  vertauscht, entlang der eigenen Breite, vor dem Drehen). Fehlt der Schlüssel, gilt `false`;
  ein nicht gespiegeltes Objekt schreibt ihn nicht, ältere Projekte laden und speichern
  unverändert. Die Bauform in 3D (LH-97) wird gespiegelt; ein Rechteck und eine Ellipse sehen im
  Plan gleich aus. Eine freie Form (`polygon`) hat das Feld nicht nötig: Spiegeln kehrt ihre
  Punkte um (x wird -x, Reihenfolge umgekehrt), `mirrored` bleibt `false`. Keine neue
  Formatversion (noch kein Release), ältere Fassungen verlieren das Feld beim Speichern.
- **Art ändern, Maße zurücksetzen (LH-114, LH-116):** keine Felder, nur Bearbeitungen. Eine neue
  Art (`kind`) behält Mitte, Drehung, Ebene und Unterkante. Breite, Tiefe, Höhe und Name folgen
  dem neuen Bibliothekseintrag, solange das Objekt noch die des alten Eintrags hat; hat der
  Nutzer sie geändert (oder kennt keine Bibliothek die alte Art), bleiben sie. Die Form
  (`shape`) folgt dem neuen Eintrag, außer bei einer freien Form. Eine Art ohne Eintrag und die
  freie Form (`form`) als Ziel werden abgelehnt. „Maße zurücksetzen“ setzt Breite, Tiefe und
  Höhe auf die des Eintrags der Art; ohne Eintrag wird es abgelehnt.
- **Höhe von Objekten (LH-17):** `[[set.objects]]` und `[[objekt]]` der Bibliothek haben optional
  `height_m`, die Höhe in Metern (mindestens 0,05, höchstens 100). Fehlt der Schlüssel, ist keine
  Höhe angegeben (Fläche, Teppich); ein Objekt ohne Höhe schreibt ihn nicht, ältere Projekte
  laden und speichern unverändert. Ein neues Objekt übernimmt die Höhe seines
  Bibliothekseintrags, „Als Bibliotheksobjekt ablegen“ die des Objekts. Eine Bibliotheksdatei mit
  unbrauchbarer Höhe wird als Ganzes abgelehnt. Keine neue Formatversion, wie bei den Notizen.
- **Höhen des Sets (LH-90, LH-91), seit Formatversion 2:** `[set]` hat `wall_height_m`, die
  Raumhöhe (Standard 2,6); fehlt der Schlüssel, gilt 2,6. Jede `[[set.walls]]` hat optional
  `height_m` (sonst Raumhöhe), jede Öffnung optional `sill_m` (Brüstung) und `head_m` (Sturz),
  sonst die ihrer Art: Tür 0 und 2,1, Fenster 0,9 und 2,1. Jedes `[[set.objects]]` hat optional
  `base_m`, die Unterkante; fehlt sie, steht das Objekt auf dem größten Objekt mit Höhe, das
  größer ist und seine Mitte trägt, sonst auf dem Boden. Ein Objekt ohne `height_m` wird in
  der Ansicht 0,9 m hoch gezeigt und trägt nichts. Leere Werte schreibt `save` nicht.
  Raum-, Wand- und Sturzhöhe liegen in [0,05, 100] m, Brüstung und Unterkante in [0, 100] m, die
  Brüstung unter dem Sturz; sonst wird der Drehort beim Öffnen abgelehnt.
  Formatversion 1 lädt unverändert (Raumhöhe 2,6, die feste Wandhöhe von früher) und wird als
  2 gespeichert; eine Fassung für Version 1 lehnt das Projekt danach ab.
- **Drehort draußen (D-58):** `[set]` hat optional `venue`, `"outdoor"` für einen Drehort im
  Freien; fehlt der Schlüssel, ist der Drehort ein Raum (`"indoor"`, wird nicht geschrieben), ältere
  Projekte laden unverändert. Draußen gilt `wall_height_m` nicht: eine Wand ohne eigene
  `height_m` ist 2 m hoch (Gartenmauer, Zaun). `wall_height_m` bleibt gespeichert und gilt wieder,
  wenn der Drehort zum Raum wird. Keine neue Formatversion.
- **Freie Form (LH-92):** ein Objekt mit `shape` `polygon`: ein Umriss aus Punkten statt Rechteck
  oder Ellipse. Im Drehort steht es als Tabelle `[set.objects.shape.polygon]` mit der Liste
  `[[set.objects.shape.polygon.points]]`, je Punkt `x_m` und `y_m`. Die Punkte liegen in Metern
  relativ zur Mitte `at` des Objekts, vor der Drehung `rotation_deg`, in der Reihenfolge um den
  Umriss. `width_m` und `depth_m` sind die Größe des Kastens um die Punkte; die Mitte des Kastens
  ist `at`. Ändert man die Größe, wird der Umriss auf sie gestreckt, die Punkte bleiben
  unverändert gespeichert. Eine freie Form ist ein Objekt wie jedes andere (Ebene Set, `height_m`,
  `base_m`; eine neue hat `kind = "form"` und keine Höhe). Eine Bibliotheksdatei und
  `bibliothek.toml` nehmen dieselbe `shape` an. Laden lehnt einen Umriss mit weniger als drei
  Punkten, einer Zahl, die keine ist, ohne Fläche, mit einem Kasten unter 0,05 m in einer Richtung
  oder größer als 1000 m ab (Drehort mit Meldung,
  Bibliotheksdatei als Ganzes). Keine neue Formatversion (noch kein Release).
- **Kamerahöhe und Neigung (LH-34):** jeder Kamera-Mark (`marks` in `szenen/<id>.json`) hat
  `height_m` (Höhe des Objektivs über dem Boden, 0 bis 50, bei einer Drohne bis 120, siehe `rig`) und `tilt_deg` (Standard 0, −90 bis
  90). Die Neigung gilt vom Horizont aus: positiv blickt nach oben, negativ nach unten, 0 ist
  waagerecht. Beides gab es schon im Format; neu sind die Grenzen und die Bedienung. Keine
  neue Formatversion.
- **Gerät und Brennweite je Kamera-Mark (LH-33):** jeder Kamera-Mark (`marks` in
  `szenen/<id>.json`) hat optional `rig`, das Gerät, mit dem die Kamera vom vorigen Mark hierher
  kommt: `tripod` (Stativ: nur Schwenk und Neigung, der Ort bleibt der des vorigen Marks),
  `dolly` (Standard), `track` (Schiene), `rickshaw` (Rikscha), `crane`, `handheld`, `gimbal` (Steadicam oder Gimbal),
  `drone` (Drohne; seit D-60),
  und optional `lens_mm`, die Brennweite an diesem Mark (größer als 0, höchstens 5000). Am ersten
  Mark zählt `rig` nicht. Zwischen zwei Marks mit `lens_mm` läuft die Brennweite linear mit der
  Zeit (nach der Pause des ersten bis zur Ankunft am zweiten, wie der Ort); davor und danach
  hält sie. Höhe und Neigung (`height_m`, `tilt_deg`) laufen ebenso linear zwischen den Marks.
  Hat irgendein Mark der Kamera `lens_mm`, gilt allein das; sonst gelten wie bisher
  das Objektiv des Shots, dann das der Kamera. Ein Wert mit Standard (`dolly`, keine Brennweite)
  wird nicht geschrieben; ältere Projekte laden und speichern unverändert. Ein Mark mit
  `tripod` an einem anderen Ort als der vorige lässt die Bearbeitung nicht zu; eine Datei mit
  einem solchen Mark lädt, der Ort gilt. Keine neue Formatversion, wie bei den Notizen.
  Die Höhe eines Marks gilt gegen das Gerät seiner Strecke: bei `drone` bis 120 m, sonst bis 50 m;
  der erste Mark zählt mit dem Gerät der Strecke, die von ihm wegführt (ein einzelner Mark mit
  seinem eigenen). Die Bearbeitung lässt eine höhere Höhe nicht zu und nimmt einem hohen Mark
  die Drohne nicht; eine Datei mit einem solchen Mark lädt, die Höhe gilt. Der Plan nennt an
  jedem Mark einer Drohne die Höhe in ganzen Metern („35 m“), im Fenster und im Export.
- **Notizen (LH-16):** `[[set.notes]]` im Drehort: `id` (`n1`, `n2` …, innerhalb des Drehorts),
  Ort `at` in Metern, `text` und die Breite `width_m` des Kärtchens in Metern (mindestens 0,6,
  schmaler lädt nicht; fehlt sie, gilt 2,4) und optional `rotation_deg` (Grad im Uhrzeigersinn um
  die obere linke Ecke `at`, Standard 0, bei 0 nicht geschrieben; keine endliche Zahl lädt nicht): Karte und Text drehen sich
  zusammen, im Plan und in den Ausgaben. Beschriftungen (`labels`) haben es ebenso. Fehlt der Abschnitt, gibt es keine Notizen; ohne Notizen wird
  er nicht geschrieben, ältere Projekte laden und speichern unverändert. Keine neue
  Formatversion: ein Feld mehr, das ältere Fassungen nicht kennen und beim Speichern verlieren.
- **Beschriftung an ein Element gebunden (LH-118):** eine Notiz mit `bound`, dem Schlüssel
  des Elements, dessen Beschriftung sie ist. Ein Objekt gehört dem Drehort: seine Beschriftung
  ist eine gewöhnliche `[[set.notes]]` mit `bound = "object:<id>"`. Figur, Kamera, Lampe und
  ihre Marks gehören dem Plan: ihre Beschriftungen stehen in `labels` im Floorplan
  (`szenen/<id>.json`), je Eintrag wie eine Notiz (`id` `t1`, `t2` …, innerhalb des Plans, `at`,
  `text`, `width_m`) mit `bound` = `figure:<figur>` (die Figur am Abspielkopf),
  `mark:<figur>:<index>` (der Mark mit diesem Index, von 0), `camera:<id>` (die Kamera am
  Abspielkopf), `camera-mark:<id>:<index>` (der Mark der Kamera mit diesem Index, von 0) oder
  `light:<id>` (die Lampe). Sie leben und sterben mit dem Plan: eine Kopie des Plans kopiert sie, das
  Löschen des Plans oder der Szene nimmt sie mit; kein Schlüssel nennt Plan oder Szene. Sie
  werden im Plan, in 3D und in den Ausgaben wie Notizen gezeichnet. `at` bleibt der Ort des
  Kärtchens. Die Bearbeitung verschiebt es um dieselbe Strecke wie das Element; zieht man die
  Notiz selbst, bleibt sie gebunden und das Abstandsmaß ändert sich. Fehlt das Element
  (entfernt) oder ändert sich bei `mark:` oder `camera-mark:` die Zahl der Marks der Figur oder Kamera (der Index meint sonst
  einen anderen Mark), wird die Bindung gelöst, die Notiz bleibt stehen. Eine Kopie (Strg+D)
  ist ungebunden. Bei gesperrter Ebene Notizen lehnt die Sitzung eine Bearbeitung ab, die eine
  Notiz oder Beschriftung verschieben oder lösen würde. Ohne Bindung fehlt der Schlüssel, ohne
  Beschriftungen fehlt `labels`; ein unlesbarer Schlüssel bindet nichts. Laden lehnt eine Beschriftung ab, deren Breite unter
  0,6 m liegt oder keine Zahl ist, mit doppelter `id` im Plan, mit einer `id`, die nicht mit `t` beginnt, oder mit
  `bound` ungleich `figure:`/`mark:`/`camera:`/`camera-mark:`/`light:`. Eine Notiz des Drehorts lädt nicht, wenn ihre `id` nicht mit
  `n` beginnt oder ihr `bound` nicht `object:<id>` ist. So sind die Ids beider Arten nie gleich,
  auch wenn eine Szene an einen anderen Drehort zieht (`Source::Note` nennt beide nur mit der
  `id`). Ältere Projekte laden
  und speichern unverändert, ältere Fassungen verlieren beides beim Speichern. Keine neue
  Formatversion (noch kein Release).
- **Bilder (LH-18):** `[[set.images]]` im Drehort: Fotos und Skizzen, frei auf dem Plan. Je Bild
  `id` (`i1`, `i2` …, innerhalb des Drehorts), `file` (relativ zum Projektordner, die Datei liegt
  in `bilder/`, PNG oder JPEG wie beim Hintergrund), die Mitte `at` in Metern, die Breite
  `width_m` in Metern (zwischen 0,05 und 1000, sonst lädt der Drehort nicht) und `rotation_deg`
  im Uhrzeigersinn um die Mitte (0 wird nicht geschrieben) und `opacity` (Deckkraft, 0,1 bis 1;
  fehlt sie, gilt 1, und 1 wird nicht geschrieben; ein Wert außerhalb lädt nicht). Die Höhe folgt aus dem
  Seitenverhältnis des Bildes. Ein Bild liegt auf der Ebene der Notizen. Fehlt die Datei, zeigt
  der Plan einen leeren Rahmen (4:3) mit dem Dateinamen; das Bild bleibt im Projekt. Fehlt der
  Abschnitt, gibt es keine Bilder; ohne Bilder wird er nicht geschrieben. Keine neue
  Formatversion (noch kein Release), ältere Fassungen verlieren die Bilder beim Speichern.
- **Türen und Fenster in Wänden (LH-10):** jede `[[set.walls]]` kann `[[set.walls.openings]]`
  tragen: `kind` (`door` oder `window`), `at_m` (Meter von `from` der Wand bis zur Mitte der
  Öffnung, entlang der Wand) und `width_m` (mindestens 0,30 m, höchstens 1000). Die Wand hat dort eine Lücke; die Tür
  schwingt auf dem Plan standardmäßig nach rechts, von `from` Richtung `to` gesehen, das
  Scharnier liegt am Anfang der Lücke (der Seite von `from`). Optional `side` (`right` oder
  `left`, Standard `right`) und `hinge` (`start` oder `end`, Standard `start`) ändern das;
  beide fehlen in der Datei, wenn sie dem Standard entsprechen, ein anderer Wert lässt das
  Laden scheitern, ein Fenster ignoriert sie. Ohne Öffnungen steht der Schlüssel nicht in der Datei, ältere Projekte
  laden und speichern unverändert. Laden lehnt eine Öffnung ab, deren Breite oder Lage keine
  Zahl ist oder deren Breite unter 0,30 m liegt. Eine Öffnung, die über das Wandende reicht
  oder eine andere überdeckt, lädt; die Bearbeitung lässt so etwas nicht zu. Öffnungen werden
  über Wand und Index angesprochen, nicht über eine Id. Treppen bleiben Objekte der Bibliothek
  (`kind = "stairs"`); `door` und `window` gibt es dort weiter als Objekte ohne Wand. Keine
  neue Formatversion, wie bei den Notizen.
- **Zeichnungen (LH-19):** `drawings` im Floorplan der Szene (`szenen/<id>.json`), je Eintrag
  `id` (`d1`, `d2` …, innerhalb des Floorplans), `shape`, `color`, `dash` und `fill`. `shape` hat
  `kind`: `line` und `arrow` (Spitze bei `to`) mit `from` und `to`; `rect` und `ellipse` mit zwei
  gegenüberliegenden Ecken `from` und `to` (achsenparallel); `area` mit `points` (geschlossenes
  Polygon, mindestens drei). Punkte in Metern. `color` ist eine Rolle wie bei Figuren (`purple`,
  `blue`, `green`, `yellow`, `orange`, `red`, `cyan`), `dash` `solid`, `dashed` oder `dotted`
  (Standard `solid`), `fill` `outline` oder `filled` (Standard `outline`; nur Rechteck, Ellipse und
  Fläche haben ein Inneres). Optional `rotation_deg` (Grad, im Uhrzeigersinn, Standard 0, bei 0 nicht
  geschrieben): die Zeichnung ist um die Mitte des Kastens ihrer Punkte gedreht, ein gedrehtes
  Rechteck oder eine gedrehte Ellipse ist also nicht mehr achsenparallel; die Punkte bleiben ungedreht
  gespeichert. Ohne Zeichnungen fehlt der Schlüssel; ältere Projekte laden und
  speichern unverändert. Keine neue Formatversion, wie bei den Notizen.
- **Skizzen (LH-120):** `sketches` im Floorplan der Szene (`szenen/<id>.json`), je Eintrag ein
  Strich des Skizzenstifts: `points`, eine Liste von Punkten (`x_m`, `y_m` in Metern) in der
  Reihenfolge, in der der Stift sie berührt hat (mindestens zwei; der Stift lässt Punkte unter
  3 cm Abstand aus). Die Striche liegen auf der Ebene „Skizzen“, über allem anderen, haben keine
  Id und sind nicht wählbar; ein Befehl löscht alle. Ohne Skizzen fehlt der Schlüssel; ältere
  Projekte laden und speichern unverändert. Keine neue Formatversion, wie bei den Notizen.
- **VFX-Checkliste (LH-124, LH-125):** ein Shot hat optional `vfx` im Floorplan
  (`szenen/<id>.json`) mit `effect` (freier Text: was der Effekt ist), `needs` (Ids der Punkte der
  Checkliste, die der Shot braucht) und `done` (Ids der erledigten Punkte, immer eine Teilmenge
  von `needs`); jeder Schlüssel nur geschrieben, wenn nicht leer, `vfx` selbst nur, wenn einer
  gesetzt ist. Die Checkliste gehört dem Projekt: Klappe bringt eine Standardliste mit
  (`crates/store/vfx/standard.toml`: `clean-plate`, `tracking-markers`, `screen`, `hdri`,
  `balls`, `color-chart`, `lens-data`, `survey`, `witness`, `rig-removal`; Namen im Katalog unter
  `vfx.<id>`, also in der Sprache der Oberfläche). Solange das Projekt sie nicht ändert, fehlt
  `vfx` in `projekt.toml` und es gilt die Standardliste. Die erste Änderung (Punkt hinzufügen,
  umbenennen, entfernen) schreibt die ganze Liste als `[[vfx]]` in `projekt.toml`, je Eintrag
  `id` (eindeutig; neue Punkte bekommen sie aus dem Namen, Umbenennen ändert sie nicht) und
  `name` (nur geschrieben für einen Punkt mit eigenem Namen; ohne `name` gilt der Katalogname,
  das geht nur für eine Standard-`id`). Eine geleerte Liste ist `vfx = []` und bleibt leer.
  Ein Punkt, den ein Shot braucht, wird nicht entfernt (das Programm lehnt es ab). Ein Eintrag
  ohne Namen mit einer Id, die nicht zur Standardliste gehört, eine leere oder eine doppelte
  `id` (ohne Beachtung der Groß-/Kleinschreibung) lässt das Projekt beim Öffnen mit Meldung
  ablehnen. Eine Id in `needs`, die die Liste nicht kennt (etwa nach einem Git-Merge, in dem
  ein Zweig den Punkt entfernt und der andere ihn einem Shot gegeben hat), und ein `done` ohne
  `needs` laden und wirken nicht (kein Fehler, wie andere Verweise ins Leere): Oberfläche und
  Druck zeigen sie nicht. Sie bleiben in der Datei, bis der Bedarf des Shots am Punkt geändert
  wird; Abwählen eines solchen Punkts ist erlaubt und räumt ihn aus `needs` und `done`. Ältere Projekte laden und speichern
  unverändert. Keine neue Formatversion, wie bei `setup_of`.
- **Stränge (K-43):** `[[strang]]` in `projekt.toml`, je Eintrag `id` (zufällig, stabil,
  eindeutig, nicht leer), `name` und `color` (eine der Kante-Etikettfarben als Name: `red`,
  `orange`, `yellow`, `green`, `cyan`, `blue`, `purple`); die Reihenfolge der Liste ist die, in der
  Klappe sie zeigt. Eine Szene nennt ihre Stränge in `strands` ihres Szenenblatts; eine Id ohne
  Strang lädt und wirkt nicht. Der Name ist einmalig (Groß- und Kleinschreibung zählt nicht), das
  prüft das Programm beim Ändern, nicht Laden.
- **Gespeicherte Ansichten (LH-119):** `[[ansicht]]` in `projekt.toml`, je Eintrag `id`
  (eindeutig, ohne Beachtung der Groß-/Kleinschreibung), `name`, `layers` (Namen der sichtbaren
  Ebenen: `set`, `figures`, `cameras`, `lights`, `notes`, `drawings`, `sketches`), `cameras` (Ids der
  sichtbaren Kameras) und `figures` (Ids der Figuren, deren Figur sichtbar ist). Was eine Liste
  nicht nennt, ist beim Wählen der Ansicht aus; Lampen und Ebenen-Sperren und -Abblendung gehören
  nicht dazu. Eine Ansicht im Plan zu wählen ist keine Änderung des Projekts. Fehlen `id` oder
  `name` oder steht eine `id` zweimal, wird das Projekt beim Öffnen mit Meldung abgelehnt. Ohne
  Ansichten fehlt der Abschnitt; ältere Projekte laden und speichern unverändert. Keine neue
  Formatversion (noch kein Release).
- **Lampen (LH-50, LH-51):** `lights` im Floorplan der Szene (`szenen/<id>.json`), je Eintrag
  `id` (`l1`, `l2` …), `label`, `kind` (`fresnel`, `led-panel`, `tube`, `balloon`, `reflector`,
  `flag`), `at` in Metern, `facing_deg` (Richtung, 0° nach rechts, im Uhrzeigersinn),
  `beam_deg` (Abstrahlwinkel, Kegel im Plan und im Export), `color_temp_k` und `power_w`. Nur
  LED-Lampen (`led-panel`, `tube`) stellen die Farbtemperatur ein. Die eingebaute
  Lampenbibliothek (`crates/store/light/standard.toml`) steht nicht im Projektordner: eine Lampe
  aus ihr übernimmt Art, Winkel, Leistung und Farbtemperatur als gewöhnliche Werte, ohne Verweis
  auf den Eintrag. Keine neue Formatversion; die Felder gab es schon.
- **Kurvenwege (LH-21):** jeder Mark einer Figur und einer Kamera (`marks` in `szenen/<id>.json`)
  hat optional `via`, eine Liste von Punkten in Metern (Knicke): der Weg vom vorigen Mark zu
  diesem ist die glatte Kurve (Catmull-Rom-Spline) durch den vorigen Mark, die Punkte von `via`
  in dieser Reihenfolge und diesen Mark; sie geht durch jeden Punkt. Ohne `via` ist der Weg
  gerade; am ersten Mark zählt `via` nicht. Die Bewegung läuft entlang der Kurve mit
  gleichmäßigem Tempo, die Ankunftszeiten bleiben die der Marks. Ohne Knicke fehlt der
  Schlüssel; eine leere Liste wird nicht geschrieben. Bruch vor dem ersten Release, ohne
  Übergang: `via` war ein einzelner Punkt (Kontrollpunkt einer quadratischen Bézierkurve);
  Beispielprojekte, Demo und Testdaten sind umgestellt, der Punkt der Liste ist die Mitte der
  alten Kurve, (a + 2 via + b) / 4 mit a, b als Orten des vorigen und dieses Marks.
- **Gerade oder weiche Wege (LH-108):** jeder Mark einer Figur und einer Kamera (`marks` in
  `szenen/<id>.json`) hat optional `curve`, die Form des Wegs vom vorigen Mark hierher:
  `smooth` (Standard, die Kurve aus „Kurvenwege“) oder `straight` (gerade Strecken vom vorigen
  Mark über die Knicke von `via` zu diesem Mark, mit Ecken an den Knicken). Die Bewegung läuft
  auch dann gleichmäßig entlang der Strecken. Ohne Knicke sind beide gleich; `smooth` wird nicht
  geschrieben; am ersten Mark zählt `curve` nicht. Keine neue Formatversion, ältere Dateien
  laden unverändert. Ein Mark, der vor den ersten gesetzt wird (LH-105), ist ein gewöhnlicher
  Mark: der alte erste bekommt den Weg dorthin, seine Zeit und die aller späteren Marks
  verschieben sich um die Laufzeit des neuen Wegs.
- **Auftritt und Abgang (LH-26):** jeder Mark einer Figur (`marks` in `szenen/<id>.json`) hat
  optional `arrival` (`walk` oder `appear`, Standard `walk`) und `departure` (`stay` oder
  `leave`, Standard `stay`). Bei `appear` ist die Figur vor `at_s` dieses Marks nicht zu sehen
  und erscheint dort, statt vom vorigen Mark zu laufen; am ersten Mark heißt das: vor `at_s`
  unsichtbar. Bei `leave` ist sie nach `at_s + hold_s` nicht mehr zu sehen, bis ein späterer Mark
  `appear` hat. Ein Wert mit Standard wird nicht geschrieben; ältere Projekte laden und speichern
  unverändert. Keine neue Formatversion, wie bei den Notizen.
- **Blickpunkt einer Figur (D-64, Formatversion 5):** eine Spur einer Figur (`figures` in
  `szenen/<id>.json`) hat optional `gaze`, eine Liste `{ "at_s": <s>, "target": ... }`
  nach `at_s` geordnet (endliche Zeiten, Punkte im Rahmen des Plans; sonst lädt das Projekt nicht);
  ein Mark einer Figur hat kein `facing_deg` mehr. `target` ist `{ "kind": "point", "at": Punkt }`
  (ein freier Punkt des Plans) oder `{ "kind": "figure" | "camera" | "object", "id": <id> }`
  (die Id einer Figur, Kamera oder eines Objekts, dem der Blick folgt) oder `{ "kind": "way" }`
  (ohne Felder: die Figur schaut, wohin sie geht, wie ohne `gaze`). Klappe leitet `way` nach jeder Bearbeitung aus den Marks und den anderen Blicken neu ab: ein
  Blick gilt, bis die Figur den Mark verlässt, an dem sie steht (ein Blick im Gehen bis zum
  nächsten Losgehen), danach `way`, außer ein weiterer Blick liegt auf dem Weg; ein von Hand
  gesetztes `way` bleibt nicht erhalten. Ein altes Feld `turned` wird beim Laden übergangen und
  nicht mehr geschrieben. Der Körper dreht sich zum Blickpunkt, auch im Gehen. Zwischen zwei Zeitpunkten hält der Blick auf dem alten
  Ziel und wechselt in der letzten halben Sekunde vor dem neuen Zeitpunkt (auf dem kurzen Weg);
  ist der Abstand kleiner, beginnt der Wechsel beim früheren. Vor dem ersten Zeitpunkt gilt der
  erste, nach dem letzten der letzte. Ohne `gaze` schaut die Figur in Gehrichtung; steht sie, in
  die Richtung, aus der sie zuletzt kam; ging sie noch nie, zum nächsten Mark; sonst 0°. Dasselbe
  gilt, wenn das Ziel fehlt, nicht im Bild ist (Figur abwesend, LH-26) oder am Ort der Figur liegt.
  Ein Ziel, das es nicht gibt, ist kein Fehler (wie `carried_by`); das gilt beim Laden. Löscht Klappe
  ein Ziel, macht es jeden Blick darauf zu einem freien Punkt dort, wo das Ziel zur Zeit des Blicks
  stand; ohne Ort entfällt der Blick. Ein gelöschtes Set-Objekt gilt so in allen Plänen des Drehorts. Ältere Projekte (Formatversion 4) werden nicht migriert, es
  gibt kein Release. Eine Vorlage (`[[vorlage.figures.gaze]]`) hat dasselbe; ein Ziel `figure`
  nennt dort einen `slot`, ein Ziel `camera` die Kamera der Vorlage.
- **Wege von Gegenständen (LH-24):** ein Floorplan (`plans` in `szenen/<id>.json`) hat optional
  `object_tracks`, eine Liste `{ "object": <id>, "marks": [...] }`; `object` ist die Id eines
  Objekts im Set des Drehorts (Verweis nur über die Id, das Objekt bleibt im Set). Ein Mark hat
  `at_s`, `at`, `rotation_deg`, optional `hold_s` (Standard 0) und `carried_by`, die Id einer
  Figur (`character` einer Spur desselben Floorplans): von diesem Mark bis zum nächsten des
  Objekts bewegt diese Figur den Gegenstand, er behält seinen Versatz zu ihr (aus `at` und dem
  Ort der Figur zur Zeit `at_s`, nicht gespeichert), seine Drehung bleibt; ist die Figur dann
  nicht in der Szene, gelten die Marks. Zwischen zwei Marks läuft der Gegenstand gerade, nach der
  Pause, gleichmäßig; vor dem ersten und nach dem letzten steht er auf dem Mark. Am nächsten
  Mark nach einer getragenen Strecke springt er an dessen `at` (er wird dort abgesetzt); ein
  neuer Mark nach einem Trage-Mark entsteht am Abspielkopf dort, wohin der Gegenstand gerade
  getragen wird, ohne Sprung. Ein Objekt ohne
  Spur steht unverändert an seinem Ort im Set; `object_tracks` fehlt, wenn leer. Ein Verweis auf
  ein fehlendes Objekt oder eine fehlende Figur lädt und wirkt nicht (kein Fehler). Keine neue
  Formatversion, ältere Dateien laden unverändert.
- **Spielorte (DB-51):** `orte.toml` hat je Spielort ein `[[ort]]` mit `id` (zufällig, stabil),
  `name` und optional `variants`, andere Schreibweisen des Orts im Szenenkopf (`variants =
  ["SAAL"]`). Der Ort im Kopf ist der Text ohne Präfix (`INT.`, `INNEN` …), Tageszeit (nach dem
  letzten ` - `, ` – ` oder ` — `) und Szenennummer: `INT. SÄNGERSAAL – TAG #12#` hat den Ort
  `SÄNGERSAAL`. Er gehört zum Spielort, der ihn als `name` oder in `variants` trägt (Groß- und
  Kleinschreibung und Leerraum zählen nicht, `ß` gilt wie `SS`). Ein Ort, den kein Spielort trägt,
  wird beim Import, beim Speichern und bei der Übernahme eines außen geänderten Buchs still ein
  neuer Spielort, wenn er nicht zu verwechseln ist; sonst wird er vorgelegt: neuer Spielort,
  Variante eines bekannten oder Umbenennung eines bekannten (`name` ändert sich, `id` bleibt).
  Zu verwechseln ist er, wenn ein Spielort da ist, den kein Szenenkopf mehr nennt, oder wenn er
  einem anderen Ort ähnelt: die Wörter des einen (Satzzeichen und Leerraum trennen nur, Groß- und
  Kleinschreibung zählt nicht) stehen als Folge im anderen (`SAAL` und `SAAL NEBEN`, `SAAL` und
  `WARTBURG/SAAL`). Ein Name oder eine Variante
  gehört genau einem Spielort, jede `id` kommt einmal vor, kein Name ist leer; sonst lehnt Laden
  das Projekt ab. Die Datei steht nur, wenn es Spielorte gibt. Eine Antwort schreibt nur diese
  Datei, ausgehend vom Stand auf der Platte (ein Programm daneben, etwa das TUI beim Fenster,
  behält seine Änderungen); die Sicherung schreibt sie nie, Speichern nur, wenn es still Spielorte anlegt
  (eine Sicherung enthält keine `orte.toml`): der Stand auf der Platte gilt. Eine Frage, die
  eine Antwort schon nicht mehr offen findet, verschwindet nach dem Neulesen der Platte. Eine Antwort ist
  ein Schritt von Rückgängig; sie und ihr Rückgängig und Wiederholen ändern nur ihren Eintrag in der
  Datei, wie sie auf der Platte steht (eine Umbenennung nimmt den alten Namen nur zurück, wenn der
  Eintrag noch den neuen trägt). Die Datei fehlt in älteren Projekten und gilt dann als leer.
- **Gruppe eines Spielorts (K-65):** ein `[[ort]]` hat optional `group`, die von Hand gesetzte
  Gruppe. Fehlt sie, ist die Gruppe, was im `name` vor dem ersten ` – ` oder ` - ` steht
  (`HAUS – KÜCHE` gehört zu `HAUS`); ein Name ohne Trenner ist seine eigene Gruppe. Der Bericht
  „Spielorte“ zeigt je Gruppe eine Summenzeile (Gruppe, Szenen aller ihrer Orte) und darunter die
  Orte, zwei Leerzeichen eingerückt; ein Ort, der seine eigene Gruppe ist, steht als einfache
  Zeile. Keine neue Formatversion, ältere Dateien laden unverändert.
- **Spielort → Drehort (DB-51, Formatversion 4):** ein `[[ort]]` hat optional `location`, die Id
  des Drehorts, an dem seine Szenen gedreht werden; fehlt sie, hat er „noch keinen Drehort“.
  `szenen/<id>.json` hat optional `location`, den eigenen Drehort der Szene, nur wenn sie anders
  als ihr Spielort gedreht wird. Gedreht wird eine Szene an ihrem eigenen Drehort, sonst an dem
  ihres Spielorts. Jeder Floorplan hat `location`, den Drehort, auf dessen Set er gezeichnet ist;
  er bleibt, wenn die Szene später woanders gedreht wird (Marks wandern nie still in einen
  anderen Raum). Ein neuer Plan entsteht auf dem Drehort der Szene; ohne Drehort gibt es keinen.
  Wird ein Drehort gelöscht (D-56), verlieren die Spielorte und Szenen, die ihn nannten, den
  Drehort (`location` entfällt), und die Pläne auf ihm werden mit ihrem Inhalt gelöscht.
- **Aliasnamen und Nicht-Figuren (DB-50):** eine Figur in `figuren.toml` hat optional `aliases`,
  eine Liste weiterer Namen, unter denen das Buch sie nennt (`aliases = ["LIESL"]`); nur
  geschrieben, wenn nicht leer, jeder Eintrag nicht leer (Laden lehnt einen leeren ab). Eine
  Figurenzeile des Buchs gehört zur Figur, wenn sie ihren `name` oder einen Alias trägt
  (Groß- und Kleinschreibung zählt nicht, `ß` gilt wie `SS`; Erweiterung `(V.O.)` und Dual-Zeichen `^`
  gehören nicht zum Namen). Ein Name, den keine Figur trägt, wird beim Import, beim Speichern und
  bei der Übernahme eines außen geänderten Buchs still eine neue Figur, wenn er nicht zu
  verwechseln ist: keine Figur ist da, die das Buch nicht mehr nennt, und er ähnelt keinem anderen
  Namen des Buchs, keinem Namen oder Alias einer Figur und keinem Eintrag in `not_figures` (Regel
  wie bei den Spielorten: `LUDWIG` und `LUDWIG IV.`). Sonst wird er vorgelegt; die Antwort ist ein
  Alias oder eine neue Figur oder, für `ALLE` und `STIMME`, ein Eintrag in `not_figures`, einer
  Liste am Anfang von `figuren.toml` vor den `[[figur]]` (nur geschrieben, wenn nicht leer). Wer eine
  Figur entfernt, deren Namen das Buch noch nennt, trägt diese Namen in `not_figures` ein; eine neue
  Figur, ein Umbenennen oder ein Alias mit einem Namen aus `not_figures` nimmt ihn dort wieder heraus. Umbenennen in Klappe ändert `name`, nicht `id` und nicht
  `aliases`. Ein Name oder Alias gehört genau einer Figur: tragen zwei Figuren denselben (Groß- und
  Kleinschreibung zählt nicht), lehnt Laden das Projekt ab. Keine neue Formatversion: Schlüssel,
  die fehlen, gelten als leer. Eine zweite Sitzung (die TUI neben dem Fenster) kann
  `figuren.toml` ändern; darum liest eine Antwort die Datei neu. Eine Antwort auf einen Namen,
  auch ihr Rückgängig und Wiederholen, ändert nur ihren Eintrag (Figur, Alias, `not_figures`).
  Speichern im Fenster übernimmt aus der Datei, was eine Antwort hinzugefügt hat (Figur, Alias,
  `not_figures`), sofern kein Name kollidiert; alles andere überschreibt es. Grenze: macht die
  TUI eine Antwort rückgängig, die ein Speichern im Fenster schon übernommen hat, schreibt das
  nächste Speichern im Fenster sie zurück (die Frage gilt als beantwortet). Wiederherstellen
  einer Sicherung nimmt deren Figuren: eine Figur, die die TUI seit der Sicherung und vor
  dem Öffnen des Fensters anlegte, geht verloren und wird wieder gefragt, samt ihren Aliasen;
  einen Alias auf eine Figur der Sicherung, ein `not_figures` und alles nach dem Öffnen
  Beantwortete übernimmt das nächste Speichern.
- **Gruppen (LH-23):** eine Figur in `figuren.toml` hat optional `group`, die Zahl der Personen
  (2 bis 999). Mit `group` ist die Figur eine Gruppe (Gäste, Wachen): sie hat eine Spur, Marks
  und Wege wie jede Figur und wird größer gezeichnet, mit drei Punkten im Umriss, ihr Name trägt
  die Zahl (`Gäste (12)`). Ohne Gruppe fehlt der Schlüssel; ältere Projekte laden und speichern
  unverändert. Keine neue Formatversion, wie bei den Notizen.
- **Größe von Figuren (LH-25):** eine Figur in `figuren.toml` hat optional `size_m`, den
  Durchmesser des Körpers in Metern (0,1 bis 20), etwa Kind, Pferd oder Kutsche. Ohne `size_m`
  gilt der Standard (0,7 m). Eine Gruppe bleibt um denselben Faktor größer als eine einzelne
  Figur. Ohne Größe fehlt der Schlüssel; ältere Projekte laden und speichern unverändert.
  Laden lehnt einen Wert außerhalb 0,1 bis 20 ab. Keine neue Formatversion, wie bei den
  Gruppen.
- **Rollenprofil (K-60, D-80):** eine Figur in `figuren.toml` hat optional die Tabelle
  `[figur.profile]`, nach ihren übrigen Schlüsseln: `role_size` (`lead` Haupt-, `supporting`
  Neben-, `minor` Kleindarsteller, `extra` Komparse), `age_from` und `age_to` (Spielalter in
  Jahren, 0 bis 120, `age_from` nicht über `age_to`), `gender` (`female`, `male`, `diverse`;
  fehlt: keine Angabe), `summary` (ein Satz), `description` (mehrzeilig) und `photo` (das eine
  Foto der Rolle, `"fotos/<hash>.jpg"`, siehe Fotos; ein anderer Pfad lädt nicht), `off_only`
  (nur im Off) und `minor` (minderjährig; beide N-53, nur als `true` geschrieben). Jeder Schlüssel ist
  optional; leere werden nicht geschrieben, ohne Inhalt fehlt die Tabelle. Ein Alter außerhalb
  der Grenzen lädt nicht. Keine neue Formatversion: ältere Fassungen verlieren das Profil beim
  Speichern.
- **Vorlagen (LH-07):** eine Vorlage ist ein Satz Figuren-Platzhalter und Kameras mit Marks für
  eine typische Auflösung. Die eingebauten sind Teil des Programms
  (`crates/store/template/standard.toml`: `shot-reverse`, `triangle`, `long-take`; Namen im Katalog
  unter `template.<id>`). `vorlagen.toml` hält die eigenen des Projekts, je ein `[[vorlage]]` mit
  `id` (eindeutig im Projekt), `label` (Name) und beliebig vielen `[[vorlage.figures]]` und
  `[[vorlage.cameras]]`. Eine Figur hat `slot` (eindeutig in der Vorlage, auch der Name einer dafür
  angelegten Figur) und `[[vorlage.figures.marks]]` wie ein Mark einer Spur; eine Kamera hat die
  Felder einer Kamera der Szene und `[[vorlage.cameras.marks]]`, `follows` nennt einen `slot`. Orte
  der Marks sind Meter vom Einfügepunkt, Zeiten Sekunden ab Szenenbeginn; `id` und `label` einer
  Kamera sind Platzhalter, eine eingefügte Kamera bekommt freie. Optional `[[vorlage.object_tracks]]`,
  Wege von Gegenständen wie `object_tracks` eines Floorplans (LH-24: `object`, `[[vorlage.object_tracks.marks]]`
  mit `at_s`, `at`, `rotation_deg`, `hold_s`, `carried_by`), `carried_by` nennt einen `slot`; die
  Objekte selbst sind nicht in der Vorlage. Beim Einfügen kommt ein Weg nur mit, wenn das Set des
  Plans ein Objekt dieser `object`-Id hat und der Plan noch keinen Weg dafür; sonst bleibt er weg.
  Ohne Wege fehlt der Schlüssel. Eine Datei mit unbrauchbarer
  Vorlage (leere oder doppelte `id`, leeres `label`, nichts darin, leerer oder doppelter `slot`, Figur oder
  Kamera ohne Marks, `follows` ohne passenden `slot`, ein Weg ohne `object`, ohne Marks, doppelt
  oder mit `carried_by` ohne passenden `slot`, eine Zahl `nan` oder `inf`, ein Wert
  außerhalb der Grenzen des Editors) wird beim Öffnen mit Meldung abgelehnt. Die Grenzen
  (`crates/model/src/limits.rs`): Orte bis ±1000 m, Pause nicht negativ, Höhe eines Kamera-Marks
  0 bis 50 m, Neigung bis ±90°, Brennweite 1 bis 5000 mm, Sensorbreite über 0 bis 500 mm,
  Seitenverhältnis über 0 bis 20. Ohne eigene Vorlagen gibt es die Datei nicht: `save` löscht sie dann.
  Keine neue Formatversion, wie bei der Bibliothek.
  Eigene Vorlagen lassen sich umbenennen (`label`) und löschen; die eingebauten nicht. Eine
  Vorlagendatei zum Weitergeben hat dasselbe Format wie `vorlagen.toml` (je `[[vorlage]]`; ohne
  `vorlage` ist sie keine Vorlagendatei) und wird als Ganzes abgelehnt, wenn eine Vorlage
  unbrauchbar ist. Beim Import wird eine Vorlage mit gleichem `label`, gleichen Figuren,
  Kameras und Wegen übersprungen; ist ihre `id` sonst schon vergeben (eigen oder eingebaut), bekommt sie
  eine freie (`id-2`, `id-3` …).
- **Team (Besetzung/Team):** `personen.toml` hat je Person ein `[[person]]` mit `id` (zufällig,
  stabil), `name`, `department` (nur geschrieben, wenn gesetzt), `function` (nur
  geschrieben, wenn nicht leer) und je Rolle ein `[[besetzung]]` mit `character` (die Figuren-Id),
  `fixed` (die Id der festen Person, immer auch in `proposed`), `proposed` (Personen-Ids in der
  Folge der Vorschläge) und `cast_number` (die gespeicherte Cast-Nummer, 1 oder mehr: von Hand
  gesetzt oder beim Festschreiben); jeder Schlüssel außer `character` nur geschrieben, wenn er
  etwas sagt, eine Besetzung ohne Inhalt hat keinen Eintrag. `numbers_locked = true` (sonst nicht
  geschrieben): die Cast-Nummern folgen nicht mehr dem Buch, eine neue Figur bekommt die Nummer
  nach der höchsten. Ohne gespeicherte Nummer richtet sich die Cast-Nummer nach der Zahl der Szenen
  im Buch (die meisten zuerst, dann die frühere erste Szene, dann der Name), mit den niedrigsten
  freien Nummern; eine Gruppe (`group` der Figur) hat keine. `department`: `direction`,
  `production`, `unit-management`, `casting`, `camera`, `lighting`, `sound`, `production-design`,
  `set-decoration`, `props`, `costume`, `makeup`, `editing`, `vfx`, `sfx`, `stunt`, `cast` (in
  dieser Folge). `kontakte.toml` hat je Person mit Kontakt ein `[[kontakt]]` mit `person` (die
  Personen-Id), `phone`, `mail` und `address` (mehrzeilig möglich), `agency` (die Id der
  Agentur) und den weiteren Angaben `clothing_size`, `height`, `shoe_size`, `diet`, `allergies`,
  `emergency_name` und `emergency_phone` (N-52; je nur geschrieben, wenn nicht leer), nach
  Personen-Id sortiert. Daneben je Agentur ein `[[agentur]]` mit `id`, `name`, `contact_person`,
  `phone` und `mail` und je Verteiler ein `[[verteiler]]` mit `id`, `name`, `persons` und
  `agencies` (Ids; leere Werte werden nicht geschrieben; N-54). Die Datei steht in einer eigenen Datei als Grenze für Rechte
  (`planung/DATENMODELL.md`, Abschnitt 10). Beide Dateien sind optional und fehlen, solange es
  nichts gibt. Jede `id` und jede `person` kommt einmal vor und ist nicht leer, jede `character`
  einmal, eine unbekannte `department`, eine `cast_number` von 0 oder eine, die zwei
  Besetzungen tragen, lädt nicht. Eine Id, die
  keine Person oder Figur nennt (Besetzung einer gelöschten Figur, Vorschlag einer fehlenden
  Person), lädt und bleibt beim Speichern; angeboten wird sie nicht. `breakdown/elemente.toml` kennt je
  Element `responsible`, die Id der verantwortlichen Person (nur geschrieben, wenn gesetzt).
- **Drehplan (planung/drehplan/LASTENHEFT.md):** `drehplan/<id>.toml` je Version, mit `id`
  (zufällig, zugleich Dateiname), `name` (nicht leer) und je Drehtag in Drehfolge ein `[[tag]]` mit `id` (zufällig, je Version
  einmal), `date` (`JJJJ-MM-TT`, ein Tag, den es gibt; nur geschrieben, wenn gesetzt), `art`
  (`off` = drehfrei, `travel` = Reisetag; fehlt bei einem Drehtag), `unit` (1
  bis 255, nur geschrieben, wenn nicht 1) und je Streifen in Drehfolge ein `[[tag.streifen]]` mit
  `kind`: `scene` mit `scene` (die Id im Register; je Version einmal) oder eine freie Zeile
  `move` (Umzug), `break` (Pause), `rebuild` (Umbau), `costume` (Kostümwechsel) oder `banner`
  (freier Text), mit `note` (beim Banner der Text), `minutes` (Dauer) und `no_print = true`
  (nicht drucken), jeweils nur geschrieben, wenn gesetzt. Gemerkte Zeilen stehen für alle
  Versionen in `projekt.toml`, je ein `[[drehplan_vorlage]]` mit `kind`, `note`, `minutes`,
  `no_print` wie oben. Eine Szenen-Id, die keine
  Szene nennt, lädt und bleibt. Eine Szene zweimal, ein Datum, das es nicht
  gibt, oder Unit 0 laden nicht. Fehlt der Ordner, gibt es keinen Drehplan. Die aktive Version
  nennt allein `projekt.toml` mit `aktiver_drehplan = "<id>"` (nur geschrieben, wenn eine aktiv
  ist); eine Id, zu der es keine Version gibt, lädt als „keine aktiv“ und entfällt beim nächsten
  Speichern.
- **Fassungen (DB-40, DB-41):** `drehbuch/fassungen.toml` hat je gesperrter Fassung ein
  `[[fassung]]` in der Reihenfolge des Sperrens, mit `id` (zufällig wie die Ids des Registers,
  zugleich Dateiname), `name`, `datum` (Zeichenkette `JJJJ-MM-TT`, ein Tag, den es gibt) und
  `farbe` der Revision: `white`, `blue`, `pink`, `yellow`, `green`, `goldenrod`, `buff`,
  `salmon`, `cherry`; eine neue Fassung bekommt die Farbe nach der der letzten Fassung (die erste Weiß), nach der
  letzten Farbe beginnt die Folge von vorn. `drehbuch/fassungen/<id>.fountain` ist der Buchtext genau so, wie er beim
  Sperren gespeichert wurde (Vergleichsbasis der Revisionen). Je Fassung steht, wo die Seiten des
  Drehbuchs beim Sperren begannen (DB-34), je Seite ein `[[fassung.seiten]]` mit `nummer`
  (`"12"`, `"12A"`), `zeile` (Textzeile des gesperrten Textes ab 0, mit der die Seite beginnt;
  die Zahl der Zeilen bei einer Seite, die am Ende gestrichen war) und `spalte` (Byte in der
  Zeile, nur wenn die Seite mitten in einer Zeile beginnt, sonst nicht geschrieben); mehrere Seiten
  an derselben Stelle sind gestrichene (ENTFÄLLT). Die letzte Fassung sperrt die Seiten, solange
  sie `seiten` hat; eine Fassung ohne `seiten` (vor diesem Feld gesperrt) sperrt keine. `fortsetzung`
  (`true`, sonst nicht geschrieben): die Seiten wurden mit den Zeilen für Szenen über den
  Seitenumbruch (K-40) gezählt; fehlt es (auch in älteren Fassungen), ohne. Beides gehört der Sitzung, nicht
  dem Projekt, wie `nummern.toml`: Speichern, Rückgängig und die Sicherung tragen sie nicht;
  nur Sperren und Löschen einer Fassung schreiben sie (erst der Text, dann die Liste). Beide lesen
  die Liste unmittelbar vorher, sodass bleibt, was eine andere Sitzung oder ein anderer Rechner
  gesperrt oder gelöscht hat; ein offenes Fenster übernimmt eine außen geänderte Liste (#671).
  Fassungen mit gleicher Farbe (zusammengeführte Listen) bleiben beide und behalten sie. Fehlt
  die Liste, gibt es keine Fassungen (keine neue Formatversion). Eine kaputte Liste
  (Git-Konfliktmarken, ein Wert falschen Typs, unbekannte Farbe oder Schlüssel, ein Datum, das
  es nicht gibt, eine unsichere oder doppelte Id) lässt das Projekt nicht laden, wie bei
  `nummern.toml`; die Meldung nennt Pfad und Zeile.
- **Steckbrief eines Drehorts (K-61, D-80):** `drehorte/<id>.toml` hat neben `name` freiwillig
  `kind` (`studio` oder `motive`), `address`, `description` und `contact` (die Id der Person aus
  `personen.toml`; Telefon und Mail bleiben in `kontakte.toml`); leere Werte werden nicht
  geschrieben. Entfernt Klappe die Person, entfernt es `contact` mit.
- **Sperrzeiten (N-51, D-80):** wann eine Person oder ein Drehort nicht zu haben ist. Bei der
  Person im Eintrag von `kontakte.toml` je ein `[[kontakt.sperrzeit]]` (vertraulich, D-74; eine
  Person nur mit Sperrzeiten hat einen Eintrag ohne Telefon, Mail und Adresse), beim Drehort in
  `drehorte/<id>.toml` je ein `[[sperrzeit]]`: `from` und `to` (erster und letzter Tag,
  `JJJJ-MM-TT`, bei einem Tag gleich), freiwillig `start` und `end` (`HH:MM`, nur beide, `end`
  nach `start`; die Stunden gelten an jedem Tag der Spanne) und `title` (nur geschrieben, wenn
  nicht leer). Ein Tag, den es nicht gibt, `to` vor `from` oder eine halbe oder verkehrte
  Uhrzeit lädt nicht. Ohne Sperrzeiten sind die Dateien wie zuvor; keine neue Formatversion,
  ältere Fassungen verlieren sie beim Speichern.
- **Fotos (K-61, D-80):** Klappe legt jedes Foto als neu geschriebenes JPEG in `fotos/` ab
  (längste Kante höchstens 2000 px, sRGB, nach den Metadaten gedreht, ohne Metadaten, also ohne
  Aufnahmeort und Kameradaten), Name `<hash>.jpg` (XXH3-128 des Inhalts, 32 Hex-Ziffern), so
  dass gleiche Fotos eine Datei sind und zwei Geräte sich nicht in die Quere kommen. Wem ein Foto
  gehört, steht beim Besitzer: `drehorte/<id>.toml` mit `photos = ["fotos/<hash>.jpg"]` in der
  Reihenfolge der Anzeige, `figuren.toml` mit `photo` im Rollenprofil (K-60); ein anderer Pfad
  lädt nicht. Wie in
  `bilder/` löscht Klappe hier nie eine Datei, auch nicht, wenn kein Drehort das Foto mehr nutzt:
  Rückgängig, ein anderes Fenster oder ein wartender Abgleich kann es noch nennen. Abgleich und
  Git nehmen den Ordner mit.
- **Bilder:** `bilder/` gehört dem Nutzer. `save` löscht dort nie etwas, auch nicht, wenn kein
  Drehort das Bild mehr nutzt. Beim Hinzufügen wird nicht doppelt kopiert (gleicher Name und
  gleicher Inhalt); anderer Inhalt unter demselben Namen bekommt `-2`, `-3` … vor der Endung.
- Fehlende `figuren.toml`, `orte.toml`, `breakdown/`, `personen.toml`, `kontakte.toml`, `drehplan/`, fehlende Ordner und fehlendes Drehbuch gelten als leer.
- **Speichern und Änderungen von außen:** Eine Sitzung merkt sich je Datei, was sie zuletzt gelesen
  oder geschrieben hat, und was sie selbst daraus kodiert. Einheiten sind `projekt.toml`,
  `figuren.toml`, `bibliothek.toml`, `vorlagen.toml`, `drehorte/<id>.toml`, `szenen.toml`,
  `szenen/<id>.json`, `breakdown/elemente.toml`, `breakdown/looks.toml`, `breakdown/szenen/<id>.toml`,
  `personen.toml`, `kontakte.toml`, `drehplan/<id>.toml`, `drehbuch.fountain` und
  `drehbuch/fassungen.toml`;
  `orte.toml` und `nummern.toml` liest sie mit, sie
  ändert sie nie als eigene Änderung. `bilder/` und versteckte Ordner gehören nicht dazu.
  Speichern schreibt nur Dateien, deren Kodierung von der Datei auf der Platte abweicht, die
  Szenendateien vor `szenen.toml`; gelöscht wird nur, was die Sitzung kannte und nicht mehr
  hat. Eine Datei, die sich außerhalb geändert hat und in der Sitzung nicht, wird übernommen
  (die Sitzung liest sie neu, Rückgängig beginnt von vorn); eine Datei, die beide geändert
  haben, wird erst beim Speichern gefragt (neu laden oder überschreiben). Eine außen gelöschte
  Datei, die die Sitzung noch hat, wird nie still übernommen: Auch sie wird gefragt, und
  „Überschreiben“ schreibt sie zurück. Solange eine Löschung offen ist, wird von außen gar
  nichts übernommen (außer der Liste der Fassungen), weil Dateien aufeinander verweisen (eine
  entfernte Szene ändert Datei, Blatt und `szenen.toml`); „Überschreiben“ schreibt dann den
  Stand der Sitzung, „Neu laden“ nimmt den Ordner. `orte.toml` und `nummern.toml` sind davon
  ausgenommen. Eine Antwort im TUI
  schreibt `szenen.toml` ganz aus der Sitzung; ist etwas unlesbar und die Datei außen geändert,
  wird nichts geschrieben und der Fehler gemeldet. Antworten des Terminals in `figuren.toml`
  (neue Figuren, Aliase, Nicht-Figuren) sind keine Änderung, die gefragt wird. Eine von außen neu
  angelegte Datei zählt als Änderung von außen und bleibt.
  `drehbuch/fassungen.toml` gehört nicht zum Projekt: Speichern schreibt und löscht sie nie, und
  geändert wird nur sie neu gelesen, Rückgängig und ungespeicherter Text bleiben.
  Zum Lesen der Mischung aus Datei und eigener Fassung schreibt `load_tree` sie nach
  `.abgleich/` im Projektordner, liest sie wie ein Projekt und löscht den Ordner; ein Rest
  nach einem Absturz wird beim nächsten Aufruf entfernt. Git soll ihn ignorieren (`.abgleich/`).
- **Verdrängtes:** Bevor „Überschreiben“ etwas schreibt, kommt jede Datei, die sich außerhalb
  geändert hat und ersetzt oder entfernt wird, unverändert nach `.verdraengt/<Zeit>/<Name>`
  (`<Zeit>`: Ortszeit, `2026-12-24-140305`, bei belegtem Namen `-2`, `-3` …). Lässt sie sich
  nicht ablegen, wird nicht gespeichert. Abgelegt
  wird, was seit dem letzten Speichern oder Neuladen gesehen wurde, auch wenn es außen schon
  wieder zurückgenommen ist. Ausnahmen: `orte.toml`, `nummern.toml` sowie eine alte
  `personen.toml` und ihre `kontakte.toml`, die beim Umstellen ohne Kopie umgeschrieben werden.
  Klappe liest und löscht die Kopien nie; sie bleiben, bis der Nutzer sie
  löscht. Der Abgleich lässt sie aus, das Archiv des Projekts enthält sie. Sie können Kontakte
  und Angaben aus `kontakte.toml` enthalten; Git soll sie ignorieren (`.verdraengt/`).
- **Sicherung (LH-05):** ungespeicherte Änderungen schreibt die Sitzung regelmäßig nach
  `.sicherung/`, ein vollständiger Projektordner im selben Format. Die Projektdateien bleiben
  dabei unberührt; erst der Nutzer speichert, und das Speichern löscht `.sicherung/`, außer die Sitzung
  hat sie beim Öffnen gefunden und der Nutzer hat noch nicht entschieden. Beim
  Öffnen bietet die Sitzung eine abweichende Sicherung zur Wiederherstellung an; eine
  gleiche wird still gelöscht. Was die Sitzung zwischen Öffnen und Wiederherstellen von außen
  übernommen hat, macht die Sicherung nicht rückgängig. Ein Sicherungsordner gilt nur mit
  der Datei `fertig`: sie wird zuletzt geschrieben und beim Löschen zuerst entfernt, ein
  Absturz hinterlässt also nie einen lesbaren halben Ordner. Die Sicherung wird als Ganzes
  ersetzt: erst entsteht `.sicherung.neu/` (zuletzt `fertig`), dann wird `.sicherung/` zu
  `.sicherung.alt/` umbenannt, `.sicherung.neu/` zu `.sicherung/` und `.sicherung.alt/`
  gelöscht. Ein fertiger `.sicherung.neu/` ist neuer als `.sicherung/` und wird zuerst
  gelesen; vor dem nächsten Schreiben wird er befördert, nie gelöscht. Ordner ohne `fertig`
  sind Absturzreste und werden ignoriert. Speichert der
  Nutzer nur das Drehbuch (TUI: schreibt `drehbuch.fountain` und `szenen.toml`, dazu neue Namen
  ohne Verwechslungsgefahr in `figuren.toml` und `orte.toml`, nicht `szenen/<id>.json`; im PDF-Formular nur den Schalter `contd_after_action` in `projekt.toml`), wird die Sicherung entfernt, wenn nur das Drehbuch ungesichert
  war, sonst mit dem gespeicherten Drehbuch neu geschrieben. `load` liest `.sicherung/` nie
  als Teil des Projekts. Git soll die Ordner ignorieren; Vorschlag für `.gitignore` im Projekt:

  ```
  .sicherung/
  .sicherung.neu/
  .sicherung.alt/
  .verdraengt/
  ```

## Daten vom Set: `unterwegs/`

Entscheidungen E-19 bis E-23 (`planung/KONZEPT.md`). Lesen und Schreiben der Datei des
VFX-Datenblatts: `crates/datenblatt` (`device_yaml`, `read_device`); Klappe Companion liest und
schreibt `unterwegs/vfx/` und `unterwegs/geraete/`.

- Das Projekt ist das Klappe-Projekt (der Ordner); keine Datei unter `unterwegs/<modul>/` nennt
  Name oder Zustand eines Projekts (E-27). Alle `sheets` aller Dateien in `unterwegs/vfx/` sind
  ein Datenblatt, unabhängig von ihrer Id: Klappe und Companion lesen sie so als eines (jedes
  jüngere Blatt wird im Speicher dem ältesten zugeschlagen; gespeichert wird das nicht).
- Je Modul der Companion ein Ordner (`unterwegs/vfx/` für das VFX-Datenblatt, `sucher/` und
  das gemeinsame `unterwegs/material/` (siehe unten), später `licht/` und `begehung/`), darin eine YAML-Datei je Gerät: `<gerät>.yaml`, `<gerät>` ist die
  Id der Installation, mit der auch ihre Änderungsmarken zeichnen (8 Hexziffern). Klappe ist ein Gerät wie jedes Handy
  und hat seine eigene Datei.
- Klappes eigene Datei `unterwegs/vfx/<gerät>.yaml` (`<gerät>` aus `klappe/geraet` im
  Konfigurationsordner; fehlt die Datei dort, legt Klappe sie einmal an: 8 Hexziffern,
  kleingeschrieben; ist sie unbrauchbar, legen Klappe und `klappe-abzug` eine neue an, behalten
  die alte als `klappe/geraet.unbrauchbar` und sagen es; lässt sie sich nicht lesen, ist das ein
  Fehler) enthält nur, was Klappe einstellt: Feldvorlage, Objektive und Filter, je als
  geänderte Einträge mit Marken von Klappes Gerät, im Blatt mit der Id des ältesten gelesenen
  Blatts (so sehen die Handys dasselbe Blatt); gibt es noch kein Blatt, legt Klappe eines mit der
  Standardvorlage an. Jede Änderung wird sofort geschrieben, nach neuem Lesen der Datei, ohne
  Rückgängig (E-21). Eine Datei mit neuerem Schema oder Git-Konfliktmarken wird gemeldet und nie
  überschrieben; ist es Klappes eigene, schreibt Klappe nicht. Die Dateien unter
  `unterwegs/vfx/medien/` liest Klappe nicht.
- Jedes Gerät schreibt nur seine Datei, immer ganz. Gelesen wird die Vereinigung aller Dateien des
  Ordners: je Wert gilt die spätere Änderungsmarke (Zeit, Zähler, Gerät), auch das Leeren und das
  Löschen; das Ergebnis hängt nicht von Reihenfolge oder Wiederholung ab. Darum gibt es zwischen
  Geräten keine Konflikte, weder in Git noch in einer Cloud-Ablage. Vor dem Schreiben liest ein
  Gerät seine eigene Datei neu und führt sie mit seinem Stand zusammen (zwei Prozesse derselben
  Installation); eine Datei mit Git-Konfliktmarken (eigene Datei auf zwei Zweigen) wird gemeldet,
  nicht gelesen und nicht überschrieben, bis der Konflikt gelöst ist.
- Inhalt von `unterwegs/vfx/<gerät>.yaml`: `schema` (Schema des Datenblatts) und `sheets`, die
  Datenblätter des Projekts (mehrere, wenn Geräte sie getrennt begonnen haben), jedes mit `id`,
  `born`, Einstellungen, Feldvorlage, Objektiven, Filtern, Drehtagen, Takes, Antworten je
  Einstellung, Splats und Medien, jeweils mit Marken und Löschvermerken. Eine Einstellung (Bild
  und Einstellung eines Drehtags) nennt ihren Shot, der für alle ihre Takes gilt (LF-73): mit
  dessen Id und Nummer oder, wenn es den Shot im Plan nicht gibt, nur als freien Text (E-23). Ein Take nennt den Splat, zu dem er
  gehört (LF-17), mit dessen Id; ein gelöschter Splat liest sich wie keiner. Fokus von und bis
  sind Entfernungen (Art `distance`, LF-14): `{reach: 2.4, unit: m}`, ∞ als `reach: "inf"`; die
  Einheit (`m` oder `ft`) gehört zum Wert, die des Projekts (`settings.focus_unit`) gilt für neue
  Eingaben. `settings.first_day` ist der Name des ersten Drehtags (Vorgabe `DT01`, endet auf eine
  Ziffer; fehlt er, gilt `DT01`); weitere Tage zählen vom neuesten weiter. Das ist Schema 9;
  Schema 4 bis 8 werden gelesen und als 9 weitergeschrieben. Bis 8 heißt die Liste `projects`,
  und ein Blatt nennt den Namen seines Projekts, dessen Löschung und wozu es gehört (`project`,
  `deleted`, `belongs`): das wird überlesen. Bis 7 fehlen die Medien, davor Splat (5) und Shot
  (4). Fokustext wird zur Entfernung in m, wo er sich lesen lässt (LF-18); anderer Text bleibt
  im Fokusfeld, wird als Text gezeigt und exportiert, bis eine Entfernung ihn ersetzt.
- `media` (Liste im Datenblatt, ab Schema 8): ein Referenzfoto an einem Take oder Splat, eine
  Sprachnotiz an einem Take, nie an einem Splat. Je Eintrag `id` (UUID), `born` (Marke der Anlage;
  ihr Gerät hält die Datei und lädt sie hoch), `owner` (Id des Takes oder Splats), `kind` (`photo`
  oder `voice`) und `deleted` (Löschvermerk mit Marke wie bei den anderen Einträgen; die spätere
  Marke gilt, auch beim Wiederherstellen). Die Endung der Datei folgt aus `kind` (`jpg`,
  `m4a`) und steht nicht im Eintrag. Die Medien eines gelöschten Takes oder Splats lesen sich
  als weg, sind aber selbst nicht gelöscht und kommen mit ihm zurück. Mehrere Blätter
  und zusammengelegte Tage behalten ihre Medien, die Ids von Take und Splat ändern sich dabei
  nicht.
- Die Dateien der Medien liegen unter `unterwegs/vfx/medien/<gerät>/<id>.<endung>`, `<gerät>` ist
  das Gerät aus `born`. Nur dieses Gerät schreibt die Datei, einmal; sie wird auf dem Server weder
  geändert noch gelöscht, auch nicht, wenn der Eintrag gelöscht ist. Andere Geräte laden sie nur.
  Die Datei steht nie in der YAML-Datei des Geräts.
- Eine Datei mit neuerem `schema`, als das Programm kennt, wird nicht gelesen und nicht
  überschrieben; das Programm meldet es.
- `unterwegs/geraete/<gerät>.yaml` schreibt jede Installation der Companion (die Hülle, für alle
  Module), Klappe darf seine eigene ebenso schreiben: `schema` (1) und `name`, der Name, den die
  Person dem Gerät gegeben hat (darf leer sein). `<gerät>` ist die Id wie bei den Modulen. Jedes
  Gerät schreibt nur seine Datei, immer ganz; jedes liest alle Dateien, um die anderen Geräte zu
  benennen (zum Beispiel „VFX-Assistenz“ bei einer Änderung). Keine Daten eines Moduls.
- Shots, Szenen und die VFX-Checkliste bleiben Klappes Dateien; die Companion liest sie nur. Was
  vom Set kommt (z. B. „erledigt“ an einem Punkt der Checkliste), übernimmt Klappe als eigene
  Änderung (E-20).
- `unterwegs/abzug/<gerät>.yaml` schreibt das Programm `klappe-abzug` (Kartenabzug), wenn es
  mit `--projekt` läuft: `schema` (1) und `runs`, je Lauf `id`, `started`, `finished` (UTC),
  `card` (Name der Karte), `targets` (Zielordner, als absoluter, aufgelöster Pfad dieses Rechners, auch wenn `--ziel` relativ angegeben war), `file_count`, `bytes`, `state` (`ok`,
  `conflict`, `failed`; der schlimmste Stand einer Datei) und `files` (Pfad unter dem Ziel und
  XXH3-128 als 32 Hexziffern, nur Dateien, die an jedem Ziel stimmen). `<gerät>` steht in `klappe/geraet` im
  Konfigurationsordner (`$XDG_CONFIG_HOME`, sonst `~/.config`, Windows `%APPDATA%`, macOS
  `~/Library/Application Support`). Das Programm liest seine Datei vor dem Schreiben neu und
  hängt den Lauf an.
- Jedes Ziel eines Laufs (mit oder ohne `--projekt`) bekommt an seiner Wurzel neben der eigenen
  Liste `abzug-<Zeit>.yaml` einen Ordner `ascmhl/` nach dem offenen Standard ASC MHL 2.0
  (Entscheidung D-70; Spezifikation und Schema: github.com/ascmitc/mhl-specification, github.com/ascmitc/mhl).
  Je Lauf eine Generation `ascmhl/NNNN_<Ordnername des Ziels>_<JJJJ-MM-TT>_<HHMMSS>Z.mhl` (UTC,
  `processinfo/process` = `transfer`, beim Einsortieren durch Klappe `in-place`, `creatorinfo` mit Rechnername und Programm) und der Eintrag
  in `ascmhl/ascmhl_chain.xml` (Nummer, Dateiname, C4-Id der Generation). Eine Generation führt je
  Datei, die an diesem Ziel stimmt (nicht Konflikte oder Fehler), ein `hash` mit Pfad unter dem
  Ziel (immer `/`), Größe, Änderungszeit der Datei im Ziel und `xxh128` (gleicher Wert wie in der
  Liste, 32 Hexziffern). `action` ist `original`, wenn keine frühere Generation den Pfad kennt,
  `verified` bei gleichem Hash, `failed` bei anderem. Ein späterer Lauf liest die Kette, hängt die
  nächste Generation an und ändert keine frühere. Ordner-Hashes (`directoryhash`, `roothash`)
  schreibt das Programm nicht. Sortiert Klappe die Dateien ein (D-68, E6), hängt es eine
  Generation an (beim Kopieren auf einen anderen Ordner, D-80, an die mitkopierte Liste im Ziel), die nur die verschobenen Dateien der Liste nennt: neuer Pfad, neu gelesener Hash
  und `previousPath` mit dem alten Pfad; `action` gilt gegen den Hash des alten Pfads. Der
  alte Pfad ist danach frei: Was später dort liegt, ist eine neue Datei (`original`). Ein `failed` meldet der Lauf je Datei und Ziel als Problem (Stand
  `failed`, Ausgang nicht null). Lässt sich die Kette oder eine Generation nicht lesen, fehlt sie
  oder weicht ihre C4-Id von der der Kette ab, wird für dieses Ziel nichts geschrieben und der Lauf
  meldet es als Problem; die anderen Ziele und die Listen bleiben. Eine Datei, deren Name sich in
  XML 1.0 nicht schreiben lässt (Steuerzeichen), fehlt in der Generation und wird als Problem genannt.
- Klappe liest diesen Bericht, aber nur den dieses Geräts (die Zielordner gelten für diesen
  Rechner), beim Öffnen des Projekts und, solange es offen ist, alle paar Sekunden, wenn sich die
  Änderungszeit der Datei ändert (D-70 A3, F4). Aus jedem Lauf mit `state` `ok` oder `conflict`,
  der noch nicht genommen ist, wird das erste Ziel eine Quelle des Materials (Name: der Ordnername;
  unter `material/` und in `quellen.yaml`), wenn das Projekt keine Quelle mit diesem Ordner hat
  (verglichen als aufgelöste Pfade), und die Quelle wird eingelesen. Ein Lauf mit `failed` wird
  nicht genommen; ein Lauf, dessen Zielordner fehlt (Laufwerk nicht da), bleibt liegen und wird
  geprüft, bis das Laufwerk da ist oder der Benutzer „Nicht mehr warten“ wählt; dann wird er
  ohne Einlesen als genommen eingetragen und nie eingelesen, auch wenn das Laufwerk
  wiederkommt. Ein Lauf mit relativem Zielpfad wird nicht gelesen.
- `unterwegs/abzug/<gerät>.genommen.yaml` schreibt Klappe: `schema` (1) und `runs`, die Ids der
  Läufe, die es eingelesen hat, damit ein Lauf nur einmal eingelesen wird. Eine Id kommt erst
  hinein, wenn das Einlesen der Quelle gelungen ist; bricht es ab (Programmende, Fehler), kommt der
  Lauf beim nächsten Öffnen wieder. Einzige Ausnahme: „Nicht mehr warten“ schreibt die Ids
  wartender Läufe ohne Einlesen. Je Projekt und Gerät, wie
  der Bericht; die Datei bleibt beim Projekt und übersteht einen Neustart.
- `unterwegs/` gehört nicht zu den Dateien, die `save` schreibt oder aufräumt; die
  Formatversion gilt dafür nicht.

### Gemeinsames Material: `unterwegs/material/`

Entscheidung E-29. Nicht der Ordner `material/` mit den Quellen des Drehs (D-68). Gemeinsames
Material von Licht und Sucher für alle Geräte eines Projekts; die Messungen von Licht bleiben
vorerst auf dem Telefon. Jedes Gerät, Klappe eingeschlossen, schreibt nur seine Datei
`<gerät>.yaml`, gelesen wird die Vereinigung, je Wert gilt die spätere Marke (wie oben).

- Inhalt: `schema` (1), `luts`, `frames`, `false_colors`, `scope_targets`. Jeder Eintrag hat
  `id` (UUID), `born` (Marke der Anlage), `spec` (ein Register: Wert `v` mit Marke `at`, so
  mischen sich zwei Änderungen desselben Eintrags nicht) und `deleted` (Löschvermerk mit Marke;
  die spätere Marke gilt, auch beim Wiederherstellen).
- `luts`: eine Look-LUT. `spec`: `name`, `input` (der Raum, den die LUT erwartet: `logc3` für
  ARRI LogC3 in AWG3, `acescct` für ACEScct in AP1, `rec709`). Dazu außerhalb von `spec`, weil
  sie sich nie ändert, `size` (Stufen je Achse, 2 bis 65, wie in der Datei). Die Datei ist die
  `.cube`-Datei, wie sie geladen wurde: `unterwegs/material/medien/<gerät>/<id>.cube`, `<gerät>`
  aus `born`; nur dieses Gerät schreibt sie, einmal, und sie wird auf dem Server weder geändert
  noch gelöscht.
- `frames`: ein Rahmen (Seitenverhältnis). `spec`: `name` (darf leer sein) und `width`,
  `height` als Zahlen (mit Punkt), wie die Person sie eingab (`2.39` und `1`, oder `1920` und
  `1080`); beide größer null, `width / height` zwischen 0,2 und 10.
- `false_colors`: eine eigene Falschfarben-Vorlage. `spec`: `name` und `bands`, je Band `from`,
  `to` (Signal von 0 bis 1, `from` kleiner `to`, Bänder überlappen nicht) und `color`, einer der
  Namen `purple`, `blue`, `teal`, `green`, `pink`, `straw`, `yellow`, `orange`, `red`. Was in
  keinem Band liegt, erscheint grau. Die Vorlagen der Hersteller (ARRI, RED, Blackmagic, SmallHD)
  stehen nicht in der Datei.
- `scope_targets`: ein eigenes Ziel des Vektorskops. `spec`: `name` und `cb`, `cr`, der Ort
  im Vektorskop (Farbdifferenzen nach Rec. 709, je −0,5 bis 0,5).
- Ein Eintrag außerhalb dieser Grenzen (Verhältnis, Stufen, Bänder, Ort im Vektorskop) oder mit
  einem unbekannten Namen (`input`, `color`) wird beim Lesen übergangen und nicht gezeigt; die
  übrigen Einträge und die Datei gelten weiter, und kein anderes Gerät schreibt ihn um.
- Lesen und Schreiben vorerst nur die Companion (`crates/licht` dort); Klappe bekommt dafür eine
  Crate, wenn es die Datei liest oder schreibt (E-29).
- Welche LUT, welcher Rahmen und welche Vorlage gerade gezeigt werden, wählt jedes Telefon für
  sich; das steht nicht in der Datei.
- Eine Datei mit neuerem `schema` wird nicht gelesen und nicht überschrieben (wie oben).

### Sucher: `unterwegs/sucher/`

Entscheidung E-30. Jedes Gerät schreibt nur seine Datei `<gerät>.yaml`, gelesen wird die
Vereinigung, je Wert gilt die spätere Marke (wie oben). Lesen und Schreiben: `crates/sucher` in
Klappe, das die Companion einbindet wie `crates/datenblatt`.

- Inhalt: `schema` (1), `format` und `stills`.
- `format`: ein Register (`v`, `at`) mit dem Kameraformat des Projekts, auf das sich die
  Brennweiten beziehen: `name` und `width_mm`, `height_mm` (Größe der Bildfläche des Sensors).
  Fehlt es in allen Dateien, gilt Super 35 (`Super 35`, 24,89 × 18,66 mm).
- `stills`: ein gespeichertes Bild. Je Eintrag:
  - `id` (UUID), `born` (Marke der Anlage; ihr Gerät hält die Datei und lädt sie hoch),
    `deleted` (Löschvermerk mit Marke).
  - `taken`: Zeitpunkt der Aufnahme mit dem Versatz der Uhr des Geräts
    (`2026-12-15T09:41:07+01:00`).
  - `focal_mm`: die eingestellte Brennweite, bezogen auf `format`.
  - `format`: das Kameraformat beim Speichern, kein Register, nur `name`, `width_mm` und
    `height_mm`, damit eine spätere Änderung des Projektformats das Bild nicht umdeutet.
  - `frame`: der Rahmen beim Speichern, kein Register, nur `width` und `height` als Zahlen (mit
    Punkt, beide größer null, Verhältnis 0,2 bis 10), oder fehlt, wenn kein Rahmen gezeigt war;
    das Bild ist dann das ganze Sucherbild.
  - `lut`: Name der LUT, mit der das Bild gespeichert wurde, oder fehlt.
  - `position`: `lat` und `lon` (Grad, WGS 84) aus der letzten bekannten Position, oder fehlt.
  - `place`: ein Register mit der Id eines Drehorts (`drehorte/<id>.toml`) oder `null`, solange
    das Bild keinem zugeordnet ist.
  - `name` und `note`: je ein Register mit Text (darf leer sein).
- Die Bilddatei ist ein JPEG unter `unterwegs/sucher/medien/<gerät>/<id>.jpg`, `<gerät>` aus
  `born`; nur dieses Gerät schreibt sie, einmal, und sie wird auf dem Server weder geändert noch
  gelöscht. Sie zeigt den Rahmenausschnitt, wie der Sucher ihn zeigte (mit LUT), und oben und
  unten eine schmale Leiste mit den Angaben, die die Person gewählt hat; die Angaben stehen auch
  im Eintrag, die Leiste ist nur zum Ansehen.
- Ein gelöschter Drehort lässt das Bild ohne Drehort lesen; das Bild selbst bleibt.
- Ein Bild mit einer Brennweite oder Formatgröße nicht größer null oder einem Rahmen außerhalb
  0,2 bis 10 wird beim Lesen übergangen, wie beim Material; ein Projektformat mit einer Größe nicht
  größer null gilt als fehlend.
- Eine Datei mit neuerem `schema` wird nicht gelesen und nicht überschrieben (wie oben).

## Material: `material/<quelle>.yaml`

Entscheidung D-68 (`planung/DESIGN.md`). Logik und Text der Datei: `crates/material`
(`Catalog::to_yaml`, `from_yaml`); Lesen und Schreiben der Bytes: `crates/store` (`material.rs`);
die Quellen verwaltet `services/` (`Materials`). Das Material gehört nicht zum `Project`: `save`
schreibt und räumt `material/` nicht auf, die Formatversion gilt dafür nicht (eigenes `schema`).

- Je Quelle (benannter Wurzelordner, etwa eine Speicherkarte oder ein Ordner des Drehs) eine
  Datei `material/<quellen-id>.yaml`, immer ganz geschrieben (Temp-Datei, dann umbenannt). Die
  Quellen-Id ist zufällig (8 Zeichen) und gleich dem Dateinamen.
- `files`: die Dateien, die der letzte Scan fand, mit Pfad unter der Wurzel (immer `/`), Größe
  in Bytes, Änderungszeit und `meta` (Art `video`, `audio`, `image`, `other`; wo ffprobe oder
  exiftool etwas fanden: `created` samt `created_offset_s` (Sekunden östlich von UTC, in dem die
  Kamera schrieb), Länge `duration_s`, Bildrate, Bildzahl, Start-Timecode, `camera` mit Marke,
  Modell und Seriennummer, Bildgröße, `colour_profile`). Fehlende Angaben stehen nicht in der
  Datei.
- Nicht eingelesen werden versteckte Dateien, unfertige Kopien (`.abzug-teil`) und was ein Abzug
  über die Dateien schreibt (`ascmhl/`, `abzug-….yaml`).
- `missing`: Pfade von Dateien einer Aufnahme, die der letzte Scan nicht fand. Sie bleiben in ihrer
  Aufnahme, bis der Benutzer sie aufgibt.
- `recordings`: eine Aufnahme ist, was einmal aufgenommen wurde, in einer oder mehreren Dateien.
  `id` (zufällig, bleibt), `files` mit `part` je Datei, `role` (Id aus der Rollenliste), `assigned`
  (`day`, `scene`, `shot`, `take`, `splat`, `location`: Ids, `take` eine Zahl; alles
  wahlweise), `witness_of` (Id der Hauptaufnahme) und `rejected` (Schlüssel abgelehnter
  Vorschläge, die nicht wiederkehren). Vorschläge selbst werden nicht gespeichert, nur berechnet.
- `part` ist `original`, `proxy`, `sidecar`, `frame` oder `!piece n` (Kapitel n einer Aufnahme).
  Ein Video in einem Ordner `Proxy` ist der Proxy der gleichnamigen Aufnahme eine Ebene höher
  (`Main/Proxy/C0001.MP4` zu `Main/C0001.NEV`, so sucht ihn DaVinci Resolve); ohne eine solche ist
  es eine eigene Aufnahme. Das bleibt es, als `original`, auch, wenn es schon eine eigene Aufnahme
  war und der Benutzer an ihr etwas gesetzt hat.
- Eine Datei mit neuerem `schema`, als das Programm kennt, wird nicht gelesen und nicht
  überschrieben; das Programm meldet es.

```yaml
schema: 1
source:
  id: 26skhhvv
  name: Karte A
files:
- path: DT1/Main/C0001.NEV
  size: 812345678
  modified: 2026-12-03T09:20:00Z
  meta:
    kind: video
    created: 2026-12-03T09:15:30Z
    created_offset_s: 3600
    duration_s: 12.5
    frame_rate: 25.0
    camera: {make: Acme, model: Z9, serial: '1234567'}
    colour_profile: N-Log
- path: DT1/Main/C0001.MP4
  size: 20345678
  meta:
    kind: video
missing:
- DT1/Main/C0003.NEV
recordings:
- id: reyoda26
  files:
  - {path: DT1/Main/C0001.NEV, part: original}
  - {path: DT1/Main/C0001.MP4, part: proxy}
  role: main
  assigned: {scene: m4djbtj6, shot: s12-3, take: 1}
  rejected: ['role:sound']
```

### Einsortieren: `material/einsortiert/`

Entscheidung D-68 (M4). Vorlage und Plan: `crates/material` (`template.rs`, `arrange.rs`);
Verschieben und diese Dateien: `crates/store` (`material/arrange.rs`); Ablauf: `services/`.
Alle mit eigenem `schema`, immer ganz geschrieben.

- `vorlage.yaml`: wie das Projekt zuletzt einsortierte. `template` mit den Platzhaltern `{tag}`
  (der zugeordnete Drehtag, sonst das Datum; hat dieser Tag im Datenblatt des Sets einen Namen,
  der Name), `{datum}`, `{szene}`,
  `{shot}`, `{take}`, `{rolle}`, `{kamera}`, `{quelle}`, `{pfad}` (bisheriger Ordner) und
  `{datei}` (nur am Ende, darf fehlen); `proxy_folder: true` legt Kamera-Proxys in `Proxy/` neben
  das Original. Rollennamen stehen in der Sprache der Oberfläche.
- `<quellen-id>-<Zeit>.yaml`: das Protokoll eines Einsortierens, Zeit in UTC mit
  Millisekunden. `device` ist der Rechner, der verschob (nur er führt es zu Ende oder nimmt es
  zurück), `moves` sind alte und neue Pfade unter der Quelle.
- Das Protokoll steht mit `state: running` da, bevor sich die erste Datei bewegt. Danach fragt
  Klappe die Platte, wo jede Datei liegt, zieht den Katalog nach und schreibt `state: done` mit
  den Dateien, die umgezogen sind; ohne eine solche löscht es das Protokoll. Dasselbe
  geschieht nach einem Absturz vor dem nächsten Einlesen, Einsortieren oder Rückgängig.
- Solange Klappe verschiebt oder das Ergebnis eines Einlesens speichert, hält es eine Sperre auf `einsortieren.lock` im Konfigurationsordner
  des Rechners (neben `quellen.yaml`): Ein zweites Fenster verschiebt dann nichts. Ist keine der
  Dateien zu finden, bleibt das Protokoll, wie es ist, solange auch sonst keine Datei der Quelle
  da ist (Laufwerk nicht da); sonst sind sie gelöscht, und es entfällt.
- Während des Zurücknehmens steht `state: undoing` da.
- Rückgängig nimmt das jüngste Protokoll dieses Rechners zurück und löscht es. Was am alten Ort keinen Platz hat, bleibt im Protokoll.

```yaml
schema: 1
source: 26skhhvv
device: e511f9c0
at: 2026-12-17T10:17:53.071Z
state: done
moves:
- from: A001/C0001.NEV
  to: DT1/Hauptshot/C0001.NEV
```

### Auf einen anderen Ordner kopieren: `material/einsortiert/kopie-<quelle>-<Zeit>.yaml`

Entscheidung D-80 (6). Alle Dateien der Quelle (auch versteckte, `ascmhl/`, `abzug-….yaml`;
Verknüpfungen nicht) werden in den Zielordner kopiert, die der Aufnahmen nach der Vorlage, die
übrigen am bisherigen Pfad. Die Quelle wird nur gelesen. Je Datei: Nebendatei
`.klappe-<XXH3 des Zielpfads>.teil`, sync, neu gelesen, XXH3-128 mit der Quelle (und dem der
Prüfliste) verglichen, dann ohne Überschreiben an ihren Platz; die Änderungszeit bleibt. Eine
dort liegende Datei mit gleichem Inhalt gilt als kopiert. Ziel und Ordner aller Quellen dieses
Rechners dürfen nicht ineinander liegen.

Erst wenn jede Datei geprüft ist, wird in dieser Reihenfolge geschrieben: Protokoll
(`state: switching`), `quellen.yaml`, Katalog, Protokoll (`state: listing`), Prüfliste im Ziel,
Protokoll (`state: done`).
`moves` und Katalog nennen die Pfade so, wie die Dateien im Ziel heißen (auf exFAT/NTFS kommt
`Ton/…` in ein vorhandenes `ton/`). `files` nennt jede kopierte Datei mit altem Pfad und Größe. Rückgängig verlangt jede davon mit
Namen und Größe im alten Ordner (eine andere Karte dort wird abgelehnt), dann: `state: undoing`,
`quellen.yaml`, Katalog, Protokoll löschen; die Kopie bleibt.
Einen abgebrochenen Wechsel führt derselbe Rechner vor dem nächsten Einlesen, Einsortieren,
Kopieren oder Rückgängig zu Ende:

- `switching`: Hält der neue Ordner jede Datei aus `files` (Name und Größe), geht es weiter; sonst,
  wenn der alte jede hält, geht die Quelle zurück; sonst wartet das Protokoll.
- `listing` (Quelle und Katalog zeigen auf den neuen Ordner, nur die Prüfliste fehlt): Wird nie
  zurückgenommen. Ist der neue Ordner da, wird die Prüfliste fortgeschrieben, dann `done`; sonst
  wartet das Protokoll. Rückgängig von Hand geht wie bei `done`.
- `undoing`: wird zu Ende zurückgenommen.

Solange ein Protokoll wartet, wird die Quelle weder eingelesen noch einsortiert oder kopiert:
Ordner und Katalog gehören dann vielleicht nicht zusammen. Systemdateien (`.DS_Store`, `Thumbs.db`, `._*`) zählen bei keiner dieser Prüfungen
und nicht beim Rückgängig. Der Dateiname beginnt mit `kopie-`, ein Klappe ohne Kopieren
überliest ihn.

```yaml
schema: 1
source: 26skhhvv
device: e511f9c0
at: 2026-12-22T21:02:11.140Z
state: done
old_folder: /media/karten/A
new_folder: /media/platte/A
moves:
- from: A001/C0001.NEV
  to: DT1/Hauptshot/C0001.NEV
files:
- path: A001/C0001.NEV
  size: 812345678
```

### Ein Lauf von Klecks: `unterwegs/klecks/lauf-<gerät>.yaml`

Klecks schreibt die Datei beim Start eines Laufs und löscht sie am Ende; Klappe liest sie und
löscht sie nur, wenn der Benutzer die Sperre verwirft. `aufnahmen` sind die Ids der Aufnahmen,
die der Lauf liest: Klappe verschiebt sie nicht. `lebenszeichen` erneuert Klecks alle 30 s; ist
es älter als 2 Minuten, lässt sich die Sperre verwerfen. Eine unlesbare Datei sperrt alle
Aufnahmen.

```yaml
lebenszeichen: 2026-12-17T10:17:30Z
aufnahmen: [reyoda26]
```

### Wo die Quellen auf diesem Rechner liegen: `quellen.yaml`

Außerhalb des Projekts, je Rechner: `$XDG_CONFIG_HOME/klappe/quellen.yaml`, sonst im
Konfigurationsordner des Systems (`~/.config/klappe/`, Windows `%APPDATA%\klappe\`, macOS
`~/Library/Application Support/klappe/`). Eine Abbildung von Quellen-Id auf den absoluten Ordner dieses
Rechners; die Ids sind die der Projektdateien. Eine Quelle ohne Eintrag liegt nicht auf diesem
Rechner und wird nur angezeigt. Eine fehlende Datei ist eine leere Abbildung. Die Datei steht in
keinem Projekt und keinem Git.

```yaml
26skhhvv: /media/karten/A
```

### Das Material für andere Programme: `klappe-cli material`

`klappe-cli material --project <Ordner>` schreibt das Material des Projekts als YAML auf stdout
(`Materials::listing_yaml`, nur lesend; Klecks ruft es auf). Schlüssel auf Englisch, unbekannte
Angaben fehlen statt `null` zu sein. `generated` ist die Zeit des Aufrufs in UTC, `schema` die
Version dieser Ausgabe. `path` einer Quelle und die absoluten Dateipfade gibt es nur, wenn die
Quelle auf diesem Rechner liegt (`quellen.yaml`), sonst steht der Pfad unter der Quelle und
`path` fehlt. Je Aufnahme: `id`, `source`, `role`, `witness_of` (Id der Hauptaufnahme), `day`, `splat`,
`location` (Ids der Zuordnung), `take`, `tasks`, `files`. `scene` und `shot` tragen die Id und die
Nummer, wie Klappe sie zeigt (`number` fehlt, wenn das Projekt die Szene oder den Shot nicht mehr
hat); `tasks` sind
die Aufgaben der Rolle aus der Rollenliste; `recorded_at` ist `created` mit `created_offset_s`;
`part` ist `original`, `proxy`, `sidecar`, `frame` (Bild einer Serie) oder `piece` (Teil einer
geteilten Aufnahme, z. B. GoPro-Kapitel), dann ordnet `piece: <n>` die Teile;
`missing: true` steht nur bei einer Datei, die der Scan nicht mehr fand. Je Datei weiter
`recorded_at`, `duration_s`, `frame_rate`, `frames`, `start_timecode`, `camera` und
`colour_profile`, soweit bekannt. Eine Quelle, deren Katalog nicht lesbar ist, steht mit
`unreadable: newer` (von einem neueren Klappe geschrieben) oder `unreadable: broken` und ohne
Aufnahmen in der Liste, `name` ist dann ihre Id; die übrigen Quellen kommen trotzdem. `figures` sind die
Figuren des Projekts mit dem Namen der Person, die sie spielt (festgelegte Besetzung).

```yaml
schema: 1
generated: 2026-12-06T01:23:45Z
sources:
- id: 26skhhvv
  name: Karte A
  path: /media/karten/A
recordings:
- id: reyoda26
  source: 26skhhvv
  role: main
  scene: {id: m4djbtj6, number: '12'}
  shot: {id: s12-3, number: '12.3'}
  take: 2
  tasks: [edit, grade]
  files:
  - path: /media/karten/A/DT1/Main/C0001.NEV
    part: original
    recorded_at: 2026-12-03T10:15:30+01:00
    duration_s: 12.5
    frame_rate: 25.0
    camera: {make: Acme, model: Z9, serial: '1234567'}
    colour_profile: N-Log
  - path: /media/karten/A/DT1/Main/C0001.MP4
    part: proxy
figures:
- id: elisabeth
  name: Elisabeth
  actor: Clara Voss
```
