//! The statistics by gender (K-62), read back from the CSV.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::{BookState, Character, FigureColor, Gender, Project, Scene};
use klappe_services::{Language, Report, ReportFormat, Session};

fn dir_of(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);

    dir
}

fn lines(s: &mut Session, name: &str) -> Vec<String> {
    let path = dir_of(name).with_extension("csv");
    s.export_report(
        Report::Statistics,
        ReportFormat::Csv,
        &path,
        Language::German,
    )
    .unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(&path);

    text.lines().map(str::to_owned).collect()
}

/// The rows of the table `title`, up to its blank line.
fn table(csv: &[String], title: &str) -> Vec<String> {
    let at = csv.iter().position(|l| l == title).unwrap();

    csv[at + 1..]
        .iter()
        .take_while(|l| !l.is_empty())
        .cloned()
        .collect()
}

/// ADA and BEA are women, CARL and DAN men, ELI is diverse, FRED states nothing. GUS is a
/// woman who is in no scene.
const GENDERS: [(&str, Option<Gender>); 7] = [
    ("ada", Some(Gender::Female)),
    ("bea", Some(Gender::Female)),
    ("carl", Some(Gender::Male)),
    ("dan", Some(Gender::Male)),
    ("eli", Some(Gender::Diverse)),
    ("fred", None),
    ("gus", Some(Gender::Female)),
];

/// The cues of each scene, and who is in it without a line.
type Casting<'a> = [(&'a str, &'a [&'a str])];

fn open_cast(name: &str, genders: &[(&str, Option<Gender>)], scenes: &Casting) -> Session {
    open_changed(name, genders, scenes, |_| {})
}

/// As `open_cast`, with `change` made to the project before it is saved.
fn open_changed(
    name: &str,
    genders: &[(&str, Option<Gender>)],
    scenes: &Casting,
    change: impl FnOnce(&mut Project),
) -> Session {
    let dir = dir_of(name);
    let mut project = Project::new("Test");
    project.characters = genders
        .iter()
        .map(|(id, gender)| {
            let mut c = Character {
                id: id.to_string(),
                name: id.to_uppercase(),
                short: id[..1].to_uppercase(),
                color: FigureColor::ALL[0],
                ..Default::default()
            };
            c.profile.gender = *gender;

            c
        })
        .collect();

    let mut book = String::new();
    for (i, (cues, silent)) in scenes.iter().enumerate() {
        let number = (i + 1).to_string();
        let mut entry = Scene {
            id: format!("s{number}"),
            number: number.clone(),
            heading: "INT. SAAL – TAG".into(),
            state: BookState::InBook,
            ..Scene::default()
        };
        entry.sheet.characters = silent.iter().map(|id| id.to_string()).collect();
        project.scenes.push(entry);
        book.push_str(&format!("INT. SAAL – TAG #{number}#\n\n{cues}\n\n"));
    }
    change(&mut project);
    klappe_store::save(&dir, &project, Some(&book)).unwrap();

    Session::open(&dir).unwrap()
}

/// Five scenes, see the sums in the tests.
const MIXED: &Casting = &[
    ("ADA\nJa gern.\n\nBEA\nNein.\n\nELI\nHm.", &[]),
    ("CARL\nEins zwei drei.", &["dan"]),
    ("ADA\nHallo.\n\nADA\nNochmal.\n\nFRED\nWer?", &["bea"]),
    ("ADA\nLos.\n\nCARL\nGut.", &[]),
    ("BEA\nDa.", &["ada"]),
];

#[test]
fn the_genders_count_figures_scenes_replies_and_words() {
    let mut s = open_cast("stat-gender", &GENDERS, MIXED);

    let csv = lines(&mut s, "stat-gender-file");

    // In the book: 6 characters (not GUS), 5 scenes, 10 replies, 13 words.
    // female: ADA, BEA; scenes 1, 3, 4, 5; replies 2 + 2 + 1 + 1; words 3 + 2 + 1 + 1.
    // male: CARL, DAN; scenes 2, 4; replies 1 + 1; words 3 + 1.
    // diverse: ELI in scene 1; not stated: FRED in scene 3; one reply of one word each.
    assert_eq!(
        table(&csv, "Geschlecht"),
        [
            "Geschlecht,Figuren,Figuren (%),Szenen,Szenen (%),Repliken,Repliken (%),\
Wörter,Wörter (%)",
            "weiblich,2,\"33,3\",4,\"80,0\",6,\"60,0\",7,\"53,8\"",
            "männlich,2,\"33,3\",2,\"40,0\",2,\"20,0\",4,\"30,8\"",
            "divers,1,\"16,7\",1,\"20,0\",1,\"10,0\",1,\"7,7\"",
            "ohne Angabe,1,\"16,7\",1,\"20,0\",1,\"10,0\",1,\"7,7\"",
        ]
    );
}

