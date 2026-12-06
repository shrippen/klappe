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
| K-37 | Zweispaltiges Skript (Bild | Ton) | Für Interviews, Statements, Werbung und Doku ein Skript in zwei Spalten statt Drehbuchform. | L | – | FI-24 |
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
- K-73 Breakdown-Markierungen im Drehbuch-Modul zeigen (D-23 bleibt (Entscheidung zu K-73))
- Open-Scheduling-Export für fremde Planungsprogramme: Klappe baut einen eigenen Drehplan; Austausch erst bei echtem Bedarf.
- Lesefassung als E-Book (EPUB): Ein PDF mit Lesezeichen (K-K-14) leistet fast dasselbe.
- PDF mit Passwort: Ohne fremde Bibliothek aufwendig, Schutz wirkt schwach; Wasserzeichen je Empfänger ist der bessere Weg.
- Projektdatei als Datenbank, Rückgängig als gespeicherte Patch-Kette: Widerspricht Text und Git; frühere Stände über K-K-55.
- Echtzeit-Zusammenarbeit, Konto, Cloud (Fade In Access): Klappe ist offline, Zusammenarbeit über Git (DN-03).
- KI-Funktionen im Programm (umformulieren, übersetzen, Synopse erzeugen): Ein Assistent kann das über die MCP-Schnittstelle (D-65); keine Cloud-Bindung.
- Roman, Bühnenstück, Hörspiel, Comic, freie Texte, Präsentation als Vorlagen: Außerhalb des Zwecks: Klappe ist Vorproduktion für Film (Lastenheft, Abgrenzung).
- Mindmap, Welten, Weltkarte: Schreibwerkzeuge ohne Nutzen für die Vorproduktion.
- Figuren der Szene als Textzeile unter dem Szenenkopf: Verschmutzt Fountain; Klappe führt das im Szenenblatt.
- Rund 60 Fragebogenfelder je Figur: Zu viel; das Rollenprofil nimmt nur, was Casting und Dispo brauchen.
- Schrift, Größe, Farbe und Ausrichtung je Absatz, Lineal, frei formbare Elementstile: Bricht Fountain und das Industrieformat; Klappe hat feste Elemente und eine Schriftwahl (D-40).
- Frei gestaltete Titelseite mit eigener Vorlage: Fountain-Titelseite mit festen Feldern genügt (D-30).
- Regionale Vorlagen (RU, AR, HE, Tamil, Telugu), Schreibrichtung rechts nach links: Kein Bedarf in Sicht; A4, Letter und D-40 reichen.
- Papierkorb für Dokumente: Gestrichene Szenen bleiben als „nicht im Buch“ mit Plänen, der Rest steht in Git und in K-K-55.
- Schreibmaschinengeräusch: Kein Nutzen.
- Rückgängig über das Schließen hinaus: Teuer in Klappes Schichtung; frühere Stände (K-K-55) decken den Bedarf.
- Revisionsmodus beim Tippen: Klappe vergleicht mit der gesperrten Fassung (F-03); K-K-50 deckt den Rest.
- Seiten einzeln sperren und entsperren: Führt laut Nutzern zu unerwarteten Nummern; Klappe sperrt je Fassung (DB-40).
- Ordner im Navigator durch Hineinziehen: Abschnitte `#` leisten dasselbe und bleiben im Text.
- Kopierschutz im PDF: Wirkt nicht zuverlässig und stört Bildschirmleser; Wasserzeichen ist der bessere Weg.
- Erweiterungen, die Text an fremde Webseiten schicken: Datenschutz; höchstens das Nachschlagen im Netz mit ausdrücklicher Zustimmung.
- Registrierung, Update-Abfrage, Startbildschirm von Fade In: Klappe braucht nichts davon.
- Inhalte aus Fade In oder STARC (Vorlagen, Listen, Texte, Bilder, Code): Clean-Room-Regel (Lastenheft Anhang A); STARC steht unter GPL, nur Verhalten in eigenen Worten.
