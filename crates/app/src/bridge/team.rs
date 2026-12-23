//! The team (Besetzung/Team): persons, their contacts, the casting of characters and the
//! person who answers for an element. A refusal goes to the status line like every other edit.

use super::form::{choice_of, number_of};
use super::q;
use super::qobject;
use super::view::to_json;
use core::pin::Pin;
use cxx_qt_lib::QString;
use klappe_services::{
    Contact, Department, ElementCategory, Field, Gender, PersonDetails, ProjectEdit, RoleProfile,
    RoleSize, ServiceError, TeamEdit,
};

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
        let department = match choice_of(department, Department::from_name) {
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
        details: &QString,
    ) -> bool {
        // Unreadable details keep the stored ones.
        let details: Option<Box<PersonDetails>> = serde_json::from_str(&details.to_string()).ok();
        let edit = choice_of(department, Department::from_name).map(|department| {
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
                details,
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
        let edit = number_of(number, Field::Number).map(|number| {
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

    pub(super) fn set_role_flags(
        self: Pin<&mut Self>,
        character: &QString,
        off_only: bool,
        minor: bool,
    ) -> bool {
        self.change_profile(character, |profile| {
            (profile.off_only, profile.minor) = (off_only, minor);
            Ok(())
        })
    }

    pub(super) fn set_role_ages(
        self: Pin<&mut Self>,
        character: &QString,
        from: &QString,
        to: &QString,
    ) -> bool {
        let ages =
            number_of(from, Field::Age).and_then(|from| Ok((from, number_of(to, Field::Age)?)));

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
