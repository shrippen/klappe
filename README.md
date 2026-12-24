# Klappe

Film-Vorproduktionssuite für Regie und Team, lokal auf Textdateien. Linux zuerst, Windows und macOS folgen.

Module:

- **Drehbuch:** Fountain, im Fenster oder Terminal; liest und schreibt Final Draft und Fade In.
- **Stellprobe:** Floorplans mit Blocking, Kameras, Licht, 180°-Achse und Shotliste.
- **Breakdown, Drehplan, Besetzung, Team, Drehorte, Material, Berichte.**

Dazu Kommandozeile (`klappe-cli`), Abgleich über WebDAV/Nextcloud und das Abziehen von Speicherkarten mit Prüfsummen (`klappe-abzug`, Fenster `klappe-abzug-fenster`).

Bauen und prüfen: `make check` (Rust stable, `cargo-deny`, `pipx`, Qt 6.11 oder neuer mit Kirigami).
Starten: `./start.sh` (App), `./start.sh tui` oder `./start.sh cli`; mit dem Beispielprojekt: `make run`.

Assistent (MCP): Klappe öffnen, dann im Assistenten eintragen, etwa `claude mcp add klappe -- klappe mcp`. Er liest das Projekt, das das Fenster zeigt: `overview`, `script`, `plan`, `location`, `schedule` (Drehplan). Er ändert Plan und Shots: `plan_edits` (die Änderungen), `edit_plan`, `edit_shot`, `add_shot`, `copy_shot`, `version_shot`, `renumber_shots`, `delete_shot`. Er ändert das Projekt: `project_edits` (die Änderungen), `edit_project` (Szenen, Drehorte, Figuren, Bibliothek, Vorlagen, Auflösung, Team, Drehplan), `import_library`, `import_templates`, `rename_figure`, `rename_plan`, `rename_project`. Er ändert das Drehbuch zeilenweise: `edit_script`; Strg+Z in der Drehbuchansicht nimmt es zurück. Er sieht, was eine Kamera sieht: `camera_view` gibt das Bild als PNG, wie der Kamera-Export. Das Fenster zeigt jede Änderung sofort, jede ist ein Schritt für Rückgängig.

Drehbuch schreiben im Terminal: `cargo run -p klappe-tui -- testdata/beispiel.klappe` (F1 zeigt die Tasten,
`--language de|en` wählt die Sprache).

Aufbau: [`ARCHITECTURE.md`](ARCHITECTURE.md), Konzept: [`planung/KONZEPT.md`](planung/KONZEPT.md), Oberfläche: [`planung/DESIGN.md`](planung/DESIGN.md),
Lastenheft Stellprobe: [`planung/stellprobe/LASTENHEFT.md`](planung/stellprobe/LASTENHEFT.md).

Lizenz: MIT.
