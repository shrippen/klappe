//! Joins the project's scripted locations to the scene headings of the book (DB-51, DATENMODELL
//! §4): which place names the headings use that no scripted location answers to, and what the
//! user can make of each. A place name becomes a scripted location without a question only where
//! it cannot be mixed up with another (`clear`): a misspelling is a place name too.

use klappe_model::{free_random_id, same_place_name, similar_names, IdCase, Place};
use klappe_script::{heading_place, is_omitted, Element, Script};

/// A place name of the headings no scripted location is called by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingPlace {
    /// As the book spells it the first time.
    pub name: String,
    /// How many scene headings name it.
    pub headings: usize,
}

/// What the user makes of a place name of the headings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaceChoice {
    /// A new scripted location of this name.
    Create,
    /// Another spelling of the scripted location with this id.
    Variant(String),
    /// The scripted location with this id is called so now (the book renamed it): its name
    /// changes, its id stays.
    Rename(String),
}

/// The place name of every scene heading of the book, in book order.
fn heading_places(script: &Script) -> Vec<String> {
    script
        .elements
        .iter()
        .filter_map(|e| match e {
            Element::SceneHeading { text, .. } if !is_omitted(text) => {
                Some(heading_place(text).into_owned())
            }
            _ => None,
        })
        .filter(|place| !place.is_empty())
        .collect()
}

/// The place names of the headings, each once, that no scripted location is called by, in book
/// order.
pub(crate) fn pending(places: &[Place], script: &Script) -> Vec<PendingPlace> {
    let mut found: Vec<PendingPlace> = Vec::new();

    for place in heading_places(script) {
        if places.iter().any(|p| p.is_called(&place)) {
            continue;
        }
        let same = |p: &&mut PendingPlace| klappe_model::same_place_name(&p.name, &place);
        match found.iter_mut().find(same) {
            Some(known) => known.headings += 1,
            None => found.push(PendingPlace {
                name: place,
                headings: 1,
            }),
        }
    }

    found
}

/// The ids of the scripted locations the headings do not name any more: a rename outside the
/// program leaves the old name without a heading.
pub(crate) fn unused(places: &[Place], script: &Script) -> Vec<String> {
    let named = heading_places(script);

    places
        .iter()
        .filter(|p| !named.iter().any(|n| p.is_called(n)))
        .map(|p| p.id.clone())
        .collect()
}

/// The pending place names that become scripted locations without a question: the headings
/// name every scripted location (none was renamed outside the program), and the name is
/// similar to no other place name of the headings and to no name or variant of a location.
pub(crate) fn clear(places: &[Place], script: &Script) -> Vec<String> {
    if !unused(places, script).is_empty() {
        return Vec::new();
    }

    let own = places
        .iter()
        .flat_map(|p| std::iter::once(&p.name).chain(&p.variants));
    let named = heading_places(script);
    let others: Vec<&str> = named.iter().chain(own).map(String::as_str).collect();

    let mixed_up = |name: &String| {
        others
            .iter()
            .any(|o| !same_place_name(o, name) && similar_names(o, name))
    };

    pending(places, script)
        .into_iter()
        .map(|p| p.name)
        .filter(|name| !mixed_up(name))
        .collect()
}

/// Settles the place name `name` in `places` as `choice`; `false` when `choice` names no
/// scripted location or `name` already belongs to one (a name or variant belongs to one place).
pub(crate) fn decide(places: &mut Vec<Place>, name: &str, choice: &PlaceChoice) -> bool {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() || places.iter().any(|p| p.is_called(&name)) {
        return false;
    }

    match choice {
        PlaceChoice::Create => {
            let id = free_id(places);
            places.push(Place {
                id,
                name,
                variants: Vec::new(),
                location: None,
                group: None,
            });

            true
        }
        PlaceChoice::Variant(id) => {
            let Some(place) = places.iter_mut().find(|p| p.id == *id) else {
                return false;
            };
            place.variants.push(name);

            true
        }
        PlaceChoice::Rename(id) => {
            let Some(place) = places.iter_mut().find(|p| p.id == *id) else {
                return false;
            };
            place.name = name;

            true
        }
    }
}

