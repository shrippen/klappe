//! The reports of DB-61 (scenes, scripted locations, characters by scene, extract): the rows
//! as `services/` works them out, and the files they are written as.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::{BookState, Character, FigureColor, Location, Place, Project, Scene, SetPlan};
use klappe_services::{
    error_text, BreakdownEdit, ElementCategory, Language, ProjectEdit, Report, ReportFormat,
    ReportRow, Session,
};

/// ANNA speaks in 14; BOB is silent there; scene 23 has nobody. CARL is in no scene.
const BOOK: &str = "INT. WACHRAUM – NACHT #14#\n\nANNA\nHallo.\n\n\
EXT. HAFEN – NACHT #23#\n\nWasser.\n\n";

fn character(id: &str) -> Character {
    Character {
        id: id.into(),
        name: id.to_uppercase(),
        short: id[..1].to_uppercase(),
        color: FigureColor::ALL[0],
        group: None,
        size_m: None,
        aliases: Vec::new(),
    }
}

fn scene(id: &str, number: &str, heading: &str) -> Scene {
    Scene {
        id: id.into(),
        number: number.into(),
        heading: heading.into(),
        state: BookState::InBook,
        ..Scene::default()
    }
}

fn dir_of(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);

    dir
}

/// Two scenes; WACHRAUM is shot in the lighthouse, HAFEN nowhere yet. Scene 14 needs a
/// costume and two props, scene 23 a prop (none of the categories in between).
fn open(name: &str) -> Session {
    let dir = dir_of(name);
    let mut project = Project::new("Test");
    project.locations = vec![Location {
        id: "leuchtturm".into(),
        name: "Leuchtturm".into(),
        site: None,
        set: SetPlan::default(),
    }];
    project.characters = vec![character("anna"), character("bob"), character("carl")];
    project.scenes = vec![
        scene("aaaa", "14", "INT. WACHRAUM – NACHT"),
        scene("bbbb", "23", "EXT. HAFEN – NACHT"),
    ];
    klappe_store::save(&dir, &project, Some(BOOK)).unwrap();
    let places = [
        Place {
            id: "wach".into(),
            name: "WACHRAUM".into(),
            variants: Vec::new(),
            location: Some("leuchtturm".into()),
            group: None,
        },
        Place {
            id: "hafen".into(),
            name: "HAFEN".into(),
            variants: Vec::new(),
            location: None,
            group: None,
        },
    ];
    klappe_store::save_places(&dir, &places).unwrap();

    let mut s = Session::open(&dir).unwrap();
    let mantel = s.add_element(ElementCategory::Costume, "Mantel").unwrap();
    let lampe = s.add_element(ElementCategory::Prop, "Öllampe").unwrap();
    let brief = s.add_element(ElementCategory::Prop, "Brief").unwrap();
    for (scene, element) in [
        ("aaaa", &lampe),
        ("aaaa", &mantel),
        ("aaaa", &brief),
        ("bbbb", &brief),
    ] {
        s.edit_project(ProjectEdit::Breakdown(BreakdownEdit::AddSceneElement {
            scene: scene.into(),
            element: element.clone(),
        }))
        .unwrap();
    }
    s.edit_project(ProjectEdit::Breakdown(BreakdownEdit::AddSceneCharacter {
        scene: "aaaa".into(),
        character: "bob".into(),
    }))
    .unwrap();
    s.edit_project(ProjectEdit::Breakdown(BreakdownEdit::SetSheet {
        scene: "aaaa".into(),
        story_day: "Tag 3".into(),
        prestop: "1:35".into(),
        planned: "240".into(),
        continuity: String::new(),
        note: String::new(),
    }))
    .unwrap();

    s
}

