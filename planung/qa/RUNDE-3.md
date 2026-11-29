# QA-Runde 3, Klappe, 28.11.2026, Stand 11b92d5

Drei Testpersonen (P1 Jana, Regie, 1440 × 900; P3 Katrin, Regieassistenz, 1280 × 800; P4 Ole,
Licht, 1440 × 900) haben 14 Aufgaben in der umgebauten Stellprobe gespielt (D-44 bis D-53). Jede
spielte in einer eigenen, abgeschotteten Sitzung mit dem Beispielprojekt. Verfahren: Skill
`qa-personas`, Aufgaben: [`../QA.md`](../QA.md), Entscheidung zur Runde: D-52.

## Kurz

Erreicht haben die Personas Lampen stellen und drucken, eine Größe ändern und nach dem Neuöffnen
wiederfinden, die Tabelle für die Produktion, einen geraden Weg und einen neuen Shot. Nicht
erreicht haben sie eine neue Figur, die Beschreibung eines Shots bei 1280 × 800 und die Lampen
als Tabelle. Am meisten stören, dass der Plan beim Auswählen springt (die Zeitleiste bekommt eine
Spur, der Plan zoomt und rutscht), dass bei 1280 × 800 die Shot-Details abgeschnitten sind und
dass ein neuer Shot einen anderen in der Zeitleiste verdeckt.

## Die wichtigsten Funde

1. Q3-01 Beim Auswählen springt der Plan (Zoom und Lage).
2. Q3-02 Bei 1280 × 800 zeigen Shot-Details nur drei Felder, die Beschreibung ist nicht erreichbar; die Tabelle ist abgeschnitten.
3. Q3-03 Die Reihenfolge der Shots steht an zwei Stellen, und beide zeigen Verschiedenes.
4. Q3-04 „Durch Kamera sehen“ wirkt im Grundriss nicht und sagt nicht, warum.
5. Q3-05 Die Lampenliste als Tabelle ist nicht auffindbar (Blatt in „Shotliste ODS/XLSX“).
6. Q3-06 Eine neue Figur ohne Dialog anzulegen ist nicht auffindbar.
7. Q3-07 „Neuer Shot“ legt den Shot schon beim Klick an; Esc lässt ihn stehen.
8. Q3-08 Die zwei Griffe der Lampe sehen gleich aus; Richtung und Legende sind nicht erklärt.
9. Q3-12 Ein neuer Shot verdeckt in der Zeitleiste den Shot, an dessen Stelle er entsteht.

## Aufgaben

| Aufgabe | Persona | Ausgang |
|---|---|---|
| A-01 Szene ansehen, Kamera A folgen | P1 | mit Umweg (Kamerablick nur in der 3D-Ansicht, Q3-04) |
| A-02 Figur rennt herein, Bogen, Pause, setzt sich | P1 | nicht gefunden (neue Figur, Q3-06) |
| A-03 Wärter geradeaus | P1 | erreicht |
| K-02 Mark versetzen, neuer Shot, Plan und Shotliste ausgeben | P1 | erreicht (Dateien nicht geöffnet) |
| F-01 frei | P1 | 3D-Ansicht und Kamerablick probiert |
| A-08 Drehreihenfolge, gleiche Kameraposition | P3 | mit Umweg (Setups gelesen; Tabelle abgeschnitten, Q3-02; zwei Stellen, Q3-03) |
| A-09 Shotliste für die Tabellenkalkulation | P3 | erreicht (ODS; Datei nicht geöffnet) |
| A-10 Größe und Beschreibung ändern, Neustart | P3 | Größe erreicht; Beschreibung nicht gefunden (Q3-02) |
| K-03 neuer Shot, überall gleich | P3 | mit Umweg (Kamera von Hand auf A; Beschreibung nicht änderbar, Q3-02) |
| A-11 zwei Lampen stellen | P4 | mit Umweg (Licht erst unter „Auflösen“ gefunden, Q3-09) |
| A-19 Kegel enger, auf den Tisch | P4 | mit Umweg (Griff öffnete den Kegel auf 178°, Q3-08) |
| A-12 Plan mit Lampenwerten drucken | P4 | erreicht |
| A-20 Lampen als Tabelle | P4 | nicht gefunden (Q3-05) |
| F-02 frei | P4 | Ansicht, Ebenen, Breakdown kurz angesehen |

## Funde

