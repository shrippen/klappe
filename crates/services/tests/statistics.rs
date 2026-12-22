//! The statistics (DB-53) and the dialogue of one character (DB-52): the rows as `services/`
//! works them out, read back from the CSV.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::{BookState, Character, FigureColor, Place, Project, Scene, ScriptLanguage};
use klappe_script::length_text;
use klappe_services::{error_text, Language, Report, ReportFormat, ServiceError, Session};

/// ANNA is also called ANNI; ZED is no character. In 2 the second voice of a dual dialogue is
/// ANNA's. Scene 3 is struck from the book: in the boneyard.
const BOOK: &str =
    "INT. SAAL – TAG #1#\n\nANNA\n(leise)\nHallo.\nNoch eine Zeile.\n\nANNI\nNochmal.\n\n\
BOB\nJa.\n\nEXT. HOF – NACHT #2#\n\nBOB\nEins.\n\nANNA ^\nZwei.\n\nZED\nWer?\n\n\
/*\nEXT. HOF – TAG #3#\n\nBOB\nWeg.\n*/\n";

fn character(id: &str, aliases: &[&str]) -> Character {
    Character {
        id: id.into(),
        name: id.to_uppercase(),
        short: id[..1].to_uppercase(),
        color: FigureColor::ALL[0],
        group: None,
        size_m: None,
        aliases: aliases.iter().map(|a| a.to_string()).collect(),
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

fn open(name: &str) -> Session {
    let dir = dir_of(name);
    let mut project = Project::new("Test");
    project.characters = vec![
        character("bob", &[]),
        character("anna", &["Anni"]),
        character("carl", &[]),
    ];
    project.scenes = vec![
        scene("aaaa", "1", "INT. SAAL – TAG", BookState::InBook),
        scene("bbbb", "2", "EXT. HOF – NACHT", BookState::InBook),
        scene("cccc", "3", "EXT. HOF – TAG", BookState::NotInBook),
    ];
    klappe_store::save(&dir, &project, Some(BOOK)).unwrap();
    let saal = Place {
        id: "saal".into(),
        name: "SAAL".into(),
        variants: Vec::new(),
        location: None,
        group: None,
    };
    klappe_store::save_places(&dir, &[saal]).unwrap();

    Session::open(&dir).unwrap()
}

/// The report's CSV, line by line.
fn lines(s: &mut Session, report: Report, name: &str) -> Vec<String> {
    let path = dir_of(name).with_extension("csv");
    s.export_report(report, ReportFormat::Csv, &path, Language::German)
        .unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(&path);

    text.lines().map(str::to_owned).collect()
}

fn dialogue(s: &mut Session, figure: &str, name: &str) -> Vec<String> {
    let path = dir_of(name).with_extension("csv");
    s.export_dialogue(figure, ReportFormat::Csv, &path, Language::German)
        .unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(&path);

    text.lines().map(str::to_owned).collect()
}

#[test]
fn replies_count_by_name_and_alias_and_the_dual_voice() {
    let mut s = open("stat-figures");

    let csv = lines(&mut s, Report::Statistics, "stat-figures-file");

    let at = csv.iter().position(|l| l == "Figuren").unwrap();
    assert_eq!(
        csv[at + 1],
        "Figur,Szenen mit Dialog,Repliken,Wörter,Anteil am Dialog (%)"
    );
    // ANNA 6 of 8 words, BOB 2: the struck scene's BOB and ZED are not counted.
    assert_eq!(csv[at + 2], "ANNA,2,3,6,\"75,0\"");
    assert_eq!(csv[at + 3], "BOB,2,2,2,\"25,0\"");
    assert_eq!(csv[at + 4], "");
}

#[test]
fn places_and_times_count_scenes_and_length() {
    let mut s = open("stat-places");
    let csv = lines(&mut s, Report::Statistics, "stat-places-file");
    let eighths: Vec<usize> = s
        .script_pages()
        .unwrap()
        .scenes
        .iter()
        .map(|span| span.eighths)
        .collect();

    let places = csv.iter().position(|l| l == "Spielorte").unwrap();
    assert_eq!(
        csv[places + 2..places + 4],
        [
            format!("SAAL,1,{}", length_text(eighths[0])),
            format!("ohne Spielort,1,{}", length_text(eighths[1])),
        ]
    );
    let times = csv.iter().position(|l| l == "Tageszeiten").unwrap();
    assert_eq!(
        csv[times + 2..times + 4],
        [
            format!("TAG,1,{}", length_text(eighths[0])),
            format!("NACHT,1,{}", length_text(eighths[1])),
        ]
    );
}

#[test]
fn the_total_is_the_layouts_length_and_minutes() {
    let mut s = open("stat-total");
    let csv = lines(&mut s, Report::Statistics, "stat-total-file");
    let pages = s.script_pages().unwrap();

    assert_eq!(csv[0], "Gesamtlänge");
    assert_eq!(csv[1], "Seiten,Minuten (geschätzt)");
    assert_eq!(csv[2], format!("{},1 Min.", pages.length));
}

#[test]
fn a_character_has_its_replies_in_book_order() {
    let mut s = open("dialog-anna");

    let csv = dialogue(&mut s, "anna", "dialog-anna-file");

    assert_eq!(
        csv,
        [
            "Szene,Klammer,Dialog",
            "1  INT. SAAL – TAG,(leise),Hallo. Noch eine Zeile.",
            "1  INT. SAAL – TAG,,Nochmal.",
            "2  EXT. HOF – NACHT,,Zwei.",
        ]
    );
}

#[test]
fn dual_dialogue_is_in_both_characters_dialogue() {
    let mut s = open("dialog-bob");

    let csv = dialogue(&mut s, "bob", "dialog-bob-file");

    assert_eq!(
        csv[1..],
        ["1  INT. SAAL – TAG,,Ja.", "2  EXT. HOF – NACHT,,Eins."]
    );
}

#[test]
fn the_choice_lists_who_speaks_most_first() {
    let s = open("dialog-choice");

    let figures = s.dialogue_figures();

    let seen: Vec<(&str, usize)> = figures.iter().map(|f| (f.id.as_str(), f.replies)).collect();
    // CARL says nothing in the book.
    assert_eq!(seen, [("anna", 3), ("bob", 2)]);
}

#[test]
fn the_dialogue_needs_a_character_of_the_project() {
    let mut s = open("dialog-none");
    let path = dir_of("dialog-none-file").with_extension("csv");

    let unknown = s.export_dialogue("nobody", ReportFormat::Csv, &path, Language::German);
    let unchosen = s.export_report(Report::Dialogue, ReportFormat::Csv, &path, Language::German);

    assert!(matches!(unknown, Err(ServiceError::NoCharacter(_))));
    assert!(matches!(unchosen, Err(ServiceError::NoCharacter(_))));
}

#[test]
fn a_book_without_scenes_has_neither() {
    let dir = dir_of("stat-empty");
    let mut project = Project::new("Test");
    project.characters = vec![character("anna", &[])];
    klappe_store::save(&dir, &project, Some("")).unwrap();
    let mut s = Session::open(&dir).unwrap();
    let path = dir_of("stat-empty-file").with_extension("csv");

    let statistics = s.export_report(
        Report::Statistics,
        ReportFormat::Csv,
        &path,
        Language::German,
    );
    let dialogue = s.export_dialogue("anna", ReportFormat::Csv, &path, Language::German);

    for result in [statistics, dialogue] {
        let error = result.unwrap_err();
        assert_eq!(error_text(Language::German, &error), "Keine Szenen im Buch");
        assert_eq!(
            error_text(Language::English, &error),
            "No scenes in the book"
        );
    }
    assert!(s.dialogue_figures().is_empty());
}

#[test]
fn every_format_holds_the_tables() {
    let mut s = open("stat-formats");

    for format in ReportFormat::ALL {
        let path = dir_of("stat-formats-file").with_extension(format.name());
        s.export_report(Report::Statistics, format, &path, Language::English)
            .unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);

        assert!(bytes.len() > 100, "{}", format.name());
        // ODS and XLSX are stored zips and CSV is text; a PDF compresses nothing here either.
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("Total length"), "{}", format.name());
        assert!(text.contains("Most frequent words"), "{}", format.name());
    }
}