/// Scene 14 is in the book (ANNA speaks); scene 99 is struck from it but still has a sheet with
/// CARL, an element and the place HAFEN. With `keep` false, 14 is struck too.
fn open_struck(name: &str, keep: bool) -> Session {
    let dir = dir_of(name);
    let mut project = Project::new("Test");
    project.characters = vec![character("anna"), character("carl")];
    let mut kept = scene("aaaa", "14", "INT. WACHRAUM – NACHT");
    let mut struck = scene("cccc", "99", "EXT. HAFEN – TAG");
    struck.state = BookState::NotInBook;
    if !keep {
        kept.state = BookState::NotInBook;
    }
    project.scenes = vec![kept, struck];
    let book = match keep {
        true => "INT. WACHRAUM – NACHT #14#\n\nANNA\nHallo.\n\n",
        false => "",
    };
    klappe_store::save(&dir, &project, Some(book)).unwrap();
    let place = |id: &str, name: &str| Place {
        id: id.into(),
        name: name.into(),
        variants: Vec::new(),
        location: None,
        group: None,
    };
    klappe_store::save_places(&dir, &[place("wach", "WACHRAUM"), place("hafen", "HAFEN")]).unwrap();

    let mut s = Session::open(&dir).unwrap();
    let brief = s.add_element(ElementCategory::Prop, "Brief").unwrap();
    s.edit_project(ProjectEdit::Breakdown(BreakdownEdit::AddSceneElement {
        scene: "cccc".into(),
        element: brief,
    }))
    .unwrap();
    s.edit_project(ProjectEdit::Breakdown(BreakdownEdit::AddSceneCharacter {
        scene: "cccc".into(),
        character: "carl".into(),
    }))
    .unwrap();

    s
}

/// The report as CSV, read back as rows of fields (none of the cells holds a comma or a quote).
fn rows(s: &mut Session, report: Report, name: &str) -> Vec<Vec<String>> {
    let path = dir_of(name).with_extension("csv");
    s.export_report(report, ReportFormat::Csv, &path, Language::German)
        .unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(&path);

    text.lines()
        .map(|l| l.split(',').map(str::to_owned).collect())
        .collect()
}

fn write(s: &mut Session, report: Report, format: ReportFormat, name: &str) -> Vec<u8> {
    let path = dir_of(name).with_extension(format.name());
    s.export_report(report, format, &path, Language::German)
        .unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(&path);

    bytes
}

fn sheets_in(pdf: &[u8]) -> usize {
    String::from_utf8_lossy(pdf)
        .matches("/Type /Page /")
        .count()
}

#[test]
fn the_scene_report_lists_number_heading_synopsis_length_and_figures() {
    let mut s = open("report-scenes");

    let rows = rows(&mut s, Report::Scenes, "report-scenes-csv");

    assert_eq!(
        rows[0],
        ["Nummer", "Kopf", "Synopse", "Länge (Seiten)", "Figuren"]
    );
    // The length is the layout's, in eighths of a page: a short scene is not empty.
    assert_eq!(&rows[1][..3], ["14", "INT. WACHRAUM – NACHT", ""]);
    assert!(!rows[1][3].is_empty());
    // A speaking figure first, then one without dialog from the sheet; the CSV quotes the list.
    assert_eq!(rows[1][4..], ["\"ANNA", " BOB\""]);
    assert_eq!(rows[2][..2], ["23", "EXT. HAFEN – NACHT"]);
    assert_eq!(rows[2].len(), 5);
    assert_eq!(rows[2][4], "");
}

#[test]
fn the_place_report_names_the_shooting_location() {
    let mut s = open("report-places");

    let rows = rows(&mut s, Report::Places, "report-places-csv");

    assert_eq!(rows[0], ["Spielort", "Drehort", "Szenen"]);
    assert_eq!(rows[1], ["WACHRAUM", "Leuchtturm", "14"]);
    assert_eq!(rows[2], ["HAFEN", "", "23"]);
}

#[test]
fn the_cross_table_marks_who_is_in_which_scene() {
    let mut s = open("report-cast");

    let rows = rows(&mut s, Report::Cast, "report-cast-csv");

    // CARL is in no scene and has no column.
    assert_eq!(rows[0], ["Szene", "1  ANNA", "2  BOB"]);
    assert_eq!(rows[1], ["14", "X", "X"]);
    assert_eq!(rows[2], ["23", "", ""]);
}

