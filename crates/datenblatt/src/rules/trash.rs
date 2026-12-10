//! The trash (LF-63): what is deleted and can come back, and restoring.
//!
//! ```text
//! delete   deleted = Some(mark)         hidden, nothing removed
//! restore  deleted = None, new mark     an edit like any other, the later wins in a merge
//! ```
//! Nothing is ever purged from the sheet: a deleted entry stays in the data, only its listing
//! and the files of its media may leave a device (`gone_media`).
//!
//! A child deleted with its parent (same mark) is no entry of its own: it comes with the
//! parent. A child restored out of a deleted parent brings the parent back alone, without
//! its other children: the parent is its container.

use klappe_unterwegs::{Entity, Mark, Now, Reg};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::VfxError;
use crate::model::{Sheet, Slate};
use crate::template::{Field, Label};

/// What a trash entry is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrashKind {
    Project,
    Day,
    Take,
    Splat,
    Lens,
    Filter,
    Field,
}

/// How a trash entry is named.
#[derive(Debug, Clone, PartialEq)]
pub enum TrashName {
    /// Its own name: the day's, `S3` for a splat.
    Text(String),
    /// A take, by its slate; the session writes it in the language (`12/4 T1`).
    Slate(Slate),
}

/// One deleted entry that can still come back.
#[derive(Debug, Clone, PartialEq)]
pub struct TrashEntry {
    pub kind: TrashKind,
    /// The id: a UUID, or the field's id.
    pub key: String,
    pub label: TrashName,
    /// The day a take or splat belongs to.
    pub day: Option<String>,
    pub deleted: Mark,
}

fn entry(kind: TrashKind, key: String, label: TrashName, deleted: Mark) -> TrashEntry {
    TrashEntry {
        kind,
        key,
        label,
        day: None,
        deleted,
    }
}

fn parse_id(key: &str) -> Result<Uuid, VfxError> {
    Uuid::parse_str(key).map_err(|_| VfxError::BadId(key.to_string()))
}

fn gone(kind: &'static str, id: Uuid) -> VfxError {
    VfxError::NotFound { kind, id }
}

fn back(now: Now) -> Reg<Option<Mark>> {
    Reg::new(None, now.mark)
}

/// The mark of a deletion, unless it is the mark of a parent that is hidden itself: that
/// entry comes back with the parent. `parent` is the parent's deletion mark, `None` for a
/// parent that is shown (another device kept it shown, LF-61): the entry is its own.
fn listed(deleted: Option<Mark>, parent: Option<Mark>) -> Option<Mark> {
    let mark = deleted?;

    (parent != Some(mark)).then_some(mark)
}

fn field_name(field: &Field) -> String {
    match &field.label {
        Label::Key(text) | Label::Text(text) => text.clone(),
    }
}

impl Sheet {
    /// The deleted entries that can be restored.
    pub fn trash(&self) -> Vec<TrashEntry> {
        let mut out = Vec::new();
        if !self.shown() {
            if let Some(mark) = listed(self.deleted.v, None) {
                let key = self.id.to_string();
                out.push(entry(
                    TrashKind::Project,
                    key,
                    TrashName::Text(self.project.v.clone()),
                    mark,
                ));
            }
        }
        self.trash_days(&mut out);
        self.trash_in_days(&mut out);
        self.trash_config(&mut out);

        out
    }

    fn trash_days(&self, out: &mut Vec<TrashEntry>) {
        let shown: Vec<Uuid> = self.live_days().iter().map(|d| d.id).collect();
        for day in self.days.iter().filter(|d| !shown.contains(&d.id)) {
            let parent = self.deleted.v.filter(|_| !self.shown());
            if let Some(mark) = listed(day.deleted.v, parent) {
                let key = day.id.to_string();
                out.push(entry(
                    TrashKind::Day,
                    key,
                    TrashName::Text(day.name.v.clone()),
                    mark,
                ));
            }
        }
    }

    fn trash_in_days(&self, out: &mut Vec<TrashEntry>) {
        let shown: Vec<Uuid> = self.live_days().iter().map(|d| d.id).collect();
        let day_of = |id: Uuid| self.days.iter().find(|d| d.id == id);
        let items = self
            .takes
            .iter()
            .map(|t| {
                (
                    TrashKind::Take,
                    t.id,
                    t.day_id,
                    t.deleted.v,
                    TrashName::Slate(t.slate.v.clone()),
                )
            })
            .chain(self.splats.iter().map(|s| {
                let name = TrashName::Text(s.label());
                (TrashKind::Splat, s.id, s.day_id, s.deleted.v, name)
            }));
        for (kind, id, day_id, deleted, label) in items {
            let parent = day_of(day_id);
            let hidden = parent.filter(|d| !shown.contains(&d.id));
            let Some(mark) = listed(deleted, hidden.and_then(|d| d.deleted.v)) else {
                continue;
            };
            let mut item = entry(kind, id.to_string(), label, mark);
            item.day = parent.map(|d| d.name.v.clone());
            out.push(item);
        }
    }

