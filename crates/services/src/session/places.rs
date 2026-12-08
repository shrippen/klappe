//! The scripted locations against the book (DB-51): the place names of the scene headings no
//! scripted location is called by, and the user's answer for each.
//!
//! The answer is written to `orte.toml` at once, from the file as it is on disk: another
//! program (the TUI beside the window) may have changed it, and the answer changes only what
//! it touches. It is one undo step that carries its entry, not the places: undo and redo
//! change only that entry in the file as it is (`save_answer_step`, `place_file.rs`).
//! The list of scripted locations (D-21) writes it the same way: a change of one scripted
//! location is one undo step that carries its entry. Nothing else writes the file: a save
//! leaves it alone.

use klappe_model::Place;

use super::questions::Answered;
use super::undo::AnswerDelta;
use super::Session;
use crate::answer_way::Way;
use crate::book;
use crate::error::ServiceError;
use crate::field::Field;
use crate::place_file::PlaceDelta;
use crate::places::{self, PendingPlace, PlaceChoice, PlaceEdit};
use crate::script_refs;

/// Undo step of `resolve_place`.
pub(super) const RESOLVE_STEP: &str = "ResolvePlace";
/// Undo steps of `edit_place` and `remove_place`.
const EDIT_STEP: &str = "EditPlace";
const REMOVE_STEP: &str = "RemovePlace";

/// One line of the dialog for an unknown place name: a new scripted location, another spelling of
/// one, or the new name of one. Surfaces show the lines and hand back the position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceAnswer {
    /// Name of the scripted location for `Variant` and `Rename`; empty for `Create`.
    pub name: String,
    pub choice: PlaceChoice,
}

impl Session {
    /// The place names of the headings no scripted location is called by (DATENMODELL principle 6)
    /// and that `settle_book` has not made scripted locations: those that could be mixed up with
    /// another name or location, or with a location the headings no longer name.
    pub fn pending_places(&self) -> &[PendingPlace] {
        &self.pending_places
    }

    /// The answers to the question about the place name `name`: new scripted location; for each
    /// scripted location the headings no longer name, its rename and its variant; for each other
    /// its variant. Empty when there is no such question.
    pub fn place_answers(&self, name: &str) -> Vec<PlaceAnswer> {
        if !self.pending_places.iter().any(|p| p.name == name) {
            return Vec::new();
        }

        let answer = |id: &str, choice: PlaceChoice| {
            let name = self.places.iter().find(|p| p.id == id)?.name.clone();

            Some(PlaceAnswer { name, choice })
        };
        let create = PlaceAnswer {
            name: String::new(),
            choice: PlaceChoice::Create,
        };
        let unused = places::unused(&self.places, &self.script);
        let renames = unused
            .iter()
            .filter_map(|id| answer(id, PlaceChoice::Rename(id.clone())));
        let variants = unused
            .iter()
            .chain(
                self.places
                    .iter()
                    .map(|p| &p.id)
                    .filter(|id| !unused.contains(id)),
            )
            .filter_map(|id| answer(id, PlaceChoice::Variant(id.clone())));

        std::iter::once(create)
            .chain(renames)
            .chain(variants)
            .collect()
    }

    /// Answers the question about the place name `name` with line `index` of `place_answers`.
    /// A question that is gone is no error: the disk is taken and the questions refreshed.
    pub fn answer_place(&mut self, name: &str, index: usize) -> Result<Answered, ServiceError> {
        let answers = self.place_answers(name);
        if answers.is_empty() {
            return self.reload_places().map(|()| Answered::Gone);
        }

        let Some(answer) = answers.into_iter().nth(index) else {
            return Err(ServiceError::NoPlaceAnswer(index));
        };

        self.resolve_place(name, answer.choice)
    }

    /// Settles the place name `name`: a new scripted location, a variant of one, or the new name
    /// of one. One undo step, written to `orte.toml` at once. A question that is gone (another program
    /// answered it, or a backup came back) is no error: the disk is taken, the questions are
    /// refreshed and the question disappears.
    pub fn resolve_place(
        &mut self,
        name: &str,
        choice: PlaceChoice,
    ) -> Result<Answered, ServiceError> {
        if !self.pending_places.iter().any(|p| p.name == name) {
            return self.reload_places().map(|()| Answered::Gone);
        }

        let delta = self.rewrite_places(|disk| {
            let before = disk.clone();
            match places::decide(disk, name, &choice) {
                true => PlaceDelta::of(&before, &choice, disk),
                false => None,
            }
        })?;
        let Some(delta) = delta else {
            return self.reload_places().map(|()| Answered::Gone);
        };

        let (scene, shown) = self.ids_on_view();
        self.commit_answer(
            self.project.clone(),
            RESOLVE_STEP,
            AnswerDelta::Place(delta),
        );
        self.follow_scene(scene, shown);

        Ok(Answered::Step)
    }