#[test]
fn the_extract_as_a_table_has_a_row_per_element_of_a_scene() {
    let mut s = open("report-extract");

    let rows = rows(&mut s, Report::Extract, "report-extract-csv");

    assert_eq!(rows[0], ["Szene", "Kategorie", "Element", "Status"]);
    // By category in the sheet's order; categories without elements are not there.
    assert_eq!(
        rows[1..],
        [
            ["14", "Kostüm", "Mantel", "offen"],
            ["14", "Requisite", "Öllampe", "offen"],
            ["14", "Requisite", "Brief", "offen"],
            ["23", "Requisite", "Brief", "offen"],
        ]
    );
}

#[test]
fn every_table_is_a_pdf_on_landscape_sheets() {
    let mut s = open("report-pdf");

    for report in [
        Report::Scenes,
        Report::Places,
        Report::Cast,
        Report::Extract,
        Report::Notes,
    ] {
        let pdf = write(&mut s, report, ReportFormat::Pdf, "report-pdf-file");

        assert!(pdf.starts_with(b"%PDF"), "{}", report.name());
        let text = String::from_utf8_lossy(&pdf);
        let landscape = text.contains("/MediaBox [0 0 841.89 595.28]");
        assert_eq!(landscape, report != Report::Extract, "{}", report.name());
    }
}

#[test]
fn the_extract_pdf_has_a_portrait_page_per_scene_and_no_empty_category() {
    let mut s = open("report-extract-pdf");

    let pdf = write(
        &mut s,
        Report::Extract,
        ReportFormat::Pdf,
        "report-extract-file",
    );

    assert_eq!(sheets_in(&pdf), 2);
    let text = String::from_utf8_lossy(&pdf);
    assert!(text.contains("/MediaBox [0 0 595.28 841.89]"));
    assert!(text.contains("(Spieltag: Tag 3"));
    assert!(text.contains("Vorstopp: 1:35"));
    assert!(text.contains("(Requisite)"));
    // ü is the octal escape 374 in the PDF's text.
    assert!(text.contains("(Kost\\374m)"));
    // Nobody needs sound in this film.
    assert!(!text.contains("(Ton)"));
}

#[test]
fn ods_and_xlsx_hold_the_cells() {
    let mut s = open("report-sheets");

    for format in [ReportFormat::Ods, ReportFormat::Xlsx] {
        let bytes = write(&mut s, Report::Cast, format, "report-sheets-file");
        let notes = write(&mut s, Report::Notes, format, "report-sheets-notes");
        assert!(notes.starts_with(b"PK\x03\x04"), "{}", format.name());
        assert!(String::from_utf8_lossy(&notes).contains("Notizen und Synopsen"));

        // A zip, its entries stored: the cells are in the bytes.
        assert!(bytes.starts_with(b"PK\x03\x04"));
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("ANNA"), "{}", format.name());
        assert!(text.contains("Figuren je Szene"), "{}", format.name());
    }
}

#[test]
fn the_overview_offers_the_reports() {
    let s = open("report-overview");

    let overview = s.overview();

    assert_eq!(
        ReportRow::all().iter().map(|r| r.id).collect::<Vec<_>>(),
        [
            "szenen",
            "spielorte",
            "figuren",
            "auszug",
            "kontakte",
            "statistik",
            "dialog",
            "notizen",
            "revisionen",
            "elemente"
        ]
    );
    assert_eq!(ReportRow::all()[0].key, "report.szenen");
    assert_eq!(overview.reports_ready.len(), 9);
    assert_eq!(overview.report_formats, ["pdf", "csv", "ods", "xlsx"]);
}