    fn trash_config(&self, out: &mut Vec<TrashEntry>) {
        let lenses = self.lenses.iter().map(|l| {
            (
                TrashKind::Lens,
                l.id.to_string(),
                l.deleted.v,
                l.spec.v.name.clone(),
            )
        });
        let filters = self.filters.iter().map(|f| {
            (
                TrashKind::Filter,
                f.id.to_string(),
                f.deleted.v,
                f.spec.v.name.clone(),
            )
        });
        let fields = self
            .template
            .fields
            .iter()
            .map(|f| (TrashKind::Field, f.id.0.clone(), f.deleted.v, field_name(f)));
        for (kind, key, deleted, label) in lenses.chain(filters).chain(fields) {
            if let Some(mark) = listed(deleted, None) {
                out.push(entry(kind, key, TrashName::Text(label), mark));
            }
        }
    }

    /// Takes a deleted entry back: an edit with the mark of `now`. A take or splat out of a
    /// deleted day brings the day back, a day out of a deleted project the project, each
    /// alone; a day or project brings back what was deleted along with it. Values were never
    /// touched, so a lens or field is back with all of them.
    pub fn restore(&mut self, kind: TrashKind, key: &str, now: Now) -> Result<(), VfxError> {
        match kind {
            TrashKind::Project => self.restore_project(now),
            TrashKind::Day => self.restore_day(parse_id(key)?, now),
            TrashKind::Take | TrashKind::Splat => self.restore_in_day(kind, parse_id(key)?, now),
            TrashKind::Lens => self.restore_lens(parse_id(key)?, now),
            TrashKind::Filter => self.restore_filter(parse_id(key)?, now),
            TrashKind::Field => self.restore_field(key, now),
        }
    }

    fn restore_lens(&mut self, id: Uuid, now: Now) -> Result<(), VfxError> {
        let lens = self
            .lenses
            .iter_mut()
            .find(|l| l.id == id && l.is_deleted());
        lens.ok_or(gone("lens", id))?.deleted = back(now);

        Ok(())
    }

    fn restore_filter(&mut self, id: Uuid, now: Now) -> Result<(), VfxError> {
        let filter = self
            .filters
            .iter_mut()
            .find(|f| f.id == id && f.is_deleted());
        filter.ok_or(gone("filter", id))?.deleted = back(now);

        Ok(())
    }

    fn restore_field(&mut self, key: &str, now: Now) -> Result<(), VfxError> {
        let mut fields = self.template.fields.iter_mut();
        let field = fields.find(|f| f.id.0 == key && f.deleted.v.is_some());
        field
            .ok_or(VfxError::UnknownField(key.to_string()))?
            .deleted = back(now);

        Ok(())
    }

    fn restore_project(&mut self, now: Now) -> Result<(), VfxError> {
        let mark = self.deleted.v.ok_or(gone("project", self.id))?;
        self.deleted = back(now);

        let days: Vec<Uuid> = self
            .days
            .iter()
            .filter(|d| d.deleted.v == Some(mark))
            .map(|d| d.id)
            .collect();
        for day in days {
            self.restore_day(day, now)?;
        }

        Ok(())
    }

    /// The day with what was deleted along with it, and its project if that is deleted.
    fn restore_day(&mut self, id: Uuid, now: Now) -> Result<(), VfxError> {
        let day = self.days.iter_mut().find(|d| d.id == id && d.is_deleted());
        let day = day.ok_or(gone("day", id))?;
        let mark = day.deleted.v;
        day.deleted = back(now);
        self.revive_project(now);

        // Only this day's: a deleted project gives every day, take and splat the same mark.
        let own = |day: Uuid, deleted: Option<Mark>| day == id && deleted == mark;
        for take in self.takes.iter_mut().filter(|t| own(t.day_id, t.deleted.v)) {
            take.deleted = back(now);
        }
        for splat in self
            .splats
            .iter_mut()
            .filter(|s| own(s.day_id, s.deleted.v))
        {
            splat.deleted = back(now);
        }

        Ok(())
    }

    /// A take or splat; its day and project come back alone if they are deleted.
    fn restore_in_day(&mut self, kind: TrashKind, id: Uuid, now: Now) -> Result<(), VfxError> {
        let (name, day) = match kind {
            TrashKind::Take => (
                "take",
                self.takes
                    .iter()
                    .find(|t| t.id == id && t.is_deleted())
                    .map(|t| t.day_id),
            ),
            _ => (
                "splat",
                self.splats
                    .iter()
                    .find(|s| s.id == id && s.is_deleted())
                    .map(|s| s.day_id),
            ),
        };
        let day = day.ok_or(gone(name, id))?;

        self.revive_project(now);
        let day = self.days.iter_mut().find(|d| d.id == day && d.is_deleted());
        if let Some(day) = day {
            day.deleted = back(now);
        }
        self.takes
            .iter_mut()
            .filter(|t| t.id == id)
            .for_each(|t| t.deleted = back(now));
        self.splats
            .iter_mut()
            .filter(|s| s.id == id)
            .for_each(|s| s.deleted = back(now));

        Ok(())
    }

    /// The project is back alone if it is deleted.
    fn revive_project(&mut self, now: Now) {
        if self.is_deleted() {
            self.deleted = back(now);
        }
    }
}
