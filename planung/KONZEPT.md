# Konzept: Klappe

Film-Vorproduktionssuite. Stand: 2026-11-13. Entscheidungen: Abschnitt 7.
Anforderungen des ersten Moduls: [`stellprobe/LASTENHEFT.md`](stellprobe/LASTENHEFT.md).

## 1. Module

| Modul | Zweck | Oberfläche | Reihenfolge |
|---|---|---|---|
| Stellprobe | Floorplans, Blocking, Kameras, Licht, Shotliste | GUI | zuerst |
| Drehbuch | Drehbuch schreiben (Fountain), Lastenheft: [`drehbuch/LASTENHEFT.md`](drehbuch/LASTENHEFT.md) | **TUI**, später GUI | zweites |
| Storyboard | Bilder der Shots ansehen, ordnen, ausgeben | GUI | später |
| Breakdown | Elemente je Szene für die Departments erfassen und verfolgen | GUI | später |
| Besetzung/Team | Rollen besetzen, Personen, Departments | GUI | später |
| Drehplan | Szenen auf Drehtage verteilen (Stripboard), Versionen | GUI | später |
| Dispo | Tagesdisposition je Drehtag, als Druckvorlage | GUI | später |
| Unterwegs | App für Android und Plasma Mobile für Begehung und Drehtag: Sucher (Kamera, Objektiv und Bildrahmen des Shots, Storyboard-Bild im Sucher, Bild zurück ins Storyboard, Kamera im Floorplan setzen), Begehung (Fotos mit Objektiv, Richtung und Ort, Sonne, Messen, Raum, Checkliste, Lärm, Bericht, offline), Drehtag (Shotliste, Dispo, Drehbuch, Anschlussfotos, Zeit; die Klappe später), Licht (zuerst Greenscreen, E-25); liest und schreibt dasselbe Projekt. Auswahl auf der Seite „Klappe unterwegs“ (https://claude.ai/artifact/LmRpyJhGmfZBP6Qn2fqx7S, privat), Entscheidungen E-15 bis E-18 und E-25 bis E-28, Marktanalyse: [`unterwegs/MARKTANALYSE.md`](unterwegs/MARKTANALYSE.md). Nicht in der ersten Version (E-01). | Android, Plasma Mobile | später |

Alle Module arbeiten auf demselben Projekt und demselben Datenmodell
([`DATENMODELL.md`](DATENMODELL.md): wer welche Daten besitzt, Verweise, Ablage).

## 2. Vorbild: eigene Projekte

| Projekt | Stack | Übernommen wird |
|---|---|---|
| Kontra | Rust-Workspace, QML über cxx-qt, Kirigami, Kante, Flatpak, MIT | Stack, Schichten als Crates, Abhängigkeitsregel, `make check`, `planung/` |
| Mitori | C++, Qt 6, Kirigami, Android | Plattformschicht, Android-Erfahrung (falls Tablet Muss wird) |
| Plasmai | QML, App mit eigener TUI, Windows-Client | Ein Kern, mehrere Oberflächen; Windows-Paket |

## 3. Technische Basis (entschieden: Variante A)

### Variante A: Rust-Kern, Qt/QML-GUI, ratatui-TUI

| Bereich | Wahl | Lizenz | Begründung |
|---|---|---|---|
| Sprache | Rust (stable) | MIT/Apache-2.0 | Ein Kern für GUI, TUI und CLI; Erfahrung aus Kontra. |
| GUI | Qt 6, QML, Kirigami, Kante-QML | LGPL / Kante | Kante-Regel; läuft auf Linux, Windows, macOS. |
| Rust ↔ QML | cxx-qt | MIT/Apache-2.0 | Wie Kontra. |
| Plan-Zeichenfläche | eigenes `QQuickPaintedItem` bzw. Scene-Graph-Item, zeichnet die Darstellungsliste des Kerns | – | Flüssig bei NF-05; dieselbe Liste wie im Export. |
| TUI | ratatui + crossterm | MIT | Läuft in jedem Terminal, auch unter Windows. |
| Texteditor (TUI) | eigener Editor auf ropey | MIT | Fountain braucht eigenes Verhalten (Figurennamen, Szenenköpfe, Einrückung). |
| Drehbuchformat | Fountain, eigener Parser | MIT | Offener Klartext-Standard; Git-tauglich; von anderen Programmen lesbar. |
| PDF | eigener Schreiber (PDF 1.4, Vektor, Helvetica WinAnsi), keine Abhängigkeit | MIT | Headless, ohne Qt; Export auch über CLI. Der Plan braucht nur Pfade und Text; eine PDF-Bibliothek brächte viele Crates mit, und derselbe Code schreibt SVG und PDF. |
| SVG, CSV | eigene Ausgabe | MIT | klein |
| PNG | eigener Rasterer (`export/`: Flächenfüllung mit Kantenglättung, Liberation Sans als TrueType, PNG-Schreiber; liest PNG und JPEG für Hintergrundbilder) | MIT; Schrift SIL OFL | Die CLI soll PNG ohne Qt schreiben (LH-81); ein Rasterer aus Crates brächte viele Abhängigkeiten. Dieselbe Seite wie SVG und PDF, 150 dpi. |
| ODS, XLSX | eigene Ausgabe (`export/`: ZIP ohne Kompression, XML) | MIT | LH-85; eine Tabelle braucht keine Bibliothek. |
| Kamerablick und 3D-Ansicht | eigener Rasterer mit Tiefenpuffer (Baustein `raster/`), eine Szene für Plan, 3D und Kamerablick; Druck als sortierte Vektorflächen ([`stellprobe/3D-KONZEPT.md`](stellprobe/3D-KONZEPT.md)) | MIT | Qt Quick 3D ist nur unter GPLv3 frei; fertige Rust-Renderer sind eingefroren oder Teil einer Spiel-Engine; einige hundert Dreiecke brauchen keinen GPU-Stack. |
| Pakete | Flatpak zuerst, dann Windows, dann macOS | – | Wie Kontra. |

Abhängigkeitsregel wie Kontra: nur MIT, Apache-2.0, BSD, ISC, Zlib, Unlicense, CC0, Schriften
SIL OFL; Qt und KDE Frameworks dynamisch; `cargo-deny` prüft. Im Zweifel selbst bauen.

**Risiko:** cxx-qt auf Android ist wenig erprobt. Kommt später ein Tablet-Build, wird das zuerst geprüft; für „Unterwegs“ gehört der Build-Durchstich auf Android in den ersten Prototyp (E-15).

### Variante B: C++ und Qt 6 (wie Mitori), verworfen

GUI und Kern in C++, TUI mit FTXUI (MIT) oder eigenem Terminal-Code wie Plasmai.
Vorteil: Android erprobt, Qt-Items ohne Brücke. Nachteil: kein gemeinsamer Rust-Bestand mit
Kontra und lmix, weniger Sicherheit, TUI und Export hängen an Qt oder doppeltem Code.

### Verworfen

- Rust mit egui, iced oder Slint: Kante gibt es nur für QML.
- Electron/Web: kein natives Programm, schwer, widerspricht dem Ziel.

## 4. Schichten

Bausteine, Schichten und ihre Regeln stehen in [`../ARCHITECTURE.md`](../ARCHITECTURE.md),
nur dort.

## 5. Projektformat

Ein Projekt ist ein Ordner aus Textdateien, damit Git es versionieren und vergleichen kann (NF-03):

```
wartburg.klappe/
├── projekt.toml            Formatversion, Titel
├── figuren.toml            Figuren: Id, Name, Kürzel, Farbe
├── bibliothek.toml         eigene Objekte der Bibliothek (optional)
├── drehbuch.fountain       Drehbuch; Szenen tragen Nummern (#12#), Zuordnung DB-65
├── drehorte/
│   └── saengersaal.toml    Drehort mit Set: Maße, Wände, Objekte, Hintergrundbild
├── bilder/
│   └── saengersaal.png     Bilder für Hintergründe (PNG, JPEG), Dateien des Nutzers
└── szenen/
    └── m4djbtj6.json       Szene mit ihren Floorplans: Marks, Kameras, Licht, Shots, Verweise
                            (Id zufällig; Nummer und Kopf stehen in `szenen.toml`)
```

Genaue Beschreibung: [`../FORMAT.md`](../FORMAT.md). Hintergrundbilder (LH-13) sind da, als
PNG oder JPEG im Ordner `bilder/`; PDF und Video sind keine Hintergründe (LH-13). Die Objektbibliothek
(LH-11) ist Daten, keine feste Liste im Code; eigene Objekte (LH-12) stehen in `bibliothek.toml`.

- Feste Ids als Dateinamen; JSON eingerückt mit fester Schlüsselreihenfolge, damit Diffs
  lesbar bleiben.
- Ein JSON-Schema in `schema/` folgt später (wie Kontra).
- Zum Weitergeben: derselbe Ordner als Zip (`.klappe`-Datei).

## 6. Phase 0: Prototyp, bevor gebaut wird

1. cxx-qt + Kirigami + Kante: Zeichenfläche mit 300 Objekten, 50 Figuren, 10 Kameras,
   flüssiges Verschieben und Zoomen (NF-05).
2. Darstellungsliste → Bildschirm und PDF sehen gleich aus.
3. TUI-Editor: Fountain tippen mit automatischer Formatierung von Szenenkopf, Figur, Dialog.
4. Flatpak und Windows-Build in der CI.

## 7. Entscheidungen

Eigentümer, 2026-11-13:

| Nr | Frage | Entscheidung |
|---|---|---|
| E-01 | Tablet am Set | Nein; erste Version nur Desktop und Laptop (NF-07 bleibt Kann). |
| E-02 | Shot-Designer-Pläne übernehmen | Nein; bei Bedarf von Hand nachbauen. |
| E-03 | Kamerablick (LH-36) | Soll: nach den Muss-Anforderungen, vor 1.0. |
| E-04 | Weitergabe an Kamera, Licht, Ausstattung | PDF reicht. |
| E-05 | Lizenz | MIT; Abhängigkeitsregel wie Kontra. |
| E-06 | Technische Basis | Variante A: Rust-Kern, Qt/QML über cxx-qt, TUI mit ratatui. |
| E-07 | Plattformen | Linux (Flatpak), dann Windows, dann macOS. |
| E-08 | Drehbuchformat | Fountain. |
| E-09 | Umfang der TUI | Nur Drehbuch schreiben. |
| E-10 | Programme | GUI-App `klappe` mit Modulen, dazu `klappe-tui` und `klappe-cli`. Die CLI exportiert Pläne (`klappe-cli export --project … --scene … --out plan.png`, PDF, SVG, PNG); ihre Texte kommen wie die der App aus dem Katalog in `services/i18n`. |
| E-11 | Projektformat | Ordner aus Textdateien; zum Weitergeben als Zip (`.klappe`). |
| E-12 | Technik des Kamerablicks | Eigener Rasterer mit Tiefenpuffer (`raster/`), eine Szene für Plan, 3D und Kamerablick; abgelöst am 15.11.2026 die einfache Perspektivprojektion. Einzelheiten: [`stellprobe/3D-KONZEPT.md`](stellprobe/3D-KONZEPT.md). |
| E-13 | CI | Wie Kontra: Prüfungen und Flatpak auf dem GitHub-Mirror, Status an Gitea. |
| E-14 | Oberfläche | Entwurf B der Runde 2 („Drehbuch daneben“): Drehbuch links, Plan in der Mitte, Shot mit Vorschau und Daten rechts, Zeitleiste mit Ebenenschaltern unten. Seitenleisten und Zeitleiste ein- und ausklappbar; oben Kopfzeile und Werkzeugleiste wie Entwurf A. Entwürfe: https://claude.ai/artifact/9UDTh7hdqccSMz62NLZztN Abgelöst, wo sie sich unterscheiden, durch die Designrunde vom 14.11.2026: [DESIGN.md](DESIGN.md) D-01 bis D-10. |
| E-15 | Technik von „Unterwegs“ | Qt/QML mit Kante wie die Desktop-App, derselbe Rust-Kern. Die Kamera bekommt eine eigene Schicht je System (Android: Camera2 über JNI, weil Qt Multimedia die einzelnen Objektive nicht wählt; Plasma Mobile: libcamera); zuerst ein Prototyp auf zwei, drei Handys: Rust-Kern mit cxx-qt auf Android bauen und die Kameraschicht prüfen (Marktanalyse). Eigentümer, 26.11.2026. |
| E-16 | Abgleich von „Unterwegs“ | Zuerst WebDAV (z. B. Nextcloud), dazu Git und die `.klappe`-Datei als Notweg. Kein Cloud-Konto beim Hersteller. Eigentümer, 26.11.2026. |
| E-17 | Reihenfolge von „Unterwegs“ | Zuerst Sucher und Begehung, danach der Drehtag; die digitale Klappe mit Takes später. Eigentümer, 26.11.2026. Reihenfolge ersetzt durch E-25. |
| E-18 | Ziele von „Unterwegs“ | Android und Plasma Mobile; auf Plasma Mobile kann der Sucher eingeschränkt sein, soweit die Kamera des Geräts es nicht kann. Eigentümer, 26.11.2026. |
| E-19 | Daten der Companion im Projekt | Was Klappe Companion am Set erfasst, liegt im Projektordner unter `unterwegs/<modul>/<gerät>.yaml`, eine Datei je Gerät; gelesen wird die Vereinigung, je Wert gilt die spätere Änderung (`FORMAT.md`). Klappe ist ein Gerät mit eigener Datei und stellt darin Feldvorlage, Objektive und Filter für die Companion ein. Vorschlag: https://claude.ai/artifact/BedWBK97YfNWTsdkVgrzxm. Eigentümer, 04.12.2026. |
| E-20 | Plandaten nur in Klappe | Shots, Szenen und VFX-Checkliste schreibt nur Klappe; die Companion liest sie. „Erledigt“ aus den Set-Daten übernimmt Klappe selbst als Änderung. Ausnahme: ein Projekt für alle löschen (E-28). Eigentümer, 04.12.2026. |
| E-21 | Set-Daten in Klappe sofort gespeichert | Was Klappe in seine Datei unter `unterwegs/` schreibt (Vorlage, Objektive, Filter), ist sofort gespeichert und liegt außerhalb von Rückgängig, wie in der Companion. Eigentümer, 04.12.2026. |
| E-22 | Ein Crate für das Datenblatt | Das VFX-Datenblatt der Companion zieht als `crates/datenblatt` in dieses Repo; die Companion bindet es per Git ein, dazu `klappe-model` und `klappe-store`, um Projekte auf dem Handy zu lesen (nie zu schreiben). Das VFX-Datenblatt ist schon am Set im Einsatz und kein Teil der digitalen Klappe aus E-17; Sucher und Begehung folgen wie dort. Eigentümer, 04.12.2026. |
| E-23 | Abgleich und Zuordnung | Kein eigener Server; die Companion gleicht direkt über WebDAV ab (E-16), ohne Zwischenschritt über Dateien; Git und die `.klappe`-Datei aus E-16 bleiben Notwege am Desktop. Ein Take gehört zu einem Shot, gewählt aus dem Plan; fehlt der Shot im Plan (Unvorhergesehenes am Set), ist freier Text möglich. Eigentümer, 04.12.2026. |
| E-24 | Anbindung von Klecks | Klecks (Set-Scan zu 3D) schreibt seinen Stand je Shot-`id` (Scan, eingepasst, `.blend` fertig, Güte) nach `unterwegs/klecks/<gerät>.yaml` wie die Companion (E-19), ohne Pfade, nie in Klappes eigene Dateien und nie über WebDAV; Klappe zeigt diesen Stand am Shot. Die Daten des Sets holt Klecks über einen Befehl von `klappe-cli`, den es selbst aufruft; Klappe schreibt dafür keine abgeleiteten Dateien in den Projektordner. Das Dateiformat folgt `crates/datenblatt`; gebaut wird, wenn Klappe `unterwegs/` liest. Eigentümer, 04.12.2026. Entschieden am 05.12.2026 (https://claude.ai/artifact/YJ5U4BH7ukF2AyFgXtnofp): der Stand steht als drei Felder (Scan, eingepasst, Blend) auf der Shotkachel und als Spalte „Klecks“ samt Güte in der Shottabelle, ohne Daten von Klecks fehlen beide; `klappe-cli takes --project <Ordner>` gibt die Takes der Companion (Shot-id, Nummer, Take, Uhrzeit, Objektiv, Fokus, Splat, Farbraum) als YAML auf der Standardausgabe; gebaut nach Stufe 2 des Blickpunkts (D-64). |
| E-25 | Reihenfolge der nächsten Module | Ersetzt die Reihenfolge aus E-17: zuerst die gemeinsame Kameraschicht (E-15), darauf Greenscreen als erster Teil des Moduls „Licht“ (Gleichmäßigkeit als Falschfarbe, Wand gegen Vordergrund mit Graukarte, Abstand und Spill, Key-Vorschau mit Platte, Trackingmarker, Checkliste), dann der Sucher; Begehung und Drehtag danach, sonst bleibt es bei E-17 (auch wo E-22 auf die Reihenfolge verweist). Der Rest von Licht (Strom, Leuchten, Folien) kommt später. Eigentümer, 09. und 10.12.2026. |
| E-26 | Messungen von Licht | Licht hängt seine Messung an den Shot aus Klappe, so wie das VFX-Datenblatt seine Einstellung an den Shot hängt, und schreibt sie nach E-19 in seine eigene Datei unter `unterwegs/licht/`. Eigentümer, 10.12.2026. |
| E-27 | Projektkopf der Companion | Kennung und Name eines Projekts stecken in der Companion noch in den Daten des VFX-Datenblatts. Sie ziehen vor dem Modul „Licht“ in einem eigenen Schritt in die Hülle um; die Daten auf dem Telefon werden dabei umgestellt, mit Sicherung davor und nicht direkt vor einem Drehtag. Umgesetzt mit Schema 9 des Datenblatts: ein Blatt nennt kein Projekt mehr. Eigentümer, 10.12.2026, bestätigt 15.12.2026. |
| E-28 | Projekt umbenennen und löschen in der Companion | Ein Projekt hat überall denselben Namen: Umbenennen gilt für alle Telefone und für den Titel in Klappe, und ein neuer Titel in Klappe gilt auf den Telefonen. Klappe übernimmt einen Namen vom Telefon als eigene Änderung (E-20). Beim Löschen wählt die Person: **für alle**, dann verschwindet auch der Klappe-Ordner auf dem Server (Ausnahme von E-20), oder **nur auf diesem Telefon**, dann geht nur die lokale Kopie und die anderen Geräte behalten alles. Eigentümer, 10.12.2026. |
| E-29 | Gemeinsames Material von Licht und Sucher | LUTs, Rahmen, eigene Falschfarben-Vorlagen und eigene Ziele des Vektorskops eines Projekts liegen unter `unterwegs/material/<gerät>.yaml` (E-19; bis 15.12.2026 `unterwegs/licht/`, neutral benannt vor dem ersten Release), die Dateien der LUTs unter `unterwegs/material/medien/`. Jedes Handy und Klappe darf sie anlegen, ändern und löschen; je Wert gilt die spätere Änderung. Die Messungen bleiben vorerst auf dem Telefon (Eigentümer, 11.12.2026; E-26 gilt, sobald Licht Messungen an Shots hängt). Eigentümer, 14. und 15.12.2026. |
| E-30 | Modul „Sucher“ | Der Sucher ist ein eigenes Modul mit eigener Crate in Klappe (`crates/sucher`, eingebunden wie `crates/datenblatt`, E-22) und schreibt nach `unterwegs/sucher/<gerät>.yaml`. Er zeigt das Bild der Rückkamera mit Rahmen und LUT (E-29) und nutzt jedes Objektiv des Telefons. Die Brennweite bezieht sich auf ein wählbares Kameraformat (Super 35, Vollformat oder eigene Sensorgröße), das Format gilt je Projekt, die Brennweite je Bild. Ein gespeichertes Bild ist der Rahmenausschnitt so, wie der Sucher ihn zeigt (mit LUT), mit einer schmalen Leiste oben und unten im Bild: Brennweite, Format, Tageszeit, Ort und weitere Angaben, welche, stellt die Person ein. Ein Bild gehört zu einem Drehort aus Klappe (`drehorte/`), ein Bild ohne Drehort ist erlaubt, bis es einem zugeordnet wird. Eigentümer, 15.12.2026. |