/// One scene of the character ANNA with `body` as her cue block, then BOB's two replies.
fn open_one(name: &str, body: &str) -> Session {
    let dir = dir_of(name);
    let mut project = Project::new("Test");
    project.characters = vec![character("anna", &[]), character("bob", &[])];
    project.scenes = vec![scene("aaaa", "1", "INT. SAAL – TAG", BookState::InBook)];
    let book = format!("INT. SAAL – TAG #1#\n\n{body}\n\nBOB\nJa.\n\nBOB\nJa.\n\n");
    klappe_store::save(&dir, &project, Some(&book)).unwrap();

    Session::open(&dir).unwrap()
}

#[test]
fn one_long_reply_outweighs_two_short_ones() {
    let long = "ANNA\nEs war einmal ein sehr langer Satz, der auf einer einzigen Zeile steht.";
    let mut s = open_one("stat-words", long);

    let csv = lines(&mut s, Report::Statistics, "stat-words-file");

    let at = csv.iter().position(|l| l == "Figuren").unwrap();
    assert!(csv[at + 2].starts_with("ANNA,1,1,13,"), "{}", csv[at + 2]);
    assert!(csv[at + 3].starts_with("BOB,1,2,2,"), "{}", csv[at + 3]);
}

#[test]
fn marks_and_notes_are_no_words() {
    let mut s = open_one("stat-plain", "ANNA\n*Laut* [[Regie]] hallo.");

    let csv = lines(&mut s, Report::Statistics, "stat-plain-file");
    let anna = dialogue(&mut s, "anna", "stat-plain-dialog");

    // Two words each: BOB's two replies put him first.
    assert!(csv.iter().any(|l| l.starts_with("ANNA,1,1,2,")), "{csv:?}");
    assert_eq!(anna[1], "1  INT. SAAL – TAG,,Laut hallo.");
}