/// A report that is not ready says why in the report view's list (`report.reason.<id>`).
#[test]
fn a_report_that_is_not_ready_has_its_reason() {
    let s = open("report-reason");
    let ready = s.overview().reports_ready;

    let waiting: Vec<_> = ReportRow::all()
        .into_iter()
        .filter(|r| !ready.contains(&r.id))
        .collect();

    assert_eq!(waiting.len(), 1);
    for row in waiting {
        let key = format!("report.reason.{}", row.id);
        for language in [Language::German, Language::English] {
            assert_ne!(language.text(&key), key, "{key}");
        }
    }
}

#[test]
fn struck_scenes_are_in_no_report() {
    let mut s = open_struck("report-struck", true);

    let scenes = rows(&mut s, Report::Scenes, "report-struck-scenes");
    let places = rows(&mut s, Report::Places, "report-struck-places");
    let cast = rows(&mut s, Report::Cast, "report-struck-cast");
    let extract = rows(&mut s, Report::Extract, "report-struck-extract");
    let pdf = write(
        &mut s,
        Report::Extract,
        ReportFormat::Pdf,
        "report-struck-pdf",
    );

    assert_eq!(scenes.len(), 2);
    assert_eq!(scenes[1][0], "14");
    assert_eq!(places[1..], [["WACHRAUM", "", "14"], ["HAFEN", "", ""]]);
    assert_eq!(cast, [["Szene", "1  ANNA"], ["14", "X"]]);
    assert_eq!(extract.len(), 1);
    assert_eq!(sheets_in(&pdf), 1);
}

#[test]
fn a_book_without_scenes_has_no_report() {
    let mut s = open_struck("report-none", false);
    let path = dir_of("report-none-file").with_extension("csv");

    // The contact list lists no scenes and so has none missing.
    for report in Report::ALL.into_iter().filter(|r| *r != Report::Contacts) {
        let result = s.export_report(report, ReportFormat::Csv, &path, Language::German);

        let error = result.unwrap_err();
        assert_eq!(
            error_text(Language::German, &error),
            "Keine Szenen im Buch",
            "{}",
            report.name()
        );
        assert_eq!(
            error_text(Language::English, &error),
            "No scenes in the book"
        );
    }
}

/// Scene 1's heading holds a note and an emphasis mark; ANNA speaks in it.
fn open_marked(name: &str) -> Session {
    let dir = dir_of(name);
    let heading = "INT. SAAL - TAG [[Kopfnotiz]] *HELL*";
    let mut project = Project::new("Test");
    project.characters = vec![character("anna")];
    project.scenes = vec![scene("aaaa", "1", heading)];
    let book = format!("{heading} #1#\n\nANNA\nHallo.\n");
    klappe_store::save(&dir, &project, Some(&book)).unwrap();

    Session::open(&dir).unwrap()
}

#[test]
fn reports_show_a_heading_as_printed() {
    let mut s = open_marked("report-plain");
    let printed = "INT. SAAL - TAG HELL";

    let scenes = rows(&mut s, Report::Scenes, "report-plain-scenes");
    let path = dir_of("report-plain-dialog").with_extension("csv");
    s.export_dialogue("anna", ReportFormat::Csv, &path, Language::German)
        .unwrap();
    let dialogue = std::fs::read_to_string(&path).unwrap();
    let extract = write(
        &mut s,
        Report::Extract,
        ReportFormat::Pdf,
        "report-plain-extract",
    );
    let extract = String::from_utf8_lossy(&extract);

    assert_eq!(scenes[1][1], printed);
    assert!(dialogue.contains(&format!("1  {printed}")), "{dialogue}");
    assert!(extract.contains(printed) && !extract.contains("Kopfnotiz"));
}

