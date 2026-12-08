//! What the set data says of the plan's shots: the points it answers with yes.

use klappe_datenblatt::{FieldId, Kind, Level, Sheet, Value};

use super::SetData;
use crate::catalog::Language;
use crate::vfx::vfx_name;
use crate::views::SetDone;

/// The point of the VFX checklist a setup answers with the field `hdri` (LF-77).
pub(super) const HDRI_POINT: &str = "hdri";

/// Whether a setup linked to the shot `shot_id` answers a yes/no field of its own, whose id or
/// export key is `point`, with yes. A point is the id of a checklist point (`hdri`).
pub(super) fn answered(sheet: &Sheet, shot_id: &str, point: &str) -> bool {
    let fields: Vec<FieldId> = sheet
        .template
        .active(Level::NewSetup)
        .into_iter()
        .filter(|f| f.kind == Kind::YesNo && (f.id.as_str() == point || f.export_key == point))
        .map(|f| f.id.clone())
        .collect();
    let live: Vec<_> = sheet.live_days().iter().map(|d| d.id).collect();

    sheet
        .setups
        .iter()
        .filter(|s| live.contains(&s.day_id))
        .filter(|s| s.shot.v.as_ref().and_then(|r| r.id.as_deref()) == Some(shot_id))
        .any(|s| {
            fields
                .iter()
                .any(|f| s.values.get(f) == Some(&Value::Bool(true)))
        })
}

impl SetData {
    /// The checklist points of the plan's shots that the set data answers with yes and the
    /// plan does not tick yet: only points the shot needs, and the list has.
    pub(super) fn suggested(&self, sheet: &Sheet, language: Language) -> Vec<SetDone> {
        let mut out = Vec::new();
        for shot in &self.shots {
            for point in shot.needs.iter().filter(|p| !shot.done.contains(p)) {
                let Some(known) = self.points.iter().find(|p| &p.id == point) else {
                    continue;
                };
                if !answered(sheet, &shot.id, point) {
                    continue;
                }
                out.push(SetDone {
                    shot_id: shot.id.clone(),
                    point: point.clone(),
                    name: vfx_name(language, known),
                });
            }
        }

        out
    }

    /// Whether the set data says `point` of shot `shot_id` is done, and the plan needs it and
    /// does not tick it yet.
    pub(crate) fn says_done(&self, shot_id: &str, point: &str) -> bool {
        let listed = self.shots.iter().find(|s| s.id == shot_id);
        let open = listed.is_some_and(|s| {
            s.needs.iter().any(|p| p == point) && !s.done.iter().any(|p| p == point)
        });
        let Ok(loaded) = self.load() else {
            return false;
        };

        open && super::read::one(&loaded.merged())
            .is_some_and(|sheet| answered(&sheet, shot_id, point))
    }
}