#[test]
fn a_bracket_in_the_middle_keeps_its_place() {
    let mut s = open_one("stat-mid", "ANNA\nEins.\n(leise)\nZwei.");

    let csv = dialogue(&mut s, "anna", "stat-mid-file");

    assert_eq!(
        csv[1..],
        [
            "1  INT. SAAL – TAG,,Eins.",
            "1  INT. SAAL – TAG,(leise),Zwei."
        ]
    );
}

#[test]
fn a_character_is_found_by_id_name_or_alias() {
    let s = open("dialog-find");

    for given in ["anna", "ANNA", "anni", "Anni"] {
        assert_eq!(s.figure_named(given).as_deref(), Some("anna"), "{given}");
    }
    assert_eq!(s.figure_named("nobody"), None);
}

#[test]
fn a_time_of_day_counts_as_printed() {
    let dir = dir_of("stat-time-marked");
    let marked = "INT. SAAL – *TAG* [[Notiz]]";
    let mut project = Project::new("Test");
    project.scenes = vec![
        scene("aaaa", "1", marked, BookState::InBook),
        scene("bbbb", "2", "EXT. HOF – TAG", BookState::InBook),
    ];
    let book = format!("{marked} #1#\n\nEins.\n\nEXT. HOF – TAG #2#\n\nZwei.\n");
    klappe_store::save(&dir, &project, Some(&book)).unwrap();
    let mut s = Session::open(&dir).unwrap();

    let csv = lines(&mut s, Report::Statistics, "stat-time-marked-file");

    let times = csv.iter().position(|l| l == "Tageszeiten").unwrap();
    assert!(csv[times + 2].starts_with("TAG,2,"), "{:?}", &csv[times..]);
}

