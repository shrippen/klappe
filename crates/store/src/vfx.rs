//! The VFX checklist: the built-in list and the check of a project's own (LH-125).

use std::sync::OnceLock;

use klappe_model::VfxPoint;
use serde::Deserialize;

const BUILTIN: &str = include_str!("../vfx/standard.toml");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VfxFile {
    vfx: Vec<VfxPoint>,
}

/// The points that ship with Klappe, without names (the catalogue has them). Embedded and
/// tested to parse; an unreadable file would only leave the list empty.
pub fn builtin_vfx() -> &'static [VfxPoint] {
    static ITEMS: OnceLock<Vec<VfxPoint>> = OnceLock::new();

    ITEMS.get_or_init(|| {
        toml::from_str::<VfxFile>(BUILTIN)
            .map(|file| file.vfx)
            .unwrap_or_default()
    })
}

/// A project's own list: an id each, none twice (case aside), a name unless it is standard.
pub(crate) fn check_vfx(points: &[VfxPoint]) -> Result<(), String> {
    for (index, point) in points.iter().enumerate() {
        if point.id.trim().is_empty() {
            return Err("a VFX point needs an id".to_owned());
        }
        if points[..index]
            .iter()
            .any(|p| p.id.to_lowercase() == point.id.to_lowercase())
        {
            return Err(format!("VFX point {} twice", point.id));
        }

        let named = point.name.as_ref().is_some_and(|n| !n.trim().is_empty());
        let standard = builtin_vfx().iter().any(|b| b.id == point.id);
        if !named && !standard {
            return Err(format!("VFX point {} has no name", point.id));
        }
    }

    Ok(())
}
