//! Scripted locations (Spielorte, DB-51): the place a scene heading names, with a stable id.

use serde::{Deserialize, Serialize};

/// A place of the story: `SÄNGERSAAL`. Not a shooting location (`Location`): several scripted
/// locations may be shot at one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    /// Random and stable: the name may change, the id does not.
    pub id: String,
    pub name: String,
    /// Other spellings of the place in a heading, e.g. `SAAL` for `SÄNGERSAAL`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variants: Vec<String>,
    /// The shooting location its scenes are shot at (`Location` id); `None` is "no shooting
    /// location yet". A scene may differ (`Scene::location`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
}

/// Whether two names are the same place name: the case of a heading is style, and so is the
/// white space (`ß` and `SS` agree, as the capitals of `ß` are `SS`).
pub fn same_place_name(a: &str, b: &str) -> bool {
    fold(a) == fold(b)
}

/// Whether one name occurs inside the other as a run of whole words, in any case: `LUDWIG` in
/// `LUDWIG IV.`, `SAAL` in `VOR DEM SAAL`; not `GAST 1` in `GAST 2`. Two names that are the
/// same are not similar, they are one name. Place names and cues alike: a new one that is
/// similar to another may be a variant of it, so the book asks (DATENMODELL principle 6).
pub fn similar_names(a: &str, b: &str) -> bool {
    let (a, b) = (fold(a), fold(b));
    if a == b {
        return false;
    }

    let words = |name: &str| name.split(' ').map(str::to_owned).collect::<Vec<_>>();
    let (a, b) = (words(&a), words(&b));
    let (short, long) = match a.len() <= b.len() {
        true => (a, b),
        false => (b, a),
    };

    long.windows(short.len()).any(|run| run == short)
}

fn fold(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();

    capitals(&words.join(" "))
}

/// Upper case turns `ß` into `SS`, not the capital `ẞ`: both become `SS`.
pub(crate) fn capitals(name: &str) -> String {
    name.to_uppercase().replace('ẞ', "SS")
}

impl Place {
    /// Whether the place name `name` of a heading is this place: its name or a variant.
    pub fn is_called(&self, name: &str) -> bool {
        same_place_name(&self.name, name) || self.variants.iter().any(|v| same_place_name(v, name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_inside_another_as_whole_words_is_similar() {
        assert!(similar_names("Ludwig", "LUDWIG IV."));
        assert!(similar_names("VOR DEM SITZUNGSRAUM", "sitzungsraum"));
        assert!(similar_names("WEG ZUR WARTBURG", "WEG ZUR WARTBURG 2"));
        assert!(!similar_names("GAST 1", "GAST 2"));
        assert!(!similar_names("WARTBURG UND UMGEBUNG", "WEG ZUR WARTBURG"));
        assert!(!similar_names("SAAL", "SAALHOF"));
    }

    #[test]
    fn space_and_punctuation_do_not_tell_names_apart() {
        assert!(similar_names("ANNA  MARIA", "ANNA MARIA"));
        assert!(similar_names("ANNA\u{a0}MARIA", "ANNA MARIA"));
        assert!(similar_names("LUDWIG IV", "LUDWIG IV."));
        assert!(similar_names("MARIE-LUISE", "MARIE LUISE"));
        assert!(similar_names("DR. MÜLLER", "DR MÜLLER"));
        assert!(similar_names("WARTBURG/SAAL", "SAAL"));
        assert!(!similar_names("...", "SAAL"), "no word, nothing to compare");
    }

    #[test]
    fn both_sharp_s_agree_with_ss() {
        assert!(same_place_name("STRAẞE", "STRASSE"));
        assert!(same_place_name("Straße", "STRAẞE"));
        assert!(!same_place_name("STRASE", "STRASSE"));
    }
}