/// Title page, section, synopsis, notes and a boneyard do not count. Scene 2 is long and
/// without speech; ANNI is ANNA.
fn counted_book(paragraphs: usize) -> String {
    let long = "Es regnet stark.\n\n".repeat(paragraphs);

    format!(
        "Title: Testbuch\n\n# Akt eins\n\nINT. SAAL – TAG #1#\n\n= Sie reden.\n\n\
Ein Raum. [[Notiz]]\n\nANNA\n(leise)\nHallo da.\n\nANNI\nNochmal.\n\nBOB\nJa. [[Nur Notiz]]\n\n\
EXT. HOF – NACHT #2#\n\n{long}/*\nBOB\nWeg weg weg.\n*/\n\n\
INT. KÜCHE – TAG #3#\n\nBOB\nHallo.\n\nANNA\nJa, gern.\n"
    )
}

/// Paragraphs of scene 2 that make the mean of the two scenes' lengths a half eighth.
const PARAGRAPHS_HALF: usize = 7;

fn open_counted(name: &str, scenes: usize, paragraphs: usize) -> Session {
    let dir = dir_of(name);
    let mut project = Project::new("Test");
    project.characters = vec![character("anna", &["Anni"]), character("bob", &[])];
    let heads = ["INT. SAAL – TAG", "EXT. HOF – NACHT", "INT. KÜCHE – TAG"];
    project.scenes = (0..scenes)
        .map(|i| {
            let id = format!("s{i}");

            scene(&id, &(i + 1).to_string(), heads[i], BookState::InBook)
        })
        .collect();
    let mut book = counted_book(paragraphs);
    if scenes == 2 {
        book.truncate(book.find("INT. KÜCHE").unwrap());
    }
    klappe_store::save(&dir, &project, Some(&book)).unwrap();

    Session::open(&dir).unwrap()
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

fn eighths_of(s: &Session) -> Vec<usize> {
    s.script_pages()
        .unwrap()
        .scenes
        .iter()
        .map(|span| span.eighths)
        .collect()
}

#[test]
fn the_appearances_follow_the_first_reply() {
    let mut s = open_counted("stat-appear", 3, 12);

    let csv = lines(&mut s, Report::Statistics, "stat-appear-file");

    assert_eq!(
        table(&csv, "Auftritte"),
        [
            "Figur,Erster Auftritt,Szenen mit Dialog,Repliken,Wörter der Rede",
            "ANNA,1,2,3,5",
            "BOB,1,2,2,2",
        ]
    );
}

#[test]
fn a_scene_has_its_replies_and_share_of_speech() {
    let mut s = open_counted("stat-scene", 3, 12);

    let csv = lines(&mut s, Report::Statistics, "stat-scene-file");
    let eighths = eighths_of(&s);

    assert_eq!(
        table(&csv, "Szenen"),
        [
            "Nummer,Kopf,Länge (Seiten),Repliken,Anteil Rede (%)".to_owned(),
            format!("1,INT. SAAL – TAG,{},3,71", length_text(eighths[0])),
            format!("2,EXT. HOF – NACHT,{},0,0", length_text(eighths[1])),
            format!("3,INT. KÜCHE – TAG,{},2,100", length_text(eighths[2])),
        ]
    );
}

#[test]
fn the_book_in_figures_with_an_odd_number_of_scenes() {
    let mut s = open_counted("stat-book", 3, 12);

    let csv = lines(&mut s, Report::Statistics, "stat-book-file");
    let eighths = eighths_of(&s);
    assert!(eighths[1] > eighths[0], "scene 2 must be the longest");
    let mut sorted = eighths.clone();
    sorted.sort_unstable();
    let shortest = eighths.iter().position(|e| *e == sorted[0]).unwrap();

    assert_eq!(
        table(&csv, "Buch"),
        [
            "Kennzahl,Wert".to_owned(),
            "Szenen,3".to_owned(),
            "Szenen ohne Rede,1".to_owned(),
            format!("Längste Szene (Seiten),{} (2)", length_text(eighths[1])),
            format!(
                "Kürzeste Szene (Seiten),{} ({})",
                length_text(sorted[0]),
                shortest + 1
            ),
            format!("Mittlere Szene (Seiten),{}", length_text(sorted[1])),
            "Wörter gesamt,63".to_owned(),
            "Wörter in Handlung,38".to_owned(),
            "Wörter in Rede,8".to_owned(),
            "Anteil Rede (%),17".to_owned(),
            "Zeichen gesamt (mit Leerzeichen),306".to_owned(),
        ]
    );
}

#[test]
fn the_median_of_an_even_number_of_scenes_rounds_up() {
    let mut s = open_counted("stat-even", 2, PARAGRAPHS_HALF);

    let csv = lines(&mut s, Report::Statistics, "stat-even-file");
    let eighths = eighths_of(&s);
    assert_ne!(eighths[0] % 2, eighths[1] % 2, "the mean must be a half");

    let median = (eighths[0] + eighths[1]).div_ceil(2);
    assert!(
        table(&csv, "Buch").contains(&format!("Mittlere Szene (Seiten),{}", length_text(median))),
        "{csv:?}"
    );
}

const WORDS_TITLE: &str = "Häufigste Wörter";

/// A one-scene book with `body` after the heading; BOB and ANNA (also ANNI, "Dr. Weber" and
/// "Strauß")
/// are characters, a boneyard holds a word that must not count. Returns the rows of the table
/// of words, header included.
fn word_rows(name: &str, language: Option<ScriptLanguage>, body: &str) -> Vec<String> {
    let dir = dir_of(name);
    let mut project = Project::new("Test");
    project.script.language = language;
    project.characters = vec![
        character("bob", &[]),
        character("anna", &["Anni", "Dr. Weber", "Strauß"]),
    ];
    project.scenes = vec![scene("aaaa", "1", "INT. SAAL – TAG", BookState::InBook)];
    let book = format!("INT. SAAL – TAG #1#\n\n{body}\n\n/*\nSpuk Spuk Spuk Spuk\n*/\n");
    klappe_store::save(&dir, &project, Some(&book)).unwrap();
    let mut s = Session::open(&dir).unwrap();
    let csv = lines(&mut s, Report::Statistics, &format!("{name}-file"));

    table(&csv, WORDS_TITLE)
}

fn rows_of(rows: &[String]) -> Vec<&str> {
    rows.iter().skip(1).map(String::as_str).collect()
}

#[test]
fn german_filler_words_are_not_counted() {
    let rows = word_rows(
        "stat-w-19",
        None,
        "Der Hund und die Katze. Der Hund läuft. Katze läuft.",
    );

    assert_eq!(rows[0], "Wort,Anzahl");
    assert_eq!(&rows_of(&rows)[..3], ["Hund,2", "Katze,2", "läuft,2"]);
    for filler in ["Der", "und", "die"] {
        assert!(!rows.iter().any(|r| r.starts_with(filler)), "{filler}");
    }
}

#[test]
fn english_filler_words_are_not_counted() {
    let rows = word_rows(
        "stat-w-20",
        Some(ScriptLanguage::En),
        "The dog and the cat. The dog walks. cat walks.",
    );

    assert_eq!(&rows_of(&rows)[..3], ["cat,2", "dog,2", "walks,2"]);
    assert!(!rows
        .iter()
        .any(|r| r.starts_with("The") || r.starts_with("and")));
}

#[test]
fn the_language_of_the_project_picks_the_list() {
    let body = "Der Hund and und the Katze. Der Hund and und the Katze.";

    let german = word_rows("stat-w-21", Some(ScriptLanguage::De), body);
    let english = word_rows("stat-w-21b", Some(ScriptLanguage::En), body);

    assert_eq!(&rows_of(&german)[..3], ["and,2", "Hund,2", "Katze,2"]);
    assert_eq!(
        &rows_of(&english)[..4],
        ["Der,2", "Hund,2", "Katze,2", "und,2"]
    );
    assert!(german.iter().all(|r| !r.starts_with("Der,")));
    assert!(english.iter().all(|r| !r.starts_with("and,")));
}

#[test]
fn the_report_language_stands_in_for_a_project_without_one() {
    let dir = dir_of("stat-words-fallback");
    let mut project = Project::new("Test");
    project.scenes = vec![scene("aaaa", "1", "INT. SAAL – TAG", BookState::InBook)];
    klappe_store::save(
        &dir,
        &project,
        Some("INT. SAAL – TAG #1#\n\nDer dog and the dog.\n"),
    )
    .unwrap();
    let mut s = Session::open(&dir).unwrap();
    let path = dir_of("stat-words-fallback-file").with_extension("csv");

    s.export_report(
        Report::Statistics,
        ReportFormat::Csv,
        &path,
        Language::English,
    )
    .unwrap();
    let csv: Vec<String> = std::fs::read_to_string(&path)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();

    let rows = table(&csv, "Most frequent words");
    assert_eq!(&rows[..3], ["Word,Count", "dog,2", "Der,1"]);
}

#[test]
fn names_and_aliases_of_characters_are_not_counted() {
    let rows = word_rows(
        "stat-w-23",
        None,
        "Bob sieht Anna und ANNI. Dr. Weber winkt Fremder.",
    );

    let words: Vec<&str> = rows_of(&rows)
        .iter()
        .map(|r| r.split(',').next().unwrap())
        .collect();
    for name in ["Bob", "Anna", "ANNI", "Anni", "Dr", "Weber"] {
        assert!(!words.contains(&name), "{name}");
    }
    assert!(words.contains(&"Fremder"));
    assert!(words.contains(&"winkt"));
}

#[test]
fn upper_and_lower_case_is_one_word_shown_as_most_written() {
    let rows = word_rows("stat-w-24", None, "Nebel nebel Nebel NEBEL Nebel. nebel");

    assert_eq!(rows_of(&rows)[0], "Nebel,6");
    assert!(!rows.iter().any(|r| r.starts_with("nebel,")));
}

#[test]
fn a_tie_of_spellings_shows_the_first() {
    let rows = word_rows("stat-w-25", None, "nebel Nebel");

    assert_eq!(rows_of(&rows)[0], "nebel,2");
}

#[test]
fn marks_at_the_edge_go_and_hyphen_and_apostrophe_stay() {
    let body =
        "\"Rot-Weiß,\" rief sie. Rot-Weiß! (Rot-Weiß) 'Rot-Weiß' – Rock'n'Roll… Rock’n’Roll?";

    let rows = word_rows("stat-w-26", None, body);

    assert_eq!(&rows_of(&rows)[..2], ["Rot-Weiß,4", "Rock'n'Roll,2"]);
}

#[test]
fn numbers_and_single_letters_are_not_counted() {
    let rows = word_rows("stat-w-27", None, "Haus 42 x 1.000 a Haus Haus3 7:30");

    let words: Vec<&str> = rows_of(&rows)
        .iter()
        .map(|r| r.split(',').next().unwrap())
        .collect();
    for word in ["42", "x", "1.000", "a", "7:30"] {
        assert!(!words.contains(&word), "{word}");
    }
    assert_eq!(&rows_of(&rows)[..2], ["Haus,2", "Haus3,1"]);
}

#[test]
fn the_same_count_is_in_alphabetical_order_folded() {
    let rows = word_rows(
        "stat-w-28",
        None,
        "Zulu Zulu Zulu Beta Beta Äpfel Äpfel alpha alpha",
    );

    assert_eq!(
        &rows_of(&rows)[..4],
        ["Zulu,3", "alpha,2", "Äpfel,2", "Beta,2"]
    );
}

#[test]
fn only_fifty_words_are_listed() {
    let once: String = (0..60)
        .map(|i| {
            format!(
                "wort{}{} ",
                (b'a' + (i / 26) as u8) as char,
                (b'a' + (i % 26) as u8) as char
            )
        })
        .collect();
    let body = once.repeat(2);

    let rows = word_rows("stat-w-29", None, &body);

    assert_eq!(rows.len(), 51);
    assert_eq!(rows[1], "wortaa,2");
    assert_eq!(rows[50], "wortbx,2");
}

#[test]
fn notes_synopses_and_boneyards_are_no_words() {
    let rows = word_rows(
        "stat-w-30",
        None,
        "= Zusammenfassung Plot.\n\nHaus [[Notizwort]] brennt.\n\n# Aktwort",
    );

    let words: Vec<&str> = rows_of(&rows)
        .iter()
        .map(|r| r.split(',').next().unwrap())
        .collect();
    for word in ["Zusammenfassung", "Plot", "Notizwort", "Aktwort", "Spuk"] {
        assert!(!words.contains(&word), "{word}");
    }
    assert!(words.contains(&"Haus"));
    assert!(words.contains(&"brennt"));
}

#[test]
fn every_statistics_report_has_eight_tables() {
    let mut s = open_counted("stat-tables", 3, 12);

    let csv = lines(&mut s, Report::Statistics, "stat-tables-file");

    let titles = [
        "Gesamtlänge",
        "Figuren",
        "Spielorte",
        "Tageszeiten",
        "Auftritte",
        "Szenen",
        "Buch",
        WORDS_TITLE,
    ];
    let at: Vec<usize> = titles
        .iter()
        .map(|t| csv.iter().position(|l| l == t).unwrap())
        .collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]), "{at:?}");
    assert_eq!(
        csv.iter().filter(|l| l.is_empty()).count(),
        titles.len() - 1
    );
}

