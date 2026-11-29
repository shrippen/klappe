//! What the project view and the start page need besides the session: the lists as JSON for
//! QML, the recent projects, and the texts QML sends back parsed (LH-01 to LH-03).

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use klappe_services::{
    read_number, vfx_name, CardState, Field, Language, ProjectCard, QuestionKey, Range,
    ScriptLanguage, ServiceError, Session, Unit,
};
use serde_json::{json, Value};

use crate::fileurl;

/// Projects the start page remembers.
pub const RECENT_MAX: usize = 8;

const STATE_LOADING: &str = "loading";
const STATE_MISSING: &str = "missing";
const CACHE_VAR: &str = "XDG_CACHE_HOME";
const HOME_VAR: &str = "HOME";
const CACHE_FALLBACK: &str = ".cache";
const DATA_FALLBACK: &str = ".local/share";
const CACHE_APP_DIR: &str = "klappe";
const DATA_VAR: &str = "XDG_DATA_HOME";
const DATA_APP_DIR: &str = "klappe";
const EXAMPLES_DIR: &str = "beispiel";
const BLANK_DIR: &str = "entwuerfe";
const HOME_SHORT: &str = "~";

/// `{ scenes, locations, characters, plans, plan }`: lists of plain objects for QML, `plans`
/// those of the scene on view and `plan` the id of the one shown. The colour is the model's
/// role name (`purple`), which Kante's `labelColor` takes as it is. `questions` holds the open
/// questions about the book as the session words them in `language`, scenes first, then the
/// names of the cues, then the place names of the headings:
/// `[{ kind, key, title, ask, answers: [{ number, text }] }]`, `kind` being `scene` (`key` the
/// entry id), `figure` (`key` the cue name) or `place` (`key` the place name), answered by
/// `answerQuestion(kind, key, index)` with the position in `answers`. `vfx` is the checklist
/// of the project, `[{ id, name }]`, each name as it reads in `language` (LH-125). Each of
/// `locations` lists its scripted locations as `places: [{ id, name }]` (D-57).
pub fn project_json(session: &Session, language: Language) -> String {
    let mut value = serde_json::to_value(session.overview()).unwrap_or_default();
    value["questions"] = question_rows(session, language);
    value["vfx"] = vfx_rows(session, language);
    name_places(&mut value);

    // Without a chosen language the layout uses the window's: the form shows that one and
    // saves it only when something changes.
    if value["script"]["language"] == "" {
        value["script"]["language"] = json!(ScriptLanguage::from(language).name());
    }

    value.to_string()
}

/// Gives each location its scripted locations: `places: [{ id, name }]` (D-57).
fn name_places(value: &mut Value) {
    let places = value["places"].as_array().cloned().unwrap_or_default();
    let Some(locations) = value["locations"].as_array_mut() else {
        return;
    };

    for location in locations {
        let here: Vec<Value> = places
            .iter()
            .filter(|p| p["location"] == location["id"])
            .map(|p| json!({ "id": p["id"], "name": p["name"] }))
            .collect();
        location["places"] = Value::Array(here);
    }
}

/// The question kinds of `questions`: written by `question_rows`, read back by `question_key`.
const SCENE_KIND: &str = "scene";
const FIGURE_KIND: &str = "figure";
const PLACE_KIND: &str = "place";

/// The question `kind`/`key` of `questions` names; `None` for an unknown kind.
pub fn question_key(kind: &str, key: String) -> Option<QuestionKey> {
    match kind {
        SCENE_KIND => Some(QuestionKey::Scene(key)),
        FIGURE_KIND => Some(QuestionKey::Figure(key)),
        PLACE_KIND => Some(QuestionKey::Place(key)),
        _ => None,
    }
}

fn vfx_rows(session: &Session, language: Language) -> Value {
    let rows: Vec<_> = session
        .vfx_points()
        .iter()
        .map(|p| json!({ "id": p.id, "name": vfx_name(language, p) }))
        .collect();

    Value::Array(rows)
}

fn question_rows(session: &Session, language: Language) -> Value {
    let rows: Vec<_> = session
        .book_questions(language)
        .into_iter()
        .map(|q| {
            let (kind, key) = match q.key {
                QuestionKey::Scene(id) => (SCENE_KIND, id),
                QuestionKey::Figure(name) => (FIGURE_KIND, name),
                QuestionKey::Place(name) => (PLACE_KIND, name),
            };
            let answers: Vec<_> = q
                .answers
                .iter()
                .map(|a| json!({ "number": a.number, "text": a.text }))
                .collect();

            json!({ "kind": kind, "key": key, "title": q.title, "ask": q.ask, "answers": answers })
        })
        .collect();

    Value::Array(rows)
}

