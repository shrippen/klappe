# Ausbau nach STARC und Fade In

Stand: 2026-12-06. Grundlage: zwei Untersuchungen (STARC am Quellcode, Fade In 5.0.15 an der
Installation, am Dateiformat `.fadein` und an der Hilfe), zusammengeführt zu 84 Punkten; der
Eigentümer hat je Punkt und für sechs offene Fragen entschieden (Seite „Klappe Todoliste“,
https://claude.ai/artifact/27e4jLVo6pWvCqgrLS1ycf; Entscheidung D-72 in `DESIGN.md`). Aus STARC (GPL)
werden nur Konzepte übernommen, kein Code; aus Fade In nichts außer Funktionsnamen und dem
Dateiformat für Import und Export.

Gebaut wird in drei Stufen nach Priorität, innerhalb einer Stufe in der Reihenfolge der
Abhängigkeiten. Jeder Punkt ist ein eigener PR (große Punkte mehrere); `STAND.md` führt, was fertig ist.

## Stufe 1 (Priorität hoch)

| Id | Punkt | Was du bekommst | Aufwand | braucht | Quelle |
|---|---|---|---|---|---|
| K-01 | ZIP-Dateien lesen | Grundlage dafür, dass Klappe Fade-In- und Word-Dateien aufmachen kann; nebenbei lässt sich eine weitergegebene .klappe-Datei öffnen. | M | – | FI-03 |
| K-02 | Fade-In-Datei öffnen | Bücher aus Fade In (Wartburg-Fassungen, Mitautor) kommen mit Notizen, Synopsen, Szenennummern, Figuren, Tags und Textmarkern herein statt nur als verlustreicher Fountain-Export. | L | K-01 | FI-01 |
| K-03 | PDF-Drehbuch einlesen | Ein Drehbuch, das nur als PDF vorliegt, wird ein bearbeitbares Buch mit Szenen, Figuren und Spielorten; unsichere Zeilen stehen im Importbericht. | L | – | ST-01, FI-06 |
| K-04 | Mit fremder Datei vergleichen | Die Fassung eines Mitautors (Fountain, FDX, Fade In) wird Szene für Szene mit dem eigenen Buch verglichen, einzelne Änderungen lassen sich übernehmen. | M | – | FI-05 |
| K-12 | Szenenauswahl, Sides und geänderte Seiten im Druckdialog | Im Fenster lässt sich nur eine Szenenliste („12, 14, 20-23“), ein Seitenbereich mit A-Seiten, die Sides einer Rolle oder nur die geänderten Seiten drucken, mit den echten Seitenzahlen; heute geht Sides und geänderte Seiten nur über die Kommandozeile. | M | – | ST-07, FI-47, FI-48 |
| K-22 | Rechtschreibprüfung | Rote Wellen unter Tippfehlern, Deutsch und Englisch, im Fenster und im Terminal; Figuren- und Ortsnamen gelten als richtig, „Wort ins Wörterbuch“ im Rechtsklickmenü. | L | K-24 | ST-19, FI-22 |
| K-23 | Formfehler finden (Formatprüfung) | Eine Liste der Stellen, die Fountain anders liest als gemeint oder die stören: Figur in Kleinschrift, Klammer ohne Figur, doppelte Leerzeilen, Leerzeichen am Rand, Szenenkopf ohne Tageszeit; Weiter/Zurück wie bei der Suche. | M | – | FI-14 |
| K-43 | Stränge und Stempel je Szene | Szenen tragen benannte Stränge mit Farbe (mehrere je Szene) und auf Wunsch einen Stempel („NEU“, „KÜRZEN“); Szenenliste, Karten und später der Drehplan zeigen sie. | M | – | ST-24 |
| K-50 | Stelle nicht als Revision zählen oder von Hand markieren | Ein korrigierter Tippfehler wird nicht zur Blauen Seite; man kann Änderungen ausnehmen und eine Stelle von Hand als geändert setzen. | M | – | FI-32 |
| K-51 | Anmerkungen am Text mit Antworten | Regie, Produktion oder Dramaturgie markieren eine Stelle und schreiben eine Anmerkung, andere antworten, „erledigt“ blendet sie aus; der Fountain-Text bleibt sauber. | M | – | ST-30 |
| K-60 | Rollenprofil der Figur | Je Figur Alter, Geschlecht, Rollengröße (Haupt-, Neben-, Kleindarsteller, Komparse), Ein-Satz- und lange Beschreibung und Foto: die Rollenbeschreibung fürs Casting. | M | – | ST-34 |
| K-66 | Anzahl und Hinweis je Element | In der Szene steht nicht nur „Weinglas“, sondern „Weinglas × 6, eins zerbricht“; Requisite, Kostüm und Aufnahmeleitung lesen Mengen direkt im Auszug. | M | – | ST-40 |
| K-74 | Produktionsvorgaben prüfen | Das Projekt hält Vorgaben fest (Länge 85–95 min, höchstens 12 Drehorte, höchstens 20 % Nacht außen, keine Szene über 4 Seiten); Klappe zeigt, welche erfüllt, knapp oder verfehlt sind, mit den verursachenden Szenen. | M | K-75 | ST-45 |

## Stufe 2 (Priorität mittel)

| Id | Punkt | Was du bekommst | Aufwand | braucht | Quelle |
|---|---|---|---|---|---|
| K-05 | Schnellformat und Elemente im Bereich umwandeln | Nach einem unsicheren Import oder eingefügtem Rohtext setzt eine Taste das Element der Zeile und springt zur nächsten unsicheren; im Bereich lassen sich alle Elemente einer Art auf einmal umwandeln. | S | – | ST-05, FI-21 |
| K-06 | Word- und RTF-Drehbuch einlesen | Bücher aus Word, LibreOffice oder Google Docs kommen ohne Abtippen herein. | M | K-01, K-03 | ST-02, FI-08 |
| K-07 | In Fade-In-Datei speichern | Das Buch geht mit Notizen, Synopsen und Nummern an Fade-In-Nutzer zurück, ohne dass sie Fountain importieren müssen. | M | K-02 | FI-02 |
| K-08 | FDX: Szenentitel, Farbe und Kurzinhalt | Aus Final Draft kommen Szenen-Zusammenfassungen und Farben mit, und Klappes Synopsen gehen beim FDX-Export nicht mehr verloren. | S | K-43 | ST-04 |
| K-13 | Drehbuch als Word-Datei ausgeben | Redaktion und Sender, die Word verlangen, bekommen ein sauber formatiertes, in Word bearbeitbares Dokument (auf Wunsch mit Notizen als Word-Kommentaren). | M | – | ST-03, FI-07 |
| K-14 | PDF mit Lesezeichen und Dokumentangaben | Im PDF-Betrachter springt man über Lesezeichen zu jeder Szene (Tablet am Set); Titel, Autor und Fassung stehen in den Dokumentangaben. | S | – | FI-49 |
| K-15 | Figuren im PDF hervorheben | Eine Schauspielerin bekommt das Buch oder ihre Sides mit ihren Repliken farbig hinterlegt. | S | K-12 | ST-08, FI-50 |
| K-16 | Wasserzeichen je Empfänger | Jedes PDF trägt den Namen des Empfängers schräg über jeder Seite, auf Wunsch ein PDF je Person einer Liste in einem Schritt. | M | – | ST-09, FI-51 |
| K-17 | Notizen und Markierungen mitdrucken | Eine Arbeitsfassung für Regie oder Redaktion zeigt Notizen (später Anmerkungen) am Rand und Textmarker; die saubere Fassung bleibt ohne. | S | – | ST-11, FI-54 |
| K-18 | Treatment und Szenenfolge als PDF | Szenenfolge (Nummer, Kopf, Synopse, Länge) oder Treatment als PDF für Förderanträge und Redaktion. | S | – | ST-13 |
| K-19 | Rollenprofile und Motivliste ausgeben | Ein PDF je Figur (Foto, Rolle, Alter, Beschreibung, Szenen) für Casting-Agenturen und eine Motivliste mit Fotos für Location-Scouts, auch als ODS/XLSX. | M | K-60, K-61 | ST-38 |
| K-24 | Eigene Wortlisten und Übergänge vorschlagen | Eigene Tageszeiten („DÄMMERUNG“), Präfixe, Erweiterungen, Übergänge und Spieltage werden vorgeschlagen; auf einer Übergangszeile kommen „SCHNITT AUF:“, „ABBLENDE.“ usw. | M | – | ST-16, ST-17, FI-16 |
| K-25 | Autokorrektur beim Tippen | Typografische Anführungszeichen nach Projektsprache („…“ deutsch), `...` wird `…`, `--` wird Gedankenstrich, „DIe“ wird „Die“, keine doppelten Leerzeichen; je Regel abschaltbar. | M | – | ST-18, FI-18 |
| K-26 | „(“ am Redeanfang macht eine Klammer | Wer am Anfang einer Rede „(“ tippt, ist sofort in der Klammer, ohne Tab-Umweg. | S | – | ST-14 |
| K-27 | Textmarker | Stellen farbig hinterlegen („noch zu tun“) und von Markierung zu Markierung springen; nie im Druck. Fade-In-Textmarker kommen beim Import mit. | M | – | FI-17 |
| K-28 | Alternativen je Zeile | Mehrere Fassungen einer Replik oder Handlungszeile behalten, durchschalten, eine gilt; für Proben alle gedruckt. | L | – | FI-12 |
| K-29 | Dialog einer Figur bearbeiten | Alle Repliken einer Figur untereinander, dort änderbar, um ihre Stimme gleichmäßig zu machen; Klick springt ins Buch. | M | – | FI-15 |
| K-30 | Spielort im ganzen Buch umbenennen | Aus „SÄNGERSAAL“ wird in allen Szenenköpfen mit einem Schritt „FESTSAAL“; heute bleibt das Buch beim alten Namen. | M | – | ST-21 |
| K-31 | Tischlesung im Drehbuch | Das Buch ab dem Cursor vorlesen, mit Stimme je Figur, Erzählerstimme für die Handlung und Tempo; die gelesene Zeile ist hervorgehoben. | M | K-62 | FI-55 |
| K-38 | Freie Kopf- und Fußzeile mit Platzhaltern | „VERTRAULICH“, Produktionsname, Fassung, Seite von Seiten, Datum oder aktuelle Szene auf jeder Seite, links, Mitte oder rechts; auf der ersten Seite wahlweise aus. | M | – | ST-10, FI-25 |
| K-39 | Schema und Format der Szenennummern | Produktionen wählen 12A, 12AA, 12A1 oder A12, lassen I und O aus, drucken die Nummer links, rechts oder beidseits und als „12.“ oder mit Präfix. | M | – | ST-54, FI-26 |
| K-40 | FORTSETZUNG bei Szenen über den Seitenumbruch | Läuft eine Szene über die Seite, steht unten „(FORTS.)“ und oben „FORTSETZUNG:“, auf Wunsch mit Szenennummer; Klappe setzt heute nur bei Dialog (WEITER). | M | – | FI-27 |
| K-44 | Karteikarten-Ansicht | Raster der Szenen mit Nummer, Kopf, Synopse, Strangfarbe und Länge; Ziehen verschiebt die Szene im Buch; Kartengröße einstellbar, Karten sperrbar. | L | K-43 | ST-25 |
| K-45 | Lesezeichen mit Farbe und Liste | Lesezeichen im Text mit Namen und Farbe, gesammelt in einer Liste mit den Notizen. | S | – | ST-28 |
| K-46 | Treatment-Ansicht | Eine Ansicht nur mit Abschnitten, Szenenköpfen und Synopsen, bearbeitbar; neue Köpfe dort sind neue Szenen im Buch. | M | – | ST-23 |
| K-47 | Rollbalken als Übersicht | Neben dem Text ein schmaler Streifen mit Strangfarben, Lesezeichen, Anmerkungen und Revisionsmarken; am Griff stehen Minute und Szene der sichtbaren Stelle. | M | K-43 | ST-26 |
| K-52 | Seiten in ihrer Revisionsfarbe drucken | Jede Seite trägt die Farbe ihrer höchsten Revision (oder der Text); man sieht sofort, welche Seiten auf blaues oder rosa Papier gehören. | M | – | FI-31 |
| K-53 | Revisionsbericht | Ein Begleitblatt zu den neuen Seiten: welche Szenen und Seiten in welcher Farbe geändert sind, als PDF und CSV. | S | – | FI-33 |
| K-54 | Vergleich im Fließtext | Neben dem zweispaltigen Vergleich eine Lesesicht im gewohnten Text: Gestrichenes durchgestrichen, Neues unterstrichen auf Tönung. | M | – | ST-32 |
| K-55 | Frühere Stände mit Uhrzeit | Beim Speichern entsteht eine Kopie mit Zeitstempel (die letzten n, dazu eine je Tag); eine Liste zeigt sie, zum Lesen, Vergleichen oder Wiederherstellen, auch ohne Git-Kenntnis. | M | – | ST-33, FI-56 |
| K-56 | Stände je Szene | Einen Stand einer Szene sichern, benennen, später vergleichen oder zurückholen, ohne eine ganze Fassung zu sperren. | M | – | FI-13 |
| K-61 | Drehort-Steckbrief | Je Drehort Studio oder Motiv, Adresse, Beschreibung, Fotos und Ansprechpartner für Motivsuche und Dispo. | M | – | ST-36 |
| K-62 | Geschlechterverteilung und Bechdel-Zählung | Anteil der Figuren, Szenen, Repliken und Wörter nach Geschlecht und die Zahl der Szenen mit zwei Frauen ohne Mann (und umgekehrt); Förderer fragen danach. | S | K-60 | ST-49, FI-36 |
| K-67 | Eigene und weitere Breakdown-Kategorien | Projekte ergänzen Kategorien wie Grün, Sicherheit, Sonderausrüstung, Tiertrainer, Zusatzpersonal oder mechanische Effekte mit Farbe; heute gibt es 15 feste. | M | – | ST-41, FI-39 |
| K-68 | Stumme Figuren aus dem Text vorschlagen | Nennt eine Handlungszeile „ANNA kommt herein“, schlägt das Szenenblatt ANNA als Figur ohne Dialog vor. | S | – | ST-42 |
| K-69 | Element überall markieren | Ein Element („Laterne“) in einem Schritt in allen Szenen markieren, in denen das Wort steht, mit Vorschau „in 7 Szenen“. | M | – | FI-40 |
| K-70 | Bericht „Element zu Szenen“ | Je Kategorie die Elemente mit den Szenen und Seiten, in denen sie vorkommen: die Liste für Requisite oder Kostüm. | S | – | FI-41 |
| K-71 | Shot-Zeilen im Buch als Shot-Vorschläge | Schreibt das Buch „GROSS AUF ANNA“ oder „TOTALE – DER HOF“, bietet die Stellprobe dafür einen Shot an, mit Verknüpfung zur Zeile, statt ihn abzutippen. | M | – | ST-43, FI-46 |
| K-75 | Dauer nach Wahl schätzen | Neben „eine Seite, eine Minute“ wahlweise nach Zeichen, Wörtern oder eigenen Regeln je Element; dialoglastige Bücher und Kurzfilme werden genauer. | M | – | ST-44 |
| K-76 | Diagramm: Figuren über die Laufzeit | Ein Bild zeigt je Figur, in welchen Szenen sie vorkommt (mit und ohne Rede); lange Pausen und Drehtage, die eine Figur bindet, werden sichtbar. | M | – | ST-46 |
| K-77 | Statistik und Besetzungsbericht ergänzen | Erster Auftritt je Figur, Szenen ohne Dialog und Repliken je Szene, Anteil Handlung zu Dialog, längste, kürzeste und mittlere Szene, Wörter und Zeichen, häufigste Wörter, Flüche zählen (Hilfe für die Altersfreigabe). | M | – | ST-48, FI-37, FI-38 |
| K-82 | Logline, Synopse und Exposé | Projektfelder für Logline (mit Wortzählung), Tagline und Synopse und ein Exposé-PDF aus Titelseite, Logline, Synopse und Figurenliste für Förderanträge. | M | K-60 | ST-51 |
| K-83 | Recherche-Mappe | Bilder und kurze Notizen je Szene, Figur oder Drehort (Moodboard, Referenzen für Look, Licht, Kostüm) im Projekt. | M | – | ST-52 |

## Stufe 3 (Priorität niedrig)

| Id | Punkt | Was du bekommst | Aufwand | braucht | Quelle |
|---|---|---|---|---|---|
| K-09 | Open-Screenplay-XML lesen und schreiben | Dateien anderer Programme im offenen Drehbuch-XML lassen sich öffnen und erzeugen. | S | K-02, K-07 | FI-04 |
| K-11 | Celtx-, Trelby- und KIT-Scenarist-Dateien einlesen | Umstieg aus alten freien Schreibprogrammen. | M | K-01 | ST-06 |
| K-20 | Repliknummern | Jede Replik bekommt eine laufende, auf Wunsch gesperrte Nummer am Rand (Synchron, Nachsynchron, Proben); auch im Bericht „Dialog“ und in den Sides. | M | – | ST-12, FI-28 |
| K-21 | Karteikarten drucken | Szenenkarten auf 3x5-Zoll-Karten oder halben Blättern für die Pinnwand. | S | K-44 | FI-53 |
| K-32 | Rede mit Enter teilen | Enter mitten in einer Rede trennt sie; der zweite Teil bekommt die Figurenzeile derselben Figur. | S | – | ST-15 |
| K-33 | Tab und Enter einstellbar | Umsteiger von Final Draft, Celtx oder STARC stellen die gewohnten Sprünge ein. | M | – | ST-20 |
| K-35 | Nachschlagen im Netz | Das gewählte Wort in Duden, OpenThesaurus oder einer eigenen Adresse öffnen. | S | – | FI-23 |
| K-36 | Bilder an einer Stelle des Buchs | Ein Storyboard-Bild oder eine Grafik neben eine Zeile setzen und auf Wunsch mitdrucken. | M | – | FI-19 |
| K-37 | Zweispaltiges Skript (Bild \| Ton) | Für Interviews, Statements, Werbung und Doku ein Skript in zwei Spalten statt Drehbuchform. | L | – | FI-24 |
| K-41 | Zeilenlänge feinabgleichen | Ein einzelnes Wort fällt nicht allein in eine neue Zeile; das spart Zeilen und Seiten. | M | – | FI-20 |
| K-42 | Serie mit mehreren Folgen und Nummern je Folge | Ein Projekt mit mehreren Folgen: jede Folge beginnt bei Szene 1, Akte beginnen auf neuem Blatt, Statistik und Prüfung je Folge und gesamt. | L | K-39, K-43 | ST-53, FI-29 |
| K-48 | Gehe zu Minute | „Gehe zu“ nimmt auch eine Zeit („42 min“) und springt zur Szene, die dort läuft. | S | D-43 | ST-27 |
| K-49 | Erzählzeit je Szene und Zeitleiste der Handlung | Je Szene Datum und Uhrzeit der Handlung; eine Ansicht ordnet die Szenen nach Erzählzeit statt nach Buchfolge (Rückblenden, Continuity). | M | – | ST-29 |
| K-57 | Änderungsvorschläge annehmen oder verwerfen | Jemand schlägt eine Änderung vor (streichen, einfügen), die Autorin nimmt sie mit einem Klick an oder verwirft sie. | L | K-51 | ST-31 |
| K-58 | Randmarke je Revisionsfarbe | Je Farbe eine eigene Marke (`*`, `**`, `+`), damit man Schwarzweiß-Kopien auseinanderhält. | S | – | FI-34 |
| K-59 | Wer hat geändert | Im Vergleich steht zu jeder Änderung das Kürzel des Autors, wenn das Projekt ein Git-Repo ist. | M | – | FI-35 |
| K-63 | Beziehungen der Figuren | Wer steht zu wem wie, als Liste und als Bild. | M | K-60 | ST-35 |
| K-64 | Wege zwischen Drehorten | Entfernung und Fahrzeit zwischen Drehorten; der Drehplan warnt bei Motivwechseln mit langer Fahrt am selben Tag. | M | K-61 | ST-37 |
| K-65 | Spielorte gruppieren | „BURG“ fasst „BURG – SÄNGERSAAL“ und „BURG – HOF“ zusammen; Berichte zeigen Summen je Gruppe. | S | – | ST-39 |
| K-72 | Grundliste von Elementen aus einem anderen Projekt | Eine bewährte Element- und Lookliste (Requisiten-Grundstock) ins neue Projekt holen. | M | – | FI-42 |
| K-78 | Szenenlänge als Zeit | In der Szenenliste wahlweise Minuten:Sekunden statt Achtel, hilft beim Kürzen auf eine Sendelänge. | S | – | FI-30 |
| K-79 | Diagramm: Aufbau des Buchs | Über die Laufzeit Länge jeder Szene, Anteil Handlung und Rede, Zahl der Figuren und Repliken: zeigt Rhythmus und Durchhänger. | M | K-76 | ST-47 |
| K-80 | Notizen- und Synopsenbericht | Alle Notizen und Synopsen mit Szene und Seite als Liste zum Abarbeiten. | S | K-45 | FI-43 |
| K-81 | Textbericht | Alle Stellen eines Worts, auf Elementarten begrenzt (alle „NACHT“ in Szenenköpfen), mit Szene und Seite. | S | – | FI-44 |
| K-84 | Schreibziel und Sitzung | Tagesziel („3 Seiten“), Sprint von 25 Minuten und Zähler für Wörter und neue Seiten der Sitzung in der Statusleiste. | S | D-43 | ST-50, FI-57 |

## Später

- K-10 Text für den Avid-Schnitt

## Nicht gebaut

- K-34 Vorschläge zeigen die Rolle der Figur (Eigentümer: nein)
- K-73 Breakdown-Markierungen im Drehbuch-Modul zeigen (Entscheidung: D-23 bleibt)
- Open-Scheduling-Export für fremde Planungsprogramme: Klappe baut einen eigenen Drehplan; Austausch erst bei echtem Bedarf.
- Lesefassung als E-Book (EPUB): Ein PDF mit Lesezeichen (K-14) leistet fast dasselbe.
- PDF mit Passwort: Ohne fremde Bibliothek aufwendig, Schutz wirkt schwach; Wasserzeichen je Empfänger ist der bessere Weg.
- Projektdatei als Datenbank, Rückgängig als gespeicherte Patch-Kette: Widerspricht Text und Git; frühere Stände über K-55.
- Echtzeit-Zusammenarbeit, Konto, Cloud (Fade In Access): Klappe ist offline, Zusammenarbeit über Git (DN-03).
- KI-Funktionen im Programm (umformulieren, übersetzen, Synopse erzeugen): Ein Assistent kann das über die MCP-Schnittstelle (D-65); keine Cloud-Bindung.
- Roman, Bühnenstück, Hörspiel, Comic, freie Texte, Präsentation als Vorlagen: Außerhalb des Zwecks: Klappe ist Vorproduktion für Film (Lastenheft, Abgrenzung).
- Mindmap, Welten, Weltkarte: Schreibwerkzeuge ohne Nutzen für die Vorproduktion.
- Figuren der Szene als Textzeile unter dem Szenenkopf: Verschmutzt Fountain; Klappe führt das im Szenenblatt.
- Rund 60 Fragebogenfelder je Figur: Zu viel; das Rollenprofil nimmt nur, was Casting und Dispo brauchen.
- Schrift, Größe, Farbe und Ausrichtung je Absatz, Lineal, frei formbare Elementstile: Bricht Fountain und das Industrieformat; Klappe hat feste Elemente und eine Schriftwahl (D-40).
- Frei gestaltete Titelseite mit eigener Vorlage: Fountain-Titelseite mit festen Feldern genügt (D-30).
- Regionale Vorlagen (RU, AR, HE, Tamil, Telugu), Schreibrichtung rechts nach links: Kein Bedarf in Sicht; A4, Letter und D-40 reichen.
- Papierkorb für Dokumente: Gestrichene Szenen bleiben als „nicht im Buch“ mit Plänen, der Rest steht in Git und in K-55.
- Schreibmaschinengeräusch: Kein Nutzen.
- Rückgängig über das Schließen hinaus: Teuer in Klappes Schichtung; frühere Stände (K-55) decken den Bedarf.
- Revisionsmodus beim Tippen: Klappe vergleicht mit der gesperrten Fassung (F-03); K-50 deckt den Rest.
- Seiten einzeln sperren und entsperren: Führt laut Nutzern zu unerwarteten Nummern; Klappe sperrt je Fassung (DB-40).
- Ordner im Navigator durch Hineinziehen: Abschnitte `#` leisten dasselbe und bleiben im Text.
- Kopierschutz im PDF: Wirkt nicht zuverlässig und stört Bildschirmleser; Wasserzeichen ist der bessere Weg.
- Erweiterungen, die Text an fremde Webseiten schicken: Datenschutz; höchstens das Nachschlagen im Netz mit ausdrücklicher Zustimmung.
- Registrierung, Update-Abfrage, Startbildschirm von Fade In: Klappe braucht nichts davon.
- Inhalte aus Fade In oder STARC (Vorlagen, Listen, Texte, Bilder, Code): Clean-Room-Regel (Lastenheft Anhang A); STARC steht unter GPL, nur Verhalten in eigenen Worten.

# Teil 2: Drehplan, Dispo und Breakdown nach yamdu und Fuzzlecheck

Stand: 2026-12-06. Grundlage: yamdu (Konto des Eigentümers, nur gelesen, keine echten Daten im
Bericht) und Fuzzlecheck (Herstellerseiten und Handbuch 3.4), zusammengeführt zu 62 Punkten N-01 bis
N-62 und mit Teil 1 abgeglichen; der Eigentümer hat je Punkt und für sieben Fragen entschieden
(Seite „Klappe Drehplan-Todoliste“, https://claude.ai/artifact/9iLwZtLpbu9ixMyfxkAs6x; Entscheidung
D-74 in `DESIGN.md`). N-01 Drehplan und N-29 Dispo sind die Grundmodule (`DATENMODELL.md` Schritt 4
und 5); die meisten anderen Punkte bauen darauf. Aus beiden Programmen wird nur Verhalten übernommen,
kein Code, kein Text, kein Dateiformat (`.fuz` bleibt geschlossen).

## Teil 2, Stufe 1 (Priorität hoch)

| Id | Punkt | Was du bekommst | Aufwand | braucht | Quelle |
|---|---|---|---|---|---|
| N-01 | Drehplan: Grundmodul (Stripboard, Versionen, Drehtage) | Die Szenen des Buchs werden als farbige Streifen auf Drehtage verteilt: mehrere Versionen des Plans (eine aktiv), Liste der noch nicht verplanten Szenen, Streifen für Umzug und Pause, Summen je Tag (Seiten, Vorstopp, Drehzeit), Farbe nach innen oder außen und Tag oder Nacht, ein Unit-Feld am Drehtag. Alle Punkte dieses Bereichs und von Day out of Days und Dispo bauen darauf auf; in AUSBAU.md steht das Modul nicht. | L | D-22, D-26 | – |
| N-02 | Freie Zeilen im Plan: Wechsel, Pause, Umbau, Banner, drehfrei | Zwischen den Szenen eigene Zeilen mit Dauer: Motivwechsel (mit Notiz „mit Transporter“), Mittagspause, Umbau, Kostümwechsel, freie Banner („Nachtdreh ab hier“), dazu Tage als drehfrei oder Reisetag. Die Dauer zählt in die Zeiten, wahlweise steht die Zeile nicht im Druck; häufige Zeilen werden als Vorlage gespeichert. Alles erscheint auch in der Dispo. | S | N-01 | YA-11, FC-13 |
| N-03 | Streifen sortieren, Buchfolge zeigen, Rohplan nach Regeln | Ungeplante Szenen nach Drehort, Spielort, innen oder außen und Tag oder Nacht ordnen, auch nach mehreren Regeln nacheinander („Drehort, dann innen oder außen, dann Besetzung“); daraus entsteht auf Knopfdruck eine neue Version als Rohplan. Ein Umschalter zeigt die Szenen in Buchfolge, ohne den Plan zu ändern, und ein Filter nur die Szenen einer Figur oder eines Drehorts. | M | N-01, D-21 | YA-13, FC-10 |
| N-04 | Buchänderung im Drehplan melden | Kommt eine neue Fassung des Buchs, zeigt der Drehplan: neue Szenen landen unter „nicht disponiert“ mit Marke „neu“, Szenen mit geänderter Länge oder Figuren tragen eine Marke („+2/8“, „neu: ANNA“), gestrichene Szenen stehen durchgestrichen am alten Tag, bis jemand sie entfernt. Der Plan hängt direkt am Buch; ohne Meldung gehen Änderungen am Plan vorbei. | M | N-01 | FC-23 |
| N-05 | Automatische Tagesumbrüche | Klappe teilt die Streifen auf Drehtage, wahlweise nach Zahl der Szenen je Tag, nach geplanter Drehdauer (zum Beispiel 10 Stunden) oder nach Vorstopp (zum Beispiel 4 Minuten Film je Tag); drehfreie Tage und Feiertage werden übersprungen. Danach wird von Hand verschoben. Spart beim ersten Entwurf eines Plans die meiste Arbeit. | M | N-01, N-16, N-17 | YA-12 |
| N-16 | Drehtag in Uhrzeiten | Jeder Tag hat eine Beginnzeit, jede Szene eine Drehdauer in 5-Minuten-Schritten; daraus rechnet Klappe Beginn und Ende jedes Streifens und das Drehende, samt Pausen und Wechseln. Verschiebst du eine Szene, rücken die Zeiten nach. Wahlweise beginnt der Tag bei Sonnenauf- oder Sonnenuntergang, je nach erster Szene. Grundlage für Prüfungen und die Zeiten in der Dispo. | M | N-01, D-22 | YA-10, FC-02 |
| N-17 | Arbeitskalender und Feiertage | Arbeitstage der Woche, Feiertage (Land und Bundesland wählbar) und freie Tage des Projekts an einer Stelle; Drehplan, automatische Umbrüche und Day out of Days halten sich daran, ein Drehtag auf einem Feiertag ist markiert. Ohne ihn zählt jeder Tag gleich. | M | N-01 | YA-16, FC-06 |
| N-23 | Ausdrucke aus dem Drehplan in mehreren Layouts | Der Drehplan geht als Papier an alle Departments: nach Drehtag, Drehort oder Unit, ausführlich (drei Spalten mit Besetzung und Elementen), als Überblick oder Einzeiler quer, als Drehfolge (eine Zeile je Szene), senkrecht als Gitter Figuren mal Tage, als Packliste „Elemente pro Drehtag“, als Vorstoppliste und als Übersicht der Drehzeiten und Sperrzeiten; jeder Tag endet mit einer Summenzeile; außerdem alle Drehbuchauszüge in Drehfolge als ein PDF. PDF, CSV, ODS, XLSX. | M | N-01, N-16, K-70 | YA-20, FC-15 |
| N-24 | Day out of Days mit den üblichen Zeichen | Je Rolle, Drehort und Element die Drehtage mit SW (Start Work), W (Work), WF (Work Finish), SWF und H für Halten (bezahlter Tag ohne Dreh zwischen zwei Drehtagen), dazu erster und letzter Tag, Arbeitstage, Haltetage und gesamt; Ausgabe als PDF, CSV, ODS, XLSX. Besetzung und Gagen hängen daran. DATENMODELL 7.4 plant ihn, AUSBAU.md baut ihn nicht. | M | N-01, N-17 | YA-24 |
| N-25 | Komparsen je Drehtag | Eine Tabelle der Komparsengruppen je Drehtag (und Unit) mit Kopfzahl, die Summe steht am Tagteiler; als PDF, ODS und XLSX für die Komparsenagentur. Die Daten liegen schon vor. | S | N-01 | FC-14 |
| N-29 | Dispo: Grundmodul (Tagesdisposition je Drehtag) | Je Drehtag eine Tagesdisposition als Druckvorlage: Tageszeiten, Ort mit Adresse, Parken, Krankenhaus, Szenen mit Besetzung und Elementen, Tabelle je Darsteller, Fahrzeuge, Vorschau auf den nächsten Tag, Kontakte, Catering, Status. Alle weiteren Dispo-Punkte bauen darauf auf; in AUSBAU.md steht das Modul nicht. | L | N-01, D-26, K-61 | – |
| N-30 | Dispo aus dem Drehtag mit Abgleich | Eine Dispo entsteht aus einem Drehtag mit Szenen, Zeiten, Besetzung und Orten. Ändert sich danach der Drehplan, zeigt Klappe beim Öffnen, was sich geändert hat („Szene 12 neu, Szene 9 eine Stunde später“), und übernimmt es auf Wunsch, ohne deine Notizen, Abholzeiten und Texte zu verlieren. Ohne Abgleich veraltet die Dispo nach jeder Planänderung. | M | N-29, N-16, N-04 | YA-26 |
| N-31 | Sonnenzeiten und Kopf der Dispo | Am Tagteiler und oben auf der Dispo stehen Sonnenaufgang, Sonnenuntergang und Dämmerung für den Drehort des Tages, dazu Drehort mit Adresse, Parken, nächstes Krankenhaus mit Telefon, Logo, „4. Drehtag“, Beginn groß, Wetter als Feld zum Eintragen und ein kleiner Zeitplan (Maske, Drehbeginn, Essen, Drehschluss). Liegt eine Szene „außen Tag“ nach der errechneten Zeit im Dunkeln, warnt Klappe, ebenso bei „außen Nacht“ im Hellen. Pflichtangaben jeder Dispo; die Sonnenrechnung gibt es schon. | M | N-29, N-16, N-60, K-61 | FC-03, YA-27 |
| N-32 | Zeiten je Darsteller mit Vorlauf der Departments | Du stellst einmal ein: „Maske 90 min vor Drehbeginn, Kostüm 45, Licht 60“. Klappe füllt daraus die Tabelle je Darsteller (Nummer, Rolle, Name, Day-out-of-Days-Zeichen, Abholung, Ankunft, Maske, Kostüm, Probe, drehfertig, Info) rückwärts vom ersten Auftritt und die Zeiten je Department; du änderst sie. Liegt ein Vorlauf in einer Sperrzeit, warnt Klappe. Die meistgelesene und arbeitsreichste Tabelle jeder Dispo. | M | N-29, N-16, N-24, N-51 | YA-28, FC-04 |
| N-40 | Szenentabelle mit Spaltenwahl | Alle Szenen als Tabelle, in der du die Spalten selbst wählst (Drehtag, Unit, Rollen-Nummern, Vorstopp, Seiten, Spieltag, abgedreht, je Kategorie die Elemente); sortieren und suchen, die Wahl bleibt gemerkt. Für Regieassistenz und Produktion die schnellste Übersicht; die Szenenliste von heute zeigt nur Nummer, Kopf und Marken. | M | D-22 | YA-01 |
| N-41 | Szene abgedreht, gestrichen, zählt nicht | Ein Status je Szene: abgedreht (im Plan blass oder abgehakt), gestrichen aus Produktionsgründen (fällt aus Summen und Ausdrucken, bleibt im Buch), „zählt nicht in Statistiken“ (zum Beispiel Archivmaterial) und „markiert“ als freie Merkhilfe. Liste, Plan und Dispo zeigen ihn, die Statistik rechnet den Rest („noch 14 Seiten offen“). Stehen Takes der Companion an allen Shots einer Szene, schlägt Klappe „abgedreht“ vor. Ohne Status bleibt der Plan während des Drehs blind. | S | D-22, K-77 | YA-02, FC-11 |
| N-51 | Nicht verfügbar: Sperrzeiten für Personen und Drehorte | Für jede Person und jeden Drehort trägst du ein, wann sie nicht können (ganze Tage oder Stunden, mit Titel wie „Theater Hamburg“ oder „Führung“). Im Drehplan wird ein Streifen rot, sobald er so einen Tag trifft; bei einem Drehort nennt der Tooltip den Grund, bei einer Person zeigt der Plan nur „nicht verfügbar“ ohne Titel (der Grund steht vertraulich in `kontakte.toml`, D-74), der Tagteiler die Kürzel, im Day out of Days steht der Tag grau. Der häufigste Grund, einen Plan umzustellen. Gilt je Darsteller oder Drehort, nicht je Rolle oder Spielort. | M | N-01, D-26, K-61 | YA-38, YA-41, FC-01 |

## Teil 2, Stufe 2 (Priorität mittel)

| Id | Punkt | Was du bekommst | Aufwand | braucht | Quelle |
|---|---|---|---|---|---|
| N-06 | Szene auf zwei Drehtage teilen | Eine lange Szene wird zu „34 Teil 1“ und „34 Teil 2“ auf verschiedenen Tagen. Vorstopp, Seiten und Dauer werden aufgeteilt, gleichmäßig oder von Hand; die Teile behalten die Shots der Szene, und du wählst, welche Shots in welchen Teil gehören. | M | N-01 | FC-12 |
| N-07 | Zwei Drehplanversionen nebeneinander | Zwei Versionen stehen nebeneinander, die Tage auf gleicher Höhe, Unterschiede sind hervorgehoben, und eine Szene lässt sich von einer Version in die andere ziehen: Varianten abwägen ohne Handarbeit. | M | N-01 | FC-08 |
| N-08 | Stripboard mit der Tastatur | Streifen mit Pfeilen wählen, ausschneiden und hinter den markierten Streifen einfügen, Entf schiebt in „ungeplant“, D setzt einen Tagesumbruch, B ein Banner, andere Tasten ändern die Zeilenhöhe; eine Tastenliste im Menü. Schneller als Ziehen bei langen Plänen. | S | N-01 | YA-22 |
| N-09 | Mehrere Bereiche in der Drehplan-Ansicht | Neben dem Stripboard wahlweise Kalender, Day out of Days, ungeplante Streifen, Buchfolge, Drehbuch der Szene oder Streifendetails; zwei bis vier Bereiche nebeneinander, jeder mit Klappliste. Für den Anfang genügt eine feste Zweiteilung (Stripboard und ungeplant). | M | N-01 | YA-17 |
| N-10 | Streifen einfärben und Elemente hervorheben | Streifen in der Farbe der Lichtstimmung (Tag innen, Nacht außen, Abend …, mit Namen und Farbe je Projekt) oder nach Drehort, Spielort oder Strang; dazu wählst du eine Figur, einen Drehort oder ein Element („Pferd“), und alle Streifen, in denen es vorkommt, leuchten. So siehst du, wie verstreut ein teures Element liegt. Die Farbe steht nie allein, der Name steht dabei. | S | N-01, K-24, K-43 | YA-14, FC-18 |
| N-11 | Spalten des Stripboards wählen, Rollen als Matrix | Du wählst, was ein Streifen zeigt (Nummer, Kopf, Synopse, Seiten, Vorstopp, Drehdauer, Spieltag „N3“, Rollen als Nummern oder Namen, Komparsen-Zahl, Elemente je Kategorie). Wahlweise eine Spalte je Rolle mit Kreuz: man sieht sofort, welche Tage eine Darstellerin bindet. Feste Spalten reichen für die erste Fassung des Drehplans. | M | N-01, N-40, N-42 | YA-15 |
| N-12 | Drehtage zählen, Drehblöcke und Phasen | Ein Reise- oder Probetag zählt nicht als Drehtag; ein zweiter Drehblock beginnt nach drei Wochen Pause wieder bei Tag 1 oder zählt weiter; das Startdatum steht am ersten Tag, alle anderen Daten folgen. Der Plan gliedert sich in Phasen (Vordreh, Hauptdreh, Nachdreh, zweite Unit) mit Überschrift. Ohne das stimmen die Nummern in Dispo und Day out of Days nicht. | M | N-01 | FC-07, YA-21 |
| N-18 | Warnungen beim Planen: Tageslänge, Ruhezeit, Minderjährige | Der Plan markiert Tage und Streifen, die gegen eine Regel verstoßen: Tag länger als die Höchstzeit, weniger Ruhezeit (Vorgabe 11 Stunden, einstellbar) zwischen Drehende und Beginn des nächsten Tages für Team und für jede Darstellerin mit ihren Zeiten, minderjährige Rolle über der erlaubten Drehzeit, Nachtszene vor frühem Beginn am Folgetag. Zeichen mit Text im Tooltip, Liste der Warnungen in „Allgemeine Informationen“. Sperrzeiten-Konflikte kommen aus N-51. | M | N-01, N-16, N-17, N-53, N-51 | YA-23, FC-05 |
| N-19 | Kalender der Drehtage mit Terminen und ICS-Datei | Monatsansicht mit jedem Drehtag und seinen Streifen als kleine Chips (Uhrzeit, Szene, Farbe), drehfreie Tage und Wochenenden markiert, dazu eigene Termine (Leseprobe, Kostümprobe, Motivbesichtigung) mit Kategorie und Farbe; ein Klick springt in den Streifen. Ausgabe als ICS-Datei für Thunderbird, Google oder das Handy: alle haben einen Kalender, keiner liest den Drehplan. | M | N-01, N-16, N-17 | YA-18, YA-49 |
| N-20 | Plan-Statistik: was ist verplant | Zahl der Szenen gesamt und im aktiven Drehplan, ungeplante Szenen mit Liste, Summe Seiten, Vorstopp und Drehdauer je Tag und gesamt, Zahl der Drehtage, dazu „Rollen pro Szene“. Zeigt vor dem Dreh, ob etwas fehlt. | S | N-01, K-77 | YA-19 |
| N-21 | Liste „noch offen“ für den Drehplan | Eine Liste von allem, was dem Plan noch fehlt: Rollen ohne feste Besetzung, Spielorte ohne Drehort, Elemente ohne Verantwortlichen, Szenen ohne Drehtag, Drehtage ohne Drehort-Adresse; ein Klick springt zur Stelle. | S | N-01, D-21, D-26, K-74 | FC-16 |
| N-22 | Bericht „Was hat sich im Drehplan geändert“ | Ein Blatt für die Departments: welche Szenen gegenüber dem letzten verschickten Stand den Drehtag gewechselt haben (alt nach neu), neue und gestrichene Szenen, dazu ein Vergleich der Drehzeiten je Tag; als PDF und Tabelle. Jede Planänderung muss an alle. | S | N-01, N-07, K-55 | FC-09 |
| N-26 | Drehtage an Rolle, Element und Drehort zeigen | In jedem Formular (Rolle, Element, Look, Drehort) steht „erster Drehtag 3.12., letzter 7.12., 3 Drehtage“ mit einem kleinen Wochenstreifen; Element- und Rollenlisten bekommen diese Spalten. Die Departments planen danach Ausleihe und Termine. | S | N-01, N-24, K-70 | YA-25 |
| N-27 | Kopf, Fuß, Logo und Spalten für alle Ausgaben | Logo, Produktionsname, Dokumenttitel, Datum und Uhrzeit des Drucks oben auf jedem PDF (Berichte, Drehplan, Dispo, Shotliste), Fußzeile mit Seite, Datum und eigenem Text, ein Datumsformat für alle Ausgaben; für Stripboard, Drehfolge und Dispo wählst du Spalten und Reihenfolge, dazu Deckblatt und Legende der Farben; eine Einstellung lässt sich als eigene Vorlage kopieren („Drehfolge für Kostüm“). Kein freier Zellen-Editor. | M | N-23, N-60, K-38 | YA-47, FC-17 |
| N-28 | Klappes Drehbuch-PDF für Planungsprogramme lesbar | Ein Produktionsbüro mit Fuzzlecheck (oder SESAM) liest Klappes Drehbuch-PDF ohne Nacharbeit ein: Nummern, Stimmung, Motiv, Rollen, Seiten. Ein Test sichert das ab. Billiger Weg, mit dem Branchenstandard zusammenzuarbeiten, ohne dessen Dateiformat zu kennen. | S | K-14, K-23 | FC-24 |
| N-33 | Fahrten und Abholungen | Liste der Fahrten des Tages (Zeit, Fahrgäste, Fahrzeug, Anmerkung „zurück“), vorgeschlagen aus den Abholzeiten der Darsteller (gleiche Zeit gleich eine Fahrt). Kleine Teams tragen das sonst von Hand zusammen. | S | N-32 | YA-29 |
| N-34 | Block „Tagesaktuell“ und Catering-Zahlen | Freie Zeilen „Bezeichnung und Inhalt“ (Set-Aufnahmeleitung mit Telefon, WC, Garderobe, Catering), dazu die Zahl der Personen für das Catering, gezählt aus den Darstellern des Tages und dem Team; Ernährung und Allergien als Summe („2 vegetarisch, 1 Nussallergie“, ohne Namen). Catering fragt jeden Tag danach. | S | N-29, N-52 | YA-30 |
| N-35 | Zustand und Begleittext der Dispo | Jede Dispo hat einen Zustand (in Arbeit, final, verschickt) und einen kurzen Begleittext an alle („Beginn 30 min früher“), der oben auf der Seite oder im Mailtext steht; die Liste der Dispos ordnet nach Zustand und Datum, vergangene getrennt. | S | N-29 | YA-31 |
| N-36 | Dispo verschicken über das Mailprogramm oder direkt | „Verschicken …“ legt das PDF (auf Wunsch je Empfänger mit Wasserzeichen) in den Projektordner und öffnet je Verteiler eine Mail im eigenen Mailprogramm mit Anhang, Empfängern und Begleittext, oder schickt sie direkt über einen Mailserver (Zugang in den Einstellungen, Passwort nur im Schlüsselspeicher, D-74); Klappe merkt sich, wer welche Fassung bekommen hat. „Gelesen“ und „bestätigt“ gibt es ohne Server nicht. | L | N-35, N-54, K-16 | YA-32 |
| N-37 | Shotliste des Tages zur Dispo | Zur Dispo eine Seite mit den Shots aller Szenen des Tages in Drehfolge (Nummer, Kamera, Brennweite, Bild aus dem Kamerablick) für Kamera und Regieassistenz. Verbindet die Stärke von Klappe (Shots aus dem Plan) mit der Dispo. | S | N-29 | YA-35 |
| N-42 | Feste Nummern für Elemente | Jedes Element hat eine kurze Nummer (zum Beispiel Requisite 2003), die in engen Spalten, im Stripboard und in der Dispo statt des langen Namens steht, wie die Cast-Nummer bei Rollen. | S | D-22 | YA-03 |
| N-43 | Notiz je Kategorie und Figur in der Szene | Im Szenenblatt eine Zeile je Kategorie („Kostüm: alle nass vom Regen“, „Maske: Blut ab Szenenmitte“) und je Figur eine Notiz zu Kostüm und Maske in dieser Szene. Departments schreiben das heute in „Continuity“. | S | D-22, K-66 | YA-04 |
| N-44 | Vorschläge je Element abschaltbar | Elemente mit Allerweltsnamen („Tür“, „Tisch“) schlagen sich nicht mehr in jeder Szene vor, in der das Wort steht; senkt das Rauschen, sobald K-69 viele Treffer bringt. | S | D-22, K-69 | YA-05 |
| N-45 | Fassung der Szene in der Liste | Je Szene steht, in welcher Fassung sie zuletzt geändert wurde (v3, blau), als Spalte und Filter („alle in Rosa geänderten Szenen“); die Departments sehen, wo sie nachziehen müssen. Revisionen gibt es, nur nicht je Szene sichtbar. | S | N-40 | YA-06 |
| N-46 | Drehdauer aus dem Vorstopp und Stoppuhr | Ein Schritt füllt die Drehdauer aller Szenen aus dem Vorstopp mal Faktor („1 min Vorstopp gleich 60 min Dreh“, je Projekt); von Hand Eingetragenes bleibt. Eine Stoppuhr im Szenenblatt: du liest die Szene laut, drückst Start und Stopp, das Ergebnis ist der Vorstopp. K-75 schätzt die Länge des Buchs, hier geht es um die Drehzeit. | S | D-22 | FC-22 |
| N-47 | Kostüm- und Maskenplan je Figur | Ein Bericht je Figur: Looks in Szenenfolge und in Drehfolge mit Drehtag, Kostüm- und Maskenelementen, Notizen und Größen: die Liste für die Garderobe. | S | D-25, N-01, N-43, N-52 | YA-46 |
| N-48 | Artikel: was ein Element konkret erfüllt | Unter dem Element „Laterne mal 3“ die konkreten Stücke: zwei aus dem Fundus, eine gemietet bei X, mit Foto, Quelle, Rückgabedatum und Stand (gesucht, reserviert, da, zurück); Berichte „offene Artikel“ und „Rückgaben“. Requisite und Kostüm verfolgen das heute in Tabellen daneben. | M | K-66 | YA-45 |
| N-52 | Weitere Angaben zur Person: Größen, Ernährung, Allergien | Je Darsteller und Teammitglied Konfektionsgröße, Körpergröße, Schuhgröße, Ernährung, Allergien und Notfallkontakt; nur in der vertraulichen Kontaktdatei, nie in Berichten außer zusammengezählt (Catering) oder in der Kostümliste (Größen). Kostüm und Catering brauchen es früh. Ernährung und Allergien sind Gesundheitsdaten: nur freiwillig und nie ohne Zweck in Ausgaben. | S | D-26 | YA-36 |
| N-53 | Rolle: nur im Off, minderjährig | Zwei Haken an der Rolle: „nur im Off“ nimmt sie aus Dispo-Zeiten und Kostüm; „minderjährig“ löst die Warnungen zu Drehzeiten aus. Rechtlich wichtig bei Kindern. | S | K-60 | YA-37 |
| N-54 | Agentur als eigener Kontakt und Verteiler | Eine Agentur wird einmal als Kontakt mit Ansprechpartnerin und Mail angelegt und an mehrere Darsteller gehängt (heute ein Textfeld); Liste „Darsteller je Agentur“ für Anfragen. Aus Team, Besetzung und Agenturen entstehen benannte Verteiler („Cast“, „Kamera“, „Alle am 3. Drehtag“ als Regel aus dem Plan): alle Mailadressen eines Drehtags, eines Departments oder aller Darsteller, zum Kopieren oder als Mail-Link; nutzbar für Dispo, Sides und Wasserzeichen je Empfänger. | S | D-26, K-16 | YA-39, YA-33, FC-21 |
| N-55 | Elemente, Personen und Sperrzeiten aus einer Tabelle einlesen | Eine Requisiten- oder Kostümliste (Kategorie, Name, Beschreibung, Menge) oder die Castingliste und Verfügbarkeiten, die eine Agentur als Tabelle schickt, kommen mit einem Schritt ins Projekt, mit Vorschau und Hinweis auf doppelte Namen: wahlweise als neue Einträge oder als Aktualisierung vorhandener, du wählst die Spalten (etwa nur die Sperrzeiten). Bei unsicherem Abgleich fragt Klappe (Grundsatz 6 im Datenmodell). | M | K-01, N-51, K-72 | YA-07, FC-20 |
| N-60 | Produktionsdaten und Logo | Im Projekt Produktionsart, geplante Länge, Bildformat, Farbe oder Schwarzweiß, Sprache, Logo, Produktionsbüro mit Adresse und Ansprechpartner; erscheinen auf Dispo und Ausgaben. | S | D-57 | YA-48 |
| N-61 | Aufgaben an Szenen, Elementen, Rollen und Drehorten | Eine Aufgabenliste des Projekts („Laterne besorgen“, bis 10.12., Requisite, offen) mit Frist, zuständiger Person und Stand, sichtbar am Element, an der Szene, an der Rolle, am Drehort und als Gesamtliste; überfällige rot; Ausgabe als PDF oder CSV. Ersetzt Zettel und Tabellen in der Vorbereitung. | M | D-68 | YA-08 |

## Teil 2, Stufe 3 (Priorität niedrig)

| Id | Punkt | Was du bekommst | Aufwand | braucht | Quelle |
|---|---|---|---|---|---|
| N-13 | Mehrere Units nebeneinander | Eine zweite Unit steht als eigene Spalte am selben Tag, mit eigener Zählung und Beginnzeit; Klappe warnt, wenn eine Figur oder ein Drehort am selben Tag in zwei Units steht; Ausdrucke je Unit oder gemeinsam. | M | N-01, N-12, N-16 | FC-25 |
| N-14 | Folge und Drehblock bei Serien im Drehplan | Bei Serien zeigt der Streifen die Folge; Listen, Drehplan und Day out of Days lassen sich nach Folge und Drehblock filtern, eine Folge lässt sich farbig hervorheben. | M | N-01, N-12, N-10, K-42 | FC-26, YA-52 |
| N-15 | Gesamtplan der Herstellung | Ein Balkenplan der Phasen (Entwicklung, Fassung gesperrt, Vorbereitung, Dreh, Schnitt) mit Daten; die Drehphase kommt aus dem Drehplan. Liegt am Rand von Klappes Zweck (Vorproduktion). | L | N-01 | YA-54 |
| N-38 | Dispo-Vorlagen für Reise, Probe und Nachsynchron | Neben der normalen Dispo Vorlagen mit passenden Blöcken (Reise: Abfahrt, Unterkunft; Nachsynchron: Studio, Takes). Die normale Dispo deckt fast alles. | M | N-29 | YA-34 |
| N-39 | Startseite: nächster Drehtag | Auf der Projektkachel der Startseite „nächster Drehtag: Mo 7.12., Beginn 7:30, Dispo final“; ein Klick öffnet die Dispo. | S | N-29, N-35 | YA-53 |
| N-49 | Verknüpfte Elemente („bringt mit“) | Ein Element zieht andere mit: ordnest du einer Szene „Pferd“ zu, kommen „Pferdetrainer“ und „Hänger“ mit, ebenso das Double mit der Figur; entfernst du es, gehen die anderen mit, wenn nichts anderes sie braucht. Spart Klicks, ist aber kein fehlendes Stück. | M | D-22, K-67 | FC-19 |
| N-50 | Bilder und Moods an Elementen, Rollen und Looks | An jedem Element, jeder Rolle und jedem Look Referenzbilder (Moodboard), als Kacheln oder Tabelle; das erste Bild steht auf der Karte. K-83 deckt nur Szene, Figur und Drehort ab. | S | K-83 | YA-09 |
| N-56 | Offene Stellen im Team | Liste der Positionen je Department mit „gebraucht, besetzt“ und „am Set“; unbesetzte fallen auf. Hilft bei der Teamsuche, nicht am Drehtag. | S | D-26 | YA-40 |
| N-57 | Vertrag und vertrauliche Notiz am Drehort | Datum der Unterschrift, Anmerkung, Vertrag und Entwürfe als Dateien; eine vertrauliche Notiz (Schlüsselcode, Hausmeister privat) getrennt von den weitergegebenen Daten. Ablage ginge auch im Dateisystem. | S | K-61 | YA-42 |
| N-58 | Drehorte als Karte zum Mitnehmen | Alle Drehorte (oder die eines Drehtags) als KML- oder GPX-Datei für Handy und Navi und je Drehort ein Knopf „in Karte öffnen“ (OpenStreetMap im Browser, nur auf Klick). Eine Karte im Programm bräuchte das Netz. | S | K-64 | YA-43 |
| N-59 | Strom und Fläche am Drehort | Energieart (Netz, Generator), Quelle, geschätzter und tatsächlicher Verbrauch, Zählerstände Anfang und Ende, Fläche: Grundlage für Nachweise beim Green Shooting, nur bei Förderung mit Nachweispflicht. | S | K-61 | YA-44 |

## Teil 2, später

- N-62 Abspann aus Team und Besetzung (Entscheidung: später, als kleine Ausgabe „Liste nach Departments“ ohne eigene Fassungen)

## Teil 2, nicht übernommen

- Kalkulation, Finanzierung, Lohnbuchhaltung, Stundenzettel: Außerhalb des Zwecks; Budget und Finanzierung gehören laut Datenmodell nicht zu Klappe.
- Reiseplanung: Wie oben; Fahrten am Drehtag deckt N-33.
- CO2-Rechner (PEAR, KlimAktiv): Außerhalb des Zwecks; Rohdaten am Drehort liefert N-59.
- Zugriffsrechte je Position, Rooms mit Rechten, Rechte je Spalte, private Arrangements: Nur über den optionalen Klappe-Server (F-13, Datenmodell Abschnitt 10); vorbereitet durch getrennte Dateien.
- Echtzeit-Zusammenarbeit, Konto, Online-Projekte zur Miete, Lizenzaktivierung, Feed „Was passiert im Projekt“: Klappe ist offline und ohne Konto (NF-02, NF-10); Zusammenarbeit über Git und WebDAV (D-73, PR #546), Verlauf steht in Git.
- Aktionsprotokoll mit Benutzer: Git und K-59 leisten das.
- Versand mit „gelesen“ und „bestätigt“: Braucht einen Server; N-36 nutzt das eigene Mailprogramm oder einen Mailserver.
- Kommentare an jedem Objekt: K-51 deckt den Text, Aufgaben (N-61) den Rest.
- KI-Elementvorschläge, KI-Einzeiler, KI-Versionsvergleich: Ein Assistent kann das über die MCP-Schnittstelle (D-65); keine Cloud-Bindung.
- Karte im Programm, Geokodierung der Adresse, Wetter-Abruf: Braucht das Netz; N-58 liefert Datei und Link, Wetter ist ein Feld in N-31.
- Firmenweite Datenbanken (Darsteller, Drehorte, Kostüm- und Ausstattungsfundus): F-06: für Version 2 vorbereiten, nicht jetzt.
- Einzeiler je Szene als eigenes Feld: Klappe hat Synopsen im Buch (`=`); Stripboard und Dispo nehmen die Synopse.
- Szenen-Casttyp (Sitcom, Dailies): Kein Bedarf bei Film; die Rollengröße kommt aus K-60.
- AV-Skript und Content Items als eigener Bereich: Schon beschlossen als K-37 und vorbereitet als F-07a.
- Alte und neue Drehplan-Ansicht nebeneinander: Klappe baut nur eine Ansicht.
- `.fuz`-Dateien von Fuzzlecheck lesen oder schreiben: Format geschlossen und nicht beschrieben; Zerlegen wäre Reverse Engineering. Austausch über PDF und Tabellen.
- Eigener Drehbuchimport aus PDF nach Fuzzlecheck-Regeln: K-03 ist geplant und genauer (Szenen werden bearbeitbar); die Erkennungsregeln taugen höchstens als Prüfliste.
- Frei gestaltbarer Zellen-Layout-Editor: Zu groß; N-27 nimmt nur Spaltenwahl, Logo und Legende.
- Rückgängig mit 10 Schritten, Ausschneiden für Streifen, frei schwebender Inspektor (Fuzzlecheck): Klappe hat das in eigener Form (Rückgängig je Sitzung, Karten D-46).
- Word-Export der Auswertungen: PDF, ODS und XLSX reichen (E-04).
- Inhalte von Yamdu und Fuzzlecheck (Vorlagen, Texte, Bilder, Handbuch): Clean-Room-Regel (Lastenheft Anhang A): nur Verhalten in eigenen Worten.
- Wasserzeichen auch für Dispo und Berichte: K-16 trägt den Namen des Empfängers auf jedem PDF; beim Bau von K-16 für alle Seiten aus `export/` auslegen (Dispo, Drehplan, Sides), nicht nur für das Drehbuch.
