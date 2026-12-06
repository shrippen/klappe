//! Every text key of the crate, so the catalogue can be checked for gaps.

use crate::model::Optics;
use crate::rules::{GapKind, LightWarning};
use crate::template::{Kind, Label, Level, Template};

/// Keys of the standard template's labels and choices, and of levels, kinds, optics and
/// warnings.
pub fn all_keys() -> Vec<String> {
    let mut keys: Vec<String> = Vec::new();
    for field in Template::standard().fields {
        if let Label::Key(key) = field.label {
            keys.push(key);
        }
        let Kind::Choice { options } = field.kind else {
            continue;
        };
        for option in options {
            if let Label::Key(key) = option.label {
                keys.push(key);
            }
        }
    }

    let others = Level::ALL.iter().map(Level::key);
    let kinds = Kind::ALL;
    let kinds = kinds.iter().map(Kind::key);
    let optics = Optics::ALL.iter().map(Optics::key);
    let warns = LightWarning::ALL.iter().map(LightWarning::key);
    keys.extend(
        others
            .chain(kinds)
            .chain(optics)
            .chain(warns)
            .chain([GapKind::DUPLICATE_SLATE, GapKind::MEDIA_MISSING])
            .map(str::to_string),
    );

    keys
}