/// Where a scene or a character occurs (D-08): `kind` is `scene` or `character`.
pub fn uses_json(session: &Session, kind: &str, id: &str) -> String {
    let value = match kind {
        "scene" => serde_json::to_value(session.scene_card(id)),
        "character" => serde_json::to_value(session.character_uses(id)),
        _ => return String::from("{}"),
    };

    value.map(|v| v.to_string()).unwrap_or_default()
}

/// What the bridge and the form use for "a single person".
const NO_GROUP: u32 = 0;

/// The head count as the model has it: `None` for a single person.
pub(crate) fn group_of(count: u32) -> Option<u32> {
    match count {
        NO_GROUP => None,
        n => Some(n),
    }
}

/// The diameter typed in the character form (LH-25): blank is the standard size. The session
/// sets the range.
pub fn figure_size(text: &str) -> Result<Option<f64>, ServiceError> {
    if text.trim().is_empty() {
        return Ok(None);
    }

    read_number(Field::Size, text, Unit::Metre, Range::Positive).map(Some)
}

/// Width, depth and room height typed in the location form, `"8,5"` or `"8.5 m"`; the session
/// sets the range.
pub fn sizes(width: &str, depth: &str, height: &str) -> Result<(f64, f64, f64), ServiceError> {
    let width_m = read_number(Field::Width, width, Unit::Metre, Range::Any)?;
    let depth_m = read_number(Field::Depth, depth, Unit::Metre, Range::Any)?;
    let height_m = read_number(Field::RoomHeight, height, Unit::Metre, Range::Any)?;

    Ok((width_m, depth_m, height_m))
}

/// The stored list (a JSON array of folders); anything else reads as empty.
pub fn parse_recent(stored: &str) -> Vec<String> {
    serde_json::from_str(stored).unwrap_or_default()
}

/// `path` first, once, and no more than `RECENT_MAX` in all.
pub fn push_recent(list: &[String], path: &str) -> Vec<String> {
    let mut out = vec![path.to_owned()];
    out.extend(list.iter().filter(|p| p.as_str() != path).cloned());
    out.truncate(RECENT_MAX);
    out
}

/// The list as it is stored.
pub fn recent_store(list: &[String]) -> String {
    serde_json::to_string(list).unwrap_or_default()
}

/// `[{ path, shortPath, name, state }]` for the start page before the cards are read: the
/// folder's name, `loading` while the folder is there and `missing` while it is not.
/// `shortPath` is the path with the home folder as `~` (the tile's tooltip).
pub fn recent_view(list: &[String]) -> String {
    let rows: Vec<_> = list
        .iter()
        .map(|p| {
            let state = if Path::new(p).is_dir() {
                STATE_LOADING
            } else {
                STATE_MISSING
            };
            json!({
                "path": p,
                "shortPath": short_path(p),
                "name": folder_name(p),
                "state": state,
            })
        })
        .collect();

    Value::Array(rows).to_string()
}

/// The same rows with what the cards found: `{ path, shortPath, name, state, scenes, modifiedS,
/// preview }`,
/// `state` being `ready`, `missing` or `unreadable`, `preview` a `file://` URL or empty. `cards`
/// are the first of `list` that are read; the others stay as `recent_view` shows them.
pub fn cards_view(list: &[String], cards: &[ProjectCard]) -> String {
    let Ok(Value::Array(mut rows)) = serde_json::from_str::<Value>(&recent_view(list)) else {
        return String::from("[]");
    };

    for (row, card) in rows.iter_mut().zip(cards) {
        *row = json!({
            "path": card.path.to_string_lossy(),
            "shortPath": short_path(&card.path.to_string_lossy()),
            "name": card.name,
            "state": card_state(card.state),
            "scenes": card.scenes,
            "modifiedS": card.modified_s,
            "preview": card.preview.as_deref().map(fileurl::from_path).unwrap_or_default(),
        });
    }

    Value::Array(rows).to_string()
}

/// `list` without `path`.
pub fn forget_recent(list: &[String], path: &str) -> Vec<String> {
    list.iter()
        .filter(|p| p.as_str() != path)
        .cloned()
        .collect()
}

