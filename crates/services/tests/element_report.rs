//! The elements report (K-70): the rows as `services/` works them out, read back from the CSV.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::{BookState, Character, FigureColor, Project, Scene};
use klappe_services::{
    BreakdownEdit, ElementCategory, Language, ProjectEdit, Report, ReportFormat, ServiceError,
    Session,
};

fn character(id: &str) -> Character {
    Character {
        id: id.into(),
        name: id.to_uppercase(),
        short: id[..1].to_uppercase(),
        color: FigureColor::ALL[0],
        group: None,
        size_m: None,
        aliases: Vec::new(),
        profile: Default::default(),
    }
}

fn scene(id: &str, number: &str, heading: &str, state: BookState) -> Scene {
    Scene {
        id: id.into(),
        number: number.into(),
        heading: heading.into(),
        state,
        ..Scene::default()
    }
}

fn dir_of(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);

    dir
}

fn run(s: &mut Session, edit: BreakdownEdit) {
    s.edit_project(ProjectEdit::Breakdown(edit)).unwrap();
}

fn in_scene(s: &mut Session, scene: &str, element: &str) {
    run(
        s,
        BreakdownEdit::AddSceneElement {
            scene: scene.into(),
            element: element.into(),
        },
    );
}

/// Scene 1 and 2 are on page 1 (2 is long and runs over), 3 starts on a later page. ANNA
/// speaks in 1 and 2. Scene 9 is struck from the book.
fn book() -> String {
    let long = "Wasser.\n\n".repeat(70);

    format!(
        "INT. SAAL – TAG #1#\n\nANNA\nHallo.\n\n\
INT. HOF – TAG #2#\n\nANNA\nNoch einmal.\n\n{long}\
EXT. HAFEN – NACHT #3#\n\nWeiter.\n\n"
    )
}

/// Two categories. `Brief` (prop) is on the sheets of 1, 2 and 3; `Mantel` (costume) is on the
/// sheet of 1 and in the look `Regen`, which ANNA wears in 1 and 3; `Hut` (costume) is only in
/// the look `Sonne`, worn in 2; `Öllampe` (prop) is on the sheet of 1; `Zange` (prop) is on the sheet of 3; `Kette` (prop) is only in the struck scene 9.
fn open(name: &str) -> Session {
    let dir = dir_of(name);
    let mut project = Project::new("Test");
    project.characters = vec![character("anna")];
    project.scenes = vec![
        scene("aaaa", "1", "INT. SAAL – TAG", BookState::InBook),
        scene("bbbb", "2", "INT. HOF – TAG", BookState::InBook),
        scene("cccc", "3", "EXT. HAFEN – NACHT", BookState::InBook),
        scene("dddd", "9", "INT. KELLER – TAG", BookState::NotInBook),
    ];
    klappe_store::save(&dir, &project, Some(&book())).unwrap();

    let mut s = Session::open(&dir).unwrap();
    let brief = s.add_element(ElementCategory::Prop, "Brief").unwrap();
    let mantel = s.add_element(ElementCategory::Costume, "Mantel").unwrap();
    let zange = s.add_element(ElementCategory::Prop, "Zange").unwrap();
    let kette = s.add_element(ElementCategory::Prop, "Kette").unwrap();
    let lampe = s.add_element(ElementCategory::Prop, "Öllampe").unwrap();
    for (scene, element) in [
        ("aaaa", &brief),
        ("bbbb", &brief),
        ("cccc", &brief),
        ("aaaa", &mantel),
        ("dddd", &kette),
        ("cccc", &zange),
        ("aaaa", &lampe),
    ] {
        in_scene(&mut s, scene, element);
    }

    let regen = s.add_look("anna", "Regen").unwrap();
    let sonne = s.add_look("anna", "Sonne").unwrap();
    for (look, name) in [(&regen, "Mantel"), (&sonne, "Hut")] {
        run(
            &mut s,
            BreakdownEdit::AddElementToLook {
                look: look.clone(),
                category: ElementCategory::Costume,
                name: name.into(),
            },
        );
    }
    run(
        &mut s,
        BreakdownEdit::AddSceneCharacter {
            scene: "cccc".into(),
            character: "anna".into(),
        },
    );
    for (scene, look) in [("aaaa", &regen), ("cccc", &regen), ("bbbb", &sonne)] {
        run(
            &mut s,
            BreakdownEdit::SetSceneLook {
                scene: scene.into(),
                character: "anna".into(),
                look: Some(look.clone()),
            },
        );
    }

    s
}

fn rows(s: &mut Session, name: &str) -> Vec<Vec<String>> {
    let path = dir_of(name).with_extension("csv");
    s.export_report(Report::Elements, ReportFormat::Csv, &path, Language::German)
        .unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(&path);

    // The lists are quoted and hold a comma.
    text.lines()
        .map(|l| {
            let mut cells = Vec::new();
            let mut cell = String::new();
            let mut quoted = false;
            for c in l.chars() {
                match (c, quoted) {
                    ('"', _) => quoted = !quoted,
                    (',', false) => cells.push(std::mem::take(&mut cell)),
                    _ => cell.push(c),
                }
            }
            cells.push(cell);

            cells
        })
        .collect()
}