/// What the list of scripted locations sets of one (D-21): name, other spellings in a heading
/// the shooting location (`None`: none yet) and the group set by hand (`None`: the name's).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceEdit {
    pub name: String,
    pub variants: Vec<String>,
    pub location: Option<String>,
    pub group: Option<String>,
}

/// Place `id` as `edit` makes it, white space folded. A name the headings use and the edit
/// drops stays as a variant: renaming in Klappe does not make the book ask again. `Err` with
/// the name that is empty, given twice, or another place's.
pub(crate) fn edited(
    places: &[Place],
    script: &Script,
    id: &str,
    edit: &PlaceEdit,
) -> Result<Place, String> {
    let Some(old) = places.iter().find(|p| p.id == id) else {
        return Err(id.to_owned());
    };
    let fold = |n: &str| n.split_whitespace().collect::<Vec<_>>().join(" ");
    let name = fold(&edit.name);
    let mut variants: Vec<String> = edit.variants.iter().map(|v| fold(v)).collect();
    let named = heading_places(script);
    let kept = std::iter::once(&old.name)
        .chain(&old.variants)
        .filter(|n| named.iter().any(|h| same_place_name(h, n)));
    for n in kept {
        let given = same_place_name(&name, n) || variants.iter().any(|v| same_place_name(v, n));
        if !given {
            variants.push(n.clone());
        }
    }

    let mut seen: Vec<&str> = Vec::new();
    for n in std::iter::once(&name).chain(&variants) {
        let taken = n.is_empty()
            || seen.iter().any(|s| same_place_name(s, n))
            || places.iter().any(|p| p.id != id && p.is_called(n));
        if taken {
            return Err(n.clone());
        }
        seen.push(n);
    }

    Ok(Place {
        id: id.to_owned(),
        name,
        variants,
        location: edit.location.clone(),
        group: edit.group.as_deref().map(fold).filter(|g| !g.is_empty()),
    })
}

/// How many headings name a place `place` is called by: a place they name cannot go.
pub(crate) fn headings_of(place: &Place, script: &Script) -> usize {
    heading_places(script)
        .iter()
        .filter(|n| place.is_called(n))
        .count()
}

fn free_id(places: &[Place]) -> String {
    free_random_id(places.iter().map(|p| p.id.as_str()), IdCase::Exact)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(id: &str, name: &str, variants: &[&str]) -> Place {
        Place {
            id: id.into(),
            name: name.into(),
            variants: variants.iter().map(|v| (*v).into()).collect(),
            location: None,
            group: None,
        }
    }

    #[test]
    fn a_name_of_another_place_is_refused() {
        let mut places = vec![place("a", "SÄNGERSAAL", &["SAAL"]), place("b", "HOF", &[])];

        for name in ["saal", "Sängersaal", " HOF "] {
            assert!(!decide(
                &mut places,
                name,
                &PlaceChoice::Variant("b".into())
            ));
            assert!(!decide(&mut places, name, &PlaceChoice::Create));
        }
        assert_eq!(places[1].variants, Vec::<String>::new());
        assert!(decide(
            &mut places,
            "GARTEN",
            &PlaceChoice::Variant("b".into())
        ));
    }

    #[test]
    fn sharp_s_and_ss_are_one_name() {
        let mut places = vec![place("a", "STRAßE", &[])];

        assert!(!decide(&mut places, "Strasse", &PlaceChoice::Create));
        assert!(!decide(&mut places, "STRASSE", &PlaceChoice::Create));
    }

    #[test]
    fn a_rename_keeps_the_id_and_the_variants() {
        let mut places = vec![place("a", "SÄNGERSAAL", &["SAAL"])];

        assert!(decide(
            &mut places,
            "FESTSAAL",
            &PlaceChoice::Rename("a".into())
        ));

        assert_eq!(places, [place("a", "FESTSAAL", &["SAAL"])]);
        assert!(!decide(
            &mut places,
            "X",
            &PlaceChoice::Rename("none".into())
        ));
    }
}
