//! The VFX checklist as the surfaces see it: the standard list until the project has its own,
//! and the names in the language (LH-125).

use klappe_model::{Project, VfxPoint};
use klappe_store::builtin_vfx;

use crate::catalog::Language;

/// Whether a checklist point is set or not, for "needed" and "done".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ticked {
    On,
    Off,
}

/// The project's checklist: its own list, else the standard one.
pub(crate) fn points(project: &Project) -> Vec<VfxPoint> {
    match &project.vfx {
        Some(own) => own.clone(),
        None => builtin_vfx().to_vec(),
    }
}

/// The name of `point` in `language`: the project's own, else the catalogue's.
pub fn vfx_name(language: Language, point: &VfxPoint) -> String {
    match &point.name {
        Some(name) => name.clone(),
        None => language.text(&format!("vfx.{}", point.id)),
    }
}
