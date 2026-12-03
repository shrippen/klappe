//! The other names of a character and the cues that are no character (DB-50), as the
//! character manager changes them. A name belongs to one character or to none: a name taken
//! elsewhere is refused, as when renaming.

use klappe_model::{same_character_name, Project};

use crate::error::ServiceError;
use crate::field::Field;

/// The other names of characters and the cues that are no character (DB-50).
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub enum NameEdit {
    /// Marks a cue as no character (DB-50), as `ALLE`: the book stops asking for it. Refused
    /// when a character answers to it.
    AddNotFigure { name: String },
    /// Takes the mark away: the book asks for the cue again.
    RemoveNotFigure { name: String },
}

pub(super) fn apply(project: &mut Project, edit: &NameEdit) -> Result<(), ServiceError> {
    match edit {
        NameEdit::AddNotFigure { name } => add_not_figure(project, name),
        NameEdit::RemoveNotFigure { name } => {
            remove_not_figure(project, name);
            Ok(())
        }
    }
}

/// Gives the character `id` the other names `aliases`, trimmed. Refused: an empty one, the
/// character's own name, one given twice, one another character answers to, one marked as no
/// character.
pub(super) fn set_aliases(
    project: &mut Project,
    id: &str,
    aliases: &[String],
) -> Result<(), ServiceError> {
    let Some(own) = project.character(id) else {
        return Err(ServiceError::NoCharacter(id.to_owned()));
    };

    let mut kept: Vec<String> = Vec::new();
    for alias in aliases.iter().map(|a| a.trim()) {
        let taken = alias.is_empty()
            || same_character_name(alias, &own.name)
            || kept.iter().any(|k| same_character_name(k, alias))
            || is_called_by_other(project, alias, id);
        if taken {
            return Err(bad_alias(alias));
        }
        kept.push(alias.to_owned());
    }

    // An explicit alias wins over the mark: the cue is no longer "no character".
    for alias in &kept {
        forget_not_figure(project, alias);
    }
    if let Some(character) = project.characters.iter_mut().find(|c| c.id == id) {
        character.aliases = kept;
    }
    Ok(())
}

/// Marks the cue `name` as no character. Refused: empty, or a name a character answers to or
/// already marked.
fn add_not_figure(project: &mut Project, name: &str) -> Result<(), ServiceError> {
    let name = name.trim();
    let marked = project
        .not_figures
        .iter()
        .any(|n| same_character_name(n, name));
    if name.is_empty() || marked || is_called_by_other(project, name, "") {
        return Err(ServiceError::BadValue {
            field: Field::Name,
            value: name.to_owned(),
        });
    }

    project.not_figures.push(name.to_owned());
    Ok(())
}

/// Takes the mark of the cue `name` away; a name not marked changes nothing.
fn remove_not_figure(project: &mut Project, name: &str) {
    project
        .not_figures
        .retain(|n| !same_character_name(n, name));
}

/// Whether a character other than `own` answers to `name`.
pub(super) fn is_called_by_other(project: &Project, name: &str, own: &str) -> bool {
    project
        .characters
        .iter()
        .filter(|c| c.id != own)
        .any(|c| c.is_called(name))
}

/// Takes the mark of `name` away, when a character is now called so.
pub(super) fn forget_not_figure(project: &mut Project, name: &str) {
    remove_not_figure(project, name);
}

fn bad_alias(alias: &str) -> ServiceError {
    ServiceError::BadValue {
        field: Field::Alias,
        value: alias.to_owned(),
    }
}
