//! The data from the set (E-19 to E-23, LF-45 and LF-74 of the Companion): what the phones
//! recorded in `unterwegs/vfx/` and the template, lenses and filters Klappe sets for them.
//!
//! ```text
//! unterwegs/vfx/*.yaml ─ Session::set_data ─▶ fromSetJson        (days, shots, suggestions)
//!                                          └▶ fromSetConfigJson  (template, lenses, filters)
//! page ─ editSet(json) ─▶ SetEdit ─▶ Klappe's own file, at once, outside undo
//! page ─ takeSetDone(shot, point) ─▶ one undo step of the plan
//! ```
//! The files are read when the project opens, when the window is active again, after a sync
//! and after an edit here. A change of the plan (a suggestion depends on what the plan holds
//! as done) matches the plan against what was read last, without reading the files.

use super::q;
use super::qobject;
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use klappe_services::{
    FieldEdit, FieldId, FieldKind, FieldLevel, FilterEdit, GoneKind, LensEdit, Optics,
    ServiceError, Session, SetEdit, SetKept, SetProblem,
};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer};

use super::ControllerRust;

/// What the data from the set shown were read for.
#[derive(Default)]
pub(super) struct SetRead {
    /// The `edits` of the session, i.e. the plan the view was matched against.
    pub(super) edits: Option<u64>,
    /// What the files held when they were read.
    kept: Option<SetKept>,
}

/// Whether `show_set` reads the files although the plan did not change.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Reread {
    Always,
    IfEdited,
}

/// Which switch of a field a page flips.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Switch {
    Enabled,
    Required,
    Carry,
}

/// What a page asks of `editSet`, as JSON with an `action`: the ids are those of the config.
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
enum Action {
    AddField {
        level: FieldLevel,
        label: String,
        kind: FieldKind,
    },
    SwitchField {
        id: String,
        switch: Switch,
        on: bool,
    },
    RemoveField {
        id: String,
    },
    AddLens {
        name: String,
    },
    EditLens {
        id: String,
        name: String,
        focal_mm: Option<f64>,
        #[serde(deserialize_with = "optics_of")]
        optics: Optics,
        squeeze: Option<f64>,
    },
    RemoveLens {
        id: String,
    },
    AddFilter {
        name: String,
    },
    EditFilter {
        id: String,
        name: String,
        strengths: Vec<String>,
    },
    RemoveFilter {
        id: String,
    },
    Restore {
        kind: GoneKind,
        key: String,
    },
}

/// The prefix of an optics' catalogue key; the rest is the name `SetLens::optics` carries
/// (`anamorphic_2`), which differs from the stored one (`anamorphic2`).
const OPTICS_PREFIX: &str = "vfx.optics.";

/// The optics a lens can have, by the names `SetLens::optics` carries.
pub(super) fn optics_names() -> Vec<&'static str> {
    Optics::ALL
        .iter()
        .map(|o| o.key().trim_start_matches(OPTICS_PREFIX))
        .collect()
}

/// The kinds a field of one's own can be given here. A kind with options (a choice) is left
/// out: the window has no way to type them.
pub(super) fn own_field_kinds() -> Vec<&'static str> {
    FieldKind::ALL
        .iter()
        .filter(|k| k.for_own_fields() && !matches!(k, FieldKind::Choice { .. }))
        .map(FieldKind::name)
        .collect()
}

fn optics_of<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Optics, D::Error> {
    let name = String::deserialize(deserializer)?;

    Optics::ALL
        .into_iter()
        .find(|o| o.key().strip_prefix(OPTICS_PREFIX) == Some(name.as_str()))
        .ok_or_else(|| D::Error::custom(format!("unknown optics {name}")))
}

impl Action {
    fn edit(self) -> SetEdit {
        match self {
            Action::AddField { level, label, kind } => SetEdit::AddField { level, label, kind },
            Action::SwitchField { id, switch, on } => {
                let mut edit = FieldEdit::default();
                match switch {
                    Switch::Enabled => edit.enabled = Some(on),
                    Switch::Required => edit.required = Some(on),
                    Switch::Carry => edit.carry = Some(on),
                }

                SetEdit::EditField {
                    id: FieldId(id),
                    edit,
                }
            }
            Action::RemoveField { id } => SetEdit::RemoveField(FieldId(id)),
            Action::AddLens { name } => SetEdit::AddLens(name),
            Action::EditLens {
                id,
                name,
                focal_mm,
                optics,
                squeeze,
            } => SetEdit::EditLens {
                id,
                edit: LensEdit {
                    name: Some(name),
                    focal_mm: Some(focal_mm),
                    optics: Some(optics),
                    squeeze: Some(squeeze),
                },
            },
            Action::RemoveLens { id } => SetEdit::RemoveLens(id),
            Action::AddFilter { name } => SetEdit::AddFilter(name),
            Action::EditFilter {
                id,
                name,
                strengths,
            } => SetEdit::EditFilter {
                id,
                edit: FilterEdit {
                    name: Some(name),
                    strengths: Some(strengths),
                },
            },
            Action::RemoveFilter { id } => SetEdit::RemoveFilter(id),
            Action::Restore { kind, key } => SetEdit::Restore { kind, key },
        }
    }
}

