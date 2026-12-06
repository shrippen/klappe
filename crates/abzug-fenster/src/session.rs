//! What the window knows between two clicks: the settings, the card chosen, the volumes
//! found. The bridge calls it and shows its `View`.
//!
//! ```text
//! QML ─► bridge ─► Session ─┬─► settings.rs (file)      ─► View (JSON for QML)
//!                           ├─► cards.rs, disk.rs (disks)
//!                           ├─► plan.rs (what can start)
//!                           └─► offload.rs (the run) ─► klappe_abzug
//! ```

use crate::cards::{self, Card};
use crate::disk::{self, CardSize};
use crate::plan::{self, Plan};
use crate::settings::Settings;
use jiff::Zoned;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const DAY_FORMAT: &str = "%Y-%m-%d";

pub(crate) struct Session {
    /// Where the settings live; `None` when the system has no config folder (nothing is kept).
    config: Option<PathBuf>,
    settings: Settings,
    found: Vec<Card>,
    card: Option<PathBuf>,
    card_name: String,
    card_size: CardSize,
}

/// Everything the page shows, as JSON text for QML.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct View {
    pub cards: String,
    pub card: String,
    pub targets: String,
    pub preview: String,
    pub project: String,
    /// The catalogue key of what keeps the run from starting; empty when it can start.
    pub gap: String,
}

