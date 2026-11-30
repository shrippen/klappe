use std::path::PathBuf;

use klappe_services::{FigureColor, Language, ProjectEdit, QuestionKey, ScriptLanguage, Session};
use serde_json::{json, Value};

use super::*;

/// A test's project folder, removed when the test ends.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A session whose register holds "1 Keller" and "2 Hof" against a book that numbers them
/// the other way round: both entries are asked about. Its folder goes with the `Scratch`.
fn asked(name: &str) -> (Session, Scratch) {
    // Tests run in parallel: two with one name would share and clear one folder.
    static NAMES: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
    let mut names = NAMES.lock().unwrap_or_else(|e| e.into_inner());
    assert!(
        !names.iter().any(|n| n == name),
        "folder name {name} used twice"
    );
    names.push(name.to_owned());
    drop(names);

    let dir = std::env::temp_dir().join(format!("klappe-overview-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    klappe_services::copy_example(Language::German, &dir).unwrap();
    std::fs::write(
        dir.join("drehbuch.fountain"),
        "INT. HOF – NACHT #1#\n\nEin Hund bellt.\n\nINT. KELLER – NACHT #2#\n\nWasser tropft.\n",
    )
    .unwrap();
    let entry = |id: &str, number: &str, heading: &str| {
        format!("[[szene]]\nid = \"{id}\"\nart = \"scene\"\nnumber = \"{number}\"\nheading = \"{heading}\"\n\n")
    };
    let register =
        entry("aaaa", "1", "INT. KELLER – NACHT") + &entry("bbbb", "2", "INT. HOF – NACHT");
    std::fs::write(dir.join("szenen.toml"), register).unwrap();
    let _ = std::fs::remove_dir_all(dir.join("szenen"));

    (Session::open(&dir).unwrap(), Scratch(dir))
}

/// A project without `[script] language` shows the window's language, as the layout
/// uses it; a chosen one stays.

#[test]
fn the_form_shows_the_effective_script_language() {
    let (mut session, _scratch) = asked("lang");
    session.set_script_setup(klappe_services::ScriptSetup::default());

    fn shown(session: &Session, language: Language) -> Value {
        serde_json::from_str(&project_json(session, language)).unwrap()
    }
    assert_eq!(
        shown(&session, Language::English)["script"]["language"],
        "en"
    );
    assert_eq!(
        shown(&session, Language::German)["script"]["language"],
        "de"
    );

    session.set_script_setup(klappe_services::ScriptSetup {
        language: Some(ScriptLanguage::De),
        ..klappe_services::ScriptSetup::default()
    });
    assert_eq!(
        shown(&session, Language::English)["script"]["language"],
        "de"
    );
}

#[test]
fn the_open_questions_are_listed_worded() {
    let (session, _scratch) = asked("list");

    let value: Value = serde_json::from_str(&project_json(&session, Language::English)).unwrap();

    let questions = value["questions"].as_array().unwrap();
    let scenes: Vec<_> = questions.iter().filter(|q| q["kind"] == "scene").collect();
    assert_eq!(scenes.len(), 2, "{questions:?}");
    assert!(scenes[0]["ask"]
        .as_str()
        .unwrap()
        .contains("INT. KELLER – NACHT"));
    assert_eq!(scenes[0]["answers"].as_array().map(Vec::len), Some(3));
    assert_eq!(scenes[0]["answers"][0]["text"], "INT. HOF – NACHT");
    assert_eq!(scenes[0]["answers"][0]["number"], "1");
    assert_eq!(
        scenes[0]["answers"][2]["text"],
        Language::English.text("book.none")
    );
}

/// Review of PR 298: every listed question finds its way back to the session by kind and key.
#[test]
fn each_listed_question_names_its_key() {
    let (session, _scratch) = asked("keys");
    let value: Value = serde_json::from_str(&project_json(&session, Language::English)).unwrap();
    let keys: Vec<_> = value["questions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| {
            question_key(
                q["kind"].as_str().unwrap(),
                q["key"].as_str().unwrap().into(),
            )
        })
        .collect();
    let asked: Vec<_> = session
        .book_questions(Language::English)
        .into_iter()
        .map(|q| Some(q.key))
        .collect();

    assert_eq!(keys, asked);
    assert_eq!(question_key("other", "x".into()), None);
}

#[test]
fn the_open_place_questions_follow_the_scenes() {
    let (session, _scratch) = asked("places");
    let value: Value = serde_json::from_str(&project_json(&session, Language::English)).unwrap();
    let questions = value["questions"].as_array().unwrap();
    let places: Vec<_> = questions.iter().filter(|q| q["kind"] == "place").collect();

    assert_eq!(places.len(), 2, "{questions:?}");
    assert_eq!(places[0]["key"], "HOF");
    assert_eq!(
        places[0]["title"],
        Language::English.text("book.placeTitle")
    );
    assert_eq!(places[0]["answers"][0]["text"], "New scripted location HOF");
    let last_scene = questions.iter().rposition(|q| q["kind"] == "scene");
    let first_place = questions.iter().position(|q| q["kind"] == "place");
    assert!(last_scene < first_place, "scenes first");
}

#[test]
fn the_open_figure_questions_sit_between_scenes_and_places() {
    let (_, scratch) = asked("figures");
    let book = "INT. HOF – NACHT #1#\n\nEin Hund bellt.\n\nSTIMME\nKomm.\n\n\
                    INT. KELLER – NACHT #2#\n\nWasser tropft.\n";
    std::fs::write(scratch.0.join("drehbuch.fountain"), book).unwrap();
    let session = Session::open(&scratch.0).unwrap();

    let value: Value = serde_json::from_str(&project_json(&session, Language::English)).unwrap();
    let kinds: Vec<_> = value["questions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| q["kind"].as_str().unwrap())
        .collect();

    let first = kinds.iter().position(|k| *k == "figure").unwrap();
    let place = kinds.iter().position(|k| *k == "place").unwrap();
    assert!(first < place, "{kinds:?}");
    assert!(kinds[..first].iter().all(|k| *k == "scene"), "{kinds:?}");
    assert_eq!(
        question_key("figure", "STIMME".into()),
        Some(QuestionKey::Figure("STIMME".into()))
    );
}

#[test]
fn the_plans_are_those_of_the_scene_on_view() {
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
    let mut session = Session::open(&dir).unwrap();
    session.copy_plan("Stand 1").unwrap();

    let value: Value = serde_json::from_str(&project_json(&session, Language::English)).unwrap();

    assert_eq!(
        value["plans"],
        json!([
            { "id": "plan-a", "name": "Plan A", "shots": 5 },
            { "id": "stand-1", "name": "Stand 1", "shots": 5 },
        ])
    );
    assert_eq!(value["plan"], "stand-1");
}

/// The card of a scene and the scenes of a character reach QML as plain JSON (D-08).
#[test]
fn uses_carry_the_card_and_the_scenes() {
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
    let session = Session::open(&dir).unwrap();

    let card: Value = serde_json::from_str(&uses_json(&session, "scene", "m4djbtj6")).unwrap();
    assert_eq!(card["time"], "TAG");
    assert_eq!(card["cast"][0]["id"], "elisabeth");
    assert_eq!(card["cast"][0]["cues"], 1);

    let scenes: Value =
        serde_json::from_str(&uses_json(&session, "character", "burgvogt")).unwrap();
    assert_eq!(scenes[0]["number"], "12");
    assert_eq!(scenes[0]["cues"], 1);

    assert_eq!(uses_json(&session, "location", "x"), "{}");
}

#[test]
fn the_project_lists_carry_what_the_view_shows() {
    // Next to the test binary, in the target folder.
    let dir = std::env::current_exe()
        .map(|e| e.with_file_name("overview-json"))
        .unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    let mut session = Session::create(&dir, "Film", Language::German).unwrap();
    let venue = klappe_services::Venue::Indoor;
    session
        .add_location("Halle", venue, (8.0, 5.0), 2.6, None)
        .unwrap();
    session
        .edit_project(ProjectEdit::AddScene {
            number: "1".to_owned(),
            heading: "INT. HALLE".to_owned(),
            location: Some("halle".to_owned()),
        })
        .unwrap();
    session
        .edit_project(ProjectEdit::AddCharacter {
            name: "Anna".to_owned(),
            short: "A".to_owned(),
            color: FigureColor::Red,
            group: Some(12),
            size_m: None,
        })
        .unwrap();

    let value: Value = serde_json::from_str(&project_json(&session, Language::English)).unwrap();

    assert_eq!(
        value["plans"][0],
        json!({ "id": "plan-a", "name": "Plan A", "shots": 0 })
    );
    assert_eq!(value["plan"], "plan-a");
    assert_eq!(value["scenes"][0]["locationName"], "Halle");
    assert_eq!(value["scenes"][0]["number"], "1");
    assert_eq!(value["locations"][0]["scenes"], 1);
    assert_eq!(value["locations"][0]["width"], 8.0);
    assert_eq!(value["locations"][0]["height"], 2.6);
    assert_eq!(value["locations"][0]["latitude"], Value::Null);
    assert_eq!(value["locations"][0]["north"], 0.0);
    assert_eq!(value["locations"][0]["places"], json!([]));
    assert_eq!(value["scenes"][0]["sunDate"], "");
    assert_eq!(value["characters"][0]["color"], "red");
    assert_eq!(value["characters"][0]["group"], 12);
    assert_eq!(value["characters"][0]["size"], Value::Null);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The colour goes to the pages by its role name (`project_json`).
#[test]
fn colours_go_by_their_role_name() {
    use klappe_services::FigureColor;

    assert_eq!(FigureColor::from_name("purple"), Some(FigureColor::Purple));
    assert_eq!(FigureColor::from_name("magenta"), None);
    assert_eq!(FigureColor::Cyan.name(), "cyan");
}