/// The edit a page's JSON asks for; the parser's complaint is the refusal.
fn parse(json: &str) -> Result<SetEdit, ServiceError> {
    let action: Action =
        serde_json::from_str(json).map_err(|e| SetProblem::Refused(e.to_string()))?;

    Ok(action.edit())
}

impl ControllerRust {
    /// Reads the files and keeps what they hold; the view and the config of the set data as
    /// JSON. Empty without a project, or when the machine has no config folder to read it
    /// with.
    pub(super) fn read_set(&mut self) -> (QString, QString) {
        let Some(s) = &self.session else {
            return Default::default();
        };
        let Ok(data) = s.set_data() else {
            return Default::default();
        };
        let kept = data.read();
        let shown = (
            q(&super::view::to_json(&data.view_of(&kept, self.language))),
            q(&super::view::to_json(&data.config_of(&kept, self.language))),
        );
        self.set_read.kept = Some(kept);

        shown
    }

    /// The view from the files as last read, matched against the plan as it is now.
    fn plan_set(&self) -> Option<QString> {
        let data = self.session.as_ref()?.set_data().ok()?;
        let kept = self.set_read.kept.as_ref()?;

        Some(q(&super::view::to_json(&data.view_of(kept, self.language))))
    }
}

impl qobject::Controller {
    /// Sets the two properties. `Always` reads the files; `IfEdited` leaves them while the
    /// plan is the one they were shown for and else matches the plan against the files as
    /// last read (the config does not depend on the plan).
    pub(super) fn show_set(mut self: Pin<&mut Self>, reread: Reread) {
        let edits = self.rust().session.as_ref().map(Session::edits);
        if reread == Reread::IfEdited && edits == self.rust().set_read.edits {
            return;
        }

        if reread == Reread::IfEdited {
            if let Some(view) = self.rust().plan_set() {
                self.as_mut().rust_mut().get_mut().set_read.edits = edits;
                self.as_mut().set_from_set_json(view);
                return;
            }
        }

        let (view, config) = self.as_mut().rust_mut().get_mut().read_set();
        self.as_mut().rust_mut().get_mut().set_read.edits = edits;
        self.as_mut().set_from_set_json(view);
        self.as_mut().set_from_set_config_json(config);
    }

    pub(super) fn take_set_done(mut self: Pin<&mut Self>, shot: &QString, point: &QString) -> bool {
        let result = self
            .as_mut()
            .session()
            .map(|s| s.take_set_done(&shot.to_string(), &point.to_string()));

        self.report(result)
    }

    pub(super) fn edit_set(mut self: Pin<&mut Self>, json: &QString) -> bool {
        let result = self.as_mut().session().map(|s| {
            let edit = parse(&json.to_string())?;

            s.set_data()?.edit(edit)
        });
        let done = self.as_mut().report(result);
        self.show_set(Reread::Always);

        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_switch_is_one_edit_of_the_field() {
        let json = r#"{"action":"switch_field","id":"take.iso","switch":"carry","on":true}"#;

        let Ok(SetEdit::EditField { id, edit }) = parse(json) else {
            panic!("not an edit of a field");
        };

        assert_eq!(id.as_str(), "take.iso");
        assert_eq!(edit.carry, Some(true));
        assert_eq!(edit.enabled, None);
        assert_eq!(edit.required, None);
    }

    #[test]
    fn a_lens_without_focal_length_clears_it() {
        let json = r#"{"action":"edit_lens","id":"x","name":"Zoom","focal_mm":null,"optics":"anamorphic_2"}"#;

        let Ok(SetEdit::EditLens { edit, .. }) = parse(json) else {
            panic!("not an edit of a lens");
        };

        assert_eq!(edit.focal_mm, Some(None));
        assert_eq!(edit.optics, Some(Optics::Anamorphic2));
        assert_eq!(edit.squeeze, Some(None));
    }

    #[test]
    fn an_unknown_action_is_refused_with_a_text() {
        let Err(ServiceError::SetData(SetProblem::Refused(why))) = parse(r#"{"action":"dance"}"#)
        else {
            panic!("not refused");
        };

        assert!(why.contains("dance"));
    }
}
