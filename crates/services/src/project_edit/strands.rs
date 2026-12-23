//! The strands of the story and the stamps of the scenes (K-43): the project's list of strands,
//! which of them a scene belongs to, and the short word stamped on it. Both are on the scene
//! sheet, so they follow the scene like the rest of it.

use klappe_model::{free_random_id, FigureColor, IdCase, Project, Sheet, Strand};

use super::name_of;
use crate::error::ServiceError;
use crate::field::Field;
use crate::unique_name::check_unused;

/// A stamp is stamped, not written: one word or two.
pub const MAX_STAMP_CHARS: usize = 20;

/// Edits of the strands and the stamps.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub enum StrandEdit {
    /// A new strand at the end of the list, in the first colour no strand has; `scene` puts
    /// that scene on it in the same step. Refused: an empty name or one a strand has.
    AddStrand {
        name: String,
        scene: Option<String>,
    },
    /// Renames and recolours; refused like `AddStrand`.
    EditStrand {
        id: String,
        name: String,
        color: FigureColor,
    },
    /// Puts the strand at `index` of the list; past the end is the end.
    MoveStrand {
        id: String,
        index: usize,
    },
    /// Takes the strand away, from every scene too.
    RemoveStrand {
        id: String,
    },
    AddSceneStrand {
        scene: String,
        strand: String,
    },
    RemoveSceneStrand {
        scene: String,
        strand: String,
    },
    /// The word stamped on the scene, trimmed; empty takes it off. Refused: more than
    /// `MAX_STAMP_CHARS` characters.
    SetStamp {
        scene: String,
        stamp: String,
    },
}

pub(super) fn apply(project: &mut Project, edit: &StrandEdit) -> Result<(), ServiceError> {
    match edit {
        StrandEdit::AddStrand { name, scene } => add(project, name, scene.as_deref()),
        StrandEdit::EditStrand { id, name, color } => change(project, id, name, *color),
        StrandEdit::MoveStrand { id, index } => shift(project, id, *index),
        StrandEdit::RemoveStrand { id } => remove(project, id),
        StrandEdit::AddSceneStrand { scene, strand } => put(project, scene, strand),
        StrandEdit::RemoveSceneStrand { scene, strand } => {
            sheet_mut(project, scene)?.strands.retain(|s| s != strand);
            Ok(())
        }
        StrandEdit::SetStamp { scene, stamp } => set_stamp(project, scene, stamp),
    }
}

fn place(project: &Project, id: &str) -> Result<usize, ServiceError> {
    project
        .strands
        .iter()
        .position(|s| s.id == id)
        .ok_or(ServiceError::Gone)
}

/// The trimmed name, refused when empty or taken by a strand other than `own`.
fn free_name(project: &Project, name: &str, own: &str) -> Result<String, ServiceError> {
    let name = name_of(name)?;
    let others = project.strands.iter().filter(|s| s.id != own);
    check_unused(&name, others.map(|s| s.name.as_str()))?;

    Ok(name)
}

/// The first colour no strand has; with all seven taken they start over.
fn free_color(strands: &[Strand]) -> FigureColor {
    FigureColor::ALL
        .into_iter()
        .find(|c| strands.iter().all(|s| s.color != *c))
        .unwrap_or(FigureColor::ALL[strands.len() % FigureColor::ALL.len()])
}

fn add(project: &mut Project, name: &str, scene: Option<&str>) -> Result<(), ServiceError> {
    let name = free_name(project, name, "")?;
    let id = free_random_id(project.strands.iter().map(|s| s.id.as_str()), IdCase::Exact);
    let color = free_color(&project.strands);
    project.strands.push(Strand {
        id: id.clone(),
        name,
        color,
    });

    match scene {
        Some(scene) => put(project, scene, &id),
        None => Ok(()),
    }
}

fn change(
    project: &mut Project,
    id: &str,
    name: &str,
    color: FigureColor,
) -> Result<(), ServiceError> {
    let at = place(project, id)?;
    let name = free_name(project, name, id)?;
    let strand = &mut project.strands[at];
    strand.name = name;
    strand.color = color;

    Ok(())
}

fn shift(project: &mut Project, id: &str, index: usize) -> Result<(), ServiceError> {
    let at = place(project, id)?;
    let strand = project.strands.remove(at);
    let index = index.min(project.strands.len());
    project.strands.insert(index, strand);

    Ok(())
}

fn remove(project: &mut Project, id: &str) -> Result<(), ServiceError> {
    let at = place(project, id)?;
    project.strands.remove(at);
    for scene in &mut project.scenes {
        scene.sheet.strands.retain(|s| s != id);
    }

    Ok(())
}

fn sheet_mut<'a>(project: &'a mut Project, scene: &str) -> Result<&'a mut Sheet, ServiceError> {
    let found = project.scenes.iter_mut().find(|s| s.id == scene);

    match found {
        Some(found) => Ok(&mut found.sheet),
        None => Err(ServiceError::NoScene(scene.to_owned())),
    }
}

/// The scene goes onto the strand, once.
fn put(project: &mut Project, scene: &str, strand: &str) -> Result<(), ServiceError> {
    place(project, strand)?;
    let sheet = sheet_mut(project, scene)?;
    if !sheet.strands.iter().any(|s| s == strand) {
        sheet.strands.push(strand.to_owned());
    }

    Ok(())
}

fn set_stamp(project: &mut Project, scene: &str, stamp: &str) -> Result<(), ServiceError> {
    let stamp = stamp.trim();
    if stamp.chars().count() > MAX_STAMP_CHARS {
        return Err(ServiceError::BadValue {
            field: Field::Stamp,
            value: stamp.to_owned(),
        });
    }
    sheet_mut(project, scene)?.stamp = stamp.to_owned();

    Ok(())
}
