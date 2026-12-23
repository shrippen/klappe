//! Edits of the agencies and the distribution lists (N-54).

use klappe_model::{free_random_id, Agency, IdCase, MailingList, Project};

use super::name_of;
use super::team::{check_person, TeamEdit};
use crate::error::ServiceError;
use crate::field::Field;

/// What the edits of the agencies and lists do; nothing for the other team edits.
pub(super) fn apply(project: &mut Project, edit: &TeamEdit) -> Result<(), ServiceError> {
    match edit {
        TeamEdit::AddAgency { name } => add_agency(project, name).map(drop),
        TeamEdit::EditAgency {
            id,
            name,
            contact_person,
            phone,
            mail,
        } => edit_agency(project, id, name, (contact_person, phone, mail)),
        TeamEdit::RemoveAgency { id } => remove_agency(project, id),
        TeamEdit::AddList { name } => add_list(project, name),
        TeamEdit::RenameList { id, name } => rename_list(project, id, name),
        TeamEdit::SetListMembers {
            id,
            persons,
            agencies,
        } => set_members(project, id, persons, agencies),
        TeamEdit::RemoveList { id } => remove_list(project, id),
        _ => Ok(()),
    }
}

/// Puts the person with the agency called `name`, made if there is none; empty takes the
/// agency away.
pub(super) fn set_of_person(project: &mut Project, person: &str, name: &str) {
    let name = name.trim();
    if name.is_empty() {
        project.team.agency_of.remove(person);
        return;
    }

    // The exact name first: older files may hold names that differ in case only.
    let agencies = &project.team.agencies;
    let folded = name.to_lowercase();
    let known = agencies
        .iter()
        .find(|a| a.name == name)
        .or_else(|| agencies.iter().find(|a| a.name.to_lowercase() == folded));
    let id = match known {
        Some(agency) => agency.id.clone(),
        None => push_agency(project, name.to_owned()),
    };
    project.team.agency_of.insert(person.to_owned(), id);
}

fn push_agency(project: &mut Project, name: String) -> String {
    let taken = project.team.agencies.iter().map(|a| a.id.as_str());

    let id = free_random_id(taken, IdCase::Exact);
    project.team.agencies.push(Agency {
        id: id.clone(),
        name,
        ..Agency::default()
    });

    id
}

/// An id no agency or list has.
fn unknown(id: &str) -> ServiceError {
    ServiceError::BadValue {
        field: Field::Name,
        value: id.to_owned(),
    }
}

/// `name` as an agency or a list takes it: not empty and not the name of one of `others`.
fn free_name<'a>(
    name: &str,
    mut others: impl Iterator<Item = &'a str>,
) -> Result<String, ServiceError> {
    let name = name_of(name)?;
    let folded = name.to_lowercase();
    if others.any(|other| other.to_lowercase() == folded) {
        return Err(ServiceError::NameTaken(name));
    }

    Ok(name)
}

fn add_agency(project: &mut Project, name: &str) -> Result<String, ServiceError> {
    let others = project.team.agencies.iter().map(|a| a.name.as_str());
    let name = free_name(name, others)?;

    Ok(push_agency(project, name))
}

fn edit_agency(
    project: &mut Project,
    id: &str,
    name: &str,
    (contact_person, phone, mail): (&str, &str, &str),
) -> Result<(), ServiceError> {
    let kept = project
        .team
        .agency(id)
        .is_some_and(|a| a.name == name.trim());
    let others = project.team.agencies.iter().filter(|a| a.id != id);
    // The name as it is stays, even beside one that differs in case only (older files).
    let name = match kept {
        true => Ok(name.trim().to_owned()),
        false => free_name(name, others.map(|a| a.name.as_str())),
    };

    let Some(agency) = project.team.agencies.iter_mut().find(|a| a.id == id) else {
        return Err(unknown(id));
    };
    agency.name = name?;
    agency.contact_person = contact_person.trim().to_owned();
    agency.phone = phone.trim().to_owned();
    agency.mail = mail.trim().to_owned();

    Ok(())
}

fn remove_agency(project: &mut Project, id: &str) -> Result<(), ServiceError> {
    check_agency(project, id)?;

    let team = &mut project.team;
    team.agencies.retain(|a| a.id != id);
    team.agency_of.retain(|_, agency| agency != id);
    for list in &mut team.lists {
        list.agencies.retain(|a| a != id);
    }

    Ok(())
}

fn check_agency(project: &Project, id: &str) -> Result<(), ServiceError> {
    match project.team.agency(id) {
        Some(_) => Ok(()),
        None => Err(unknown(id)),
    }
}

fn add_list(project: &mut Project, name: &str) -> Result<(), ServiceError> {
    let others = project.team.lists.iter().map(|l| l.name.as_str());
    let name = free_name(name, others)?;

    let taken = project.team.lists.iter().map(|l| l.id.as_str());
    let id = free_random_id(taken, IdCase::Exact);
    project.team.lists.push(MailingList {
        id,
        name,
        ..MailingList::default()
    });

    Ok(())
}

fn list_mut<'a>(project: &'a mut Project, id: &str) -> Result<&'a mut MailingList, ServiceError> {
    project
        .team
        .lists
        .iter_mut()
        .find(|l| l.id == id)
        .ok_or_else(|| unknown(id))
}

fn rename_list(project: &mut Project, id: &str, name: &str) -> Result<(), ServiceError> {
    let others = project.team.lists.iter().filter(|l| l.id != id);
    let name = free_name(name, others.map(|l| l.name.as_str()));

    list_mut(project, id)?.name = name?;

    Ok(())
}

fn set_members(
    project: &mut Project,
    id: &str,
    persons: &[String],
    agencies: &[String],
) -> Result<(), ServiceError> {
    let old = list_mut(project, id)?.clone();
    // An id without a person or agency that the list already holds (a Git merge) is dropped;
    // a new one is refused.
    let mut known_persons = Vec::new();
    for person in persons {
        match check_person(project, person) {
            Ok(()) => known_persons.push(person.clone()),
            Err(_) if old.persons.contains(person) => {}
            Err(error) => return Err(error),
        }
    }
    let mut known_agencies = Vec::new();
    for agency in agencies {
        match check_agency(project, agency) {
            Ok(()) => known_agencies.push(agency.clone()),
            Err(_) if old.agencies.contains(agency) => {}
            Err(error) => return Err(error),
        }
    }

    let list = list_mut(project, id)?;
    list.persons = known_persons;
    list.agencies = known_agencies;

    Ok(())
}

fn remove_list(project: &mut Project, id: &str) -> Result<(), ServiceError> {
    list_mut(project, id)?;
    project.team.lists.retain(|l| l.id != id);

    Ok(())
}