fn row(cells: [&str; 6]) -> Vec<String> {
    cells.iter().map(|c| (*c).to_owned()).collect()
}

#[test]
fn a_row_per_element_by_category_then_name() {
    let mut s = open("elements-rows");

    let rows = rows(&mut s, "elements-rows-csv");

    assert_eq!(
        rows[0],
        [
            "Kategorie",
            "Element",
            "Status",
            "Szenen",
            "Seiten",
            "Szenenzahl"
        ]
    );
    let cells: Vec<(&str, &str, &str, &str)> = rows[1..]
        .iter()
        .map(|r| (&*r[0], &*r[1], &*r[3], &*r[5]))
        .collect();
    // Costume before prop (the sheet's order); names folded, so Öllampe stands at O (after
    // Brief, before Zange); Kette is only in a struck scene.
    assert_eq!(
        cells,
        [
            ("Kostüm", "Hut", "2", "1"),
            ("Kostüm", "Mantel", "1, 3", "2"),
            ("Requisite", "Brief", "1, 2, 3", "3"),
            ("Requisite", "Öllampe", "1", "1"),
            ("Requisite", "Zange", "3", "1"),
        ]
    );
    assert!(rows.iter().all(|r| r[1] != "Kette"));
    assert_eq!(rows[1][2], "offen");
}

#[test]
fn the_pages_are_those_of_the_scenes_headings() {
    let mut s = open("elements-pages");

    let rows = rows(&mut s, "elements-pages-csv");

    // Scene 3 starts after the long scene 2: the page of its heading in the layout.
    let pages = s.script_pages().unwrap();
    let page_of = |n: usize| {
        let page = pages.scenes[n].page;
        pages
            .breaks
            .iter()
            .find(|b| b.page == page)
            .map_or_else(|| page.to_string(), |b| b.label.clone())
    };
    assert_eq!(page_of(0), "1");
    assert_eq!(page_of(1), "1");
    // By hand: A4 has 59 lines. Page 1 holds scene 1 and the start of scene 2 (lines 0-9),
    // then 24 of the 70 "Wasser." (two lines each); page 2 holds 30 (no blank line on top);
    // the last 16 and the heading of scene 3 are on page 3.
    assert_eq!(page_of(2), "3");
    assert_eq!(
        rows[3],
        row(["Requisite", "Brief", "offen", "1, 2, 3", "1, 3", "3"])
    );
    // Hut is only on page 1; Mantel is in scenes 1 and 3.
    assert_eq!(rows[1][4], "1");
    assert_eq!(rows[2][4], "1, 3");
}

#[test]
fn an_element_on_the_sheet_and_in_a_look_counts_a_scene_once() {
    let mut s = open("elements-once");

    let rows = rows(&mut s, "elements-once-csv");

    // Mantel is on the sheet of 1 and in the look ANNA wears there.
    assert_eq!(rows[2][1], "Mantel");
    assert_eq!(rows[2][3], "1, 3");
    assert_eq!(rows[2][5], "2");
}

#[test]
fn without_elements_there_is_the_head_only() {
    let dir = dir_of("elements-empty");
    let mut project = Project::new("Test");
    project.scenes = vec![scene("aaaa", "1", "INT. SAAL – TAG", BookState::InBook)];
    klappe_store::save(&dir, &project, Some("INT. SAAL – TAG #1#\n\nHallo.\n")).unwrap();
    let mut s = Session::open(&dir).unwrap();

    let rows = rows(&mut s, "elements-empty-csv");

    assert_eq!(
        rows,
        [[
            "Kategorie",
            "Element",
            "Status",
            "Szenen",
            "Seiten",
            "Szenenzahl"
        ]]
    );
}

#[test]
fn a_book_without_scenes_is_refused() {
    let dir = dir_of("elements-none");
    let mut project = Project::new("Test");
    project.scenes = vec![scene("aaaa", "1", "INT. SAAL – TAG", BookState::NotInBook)];
    klappe_store::save(&dir, &project, Some("")).unwrap();
    let mut s = Session::open(&dir).unwrap();
    let path = dir_of("elements-none-csv").with_extension("csv");

    let result = s.export_report(Report::Elements, ReportFormat::Csv, &path, Language::German);

    assert!(matches!(result, Err(ServiceError::NoBookScenes)));
}

#[test]
fn it_is_a_pdf_and_a_workbook_too() {
    let mut s = open("elements-files");

    for format in [ReportFormat::Pdf, ReportFormat::Ods, ReportFormat::Xlsx] {
        let path = dir_of("elements-file").with_extension(format.name());
        s.export_report(Report::Elements, format, &path, Language::English)
            .unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);

        let magic: &[u8] = match format {
            ReportFormat::Pdf => b"%PDF",
            _ => b"PK",
        };
        assert!(bytes.starts_with(magic), "{}", format.name());
    }
}
