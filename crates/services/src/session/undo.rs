use std::sync::atomic::{AtomicU64, Ordering};

use klappe_model::Project;

use super::book::register_moved;
use super::outside::{FIGURES_FILE, REGISTER_FILE};
use super::Session;
use crate::answer_way::Way;
use crate::error::ServiceError;
use crate::figure_file::FigureDelta;
use crate::place_file::PlaceDelta;

/// Undo keeps this many steps (LH-06 asks for no fixed limit within a session; this only
/// guards memory on very long sessions).
const UNDO_LIMIT: usize = 500;

static EDITS: AtomicU64 = AtomicU64::new(0);

/// A number no state has had before: one count for all sessions, so opening another project
/// never repeats one.
pub(super) fn next_edit() -> u64 {
    EDITS.fetch_add(1, Ordering::Relaxed)
}

/// The entry of `figuren.toml` or `orte.toml` an answer wrote.
#[derive(Debug, Clone)]
pub(super) enum AnswerDelta {
    Figure(FigureDelta),
    Place(PlaceDelta),
    /// The entries of one batch of answers (`settle_book`): one undo step.
    Many(Vec<AnswerDelta>),
}

/// A state an undo goes back to: the project, and the screenplay text when the step changed
/// it too (a rename in the project also renames in the text, as one step).
#[derive(Debug)]
pub(super) struct Snapshot {
    project: Project,
    script: Option<String>,
    /// What the step that made this state's successor did (`AddObject`); empty if unnamed.
    step: String,
    /// The entry of `figuren.toml` or `orte.toml` that step wrote, if it answered a question
    /// about a cue or a place name (DB-50, DB-51).
    answer: Option<AnswerDelta>,
}

/// The name of an edit for the undo tooltip: its variant (`Move { .. }` is `Move`). The app
/// turns it into words (`step.<name>`).
pub(super) fn step_name(edit: &impl std::fmt::Debug) -> String {
    format!("{edit:?}")
        .chars()
        .take_while(|c| c.is_alphanumeric())
        .collect()
}

impl Session {
    pub(super) fn commit(&mut self, next: Project) {
        self.commit_step(next, "");
    }

    /// Like `commit`; undo and redo name the step `step`.
    pub(super) fn commit_step(&mut self, next: Project, step: &str) {
        self.commit_with(next, None, step);
    }

    /// Like `commit`, and the screenplay becomes `script`; undo restores both.
    pub(super) fn commit_script(&mut self, next: Project, script: &str, step: &str) {
        let before = self.script_text().to_owned();

        self.commit_with(next, Some(before), step);
        self.set_script_text(script);
    }

    /// Like `commit_step`, for the answer to a cue or a place name: undo and redo write
    /// `answer` again or take it back in its file.
    pub(super) fn commit_answer(&mut self, next: Project, step: &str, answer: AnswerDelta) {
        self.commit_step(next, step);
        if let Some(last) = self.undo.last_mut() {
            last.answer = Some(answer);
        }
    }

    /// Like `commit_script`, and the step also wrote `answer` to its file: undo and redo write
    /// it again or take it back, together with the text.
    pub(super) fn commit_script_answer(
        &mut self,
        next: Project,
        script: &str,
        step: &str,
        answer: AnswerDelta,
    ) {
        self.commit_script(next, script, step);
        if let Some(last) = self.undo.last_mut() {
            last.answer = Some(answer);
        }
    }