### Q3-01 Beim Auswählen springt der Plan
- **Art:** Fehler · **Stufe:** hoch
- **Wo:** P4, A-19; P1, A-03
- **Getan / Gesehen / Erwartet:** Eine Lampe angeklickt. Die Zeitleiste bekommt eine Spur für
  die Lampe, der Plan wird kleiner (Zoom 276 % → 262 %) und rutscht nach oben links; nach dem
  Schließen springt er zurück. Erwartet: Der Plan bleibt beim Auswählen stehen (Ole: „lass den
  Rest in Ruhe“).
- **Beleg:** P4 `shot-012`, `shot-013`; P1 `shot-025`
- **Nachgeprüft:** ja (1280 × 800: Zoom 235 % → 220 % beim Klick auf die Schreibtischlampe,
  zurück auf 235 % nach dem Schließen)
- **Einordnung:** Der Plan passt sich bei jeder Größenänderung neu ein; die neue Spur der
  Zeitleiste macht ihn niedriger.
- **Status:** behoben (#402)

### Q3-02 Bei 1280 × 800 sind Shot-Details und Tabelle abgeschnitten
- **Art:** vorhanden, aber nicht auffindbar · **Stufe:** hoch
- **Wo:** P3, A-08, A-10, K-03
- **Getan / Gesehen / Erwartet:** Shot gewählt. Das Formular zeigt Nummer, Kamera, Größe,
  Bewegung, Perspektive, Brennweite; darunter ist es abgeschnitten. Ziehen, Bild ab und Ende
  rollen nicht; einen Rollbalken sah Katrin nicht. Die Beschreibung (in Dialog, Formular und
  Tabelle „Inhalt“, im Menü „Lange Beschreibung“) blieb unerreichbar. Die Tabelle zeigt rechts nur ein „G“ einer weiteren
  Spalte und bei offenem Formular zwei bis drei Zeilen. Erwartet: ein Feld „Beschreibung“ ohne
  Verrenkung, eine vollständige Tabelle (LH-70, LH-71; Katrin: „Abgeschnittene Spalten“).
- **Beleg:** P3 `shot-008`, `shot-010`, `shot-016`, `shot-026`, `shot-037`
- **Nachgeprüft:** ja (Bild der Sitzung); das Formular liegt in einer Rollfläche, die nur mit dem
  Mausrad rollt, das die Testsitzung nicht hat
- **Einordnung:** Die Shot-Spalte endet über dem Bedienband des Plans (D-44); bei 800 px Höhe
  bleiben dem Formular rund 200 px. Zwei Namen für dasselbe Feld.
- **Status:** behoben (#402; Name „Beschreibung“: #400)

### Q3-03 Reihenfolge an zwei Stellen, verschieden angezeigt
- **Art:** Fehler · **Stufe:** mittel
- **Wo:** P3, A-08
- **Getan / Gesehen / Erwartet:** Im Shot-Bereich „Drehreihenfolge“ gewählt. Das Menü „Ansicht ›
  Reihenfolge der Shotliste“ zeigt weiter „Schnittfolge“ angehakt. Erwartet: eine Stelle, oder
  beide gleich.
- **Beleg:** P3 `shot-024`
- **Nachgeprüft:** ja
- **Status:** behoben (#400)

### Q3-04 „Durch Kamera sehen“ wirkt im Grundriss nicht
- **Art:** greift nicht ineinander · **Stufe:** mittel
- **Wo:** P1, A-01
- **Getan / Gesehen / Erwartet:** „Ansicht › Durch Kamera sehen“ im Grundriss zweimal geklickt:
  das Kästchen bleibt leer, nichts geschieht, kein Hinweis. In der 3D-Ansicht wirkt der Eintrag.
  Beim Abspielen im Grundriss sah Jana keinen mitlaufenden Kamerablick. Erwartet: Kamerablick
  oder ein Hinweis, warum nicht (LH-62).
- **Beleg:** P1 `shot-011` bis `shot-013`, `shot-040`
- **Nachgeprüft:** ja (Eintrag wirkt im Grundriss nicht, ist aber nicht ausgegraut)
- **Status:** behoben (#399)

### Q3-05 Lampenliste als Tabelle nicht auffindbar
- **Art:** vorhanden, aber nicht auffindbar · **Stufe:** mittel
- **Wo:** P4, A-20 (wie in Runde 2)
- **Getan / Gesehen / Erwartet:** Menü „Ausgeben“ durchgesehen: nur „Shotliste CSV/ODS/XLSX“
  und Berichte. Erwartet: eine Lampenliste (LH-85).
- **Beleg:** P4 Bericht, Aufgabe 4
- **Nachgeprüft:** ja (Menü); die Lampen stehen als Blatt „Lampen“ in „Shotliste ODS/XLSX“
- **Status:** behoben (#399)

### Q3-06 Neue Figur nicht auffindbar
- **Art:** vorhanden, aber nicht auffindbar · **Stufe:** mittel
- **Wo:** P1, A-02
- **Getan / Gesehen / Erwartet:** Figur-Werkzeug (Liste nur der zwei Figuren), Besetzung,
  Team, Breakdown durchsucht. Erwartet: ein sichtbarer Weg, eine Figur ohne Dialog anzulegen
  (LH-03).
- **Beleg:** P1 `shot-014` bis `shot-020`
- **Nachgeprüft:** im Code: Figuren entstehen in „Datei › Projekt › Figuren“ (wie Q2: Gruppe
  nur über Datei › Projekt)
- **Status:** behoben (#399)

### Q3-07 „Neuer Shot“ legt den Shot schon beim Klick an
- **Art:** unverständlich · **Stufe:** mittel
- **Wo:** P1, K-02; P3, K-03
- **Getan / Gesehen / Erwartet:** „Neuer Shot“ geklickt: hinter dem Dialog steht schon „Shot
  14.6“; Esc „lässt den Shot ohne Namen“, er bleibt also. P1 fand nach dem Speichern einen
  weiteren Shot 14.7. Auf der Kachel liegt der Kurzname über der Nummer und ist abgeschnitten.
  Erwartet: Der Shot entsteht erst mit OK; der Name ist lesbar.
- **Beleg:** P1 `shot-028`, `shot-029`, `shot-037`, `shot-038`; P3 `shot-033`, `shot-044`
- **Nachgeprüft:** ja
- **Status:** behoben (#400)

### Q3-08 Griffe und Werte der Lampe unklar
- **Art:** unverständlich · **Stufe:** mittel
- **Wo:** P4, A-19, A-12
- **Getan / Gesehen / Erwartet:** Ole zog den gelben Griff am Ende der Linie, um auf den Tisch
  zu zielen; der Kegel ging auf 178°. Es gibt zwei gleich aussehende gelbe Griffe, gleich weit
  von der Lampe: der auf der Mittellinie dreht, der am Rand des Kegels ändert die Breite. „Richtung“ in Grad ist nicht erklärt (0° = rechts). In der PDF-Legende ist die
  letzte Zahl (Abstrahlwinkel) unbenannt, die Richtung fehlt. Die Karte verdeckt den Kegel.
- **Beleg:** P4 `shot-019`, `shot-025`, `shot-027`, PDF `lampen.pdf`
- **Nachgeprüft:** ja (zwei gleiche Griffe; Ziehen am Griff der Mittellinie dreht die Lampe)
- **Status:** behoben (#401)

### Q3-09 Licht unter „Auflösen“
- **Art:** Reibung · **Stufe:** niedrig
- **Wo:** P4, A-11
- **Getan / Gesehen / Erwartet:** Ole suchte Lampen unter „Set bauen“ und „Inszenieren“, fand
  sie unter „Auflösen“. „Auflösen“ sagt einem Beleuchter nichts.
- **Beleg:** P4 `shot-004` bis `shot-009`
- **Nachgeprüft:** im Code (`PlanTools.qml`: Licht nur im Modus „Auflösen“)
- **Status:** behoben (#401)

### Q3-10 Pfad in der Meldung abgeschnitten
- **Art:** kosmetisch · **Stufe:** niedrig
- **Wo:** P1, P3, P4 bei jeder Ausgabe
- **Gesehen:** „PDF gespeichert: /home/arian…“; der Ort der Datei ist nicht lesbar.
- **Beleg:** P1 `shot-035`; P4 `shot-024`
- **Nachgeprüft:** ja
- **Status:** behoben (#399)

### Q3-11 „GRÖBE“
- **Art:** kosmetisch · **Stufe:** niedrig
- **Wo:** P3, A-10
- **Gesehen:** Die Beschriftung „Größe“ steht in Großbuchstaben als „GRÖBE“: das große ß sieht
  in der Schrift wie ein B aus.
- **Beleg:** P3 `shot-011`, `shot-016`
- **Nachgeprüft:** ja
- **Einordnung:** Beschriftung aus Kante (Großschreibung der Schrift)
- **Status:** behoben (#404)

### Q3-12 Ein neuer Shot verdeckt einen anderen in der Zeitleiste
- **Art:** Fehler · **Stufe:** hoch
- **Wo:** P3, K-03
- **Getan / Gesehen / Erwartet:** Neuen Shot 14.6 angelegt, gespeichert, neu geöffnet. Die
  Zeitleiste zeigt „14.1·A, 14.6·A, 14.3·A, 14.4·B, 14.5·A“; 14.2 fehlt dort, die Kacheln führen
  ihn weiter. Vorher: „14.1·A, 14.2·B, 14.3·A, 14.4·B, 14.5·A“. Erwartet: Jeder Shot bleibt in der
  Zeitleiste sichtbar (LH-61).
- **Beleg:** P3 `shot-007`, `shot-044`
- **Nachgeprüft:** ja (der neue Shot 14.6 bzw. 14.7 stand an der Stelle von 14.1)
- **Status:** behoben (#400)

## Nicht bestätigt

- Ole tippte „15“ in den Abstrahlwinkel, die Zahl landete in „Richtung“ (P4 `shot-015`,
  `shot-016`): Sein Klick (`actions.log` Zeile 40) lag in beiden Bildern im Feld „Richtung“; die
  Karte war nicht verrutscht.
- Das Beispielprojekt öffnet ohne Rückmeldung (etwa 2 s; P1 `shot-002` bis `shot-004`): nicht
  nachgespielt.
- Im Drehbuch kein Zeilenumbruch mit Enter; „Nicht gespeichert“ bleibt nach Strg+Z (P1
  `shot-022`, `shot-023`): nicht nachgespielt.
- Tippen nach einem Klick in den Beschreibungstext der Tabelle löste Werkzeug- und
  Modus-Kürzel aus (P3 `shot-034`, `shot-035`): nicht nachgespielt; der Text ist dort nicht
  bearbeitbar, Tasten gehen an den Plan.
- Das PDF „Plan“ enthält Shotliste und Kamerablicke, ohne Wahl (P4): nicht nachgeprüft.
- Die Projektliste zeigt „beispiel-de.klappe“ statt „Nachtwache“ (P3 `shot-041`): nicht nachgespielt.
- Das Schild an Kamera A nennt 14.1 · 14.6 · 14.3 · 14.5, die Tabelle führt 14.3 in einem eigenen
  Setup (P3 `shot-042`): kein Fehler; das Schild nennt die Shots der Kamera, das Setup die Lage.
- Der zweite Speichern-Dialog schlägt den zuletzt getippten Namen vor (P1 „plan.pdf“ für die
  XLSX-Datei; bei P4 entstand `lampen.pdflampen2.pdf`): nicht nachgespielt.
- „Ungültiger Wert für Figur: wa…“ nach Ende im Formular (P3 `shot-028`): nicht nachgespielt.
- „Setup“ ist nirgends erklärt (P3, A-08): nicht nachgeprüft.
- Der Dialog „Neuer Shot“ kommt erst nach über einer Sekunde (P3 `shot-029`, `shot-030`): nicht
  nachgespielt.
- Das Figur-Werkzeug bleibt nach der Rückkehr in den Plan aktiv (P1 `shot-024`): so gewollt, der
  Hinweis sagt es.

## Nicht getestet

Inhalt der ausgegebenen Dateien (außer P4s PDF), Seiten je Shot, Video, Berichte, Speichern über
Neustart außer A-10, Zeichnen, Messen, Set bauen, 3D-Ansicht im Einzelnen, die schmale Stufe
unter 1000 px.

## Vorfälle (Testumgebung)

- Der Dateidialog der Sitzung ist Qts eigener Ersatzdialog (kein Desktop-Portal): Enter im
  Namensfeld speichert nicht (nachgeprüft), P3 brauchte zwei Klicks auf „Speichern“. Auf einem
  Desktop zeigt Klappe dessen Dialog; ob es dort auch auftritt, ist offen.
- P4 versuchte `cd`, `ls` und `pdftotext`; die Rechte lehnten ab. Sonst blieb alles in den
  Sitzungen.
- Die Sitzung, die die Testpersonen startete, durfte die Berichte nicht schreiben; sie gab sie
  als Text aus, der Overseer legte sie unverändert ab.