/// HAUS – KÜCHE, HAUS – FLUR and BURG – TURM (grouped by hand under HAUS) in scenes 1 to 4, and
/// HOF without a separator in scene 5.
fn open_groups(name: &str) -> Session {
    let dir = dir_of(name);
    let mut project = Project::new("Test");
    let heads = [
        "INT. HAUS – KÜCHE – TAG",
        "INT. HAUS – FLUR – TAG",
        "INT. HAUS – KÜCHE – NACHT",
        "INT. BURG – TURM – TAG",
        "EXT. HOF – TAG",
    ];
    project.scenes = heads
        .iter()
        .enumerate()
        .map(|(i, h)| scene(&format!("s{i}"), &(i + 1).to_string(), h))
        .collect();
    let book: String = project
        .scenes
        .iter()
        .map(|s| format!("{} #{}#\n\nText.\n\n", s.heading, s.number))
        .collect();
    klappe_store::save(&dir, &project, Some(&book)).unwrap();
    let place = |id: &str, name: &str, group: Option<&str>| Place {
        id: id.into(),
        name: name.into(),
        variants: Vec::new(),
        location: None,
        group: group.map(str::to_owned),
    };
    klappe_store::save_places(
        &dir,
        &[
            place("k", "HAUS – KÜCHE", None),
            place("hof", "HOF", None),
            place("f", "HAUS – FLUR", None),
            place("t", "BURG – TURM", Some("haus")),
        ],
    )
    .unwrap();

    Session::open(&dir).unwrap()
}

#[test]
fn the_place_report_sums_a_group_and_indents_its_places() {
    let mut s = open_groups("report-groups");

    let rows = rows(&mut s, Report::Places, "report-groups-csv");

    // A group stands where its first place does, its places follow in the list's order; HOF is
    // its own group: one plain row. The scenes of a group are in project order, not the
    // places'; the CSV quotes the lists.
    let lines: Vec<String> = rows[1..].iter().map(|r| r.join(",")).collect();
    assert_eq!(
        lines,
        [
            "HAUS,,\"1, 2, 3, 4\"",
            "  HAUS – KÜCHE,,\"1, 3\"",
            "  HAUS – FLUR,,2",
            "  BURG – TURM,,4",
            "HOF,,5",
        ]
    );
}

/// The cells of the tables a surface shows are those of the file: the CSV of one table, the
/// CSV of several (title, head, rows, blank line) is the view's text.
#[test]
fn the_view_holds_the_cells_of_the_file() {
    let mut s = open("report-view");

    for report in [Report::Scenes, Report::Places, Report::Cast] {
        let tables = s.report_tables(report, "", Language::German).unwrap();
        let file = write(&mut s, report, ReportFormat::Csv, "report-view-file");

        assert_eq!(tables.len(), 1, "{}", report.name());
        let [table] = tables.as_slice() else {
            unreachable!()
        };
        let one = klappe_export::ReportTable {
            title: table.title.clone(),
            head: table.head.clone(),
            rows: table.rows.clone(),
        };
        assert_eq!(
            file,
            klappe_export::report_csv(&one).into_bytes(),
            "{}",
            report.name()
        );
        assert_eq!(
            table.title,
            Language::German.text(&format!("report.{}", report.name()))
        );
    }
}

/// The extract shows as its PDF does: a table per scene, every text of it on the PDF's pages.
#[test]
fn the_view_of_the_extract_is_a_section_per_scene_as_in_the_pdf() {
    let mut s = open("report-view-extract");

    let tables = s
        .report_tables(Report::Extract, "", Language::German)
        .unwrap();
    let pdf = write(
        &mut s,
        Report::Extract,
        ReportFormat::Pdf,
        "report-view-extract-pdf",
    );

    assert_eq!(tables.len(), sheets_in(&pdf));
    assert_eq!(tables[0].title, "14  INT. WACHRAUM – NACHT");
    assert_eq!(tables[1].title, "23  EXT. HAFEN – NACHT");
    // Letters beyond ASCII are octal escapes in the PDF's text: those cells are not compared.
    let text = String::from_utf8_lossy(&pdf);
    for table in &tables {
        let cells = table.rows.iter().flatten();
        for cell in cells.filter(|c| !c.is_empty() && c.is_ascii()) {
            // The status in brackets is escaped in the PDF's text: the name before it is compared.
            let name = cell.split(" (").next().unwrap();
            assert!(text.contains(name), "{cell} is not in the PDF");
        }
    }
    let rows: Vec<_> = tables[0].rows.iter().map(|r| r.join("|")).collect();
    assert!(rows.contains(&"|Spieltag: Tag 3".to_owned()), "{rows:?}");
    assert!(
        rows.contains(&"Requisite|Öllampe (offen)".to_owned()),
        "{rows:?}"
    );
}

