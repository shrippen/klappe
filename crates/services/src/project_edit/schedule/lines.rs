//! The free lines of the schedule (N-02): move, break, rebuild, costume change and banner,
//! and the project's kept ones.

use klappe_model::{FreeKind, FreeLine, LineTemplate, Project, Strip};

use super::{day_of, version};
use crate::error::ServiceError;
use crate::sheet_time::read_line_duration;

/// A free line as typed: the duration as `45` (minutes) or `1:30`, empty for none.
pub(super) struct Typed<'a> {
    pub(super) note: &'a str,
    pub(super) duration: &'a str,
    pub(super) no_print: bool,
}

impl Typed<'_> {
    fn read(&self) -> Result<FreeLine, ServiceError> {
        Ok(FreeLine {
            note: self.note.trim().to_owned(),
            minutes: read_line_duration(self.duration)?,
            no_print: self.no_print,
        })
    }
}

/// The strip at `at` of a day, as an edit names it.
type Place<'a> = (&'a str, &'a str, usize);

/// `AddLine`: at the end when `at` is past it.
pub(super) fn add(
    project: &mut Project,
    at: Place,
    kind: FreeKind,
    typed: &Typed,
) -> Result<(), ServiceError> {
    let line = typed.read()?;

    insert(project, at, Strip::free(kind, line))
}

/// `EditLine`: nothing for a scene or past the end.
pub(super) fn edit(
    project: &mut Project,
    (schedule, day, at): Place,
    typed: &Typed,
) -> Result<(), ServiceError> {
    let new = typed.read()?;
    let strips = &mut day_of(version(project, schedule)?, day)?.strips;
    if let Some(line) = strips.get_mut(at).and_then(Strip::line_mut) {
        *line = new;
    }

    Ok(())
}

/// `RememberLine`: a line kept already is not kept twice.
pub(super) fn remember(
    project: &mut Project,
    (schedule, day, at): Place,
) -> Result<(), ServiceError> {
    let strips = &day_of(version(project, schedule)?, day)?.strips;
    let Some((kind, line)) = strips.get(at).and_then(Strip::line) else {
        return Ok(());
    };
    let template = LineTemplate {
        kind,
        line: line.clone(),
    };
    if !project.line_templates.contains(&template) {
        project.line_templates.push(template);
    }

    Ok(())
}

/// `InsertLineTemplate`: nothing without a template at `template`.
pub(super) fn from_template(
    project: &mut Project,
    at: Place,
    template: usize,
) -> Result<(), ServiceError> {
    let Some(found) = project.line_templates.get(template) else {
        return Ok(());
    };
    let strip = Strip::free(found.kind, found.line.clone());

    insert(project, at, strip)
}

/// `RemoveLineTemplate`: the lines made from it stay.
pub(super) fn forget(project: &mut Project, template: usize) {
    if template < project.line_templates.len() {
        project.line_templates.remove(template);
    }
}

fn insert(
    project: &mut Project,
    (schedule, day, at): Place,
    strip: Strip,
) -> Result<(), ServiceError> {
    let strips = &mut day_of(version(project, schedule)?, day)?.strips;
    strips.insert(at.min(strips.len()), strip);

    Ok(())
}
