//! The team (Besetzung/Team): persons, their contacts, the casting of characters and the
//! person who answers for an element. A refusal goes to the status line like every other edit.

use super::q;
use super::qobject;
use super::view::to_json;
use core::pin::Pin;
use cxx_qt_lib::QString;
use klappe_services::{
    Contact, Department, ElementCategory, Field, Gender, ProjectEdit, RoleProfile, RoleSize,
    ServiceError, TeamEdit,
};

/// A department's name as the catalogue has it; empty is none.
fn department_of(name: &QString) -> Result<Option<Department>, ServiceError> {
    let name = name.to_string();
    if name.is_empty() {
        return Ok(None);
    }

    Department::from_name(&name)
        .map(Some)
        .ok_or(ServiceError::BadValue {
            field: Field::Kind,
            value: name,
        })
}

/// The number as typed; empty gives the character back to the book.
fn number_of(text: &QString) -> Result<Option<u32>, ServiceError> {
    let text = text.to_string();
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }

    text.parse().map(Some).map_err(|_| ServiceError::BadValue {
        field: Field::Number,
        value: text.to_owned(),
    })
}

/// A playing age as typed; empty is none.
fn age_of(text: &QString) -> Result<Option<u32>, ServiceError> {
    let text = text.to_string();
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }

    text.parse().map(Some).map_err(|_| ServiceError::BadValue {
        field: Field::Age,
        value: text.to_owned(),
    })
}

/// The value `name` names; empty is none.
fn choice_of<T>(
    name: &QString,
    from_name: fn(&str) -> Option<T>,
) -> Result<Option<T>, ServiceError> {
    let name = name.to_string();
    if name.is_empty() {
        return Ok(None);
    }

    from_name(&name).map(Some).ok_or(ServiceError::BadValue {
        field: Field::Kind,
        value: name,
    })
}

/// An id; empty is nobody.
fn person_of(id: &QString) -> Option<String> {
    Some(id.to_string()).filter(|id| !id.is_empty())
}

impl qobject::Controller {
    /// The new person's id; empty when it was refused.
    pub(super) fn add_person(
        mut self: Pin<&mut Self>,
        name: &QString,
        department: &QString,
    ) -> QString {
        let department = match department_of(department) {
            Ok(department) => department,
            Err(e) => return self.made(Some(Err(e))),
        };
        let result = self
            .as_mut()
            .session()
            .map(|s| s.add_person(&name.to_string(), department));

        self.made(result)
    }

    pub(super) fn edit_person(
        self: Pin<&mut Self>,
        id: &QString,
        name: &QString,
        department: &QString,
        function: &QString,
        agency: &QString,
        phone: &QString,
        mail: &QString,
        address: &QString,
    ) -> bool {
        let edit = department_of(department).map(|department| {
            ProjectEdit::Team(TeamEdit::EditPerson {
                id: id.to_string(),
                name: name.to_string(),
                department,
                function: function.to_string(),
                agency: agency.to_string(),
                contact: Contact {
                    phone: phone.to_string(),
                    mail: mail.to_string(),
                    address: address.to_string(),
                },
            })
        });
        self.commit_project(edit)
    }

    pub(super) fn remove_person(self: Pin<&mut Self>, id: &QString) -> bool {
        self.commit_project(Ok(ProjectEdit::Team(TeamEdit::RemovePerson {
            id: id.to_string(),
        })))
    }

    pub(super) fn propose_cast(
        self: Pin<&mut Self>,
        character: &QString,
        person: &QString,
    ) -> bool {
        self.commit_project(Ok(ProjectEdit::Team(TeamEdit::ProposeCast {
            character: character.to_string(),
            person: person.to_string(),
        })))
    }

    pub(super) fn propose_new(self: Pin<&mut Self>, character: &QString, name: &QString) -> bool {
        self.commit_project(Ok(ProjectEdit::Team(TeamEdit::ProposeNew {
            character: character.to_string(),
            name: name.to_string(),
        })))
    }

    pub(super) fn fix_cast(self: Pin<&mut Self>, character: &QString, person: &QString) -> bool {
        self.commit_project(Ok(ProjectEdit::Team(TeamEdit::FixCast {
            character: character.to_string(),
            person: person_of(person),
        })))
    }

    pub(super) fn drop_proposal(
        self: Pin<&mut Self>,
        character: &QString,
        person: &QString,
    ) -> bool {
        self.commit_project(Ok(ProjectEdit::Team(TeamEdit::DropProposal {
            character: character.to_string(),
            person: person.to_string(),
        })))
    }

    pub(super) fn set_cast_number(
        self: Pin<&mut Self>,
        character: &QString,
        number: &QString,
    ) -> bool {
        let edit = number_of(number).map(|number| {
            ProjectEdit::Team(TeamEdit::SetCastNumber {
                character: character.to_string(),
                number,
            })
        });
        self.commit_project(edit)
    }

    pub(super) fn set_role_profile(
        self: Pin<&mut Self>,
        character: &QString,
        role_size: &QString,
        gender: &QString,
        summary: &QString,
        description: &QString,
    ) -> bool {
        let choices = choice_of(role_size, RoleSize::from_name)
            .and_then(|size| Ok((size, choice_of(gender, Gender::from_name)?)));

        self.change_profile(character, |profile| {
            (profile.role_size, profile.gender) = choices?;
            profile.summary = summary.to_string();
            profile.description = description.to_string();
            Ok(())
        })
    }

    pub(super) fn set_role_ages(
        self: Pin<&mut Self>,
        character: &QString,
        from: &QString,
        to: &QString,
    ) -> bool {
        let ages = age_of(from).and_then(|from| Ok((from, age_of(to)?)));

        self.change_profile(character, |profile| {
            (profile.age_from, profile.age_to) = ages?;
            Ok(())
        })
    }

    /// Commits the stored profile of `character` as `change` leaves it: one undo step.
    fn change_profile(
        mut self: Pin<&mut Self>,
        character: &QString,
        change: impl FnOnce(&mut RoleProfile) -> Result<(), ServiceError>,
    ) -> bool {
        let id = character.to_string();
        // An unknown character is refused by the edit.
        let mut profile = self
            .as_mut()
            .session()
            .and_then(|s| s.project().character(&id).map(|c| c.profile.clone()))
            .unwrap_or_default();
        let edit = change(&mut profile).map(|()| ProjectEdit::SetRoleProfile { id, profile });

        self.commit_project(edit)
    }

    pub(super) fn lock_numbers(self: Pin<&mut Self>) -> bool {
        self.commit_project(Ok(ProjectEdit::Team(TeamEdit::LockCastNumbers)))
    }

    pub(super) fn unlock_numbers(self: Pin<&mut Self>) -> bool {
        self.commit_project(Ok(ProjectEdit::Team(TeamEdit::UnlockCastNumbers)))
    }

    /// The persons, those of the department that answers for `category` first, as JSON.
    pub(super) fn persons_for(mut self: Pin<&mut Self>, category: &QString) -> QString {
        let category = ElementCategory::from_name(&category.to_string());
        let rows = match (category, self.as_mut().session()) {
            (Some(category), Some(s)) => s.persons_for(category),
            _ => Vec::new(),
        };

        q(&to_json(&rows))
    }
}