/// The files of the extract besides the PDF stay the flat table.
#[test]
fn the_extract_file_is_still_the_flat_table() {
    let mut s = open("report-view-extract-flat");

    let rows = rows(&mut s, Report::Extract, "report-view-extract-flat-csv");

    assert_eq!(rows[0], ["Szene", "Kategorie", "Element", "Status"]);
}

#[test]
fn the_statistics_view_has_the_tables_of_the_file() {
    let mut s = open("report-view-stat");

    let tables = s
        .report_tables(Report::Statistics, "", Language::German)
        .unwrap();
    let file = write(
        &mut s,
        Report::Statistics,
        ReportFormat::Csv,
        "report-view-stat-file",
    );

    assert!(tables.len() > 1);
    let as_tables: Vec<_> = tables
        .iter()
        .map(|t| klappe_export::ReportTable {
            title: t.title.clone(),
            head: t.head.clone(),
            rows: t.rows.clone(),
        })
        .collect();
    assert_eq!(file, klappe_export::tables_csv(&as_tables).into_bytes());
}

#[test]
fn the_dialogue_view_is_of_the_figure() {
    let mut s = open("report-view-dialog");

    let anna = s
        .report_tables(Report::Dialogue, "anna", Language::German)
        .unwrap();
    let nobody = s.report_tables(Report::Dialogue, "", Language::German);

    assert_eq!(anna.len(), 1);
    assert!(!anna[0].rows.is_empty());
    assert!(matches!(
        nobody,
        Err(klappe_services::ServiceError::NoCharacter(_))
    ));
}

#[test]
fn the_view_of_an_empty_book_is_the_files_error() {
    let mut s = open_struck("report-view-none", false);

    for report in Report::ALL.into_iter().filter(|r| *r != Report::Contacts) {
        let error = s.report_tables(report, "", Language::German).unwrap_err();

        assert_eq!(
            error_text(Language::German, &error),
            "Keine Szenen im Buch",
            "{}",
            report.name()
        );
    }
}

/// The ids of the scenes of the project, in order.
fn scene_ids(s: &Session) -> Vec<String> {
    s.project().scenes.iter().map(|x| x.id.clone()).collect()
}

/// The scene of each row: the reports of the book name it, the others none.
#[test]
fn a_row_of_a_report_of_the_book_names_its_scene() {
    let mut s = open("report-scene-ids");
    let ids = ["aaaa".to_owned(), "bbbb".to_owned()];

    for report in [Report::Scenes, Report::Cast] {
        let tables = s.report_tables(report, "", Language::German).unwrap();

        assert_eq!(tables[0].scenes, ids, "{}", report.name());
    }
    // The extract has a table per scene: all its rows are that scene's.
    let extract = s
        .report_tables(Report::Extract, "", Language::German)
        .unwrap();
    for (table, id) in extract.iter().zip(&ids) {
        assert!(!table.rows.is_empty());
        assert!(table.scenes.iter().all(|s| s == id), "{}", table.title);
        assert_eq!(table.scenes.len(), table.rows.len());
    }
    // Places and elements list scenes, none is one.
    for report in [Report::Places, Report::Elements, Report::Contacts] {
        let tables = s.report_tables(report, "", Language::German).unwrap();

        for table in &tables {
            assert_eq!(table.scenes.len(), table.rows.len());
            assert!(
                table.scenes.iter().all(String::is_empty),
                "{}",
                report.name()
            );
        }
    }
}