/// `xdg` as the base if absolute, else `home` joined with `fallback` if absolute; `None` if
/// neither is. Empty and relative values count as unset, or the path would depend on the
/// working directory.
fn base_dir(xdg: Option<OsString>, home: Option<OsString>, fallback: &str) -> Option<PathBuf> {
    let absolute = |v: OsString| Some(PathBuf::from(v)).filter(|p| p.is_absolute());

    xdg.and_then(absolute)
        .or_else(|| home.and_then(absolute).map(|h| h.join(fallback)))
}

/// Where the app keeps what it can make again (previews): `$XDG_CACHE_HOME/klappe`, else
/// `~/.cache/klappe`.
pub fn cache_dir() -> Option<PathBuf> {
    let base = base_dir(
        std::env::var_os(CACHE_VAR),
        std::env::var_os(HOME_VAR),
        CACHE_FALLBACK,
    )?;

    Some(base.join(CACHE_APP_DIR))
}

/// Where the app keeps what the user may change (the example copies): `$XDG_DATA_HOME/klappe`,
/// else `~/.local/share/klappe`.
pub fn data_dir() -> Option<PathBuf> {
    let base = base_dir(
        std::env::var_os(DATA_VAR),
        std::env::var_os(HOME_VAR),
        DATA_FALLBACK,
    )?;

    Some(base.join(DATA_APP_DIR))
}

/// The user's copy of the example in `language`, below `data`: `beispiel/beispiel-de.klappe`.
pub fn example_dir(language: Language, data: &Path) -> PathBuf {
    let name = match language {
        Language::German => "beispiel-de.klappe",
        Language::English => "beispiel-en.klappe",
    };

    data.join(EXAMPLES_DIR).join(name)
}

/// A new project in `data/entwuerfe`, see `Session::create_blank`.
pub fn blank_project(language: Language, data: &Path) -> Result<Session, ServiceError> {
    Session::create_blank(&data.join(BLANK_DIR), language)
}

/// `path` with `home` at its start as `~`; unchanged elsewhere.
fn tilde(path: &str, home: &Path) -> String {
    match Path::new(path).strip_prefix(home) {
        Ok(rest) if rest.as_os_str().is_empty() => HOME_SHORT.to_owned(),
        Ok(rest) => format!("{HOME_SHORT}/{}", rest.to_string_lossy()),
        Err(_) => path.to_owned(),
    }
}

fn short_path(path: &str) -> String {
    match std::env::var_os(HOME_VAR) {
        Some(home) if !home.is_empty() => tilde(path, Path::new(&home)),
        _ => path.to_owned(),
    }
}

fn card_state(state: CardState) -> &'static str {
    match state {
        CardState::Ready => "ready",
        CardState::Missing => STATE_MISSING,
        CardState::Unreadable => "unreadable",
    }
}

