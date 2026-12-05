//! Focus from text to distance (LF-14, LF-18), in two steps that sync safely:
//!
//! ```text
//! read_up  (on every read)          per register, marks kept: "2,4 m" -> 2.4 m, "∞" -> ∞;
//!                                    text that is no distance stays as it is
//! settle_focus (by the app, an edit) text left in a focus field -> the take's note
//!                                    ("Fokus von: Wand", the words from the app's catalogue),
//!                                    the focus cleared, the note switched on
//! ```
//! The read-up is a function of each register alone, so devices reading up the same data
//! agree and a merge before or after it gives the same. Moving text to the note joins two
//! registers and so is a real edit with a new mark.

use crate::distance::Distance;
use crate::error::VfxError;
use crate::mark::Now;
use crate::model::{Sheet, SCHEMA};
use crate::rules::FieldEdit;
use crate::template::{FieldId, Kind};
use crate::value::Value;

/// The standard fields that hold a focus distance since schema 7.
const FOCUS_FIELDS: [&str; 2] = ["focus_start", "focus_end"];
/// The take's note, where unreadable focus text goes.
const NOTE_FIELD: &str = "note";

impl Sheet {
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

    /// Moves focus text that is no distance to the take's note (LF-18), as an edit: the note
    /// field is switched on if it was off, the note gets `<words><text>` (`Fokus von: Wand`;
    /// `words` for from and to come from the app's catalogue, this crate holds no text), the
    /// focus is cleared. All or nothing: a note that cannot be switched on moves nothing.
    /// Whether anything changed.
    pub fn settle_focus(&mut self, now: Now, words: [&str; 2]) -> Result<bool, VfxError> {
        let note = FieldId::new(NOTE_FIELD);
        let distances: Vec<(FieldId, &str)> = FOCUS_FIELDS
            .map(FieldId::new)
            .into_iter()
            .zip(words)
            .filter(|(id, _)| {
                self.template
                    .field(id)
                    .is_some_and(|f| f.kind == Kind::Distance)
            })
            .collect();
        let unread = |take: &crate::model::Take, id: &FieldId| {
            matches!(take.values.get(id), Some(Value::Text(_)))
        };
        let any = self
            .takes
            .iter()
            .any(|t| distances.iter().any(|(id, _)| unread(t, id)));
        if !any {
            return Ok(false);
        }

        // The note first: if it cannot be switched on, nothing has moved yet.
        let off = self.template.field(&note).is_some_and(|f| !f.enabled);
        if off {
            let on = FieldEdit {
                enabled: Some(true),
                ..FieldEdit::default()
            };
            self.edit_field(&note, on, now)?;
        }

        for take in &mut self.takes {
            for (id, prefix) in distances.iter().cloned() {
                let Some(Value::Text(text)) = take.values.get(&id).cloned() else {
                    continue;
                };
                let old = match take.values.get(&note) {
                    Some(Value::Text(old)) if !old.trim().is_empty() => format!("{old}\n"),
                    _ => String::new(),
                };
                let joined = format!("{old}{prefix}{}", text.trim());
                take.values
                    .set(note.clone(), Some(Value::Text(joined)), now.mark);
                take.values.set(id, None, now.mark);
            }
        }

        Ok(true)
    }
}