#[test]
fn the_statistics_name_the_scene_in_the_table_of_scenes_only() {
    let mut s = open("report-scene-stat");

    let tables = s
        .report_tables(Report::Statistics, "", Language::German)
        .unwrap();

    let named: Vec<_> = tables
        .iter()
        .filter(|t| t.scenes.iter().any(|s| !s.is_empty()))
        .collect();
    assert_eq!(named.len(), 1);
    assert_eq!(named[0].scenes, ["aaaa", "bbbb"]);
    assert_eq!(named[0].rows[0][0], "14");
    assert_eq!(named[0].rows[1][0], "23");
}

#[test]
fn a_reply_names_the_scene_it_is_in() {
    let mut s = open("report-scene-dialog");

    let anna = s
        .report_tables(Report::Dialogue, "anna", Language::German)
        .unwrap();

    assert_eq!(anna[0].scenes, vec!["aaaa"; anna[0].rows.len()]);
}

/// A session whose book is `text` (read in as a file, which aligns the register with it).
fn read_book(s: &mut Session, name: &str, text: &str) {
    let path = dir_of(name).with_extension("fountain");
    std::fs::write(&path, text).unwrap();
    s.import_script(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    s.paginate(Language::German);
}

/// A note in scene 2 names it.
#[test]
fn a_note_names_its_scene() {
    let mut s =
        Session::create(&dir_of("report-scene-notes"), "Notizen", Language::German).unwrap();
    read_book(
        &mut s,
        "report-scene-notes-book",
        "INT. SAAL - TAG #1#\n\nEins.\n\nEXT. HOF - NACHT #2#\n\nZwei. [[Licht prüfen]]\n",
    );

    let tables = s
        .report_tables(Report::Notes, "", Language::German)
        .unwrap();

    let table = &tables[0];
    assert_eq!(table.rows.len(), 1, "{:?}", table.rows);
    assert_eq!(table.rows[0][0], "2");
    assert_eq!(table.scenes, [scene_ids(&s)[1].clone()]);
}

/// A changed scene names itself; a struck one, which is not in the book any more, none.
#[test]
fn a_revised_scene_names_itself_and_a_struck_one_none() {
    let mut s = Session::create(
        &dir_of("report-scene-revisions"),
        "Fassung",
        Language::German,
    )
    .unwrap();
    read_book(
        &mut s,
        "report-scene-revisions-1",
        "INT. SAAL - TAG #1#\n\nEins.\n\nEXT. HOF - NACHT #2#\n\nZwei.\n\nINT. KELLER - TAG #3#\n\nDrei.\n",
    );
    let ids = scene_ids(&s);
    s.lock_version(
        "Drehfassung",
        Language::German,
        klappe_services::OnOutside::Ask,
    )
    .unwrap();
    read_book(
        &mut s,
        "report-scene-revisions-2",
        "INT. SAAL - TAG #1#\n\nEins, neu.\n\nINT. KELLER - TAG #3#\n\nDrei.\n",
    );

    let tables = s
        .report_tables(Report::Revisions, "", Language::German)
        .unwrap();

    let table = &tables[0];
    assert_eq!(table.scenes.len(), table.rows.len());
    // The struck scenes first (the old SAAL and HOF), then the SAAL of the book now. The
    // struck ones, which the book does not hold, have no scene to go to.
    assert_eq!(table.scenes, ["", "", &ids[0]], "{:?}", table.rows);
    assert_eq!(table.rows[2][0], "1");
}

/// Numbers and times are sorted by their value, text by its letters.
#[test]
fn the_view_gives_a_sort_key_for_every_cell() {
    let mut s = open("report-keys");

    let tables = s
        .report_tables(Report::Scenes, "", Language::German)
        .unwrap();

    let table = &tables[0];
    assert_eq!(table.keys.len(), table.rows.len());
    assert!(table.keys.iter().all(|k| k.len() == table.head.len()));
    assert!(table.keys[0][0] < table.keys[1][0], "{:?}", table.keys);
    assert_eq!(table.keys[0][1], table.rows[0][1].to_lowercase());
}