    /// Makes the place names that cannot be mixed up (`places::clear`) scripted locations: the
    /// way `resolve_place` does it, written to `orte.toml` at once, from the file on disk, but
    /// as one batch. The caller commits the step.
    pub(super) fn make_clear_places(&mut self) -> Result<Vec<PlaceDelta>, ServiceError> {
        let names = places::clear(&self.places, &self.script);
        if names.is_empty() {
            return Ok(Vec::new());
        }
        // A file that cannot be read is no reason to refuse a save: the names stay questions.
        if klappe_store::load_places(&self.dir).is_err() {
            return Ok(Vec::new());
        }

        let deltas = self.rewrite_places(|disk| {
            let mut deltas = Vec::new();
            for name in &names {
                let before = disk.clone();
                if !places::decide(disk, name, &PlaceChoice::Create) {
                    continue;
                }
                deltas.extend(PlaceDelta::of(&before, &PlaceChoice::Create, disk));
            }

            (!deltas.is_empty()).then_some(deltas)
        })?;

        Ok(deltas.unwrap_or_default())
    }

    /// Changes scripted location `id` as the list of scripted locations says (D-21): its name,
    /// other spellings and shooting location. A name the headings use and the edit drops stays
    /// as a spelling. One undo step, written to `orte.toml` at once like an answer.
    pub fn edit_place(&mut self, id: &str, edit: &PlaceEdit) -> Result<(), ServiceError> {
        if let Some(location) = &edit.location {
            if self.project.location(location).is_none() {
                return Err(ServiceError::NoLocation(location.clone()));
            }
        }

        // The file as it is now, not the session's copy: it may be older.
        let disk = klappe_store::load_places(&self.dir)?;
        let Some(before) = disk.iter().find(|p| p.id == id).cloned() else {
            self.reload_places()?;
            return Err(ServiceError::Gone);
        };
        let after = places::edited(&disk, &self.script, id, edit).map_err(|value| {
            ServiceError::BadValue {
                field: Field::Name,
                value,
            }
        })?;
        if after == before {
            return Ok(());
        }

        self.write_place(PlaceDelta::Edited { before, after }, EDIT_STEP)
    }

    /// `edit_place` that also renames the place in the book (K-30): every heading `id` is called
    /// by (its name or a spelling) names `edit.name` afterwards, and the list of spellings is
    /// empty; `edit.variants` is not looked at. Only the place of a heading changes. The list
    /// and the book change in one undo step. Returns how many headings name the place.
    pub fn edit_place_in_book(
        &mut self,
        id: &str,
        edit: &PlaceEdit,
    ) -> Result<usize, ServiceError> {
        if let Some(location) = &edit.location {
            if self.project.location(location).is_none() {
                return Err(ServiceError::NoLocation(location.clone()));
            }
        }

        // The file as it is now, not the session's copy: it may be older.
        let disk = klappe_store::load_places(&self.dir)?;
        let Some(before) = disk.iter().find(|p| p.id == id).cloned() else {
            self.reload_places()?;
            return Err(ServiceError::Gone);
        };
        let headings = places::headings_of(&before, &self.script);
        let name = edit.name.split_whitespace().collect::<Vec<_>>().join(" ");
        let text = script_refs::place_text(self.script_text(), &before, &name)
            .unwrap_or_else(|| self.script_text().to_owned());

        // The spellings are checked against the renamed book: none of them is named any more.
        let renamed = klappe_script::parse(&text);
        let own = PlaceEdit {
            name,
            variants: Vec::new(),
            location: edit.location.clone(),
            group: edit.group.clone(),
        };
        let after =
            places::edited(&disk, &renamed, id, &own).map_err(|value| ServiceError::BadValue {
                field: Field::Name,
                value,
            })?;
        if after == before && text == self.script_text() {
            return Ok(headings);
        }

        let delta = PlaceDelta::Edited { before, after };
        self.save_place_delta(&delta, Way::Apply)?;

        // The register follows the headings, as it does after typing them.
        let mut next = self.project.clone();
        book::plan(&next, &renamed).apply(&mut next);
        let (scene, shown) = self.ids_on_view();
        self.commit_script_answer(next, &text, EDIT_STEP, AnswerDelta::Place(delta));
        self.follow_scene(scene, shown);

        Ok(headings)
    }