fn name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn text_of(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

impl Session {
    pub(crate) fn open(config: Option<PathBuf>) -> Self {
        // A file that cannot be read gives the defaults; the next change writes it anew.
        let settings = config
            .as_deref()
            .and_then(|dir| Settings::load(dir).ok())
            .unwrap_or_default();

        Self {
            config,
            settings,
            found: Vec::new(),
            card: None,
            card_name: String::new(),
            card_size: CardSize { files: 0, bytes: 0 },
        }
    }

    /// Looks for volumes again. Keeps the card chosen while it is there; otherwise the first
    /// volume found stands ready (it is never started by itself).
    pub(crate) fn refresh(&mut self) {
        self.found = cards::detect();
        if self.card.as_deref().is_some_and(Path::is_dir) {
            return;
        }
        let first = self.found.first().cloned();
        match first {
            Some(card) => self.choose_card(&card.path),
            None => self.card = None,
        }
    }

    pub(crate) fn choose_card(&mut self, path: &Path) {
        self.card = Some(path.to_path_buf());
        self.card_name = name_of(path);
        self.card_size = disk::card_size(path);
    }

    pub(crate) fn set_card_name(&mut self, name: &str) {
        self.card_name = name.to_string();
    }

    pub(crate) fn add_target(&mut self, path: &Path) {
        let text = text_of(path);
        if self.settings.targets.contains(&text) {
            return;
        }
        self.settings.targets.push(text);
        self.save();
    }

    pub(crate) fn remove_target(&mut self, index: usize) {
        if index >= self.settings.targets.len() {
            return;
        }
        self.settings.targets.remove(index);
        self.save();
    }

    pub(crate) fn set_template(&mut self, text: &str) {
        self.settings.template = text.to_string();
        self.save();
    }

    pub(crate) fn set_project(&mut self, path: Option<&Path>) {
        self.settings.project = path.map(text_of);
        self.save();
    }

    /// What a run would offload now.
    pub(crate) fn plan(&self) -> Plan {
        Plan {
            card: self.card.clone(),
            card_name: self.card_name.clone(),
            targets: self.settings.targets.iter().map(PathBuf::from).collect(),
            template: self.settings.template.clone(),
            project: self.settings.project.as_ref().map(PathBuf::from),
        }
    }

    pub(crate) fn view(&self) -> View {
        let plan = self.plan();

        View {
            cards: self.cards_json(),
            card: self.card_json(),
            targets: self.targets_json(&plan),
            preview: self.preview_json(),
            project: self.project_json(&plan),
            gap: plan.gap().map(|g| g.key().to_string()).unwrap_or_default(),
        }
    }

    pub(crate) fn template(&self) -> &str {
        &self.settings.template
    }

    fn save(&self) {
        let Some(config) = &self.config else {
            return;
        };
        // Losing the settings is no reason to stop the offload.
        if let Err(e) = self.settings.save(config) {
            eprintln!("klappe-abzug-fenster: {e}");
        }
    }

    fn cards_json(&self) -> String {
        let list: Vec<Value> = self
            .found
            .iter()
            .map(|c| json!({ "name": c.name, "path": text_of(&c.path) }))
            .collect();

        Value::Array(list).to_string()
    }

    fn card_json(&self) -> String {
        let Some(path) = &self.card else {
            return "null".to_string();
        };

        json!({
            "path": text_of(path),
            "name": self.card_name,
            "files": self.card_size.files,
            "bytes": self.card_size.bytes,
        })
        .to_string()
    }

    fn targets_json(&self, plan: &Plan) -> String {
        let list: Vec<Value> = plan
            .targets
            .iter()
            .map(|t| {
                json!({
                    "path": text_of(t),
                    "free": disk::free_bytes(t),
                    "missing": !t.is_dir(),
                })
            })
            .collect();

        Value::Array(list).to_string()
    }

    fn preview_json(&self) -> String {
        let template = &self.settings.template;
        let day = Zoned::now().strftime(DAY_FORMAT).to_string();

        json!({
            "example": plan::example(template, &self.card_name, &day),
            "fault": plan::template_fault(template),
        })
        .to_string()
    }

    fn project_json(&self, plan: &Plan) -> String {
        let Some(project) = &plan.project else {
            return "null".to_string();
        };

        json!({ "path": text_of(project), "valid": plan::is_project(project) }).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testdir::scratch;
    use std::fs;

    fn json_of(text: &str) -> Value {
        serde_json::from_str(text).unwrap()
    }

    #[test]
    fn a_new_session_has_no_card_and_a_gap() {
        let config = scratch("session-new");

        let view = Session::open(Some(config)).view();

        assert_eq!(view.card, "null");
        assert_eq!(view.gap, "gap.card");
        assert_eq!(json_of(&view.targets), json!([]));
    }

    #[test]
    fn a_chosen_card_shows_its_name_and_size() {
        let root = scratch("session-card");
        fs::create_dir_all(root.join("A001/DCIM")).unwrap();
        fs::write(root.join("A001/DCIM/C1.MP4"), [0u8; 40]).unwrap();
        let mut session = Session::open(None);

        session.choose_card(&root.join("A001"));

        let card = json_of(&session.view().card);
        assert_eq!(card["name"], "A001");
        assert_eq!(card["files"], 1);
        assert_eq!(card["bytes"], 40);
    }

    #[test]
    fn targets_template_and_project_are_kept_over_a_restart() {
        let root = scratch("session-keep");
        let config = root.join("config");
        let mut session = Session::open(Some(config.clone()));
        session.add_target(&root.join("ssd1"));
        session.add_target(&root.join("ssd2"));
        session.add_target(&root.join("ssd1"));
        session.set_template("{datum}/{karte}/{pfad}");
        session.set_project(Some(&root.join("film")));

        let again = Session::open(Some(config));

        assert_eq!(
            again.plan().targets,
            vec![root.join("ssd1"), root.join("ssd2")]
        );
        assert_eq!(again.template(), "{datum}/{karte}/{pfad}");
        assert_eq!(again.plan().project, Some(root.join("film")));
    }

    #[test]
    fn a_target_that_is_gone_is_marked() {
        let root = scratch("session-missing");
        fs::create_dir_all(root.join("ssd1")).unwrap();
        let mut session = Session::open(None);
        session.add_target(&root.join("ssd1"));
        session.add_target(&root.join("ssd2"));

        let targets = json_of(&session.view().targets);

        assert_eq!(targets[0]["missing"], false);
        assert_eq!(targets[1]["missing"], true);
        assert_eq!(targets[1]["free"], Value::Null);
    }

    #[test]
    fn removing_a_target_drops_it_from_the_file_too() {
        let root = scratch("session-remove");
        let config = root.join("config");
        let mut session = Session::open(Some(config.clone()));
        session.add_target(&root.join("a"));
        session.add_target(&root.join("b"));

        session.remove_target(0);
        session.remove_target(5);

        assert_eq!(
            Session::open(Some(config)).plan().targets,
            vec![root.join("b")]
        );
    }

    #[test]
    fn a_bad_template_shows_inline_and_blocks_the_start() {
        let mut session = Session::open(None);
        session.set_template("{nope}");

        let view = session.view();

        assert_eq!(json_of(&view.preview)["fault"], "syntax");
        assert_eq!(view.gap, "gap.card");
    }

    #[test]
    fn the_example_follows_the_template_and_the_card() {
        let root = scratch("session-example");
        fs::create_dir_all(root.join("B002")).unwrap();
        let mut session = Session::open(None);
        session.choose_card(&root.join("B002"));
        session.set_template("{karte}/{pfad}");

        let preview = json_of(&session.view().preview);

        assert_eq!(preview["example"], "B002/…");
        assert_eq!(preview["fault"], Value::Null);
    }

    #[test]
    fn a_project_without_projekt_toml_is_invalid() {
        let root = scratch("session-project");
        fs::create_dir_all(root.join("film")).unwrap();
        let mut session = Session::open(None);

        session.set_project(Some(&root.join("film")));
        assert_eq!(json_of(&session.view().project)["valid"], false);

        fs::write(root.join("film/projekt.toml"), "").unwrap();
        assert_eq!(json_of(&session.view().project)["valid"], true);
    }
}
