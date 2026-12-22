//! Edits of the blocked times (Sperrzeiten, N-51) of persons and shooting locations.

use klappe_model::{Blocked, Project};

use super::team::check_person;
use crate::error::ServiceError;
use crate::field::Field;

/// Whose blocked times an edit changes.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub enum BlockedOwner {
    Person(String),
    Location(String),
}

/// Edits of one owner's list, which is kept by first day; `index` is a place in it. Refused:
/// an unknown owner or place, days or hours that end before they begin.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub enum BlockedEdit {
    AddBlocked {
        owner: BlockedOwner,
        blocked: Blocked,
    },
    ChangeBlocked {
        owner: BlockedOwner,
        index: usize,
        blocked: Blocked,
    },
    RemoveBlocked {
        owner: BlockedOwner,
        index: usize,
    },
}

/// What the edits of blocked times do.
pub(super) fn apply(project: &mut Project, edit: &BlockedEdit) -> Result<(), ServiceError> {
    match edit {
        BlockedEdit::AddBlocked { owner, blocked } => change(project, owner, |list| {
            list.push(checked(blocked)?);
            Ok(())
        }),
        BlockedEdit::ChangeBlocked {
            owner,
            index,
            blocked,
        } => change(project, owner, |list| {
            *list.get_mut(*index).ok_or(ServiceError::Gone)? = checked(blocked)?;
            Ok(())
        }),
        BlockedEdit::RemoveBlocked { owner, index } => change(project, owner, |list| {
            if *index >= list.len() {
                return Err(ServiceError::Gone);
            }
            list.remove(*index);
            Ok(())
        }),
    }
}

/// Runs `edit` on the list of `owner` and puts it in order again.
fn change(
    project: &mut Project,
    owner: &BlockedOwner,
    edit: impl FnOnce(&mut Vec<Blocked>) -> Result<(), ServiceError>,
) -> Result<(), ServiceError> {
    let mut list = match owner {
        BlockedOwner::Person(id) => {
            check_person(project, id)?;
            project.team.blocked.get(id).cloned().unwrap_or_default()
        }
        BlockedOwner::Location(id) => project
            .location(id)
            .map(|l| l.blocked.clone())
            .ok_or_else(|| ServiceError::NoLocation(id.clone()))?,
    };
    edit(&mut list)?;
    list.sort_by(|a, b| (&a.from, &a.start, &a.to).cmp(&(&b.from, &b.start, &b.to)));

    match owner {
        // A person without any has no entry, as the file has none.
        BlockedOwner::Person(id) if list.is_empty() => {
            project.team.blocked.remove(id);
        }
        BlockedOwner::Person(id) => {
            project.team.blocked.insert(id.clone(), list);
        }
        BlockedOwner::Location(id) => {
            if let Some(location) = project.locations.iter_mut().find(|l| l.id == *id) {
                location.blocked = list;
            }
        }
    }

    Ok(())
}

/// `blocked` with its words trimmed and empty hours left out, once it is a span of time.
fn checked(blocked: &Blocked) -> Result<Blocked, ServiceError> {
    let time = |t: &Option<String>| {
        t.as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
    };
    let blocked = Blocked {
        from: blocked.from.trim().to_owned(),
        to: blocked.to.trim().to_owned(),
        start: time(&blocked.start),
        end: time(&blocked.end),
        title: blocked.title.trim().to_owned(),
    };

    if !blocked.has_valid_days() {
        return Err(ServiceError::BadValue {
            field: Field::Date,
            value: format!("{} – {}", blocked.from, blocked.to),
        });
    }
    if !blocked.has_valid_hours() {
        let shown = |t: &Option<String>| t.clone().unwrap_or_default();
        return Err(ServiceError::BadValue {
            field: Field::Time,
            value: format!("{} – {}", shown(&blocked.start), shown(&blocked.end)),
        });
    }

    Ok(blocked)
}