    /// How many headings of the book name place `id`, by its name or a spelling.
    pub fn place_headings(&self, id: &str) -> usize {
        self.places
            .iter()
            .find(|p| p.id == id)
            .map_or(0, |p| places::headings_of(p, &self.script))
    }

    /// Whether `edit_place` would take `edit` for place `id`: the name and the spellings are
    /// neither empty, nor given twice, nor another place's, as `orte.toml` has them now.
    pub fn place_edit_ok(&self, id: &str, edit: &PlaceEdit) -> bool {
        let Ok(disk) = klappe_store::load_places(&self.dir) else {
            return false;
        };

        places::edited(&disk, &self.script, id, edit).is_ok()
    }

    /// Takes scripted location `id` out of the list; refused while a heading names it. One undo
    /// step, written to `orte.toml` at once.
    pub fn remove_place(&mut self, id: &str) -> Result<(), ServiceError> {
        let disk = klappe_store::load_places(&self.dir)?;
        let Some(place) = disk.iter().find(|p| p.id == id).cloned() else {
            self.reload_places()?;
            return Err(ServiceError::Gone);
        };
        let headings = places::headings_of(&place, &self.script);
        if headings > 0 {
            return Err(ServiceError::PlaceInUse { headings });
        }

        self.write_place(PlaceDelta::Removed(place), REMOVE_STEP)
    }

    /// Takes the shooting location `location` from every scripted location that names it
    /// (D-56), written to `orte.toml` at once like a list edit. The entries it changed, for the
    /// undo step of the delete that caused it; empty when none names it.
    pub(super) fn unlink_places(
        &mut self,
        location: &str,
    ) -> Result<Vec<PlaceDelta>, ServiceError> {
        let deltas = self.rewrite_places(|disk| {
            let mut deltas = Vec::new();
            for place in disk
                .iter_mut()
                .filter(|p| p.location.as_deref() == Some(location))
            {
                let before = place.clone();
                place.location = None;
                deltas.push(PlaceDelta::Edited {
                    before,
                    after: place.clone(),
                });
            }

            (!deltas.is_empty()).then_some(deltas)
        })?;

        Ok(deltas.unwrap_or_default())
    }

    /// Writes `delta` to `orte.toml` as it is on disk and keeps it as undo step `step`.
    fn write_place(&mut self, delta: PlaceDelta, step: &str) -> Result<(), ServiceError> {
        self.save_place_delta(&delta, Way::Apply)?;

        let (scene, shown) = self.ids_on_view();
        self.commit_answer(self.project.clone(), step, AnswerDelta::Place(delta));
        self.follow_scene(scene, shown);

        Ok(())
    }

    /// Applies a place delta or takes it back (an answer's undo or redo, a list edit): its entry in
    /// `orte.toml`, in the file as it is on disk.
    pub(super) fn save_place_delta(
        &mut self,
        delta: &PlaceDelta,
        way: Way,
    ) -> Result<(), ServiceError> {
        self.rewrite_places(|disk| {
            delta.run(disk, way);
            Some(())
        })
        .map(|_| ())
    }

    /// The one way `orte.toml` is written: reads it from disk, lets `change` alter it, writes it,
    /// takes it as the session's places and recomputes the open questions. `change` returning
    /// `None` leaves the file alone.
    fn rewrite_places<T>(
        &mut self,
        change: impl FnOnce(&mut Vec<Place>) -> Option<T>,
    ) -> Result<Option<T>, ServiceError> {
        // The file as it is now, not the session's copy: it may be older.
        let mut disk = klappe_store::load_places(&self.dir)?;
        let Some(done) = change(&mut disk) else {
            return Ok(None);
        };
        klappe_store::save_places(&self.dir, &disk)?;

        self.places = disk;
        self.refresh_places();

        Ok(Some(done))
    }

    /// The scripted locations as `orte.toml` held them when last read or written.
    pub fn places(&self) -> &[Place] {
        &self.places
    }

    /// Takes the scripted locations from `orte.toml`: the file is their only source.
    pub(super) fn reload_places(&mut self) -> Result<(), ServiceError> {
        self.places = klappe_store::load_places(&self.dir)?;
        self.refresh_places();

        Ok(())
    }

    /// Asks the headings which place names are open, changing nothing.
    pub(super) fn refresh_places(&mut self) {
        self.pending_places = places::pending(&self.places, &self.script);
    }
}