    fn commit_with(&mut self, next: Project, script: Option<String>, step: &str) {
        let project = std::mem::replace(&mut self.project, next);
        self.undo.push(Snapshot {
            project,
            script,
            step: step.to_owned(),
            answer: None,
        });
        if self.undo.len() > UNDO_LIMIT {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.project_changed = true;
        self.edits = next_edit();
        self.touch();
        self.forget_cut_lanes();
        if self
            .undo
            .last()
            .is_some_and(|s| s.project.words != self.project.words)
        {
            self.apply_words();
        }
        if self
            .undo
            .last()
            .is_some_and(|s| register_moved(&s.project, &self.project))
        {
            self.refresh_pending();
        }
    }

    /// The title in the project and in every undo state, so undoing an earlier step does not
    /// bring the old title back.
    pub(super) fn set_title(&mut self, title: &str) {
        self.project.title = title.to_owned();
        for state in self.undo.iter_mut().chain(self.redo.iter_mut()) {
            state.project.title = title.to_owned();
        }
        self.touch();
    }

    pub(super) fn touch(&mut self) {
        self.dirty = true;
        self.unbacked = true;
    }

    /// The view stays with the scene `id` if the (new) project has it, else it starts over.
    pub(super) fn follow_scene(&mut self, id: Option<String>, plan: Option<String>) {
        let index = id.and_then(|id| self.project.scenes.iter().position(|s| s.id == id));
        let Some(index) = index else {
            self.scene = self.scene.min(self.project.scenes.len().saturating_sub(1));
            self.plan = 0;
            self.time_s = 0.0;
            self.selected_shot = None;
            return;
        };

        if index != self.scene {
            self.scene = index;
            self.plan = 0;
        }

        // Plans come and go too (add, snapshot, delete, undo): stay with the one on view.
        let plan_index = plan.and_then(|id| {
            self.scene()
                .and_then(|s| s.plans.iter().position(|p| p.id == id))
        });
        match plan_index {
            Some(index) => self.plan = index,
            None => {
                self.plan = 0;
                self.time_s = 0.0;
                self.selected_shot = None;
            }
        }
        self.keep_view_valid();
    }

    /// Scene and plan indices of the view fit the (new) project again.
    pub(super) fn keep_view_valid(&mut self) {
        if self.scene >= self.project.scenes.len() {
            self.scene = 0;
        }
        if self.scene().is_none_or(|s| self.plan >= s.plans.len()) {
            self.plan = 0;
        }

        // Undo and redo can take the selected shot away.
        let selected_is_gone = self.selected_shot.as_deref().is_some_and(|id| {
            self.plan()
                .is_none_or(|p| !p.shots.iter().any(|s| s.id == id))
        });
        if selected_is_gone {
            self.selected_shot = None;
        }
    }

    /// Names the state of the plan on view: it changes with every edit, undo and redo and with
    /// the scene or plan shown, not with the selection or the playhead, so what is drawn from
    /// the plan is out of date when it does. Another list of versions taken from outside
    /// changes it too: the print preview is drawn from it.
    pub fn edits(&self) -> u64 {
        self.edits
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// What undo takes back: the name of the step; `None` for no step or an unnamed one.
    pub fn undo_step(&self) -> Option<&str> {
        named(self.undo.last())
    }

    /// What redo does again, named as `undo_step`.
    pub fn redo_step(&self) -> Option<&str> {
        named(self.redo.last())
    }

    pub fn undo(&mut self) {
        let Some(previous) = self.undo.pop() else {
            return;
        };
        let step = previous.step.clone();
        let answer = previous.answer.clone();
        let on_view = self.scene().map(|s| s.id.clone());
        let plan_on_view = self.plan().map(|p| p.id.clone());
        let mut current = self.swap(previous);
        current.step = step;
        current.answer.clone_from(&answer);
        self.disk_step = answer.map(|a| (a, Way::Revert));
        let moved = register_moved(&current.project, &self.project);
        let reworded = current.project.words != self.project.words;
        self.redo.push(current);
        self.project_changed = true;
        self.edits = next_edit();
        self.touch();
        self.follow_scene(on_view, plan_on_view);
        self.forget_cut_lanes();
        self.end_stale_look();
        if reworded {
            self.apply_words();
        }
        if moved {
            self.refresh_pending();
        }
    }

    pub fn redo(&mut self) {
        let Some(next) = self.redo.pop() else {
            return;
        };
        let step = next.step.clone();
        let answer = next.answer.clone();
        let on_view = self.scene().map(|s| s.id.clone());
        let plan_on_view = self.plan().map(|p| p.id.clone());
        let mut current = self.swap(next);
        current.step = step;
        current.answer.clone_from(&answer);
        self.disk_step = answer.map(|a| (a, Way::Apply));
        let moved = register_moved(&current.project, &self.project);
        let reworded = current.project.words != self.project.words;
        self.undo.push(current);
        self.project_changed = true;
        self.edits = next_edit();
        self.touch();
        self.follow_scene(on_view, plan_on_view);
        self.forget_cut_lanes();
        self.end_stale_look();
        if reworded {
            self.apply_words();
        }
        if moved {
            self.refresh_pending();
        }
    }

    /// Writes what undo or redo left: the register, and for the answer to a cue or a place
    /// name only its entry (`save_answer_step`). For the terminal; the window has no
    /// register to write on undo.
    pub fn save_answer(&mut self) -> Result<(), ServiceError> {
        let before = self.before(REGISTER_FILE)?;
        klappe_store::save_register(&self.dir, &self.project.scenes)?;
        self.rebase(REGISTER_FILE, before)?;

        self.save_answer_step()
    }

    /// After undo or redo of the answer to a cue or a place name: its entry in `figuren.toml`
    /// or `orte.toml`, taken back or done again in the file as it is on disk (another program
    /// may have changed the rest); then what answers added to `figuren.toml` is adopted. Undo
    /// of anything else leaves the files alone.
    pub fn save_answer_step(&mut self) -> Result<(), ServiceError> {
        // The delta stays until the file is written: a failed read or write keeps it for the
        // next try (`run` leaves an entry already (not) there as it is).
        // Taken first: a take-over by `before` clears the history and with it the step.
        let step = self.disk_step.clone();
        if let Some((delta, way)) = step {
            self.write_answer(&delta, way)?;
        }
        self.disk_step = None;

        self.adopt_figures()
    }

    /// Writes the entry of `delta` (each of a batch) to its file, in `way`.
    fn write_answer(&mut self, delta: &AnswerDelta, way: Way) -> Result<(), ServiceError> {
        match delta {
            AnswerDelta::Figure(delta) => {
                let before = self.before(FIGURES_FILE)?;
                self.save_figure_delta(delta, way)?;
                self.rebase(FIGURES_FILE, before)
            }
            AnswerDelta::Place(delta) => self.save_place_delta(delta, way),
            AnswerDelta::Many(deltas) => deltas.iter().try_for_each(|d| self.write_answer(d, way)),
        }
    }

    /// Changes the project as it is and as every undo and redo step holds it, without a step of
    /// its own: what the file gave the session (DB-50) must not vanish with an undo.
    pub(super) fn in_every_state(&mut self, change: impl Fn(&mut Project)) {
        change(&mut self.project);
        for step in self.undo.iter_mut().chain(self.redo.iter_mut()) {
            change(&mut step.project);
        }
    }

    /// Makes `step` the state and returns the one it replaces, for the other stack.
    fn swap(&mut self, step: Snapshot) -> Snapshot {
        // The export paper, the screenplay setup, its head and foot, the format checks and the
        // autocorrection are
        // settings, not edits: undo and redo keep the current ones.
        let (paper, script) = (self.project.paper, self.project.script);
        let checks = self.project.format_checks;
        let autocorrect = self.project.autocorrect;
        let page_lines = self.project.page_lines.clone();
        let project = std::mem::replace(&mut self.project, step.project);
        self.project.paper = paper;
        self.project.script = script;
        self.project.format_checks = checks;
        self.project.autocorrect = autocorrect;
        self.project.page_lines = page_lines;
        let script = step.script.map(|text| {
            let now = self.script_text().to_owned();
            self.set_script_text(&text);
            now
        });

        Snapshot {
            project,
            script,
            step: String::new(),
            answer: None,
        }
    }
}

fn named(step: Option<&Snapshot>) -> Option<&str> {
    step.map(|s| s.step.as_str()).filter(|s| !s.is_empty())
}