fn folder_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use klappe_services::{FigureColor, ProjectEdit};

    fn os(s: &str) -> Option<OsString> {
        Some(OsString::from(s))
    }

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

        let dir = std::env::temp_dir().join(format!("klappe-manage-{name}-{}", std::process::id()));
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

        let value: Value =
            serde_json::from_str(&project_json(&session, Language::English)).unwrap();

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
        let value: Value =
            serde_json::from_str(&project_json(&session, Language::English)).unwrap();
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
        let value: Value =
            serde_json::from_str(&project_json(&session, Language::English)).unwrap();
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

        let value: Value =
            serde_json::from_str(&project_json(&session, Language::English)).unwrap();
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
    fn an_empty_or_relative_home_is_no_base() {
        assert_eq!(base_dir(None, os(""), DATA_FALLBACK), None);
        assert_eq!(base_dir(None, os("home"), DATA_FALLBACK), None);
        assert_eq!(base_dir(None, None, DATA_FALLBACK), None);
    }

    #[test]
    fn an_empty_or_relative_xdg_falls_back_to_home() {
        let want = Some(PathBuf::from("/h/.cache"));

        assert_eq!(base_dir(os(""), os("/h"), CACHE_FALLBACK), want);
        assert_eq!(base_dir(os("rel"), os("/h"), CACHE_FALLBACK), want);
        assert_eq!(
            base_dir(os("/x"), os("/h"), CACHE_FALLBACK),
            Some(PathBuf::from("/x"))
        );
    }

    fn list(paths: &[&str]) -> Vec<String> {
        paths.iter().map(|p| (*p).to_owned()).collect()
    }

    #[test]
    fn the_newest_project_comes_first_once() {
        let recent = push_recent(&list(&["/a", "/b", "/c"]), "/b");

        assert_eq!(recent, list(&["/b", "/a", "/c"]));
    }

    #[test]
    fn only_eight_are_kept() {
        let mut recent = Vec::new();
        for n in 0..RECENT_MAX + 3 {
            recent = push_recent(&recent, &format!("/p{n}"));
        }

        assert_eq!(recent.len(), RECENT_MAX);
        assert_eq!(recent[0], format!("/p{}", RECENT_MAX + 2));
        assert!(!recent.contains(&"/p0".to_owned()));
    }

    #[test]
    fn the_store_round_trips_and_bad_text_is_empty() {
        let recent = list(&["/a", "/b c"]);

        assert_eq!(parse_recent(&recent_store(&recent)), recent);
        assert!(parse_recent("").is_empty());
        assert!(parse_recent("{\"a\":1}").is_empty());
    }

    #[test]
    fn the_view_keeps_folders_that_are_gone_as_missing() {
        let here = env!("CARGO_MANIFEST_DIR");
        let view: Value = serde_json::from_str(&recent_view(&list(&[here, "/gibt/es/nicht"])))
            .unwrap_or_default();

        assert_eq!(view.as_array().map(Vec::len), Some(2));
        assert_eq!(view[0]["name"], "app");
        assert_eq!(view[0]["path"], here);
        assert_eq!(view[0]["state"], STATE_LOADING);
        assert_eq!(view[1]["name"], "nicht");
        assert_eq!(view[1]["state"], STATE_MISSING);
    }

    #[test]
    fn the_cards_replace_the_rows_they_cover() {
        let here = env!("CARGO_MANIFEST_DIR");
        let card = ProjectCard {
            path: PathBuf::from(here),
            name: "Film".into(),
            scenes: 3,
            modified_s: 7,
            preview: Some(PathBuf::from("/cache/a.png")),
            state: CardState::Ready,
        };
        let view: Value =
            serde_json::from_str(&cards_view(&list(&[here, "/gibt/es/nicht"]), &[card]))
                .unwrap_or_default();

        assert_eq!(view[0]["name"], "Film");
        assert_eq!(view[0]["state"], "ready");
        assert_eq!(view[0]["scenes"], 3);
        assert_eq!(view[0]["modifiedS"], 7);
        assert_eq!(view[0]["preview"], "file:///cache/a.png");
        assert_eq!(view[1]["state"], STATE_MISSING);
    }

    #[test]
    fn the_home_folder_is_a_tilde() {
        let home = Path::new("/home/anna");

        assert_eq!(tilde("/home/anna/film/a.klappe", home), "~/film/a.klappe");
        assert_eq!(tilde("/home/anna", home), "~");
        assert_eq!(tilde("/home/annabel/a", home), "/home/annabel/a");
        assert_eq!(tilde("/srv/film", home), "/srv/film");
    }

    #[test]
    fn the_rows_carry_the_short_path() {
        let view: Value =
            serde_json::from_str(&recent_view(&list(&["/gibt/es/nicht"]))).unwrap_or_default();

        assert_eq!(view[0]["shortPath"], "/gibt/es/nicht");
    }

    #[test]
    fn a_blank_project_has_one_scene_with_its_plan_and_is_saved() {
        let data = std::env::current_exe()
            .map(|e| e.with_file_name("manage-blank"))
            .unwrap_or_default();
        let _ = std::fs::remove_dir_all(&data);

        let first = blank_project(Language::German, &data).unwrap();
        let second = blank_project(Language::English, &data).unwrap();

        assert!(first.dir().ends_with("entwuerfe/unbenannt-1.klappe"));
        assert!(second.dir().ends_with("entwuerfe/untitled-1.klappe"));
        assert_eq!(first.project().title, "Unbenannt");
        assert_eq!(first.project().scenes.len(), 1);
        assert!(first.plan().is_some());
        assert!(!first.is_dirty());
        assert!(
            !first.can_undo(),
            "the blank plan must not undo into an empty project"
        );

        let third = blank_project(Language::German, &data).unwrap();
        assert!(third.dir().ends_with("unbenannt-2.klappe"));
        assert_eq!(third.project().title, "Unbenannt 2");
        let _ = std::fs::remove_dir_all(&data);
    }

    #[test]
    fn the_example_copy_lives_in_the_data_folder_by_language() {
        let data = Path::new("/data/klappe");

        assert_eq!(
            example_dir(Language::German, data),
            Path::new("/data/klappe/beispiel/beispiel-de.klappe")
        );
        assert_eq!(
            example_dir(Language::English, data),
            Path::new("/data/klappe/beispiel/beispiel-en.klappe")
        );
    }

    #[test]
    fn a_forgotten_project_leaves_the_list() {
        let rest = forget_recent(&list(&["/a", "/b", "/c"]), "/b");

        assert_eq!(rest, list(&["/a", "/c"]));
    }

    #[test]
    fn lengths_take_commas_and_units() {
        assert_eq!(sizes("8,5", " 12 m ", "2,6").ok(), Some((8.5, 12.0, 2.6)));
        assert!(matches!(
            sizes("8", "breit", "2,6"),
            Err(ServiceError::BadValue {
                field: Field::Depth,
                ..
            })
        ));
        assert!(matches!(
            sizes("8", "5", "hoch"),
            Err(ServiceError::BadValue {
                field: Field::RoomHeight,
                ..
            })
        ));
    }

    /// Audit, Fund 2: no range here (the session sets it), but never NaN or infinity.
    #[test]
    fn lengths_have_no_range_here() {
        assert_eq!(sizes("0", "-3", "0").ok(), Some((0.0, -3.0, 0.0)));
        assert!(sizes("", "1", "1").is_err());
        assert!(sizes("inf", "1", "1").is_err());
        assert!(sizes("8 s", "1", "1").is_err());
        assert!(sizes("1", "1", "").is_err());
    }

    #[test]
    fn colours_go_by_their_role_name() {
        assert_eq!(FigureColor::from_name("purple"), Some(FigureColor::Purple));
        assert_eq!(FigureColor::from_name("magenta"), None);
        assert_eq!(FigureColor::Cyan.name(), "cyan");
    }

    #[test]
    fn the_plans_are_those_of_the_scene_on_view() {
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
        let mut session = Session::open(&dir).unwrap();
        session.copy_plan("Stand 1").unwrap();

        let value: Value =
            serde_json::from_str(&project_json(&session, Language::English)).unwrap();

        assert_eq!(
            value["plans"],
            json!([
                { "id": "plan-a", "name": "Plan A", "shots": 5 },
                { "id": "stand-1", "name": "Stand 1", "shots": 5 },
            ])
        );
        assert_eq!(value["plan"], "stand-1");
    }

    /// LH-25: a blank size field is the standard, a number is metres, anything else is refused.
    #[test]
    fn a_typed_figure_size_is_metres_or_standard() {
        assert_eq!(figure_size("  ").unwrap(), None);
        assert_eq!(figure_size("2,4 m").unwrap(), Some(2.4));
        assert_eq!(figure_size("0.7").unwrap(), Some(0.7));
        assert!(figure_size("gross").is_err());
        assert!(figure_size("-1").is_err());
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
            .map(|e| e.with_file_name("manage-json"))
            .unwrap_or_default();
        let _ = std::fs::remove_dir_all(&dir);
        let mut session = Session::create(&dir, "Film", Language::German).unwrap();
        session
            .edit_project(ProjectEdit::AddLocation {
                name: "Halle".to_owned(),
                width_m: 8.0,
                depth_m: 5.0,
                wall_height_m: 2.6,
                site: None,
            })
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

        let value: Value =
            serde_json::from_str(&project_json(&session, Language::English)).unwrap();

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
        assert_eq!(value["scenes"][0]["sunDate"], "");
        assert_eq!(value["characters"][0]["color"], "red");
        assert_eq!(value["characters"][0]["group"], 12);
        assert_eq!(value["characters"][0]["size"], Value::Null);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_location_names_its_scripted_locations() {
        let mut value = json!({
            "locations": [{ "id": "hof" }, { "id": "saal" }],
            "places": [
                { "id": "burg", "name": "Burg", "location": "hof" },
                { "id": "hof", "name": "Hof", "location": "hof" },
                { "id": "loses", "name": "Loses", "location": "" }
            ]
        });

        name_places(&mut value);

        assert_eq!(
            value["locations"][0]["places"],
            json!([{ "id": "burg", "name": "Burg" }, { "id": "hof", "name": "Hof" }])
        );
        assert_eq!(value["locations"][1]["places"], json!([]));
    }
}
