//! The recipient's name on a screenplay's PDF, one PDF per recipient (K-16).
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::{Casting, Character, Contact, FigureColor, Person, Project};
use klappe_services::{
    error_text, Existing, Language, PrintPart, Recipient, RecipientProblem, SceneNumbers,
    ScriptPrint, ServiceError, Session,
};

fn base_print() -> ScriptPrint {
    ScriptPrint {
        scene_numbers: SceneNumbers::Shown,
        ..Default::default()
    }
}

const BOOK: &str = "Title: Nachtwache\n\nINT. SAAL – TAG\n\nANNA\nHallo.\n\n\
INT. KÜCHE – TAG\n\nBERT\nJa.\n\n";

fn person(id: &str, name: &str, function: &str) -> Person {
    Person {
        id: id.into(),
        name: name.into(),
        department: None,
        function: function.into(),
        agency: "Agentur Nord".into(),
    }
}

/// A saved project `title` with a team of three, one of them cast as Anna.
fn open(name: &str, title: &str) -> (Session, PathBuf) {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&base);
    let dir = base.join("film.klappe");
    let mut project = Project::new(title);
    project.characters = vec![Character {
        id: "anna".into(),
        name: "Anna".into(),
        short: "A".into(),
        color: FigureColor::Red,
        ..Default::default()
    }];
    project.team.persons = vec![
        person("p3", "Zora Quandt", "Ton"),
        person("p1", "Alma Ostwald", "Schauspielerin"),
        person("p2", "Özlem Brandt", ""),
    ];
    project.team.contacts.insert(
        "p1".into(),
        Contact {
            phone: "0151 000111".into(),
            mail: "alma@example.org".into(),
            address: "Hafenweg 3".into(),
        },
    );
    project.team.castings = vec![Casting {
        character: "anna".into(),
        fixed: Some("p1".into()),
        proposed: vec!["p1".into()],
        cast_number: None,
    }];
    klappe_store::save(&dir, &project, Some(BOOK)).unwrap();

    (Session::open(&dir).unwrap(), base.join("out"))
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|n| (*n).to_owned()).collect()
}

fn export(
    s: &mut Session,
    out: &Path,
    list: &[&str],
    existing: Existing,
) -> Result<Vec<PathBuf>, ServiceError> {
    s.export_recipient_pdfs(
        out,
        &names(list),
        (&base_print(), &PrintPart::Book),
        existing,
    )
}

fn file_names(paths: &[PathBuf]) -> Vec<String> {
    paths
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect()
}

fn read(path: &Path) -> String {
    String::from_utf8_lossy(&std::fs::read(path).unwrap()).into_owned()
}

#[test]
fn the_recipients_are_the_team_by_name_with_role_or_function() {
    let (s, _) = open("wm-list", "Nachtwache");

    let list = s.recipients();

    let expected = [
        ("Alma Ostwald", "Anna"),
        ("Özlem Brandt", ""),
        ("Zora Quandt", "Ton"),
    ]
    .map(|(name, note)| Recipient {
        name: name.into(),
        note: note.into(),
    });
    assert_eq!(list, expected);
}

#[test]
fn each_recipient_gets_a_pdf_with_the_name_on_it() {
    let (mut s, out) = open("wm-each", "Nachtwache");

    let list = ["Alma Ostwald", "  ", "Zora Quandt", "Alma  Ostwald"];
    let written = export(&mut s, &out, &list, Existing::Keep).unwrap();

    // The blank and the second Alma are gone.
    assert_eq!(
        file_names(&written),
        [
            "Nachtwache - Alma Ostwald.pdf",
            "Nachtwache - Zora Quandt.pdf"
        ]
    );
    let alma = read(&written[0]);
    assert!(
        alma.contains("(Alma Ostwald) Tj") && !alma.contains("Zora"),
        "{alma}"
    );
    for secret in ["0151", "example.org", "Hafenweg", "Agentur"] {
        assert!(!alma.contains(secret), "{secret}");
    }
}

#[test]
fn file_names_are_safe_and_colliding_ones_numbered() {
    let (mut s, out) = open("wm-names", "Nacht: Teil 1/2.");

    let list = ["A/B", "A?B", "a-b", "Bo..."];
    let written = export(&mut s, &out, &list, Existing::Keep).unwrap();

    assert_eq!(
        file_names(&written),
        [
            "Nacht- Teil 1-2. - A-B.pdf",
            "Nacht- Teil 1-2. - A-B (2).pdf",
            "Nacht- Teil 1-2. - a-b (3).pdf",
            "Nacht- Teil 1-2. - Bo.pdf"
        ]
    );
}

#[test]
fn a_device_name_and_a_very_long_name_still_make_files() {
    let (mut s, out) = open("wm-device", "CON.");
    let long = "Ä".repeat(300);

    let written = export(&mut s, &out, &["Alma", &long], Existing::Keep).unwrap();

    let found = file_names(&written);
    assert_eq!(found[0], "_CON. - Alma.pdf");
    assert!(found[1].len() <= 200, "{}", found[1].len());
}

