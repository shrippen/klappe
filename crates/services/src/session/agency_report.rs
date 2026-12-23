//! The report "actors per agency" (N-54). It names persons, so it is the one report that says a
//! role is a child's (N-53).

use klappe_model::{Character, Person};

use super::team::fold_name;
use super::Session;
use crate::catalog::Language;

impl Session {
    /// A row per person with an agency: agency, contact person, phone, mail, name and roles;
    /// by agency, then as the team lists the persons.
    pub(super) fn agency_report_rows(&self, language: Language) -> Vec<Vec<String>> {
        let team = &self.project.team;
        let mut represented: Vec<_> = self
            .listed_persons()
            .into_iter()
            .filter_map(|p| Some((team.agency_for(&p.id)?, p)))
            .collect();
        // The sort is stable: within an agency the list's order stays.
        represented.sort_by_cached_key(|(agency, _)| fold_name(&agency.name));

        represented
            .into_iter()
            .map(|(agency, person)| {
                vec![
                    agency.name.clone(),
                    agency.contact_person.clone(),
                    agency.phone.clone(),
                    agency.mail.clone(),
                    person.name.clone(),
                    self.roles_of(person, language),
                ]
            })
            .collect()
    }

    /// The roles the person is fixed for, e.g. `ANNA, KIND (Off, minderjährig)`.
    fn roles_of(&self, person: &Person, language: Language) -> String {
        let team = &self.project.team;
        let roles: Vec<String> = self
            .project
            .characters
            .iter()
            .filter(|c| {
                team.casting(&c.id)
                    .is_some_and(|k| k.fixed.as_ref() == Some(&person.id))
            })
            .map(|c| role_words(c, language))
            .collect();

        roles.join(", ")
    }
}

/// The role's name with what its profile says in words.
fn role_words(role: &Character, language: Language) -> String {
    let flags = [
        (role.profile.off_only, "report.offOnly"),
        (role.profile.minor, "report.minor"),
    ];
    let words: Vec<String> = flags
        .into_iter()
        .filter(|(set, _)| *set)
        .map(|(_, key)| language.text(key))
        .collect();
    if words.is_empty() {
        return role.name.clone();
    }

    format!("{} ({})", role.name, words.join(", "))
}