#[test]
fn a_word_with_an_umlaut_is_no_filler_of_its_plain_form() {
    let rows = word_rows("stat-w-umlaut", None, "schön schön schön schon schon");

    let rows = rows_of(&rows);
    assert!(rows.contains(&"schön,3"), "{rows:?}");
    assert!(!rows.iter().any(|r| r.starts_with("schon")), "{rows:?}");
}

#[test]
fn a_name_with_a_genitive_is_not_counted() {
    let body = "Bobs Hut. Bob's Hut. Bob’s Hut. Annas Hut. Anna's Hut. Annis Hut. Bobsen Hut.";

    let rows = word_rows("stat-w-genitive", None, body);

    let rows = rows_of(&rows);
    assert_eq!(rows[0], "Hut,7");
    assert_eq!(rows[1], "Bobsen,1");
    for name in ["Bobs", "Bob's", "Annas", "Anna's", "Annis"] {
        assert!(
            !rows.iter().any(|r| r.starts_with(&format!("{name},"))),
            "{name}"
        );
    }
}

#[test]
fn the_extension_of_a_cue_is_no_word() {
    let body =
        "ANNA (V.O.)\nHallo hallo.\n\nBOB (O.S.)\nJa.\n\nANNA (CONT'D)\nHallo.\n\nZED (V.O.)\nWer?";

    let rows = word_rows("stat-w-extension", None, body);

    let rows = rows_of(&rows);
    assert_eq!(rows[0], "Hallo,3");
    for extension in ["V.O", "O.S", "CONT'D", "CONT"] {
        assert!(
            !rows.iter().any(|r| r.starts_with(extension)),
            "{extension}"
        );
    }
    assert!(rows.contains(&"ZED,1"), "{rows:?}");
}

#[test]
fn a_name_with_sharp_s_is_not_counted_when_written_with_ss() {
    let body = "STRAUSS\nHallo.\n\nStrauss kommt. Strauß geht.";

    let rows = word_rows("stat-w-sharp-s", None, body);

    let rows = rows_of(&rows);
    for name in ["STRAUSS", "Strauss", "Strauß"] {
        assert!(
            !rows.iter().any(|r| r.starts_with(&format!("{name},"))),
            "{name}: {rows:?}"
        );
    }
}