#[test]
fn a_scene_counts_for_two_of_one_gender_and_none_of_the_other() {
    let mut s = open_cast("stat-pairs", &GENDERS, MIXED);

    let csv = lines(&mut s, "stat-pairs-file");

    // Women: scene 1 (ELI counts for neither) and 5 (ADA is silent). Scene 3 has two women
    // too, but FRED states nothing. Men: scene 2, where DAN is silent. Scene 4 is mixed.
    assert_eq!(
        table(&csv, "Szenen nach Geschlecht"),
        [
            "Kennzahl,Wert",
            "Szenen mit mindestens zwei Frauen und keinem Mann,2",
            "Szenen mit mindestens zwei Männern und keiner Frau,1",
            "Szenen mit Figuren ohne Angabe,1",
        ]
    );
}

/// A group is as many people as it counts (LH-23): five nuns are two women and more.
#[test]
fn a_group_alone_is_more_than_one() {
    let genders = [("nonnen", Some(Gender::Female)), ("ada", None)];
    let mut s = open_changed(
        "stat-group",
        &genders,
        &[("NONNEN\nAmen.", &[])],
        |project| {
            project.characters[0].group = Some(5);
        },
    );

    let csv = lines(&mut s, "stat-group-file");

    assert_eq!(
        table(&csv, "Szenen nach Geschlecht")[1..],
        [
            "Szenen mit mindestens zwei Frauen und keinem Mann,1",
            "Szenen mit mindestens zwei Männern und keiner Frau,0",
        ]
    );
}

/// WACHTMEISTER speaks but is no character yet: nobody knows whether scene 1 has a man. ALLE
/// is known to be nobody, so scene 2 counts.
#[test]
fn a_name_without_a_character_is_not_stated() {
    let scenes: &Casting = &[
        ("ADA\nJa.\n\nBEA\nNein.\n\nWACHTMEISTER\nHalt.", &[]),
        ("ADA\nJa.\n\nBEA\nNein.\n\nALLE\nHurra.", &[]),
    ];
    let mut s = open_changed("stat-open-name", &GENDERS[..2], scenes, |project| {
        project.not_figures.push("Alle".into());
    });

    let csv = lines(&mut s, "stat-open-name-file");

    assert_eq!(
        table(&csv, "Szenen nach Geschlecht")[1..],
        [
            "Szenen mit mindestens zwei Frauen und keinem Mann,1",
            "Szenen mit mindestens zwei Männern und keiner Frau,0",
            "Szenen mit Figuren ohne Angabe,1",
        ]
    );
}

/// Two entries alike: which of them is which scene is still asked, so nobody knows who speaks.
#[test]
fn a_scene_not_found_in_the_book_is_not_stated() {
    let women: &[&str] = &["ada", "bea"];
    let scenes: &Casting = &[("CARL\nEins.", women), ("CARL\nZwei.", women)];
    let mut s = open_changed("stat-twins", &GENDERS[..3], scenes, |project| {
        for scene in &mut project.scenes {
            scene.number = "7".into();
        }
    });

    let csv = lines(&mut s, "stat-twins-file");

    assert_eq!(
        table(&csv, "Szenen nach Geschlecht")[1..],
        [
            "Szenen mit mindestens zwei Frauen und keinem Mann,0",
            "Szenen mit mindestens zwei Männern und keiner Frau,0",
            "Szenen mit Figuren ohne Angabe,2",
        ]
    );
}

#[test]
fn only_genders_in_the_book_have_a_row() {
    let mut s = open_cast("stat-gender-one", &GENDERS, &[("ADA\nJa.", &[])]);

    let csv = lines(&mut s, "stat-gender-one-file");

    // ADA alone: one woman is no pair, and everyone has stated a gender.
    assert_eq!(
        table(&csv, "Geschlecht")[1..],
        ["weiblich,1,\"100,0\",1,\"100,0\",1,\"100,0\",1,\"100,0\""]
    );
    assert_eq!(
        table(&csv, "Szenen nach Geschlecht")[1..],
        [
            "Szenen mit mindestens zwei Frauen und keinem Mann,0",
            "Szenen mit mindestens zwei Männern und keiner Frau,0",
        ]
    );
}

#[test]
fn without_a_stated_gender_in_the_book_there_is_no_table() {
    // GUS states one, but is in no scene.
    let genders = [("fred", None), ("gus", Some(Gender::Female))];
    let mut s = open_cast("stat-gender-none", &genders, &[("FRED\nJa.", &[])]);

    let csv = lines(&mut s, "stat-gender-none-file");

    assert!(!csv.iter().any(|l| l.contains("Geschlecht")), "{csv:?}");
}

#[test]
fn every_format_and_the_view_hold_the_tables() {
    let mut s = open_cast("stat-gender-formats", &GENDERS, MIXED);
    let titles = ["Gender", "Scenes by gender"];

    for format in ReportFormat::ALL {
        let path = dir_of("stat-gender-formats-file").with_extension(format.name());
        s.export_report(Report::Statistics, format, &path, Language::English)
            .unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);

        // ODS and XLSX are stored zips and CSV is text; a PDF compresses nothing here either.
        let text = String::from_utf8_lossy(&bytes);
        for title in titles {
            assert!(text.contains(title), "{} {title}", format.name());
        }
    }

    let view = s
        .report_tables(Report::Statistics, "", Language::English)
        .unwrap();
    for title in titles {
        assert!(view.iter().any(|t| t.title == title), "{title}");
    }
}