#[test]
fn existing_files_are_reported_and_kept() {
    let (mut s, out) = open("wm-exists", "Nachtwache");
    std::fs::create_dir_all(&out).unwrap();
    let old = out.join("Nachtwache - Zora Quandt.pdf");
    std::fs::write(&old, "old").unwrap();
    let list = ["Alma Ostwald", "Zora Quandt"];

    let refused = export(&mut s, &out, &list, Existing::Keep).unwrap_err();

    let ServiceError::Recipients(RecipientProblem::Exist(found)) = &refused else {
        panic!("{refused:?}");
    };
    assert_eq!(found, std::slice::from_ref(&old));
    assert!(error_text(Language::English, &refused).contains("Nachtwache - Zora Quandt.pdf"));
    // Nothing is written, also not the free one.
    assert!(!out.join("Nachtwache - Alma Ostwald.pdf").exists());
    assert_eq!(read(&old), "old");

    export(&mut s, &out, &list, Existing::Overwrite).unwrap();
    assert!(read(&old).starts_with("%PDF"));
}

/// A file that turns up after the check is not replaced. A link to nothing stands in for it:
/// the check does not see it. Linux, where the system renames without replacing.
#[cfg(target_os = "linux")]
#[test]
fn a_file_the_check_missed_is_kept() {
    let (mut s, out) = open("wm-missed", "Nachtwache");
    std::fs::create_dir_all(&out).unwrap();
    let late = out.join("Nachtwache - Bo.pdf");
    std::os::unix::fs::symlink(out.join("nowhere"), &late).unwrap();

    let failed = export(&mut s, &out, &["Al", "Bo"], Existing::Keep).unwrap_err();

    assert!(matches!(
        failed,
        ServiceError::Recipients(RecipientProblem::Partly { .. })
    ));
    assert!(late.symlink_metadata().unwrap().is_symlink());
}

#[test]
fn a_failed_file_names_what_was_written() {
    let (mut s, out) = open("wm-failed", "Nachtwache");
    // A folder where the second file belongs.
    std::fs::create_dir_all(out.join("Nachtwache - Bo.pdf")).unwrap();

    let failed = export(&mut s, &out, &["Al", "Bo", "Cy"], Existing::Overwrite).unwrap_err();

    let ServiceError::Recipients(RecipientProblem::Partly {
        written, unwritten, ..
    }) = &failed
    else {
        panic!("{failed:?}");
    };
    assert_eq!(file_names(written), ["Nachtwache - Al.pdf"]);
    assert_eq!(
        file_names(unwritten),
        ["Nachtwache - Bo.pdf", "Nachtwache - Cy.pdf"]
    );
    let text = error_text(Language::English, &failed);
    assert!(text.contains("Al.pdf") && text.contains("Cy.pdf"), "{text}");
}

#[test]
fn sides_and_scenes_carry_the_name_too() {
    let (mut s, out) = open("wm-parts", "Nachtwache");

    for (i, part) in [
        PrintPart::Sides("Anna".into()),
        PrintPart::Scenes("2".into()),
    ]
    .iter()
    .enumerate()
    {
        let dir = out.join(i.to_string());
        let written = s
            .export_recipient_pdfs(
                &dir,
                &names(&["Alma"]),
                (&base_print(), part),
                Existing::Keep,
            )
            .unwrap();
        assert!(read(&written[0]).contains("(Alma) Tj"), "{part:?}");

        let one = dir.join("one.pdf");
        let print = ScriptPrint {
            watermark: Some("Bo".into()),
            ..base_print()
        };
        s.export_part_pdf(&one, &print, part).unwrap();
        assert!(read(&one).contains("(Bo) Tj"), "{part:?}");
    }
}

#[test]
fn a_list_without_a_name_is_refused() {
    let (mut s, out) = open("wm-none", "Nachtwache");

    let refused = export(&mut s, &out, &["", " "], Existing::Keep).unwrap_err();

    assert!(matches!(
        refused,
        ServiceError::Recipients(RecipientProblem::NoName)
    ));
    assert!(!out.exists());
}

#[test]
fn the_print_view_shows_the_name() {
    let (mut s, _) = open("wm-view", "Nachtwache");
    let print = ScriptPrint {
        watermark: Some("Alma Ostwald".into()),
        ..base_print()
    };

    let pages = s.print_pages(&print);

    assert!(pages.iter().all(|p| p.watermark.is_some()));
}

#[test]
fn sides_per_recipient_keep_their_colours() {
    let (mut s, out) = open("wm-sides-colour", "Nachtwache");
    let print = ScriptPrint {
        highlight: vec!["Anna".into()],
        ..base_print()
    };
    let part = PrintPart::Sides("Anna".into());

    let written = s
        .export_recipient_pdfs(&out, &names(&["Al", "Bo"]), (&print, &part), Existing::Keep)
        .unwrap();

    for (path, name) in written.iter().zip(["Al", "Bo"]) {
        let pdf = read(path);
        assert!(pdf.contains("re f Q"), "{pdf}");
        assert!(pdf.contains(&format!("({name}) Tj")), "{pdf}");
    }
}

#[test]
fn a_name_the_pdf_cannot_print_writes_nothing() {
    let (mut s, out) = open("wm-unprintable", "Nachtwache");
    let list = ["Alma", "Иван", "Łukasz", "Ελένη"];

    let refused = export(&mut s, &out, &list, Existing::Keep).unwrap_err();

    let text = error_text(Language::English, &refused);
    assert!(text.contains("Иван") && text.contains("Ελένη"), "{text}");
    assert!(!text.contains("Alma") && !text.contains("Łukasz"), "{text}");
    assert!(!out.exists());

    // One PDF for one name is refused the same way.
    let one = out.join("one.pdf");
    let print = ScriptPrint {
        watermark: Some("Иван".into()),
        ..base_print()
    };
    assert!(s.export_script_pdf(&one, &print).is_err());
    assert!(!one.exists());
}
