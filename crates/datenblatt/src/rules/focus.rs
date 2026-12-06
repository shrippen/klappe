//! Focus from text to distance (LF-14, LF-18), on every read, per register with its mark:
//!
//! ```text
//! "2,4 m" -> 2.4 m    "8 ft" -> 2.44 m    "∞" -> ∞    "Wand" -> stays "Wand"
//! ```
//! The read-up is a function of each register alone, so devices reading up the same data
//! agree and a merge before or after it gives the same. Text that is no distance stays in its
//! register, shown and exported as text, until a distance replaces it: moving it elsewhere
//! (the note) would be an edit, and two devices doing it apart would lose one text (owner,
//! 05.12.2026: show only).

use crate::distance::{Distance, Reach};
use crate::error::VfxError;
use crate::model::{Sheet, SCHEMA};
use crate::template::{FieldId, Kind};
use crate::value::Value;

/// The standard fields that hold a focus distance since schema 7.
const FOCUS_FIELDS: [&str; 2] = ["focus_start", "focus_end"];

impl Sheet {
    /// A reach the person typed into a distance field (LF-14): the distance it saves, in the
    /// project's focus unit ("8" in a metre project is 8 m); `None` when the field holds that
    /// already, so the same input again writes nothing. A carried 8 ft with "8" typed beside it
    /// is new input: 8 m. ∞ is ∞ in any unit. Only for typed input: a field left without
    /// typing saves nothing, which the page knows, not this crate. The Companion's distance
    /// field decided all this itself (its audit, finding 3).
    pub fn typed_distance(&self, reach: Reach, held: Option<&Distance>) -> Option<Distance> {
        let typed = Distance {
            reach,
            unit: self.settings.v.focus_unit,
        };
        let infinite = |d: &Distance| d.reach == Reach::Infinite;
        let same = held.is_some_and(|h| *h == typed || (infinite(h) && infinite(&typed)));

        (!same).then_some(typed)
    }

    /// The sheet as this version keeps it, read from any schema it reads: older data is read
    /// up (LF-18: focus text to distance where it reads as one, marks kept), the schema set
    /// to the current one, the settings checked and the template put in order.
    pub fn read_up(mut self) -> Result<Sheet, VfxError> {
        crate::export::check_schema(Some(u64::from(self.schema)))?;
        // Whatever the schema says: a merge stamps the current one on old content, and the
        // reading touches only text where a distance belongs, so it is safe to repeat.
        self.focus_to_distance();

        self.schema = SCHEMA;
        self.settings.v.validate()?;
        self.template.normalize();
        Ok(self)
    }

    /// The focus fields become distances; each focus text that reads as one is converted in
    /// its register, on every take (deleted ones too, for a restore).
    fn focus_to_distance(&mut self) {
        for field in &mut self.template.fields {
            if !FOCUS_FIELDS.contains(&field.id.as_str()) || field.kind != Kind::Text {
                continue;
            }
            field.kind = Kind::Distance;
            field.suggestions.clear();
        }

        for take in &mut self.takes {
            for id in FOCUS_FIELDS.map(FieldId::new) {
                take.values.convert(&id, |value| match value {
                    Value::Text(text) => Distance::from_old_text(text).map(Value::Distance),
                    _ => None,
                });
            }
        }
    }
}
