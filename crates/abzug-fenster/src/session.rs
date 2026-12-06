//! What the window knows between two clicks: the settings, the card chosen, the volumes
//! found. The bridge calls only this and shows its `View`.
//!
//! ```text
//! QML ─► bridge ─► Session ─┬─► settings.rs (file)      ─► View (JSON for QML)
//!                           ├─► cards.rs, disk.rs (disks)
//!                           ├─► plan.rs (what can start)
//!                           └─► Run ─► offload.rs ─► klappe_abzug
//! ```

use crate::cards::{self, Card};
use crate::disk::{self, CardSize};
use crate::offload;
pub(crate) use crate::offload::{Outcome, Update};
use crate::plan::{self, Plan};
use crate::settings::{config_dir, file_in, OldFile, Settings};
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
    /// What the user is told about the settings file, until a good one is written.
    notice: Option<Notice>,
    /// A copy of the unreadable file is kept with the first write.
    keep_due: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Notice {
    /// The file cannot be read.
    Broken(PathBuf),
    /// There is no file, only a kept copy of one that could not be read.
    Gone(PathBuf),
}

/// A run that may start: the plan as it was at the click.
#[derive(Debug, Clone)]
pub(crate) struct Run(Plan);

impl Run {
    /// Runs it and blocks until it ends; `on_update` sees every step.
    pub(crate) fn go(&self, on_update: &mut dyn FnMut(Update)) -> Outcome {
        offload::offload(&self.0, on_update)
    }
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
    /// `{ kind, path }` with `kind` `broken` or `gone`; empty for nothing to tell.
    pub notice: String,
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
    /// The session of this machine: settings in the system's config folder.
    pub(crate) fn system() -> Self {
        Self::open(config_dir().ok())
    }

    pub(crate) fn open(config: Option<PathBuf>) -> Self {
        let mut notice = None;
        let mut settings = Settings::default();
        if let Some(dir) = config.as_deref() {
            match Settings::load(dir) {
                Ok(loaded) => {
                    // A crash after the copy but before the rename leaves only the copy.
                    notice = Settings::kept_copy(dir).map(Notice::Gone);
                    settings = loaded;
                }
                Err(e) => {
                    // Told; the file stays until the user changes something.
                    eprintln!("klappe-abzug-fenster: {e}");
                    notice = Some(Notice::Broken(file_in(dir)));
                }
            }
        }

        Self {
            config,
            settings,
            found: Vec::new(),
            card: None,
            card_name: String::new(),
            card_size: CardSize { files: 0, bytes: 0 },
            keep_due: matches!(notice, Some(Notice::Broken(_))),
            notice,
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
            notice: self.notice_json(),
        }
    }

    /// The run, if the plan is complete now; the page's `gap` may be older.
    pub(crate) fn begin(&self) -> Option<Run> {
        let plan = self.plan();
        if plan.gap().is_some() {
            return None;
        }

        Some(Run(plan))
    }

    pub(crate) fn template(&self) -> &str {
        &self.settings.template
    }

    fn save(&mut self) {
        let Some(config) = self.config.clone() else {
            return;
        };
        let old = if self.keep_due {
            OldFile::Keep
        } else {
            OldFile::Replace
        };
        // Losing the settings is no reason to stop the offload.
        if let Err(e) = self.settings.save(&config, old) {
            eprintln!("klappe-abzug-fenster: {e}");
            return;
        }
        self.keep_due = false;
        self.notice = None;
    }

    fn notice_json(&self) -> String {
        let (kind, path) = match &self.notice {
            Some(Notice::Broken(path)) => ("broken", path),
            Some(Notice::Gone(path)) => ("gone", path),
            None => return String::new(),
        };

        json!({ "kind": kind, "path": text_of(path) }).to_string()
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

    #[test]
    fn begin_checks_the_plan_at_the_click() {
        let root = scratch("session-begin");
        for name in ["A001", "ssd1", "ssd2"] {
            fs::create_dir_all(root.join(name)).unwrap();
        }
        let mut session = Session::open(None);
        session.choose_card(&root.join("A001"));
        session.add_target(&root.join("ssd1"));
        session.add_target(&root.join("ssd2"));
        assert_eq!(session.view().gap, "");
        assert!(session.begin().is_some());

        // The disk is pulled after the page was drawn.
        fs::remove_dir_all(root.join("ssd2")).unwrap();

        assert!(session.begin().is_none());
    }

    #[test]
    fn a_broken_file_is_told_and_left_alone_until_a_change() {
        let root = scratch("session-broken");
        let file = root.join("config/klappe/abzug-fenster.yaml");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "targets: {\n").unwrap();

        let mut session = Session::open(Some(root.join("config")));
        session.refresh();

        let notice = json_of(&session.view().notice);
        assert_eq!(notice["kind"], "broken");
        assert!(notice["path"]
            .as_str()
            .unwrap()
            .ends_with("abzug-fenster.yaml"));
        assert_eq!(fs::read_to_string(&file).unwrap(), "targets: {\n");

        session.set_template("{karte}");

        let kept = root.join("config/klappe/abzug-fenster.yaml.kaputt");
        assert_eq!(fs::read_to_string(kept).unwrap(), "targets: {\n");
        assert_eq!(
            Session::open(Some(root.join("config"))).template(),
            "{karte}"
        );
        // Written well: nothing to tell any more.
        assert_eq!(session.view().notice, "");
    }

    fn broken_in(name: &str) -> (PathBuf, PathBuf) {
        let root = scratch(name);
        let dir = root.join("config/klappe");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("abzug-fenster.yaml"), "targets: {\n").unwrap();

        (root.join("config"), dir)
    }

    #[test]
    fn a_file_deleted_meanwhile_does_not_stop_saving() {
        let (config, dir) = broken_in("session-deleted");
        let mut session = Session::open(Some(config.clone()));
        fs::remove_file(dir.join("abzug-fenster.yaml")).unwrap();

        session.set_template("{karte}");

        assert_eq!(Session::open(Some(config)).template(), "{karte}");
    }

    #[test]
    fn an_older_kept_copy_is_not_overwritten() {
        let (config, dir) = broken_in("session-older");
        fs::write(dir.join("abzug-fenster.yaml.kaputt"), "old\n").unwrap();
        let mut session = Session::open(Some(config));

        session.set_template("{karte}");

        let read = |name: &str| fs::read_to_string(dir.join(name)).unwrap();
        assert_eq!(read("abzug-fenster.yaml.kaputt"), "old\n");
        assert_eq!(read("abzug-fenster.yaml.kaputt-2"), "targets: {\n");
    }

    #[test]
    fn a_kept_copy_without_a_file_is_told() {
        let (config, dir) = broken_in("session-gone");
        fs::rename(
            dir.join("abzug-fenster.yaml"),
            dir.join("abzug-fenster.yaml.kaputt"),
        )
        .unwrap();

        let notice = json_of(&Session::open(Some(config)).view().notice);

        assert_eq!(notice["kind"], "gone");
        assert!(notice["path"].as_str().unwrap().ends_with(".kaputt"));
    }
}
