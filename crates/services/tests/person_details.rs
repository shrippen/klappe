//! N-52, N-53, N-54: the details of persons, the marks of roles, agencies and distribution
//! lists, and that what is confidential stays in `kontakte.toml`.
#![allow(clippy::unwrap_used)]

mod team_common;

use std::num::NonZeroU8;
use std::path::Path;

use klappe_model::{Agency, MailingList};
use klappe_services::{
    Contact, Language, OnOutside, PersonDetails, ProjectEdit, Report, ReportFormat, ScheduleEdit,
    Session, Strip, TeamEdit,
};
use team_common::{dir_of, open, open_with, project, set_contact, team, BOOK};

/// One word per field, so a leak names it.
const DETAIL_SECRETS: [&str; 7] = [
    "GeheimKonfektion",
    "GeheimGroesse",
    "GeheimSchuh",
    "GeheimKost",
    "GeheimAllergie",
    "GeheimNotfallName",
    "GeheimNotfallNummer",
];
const AGENCY_SECRETS: [&str; 3] = [
    "GeheimBetreuer",
    "GeheimDurchwahl",
    "geheim@agentur.example",
];

fn details() -> PersonDetails {
    let [clothing_size, height, shoe_size, diet, allergies, emergency_name, emergency_phone] =
        DETAIL_SECRETS.map(str::to_owned);

    PersonDetails {
        clothing_size,
        height,
        shoe_size,
        diet,
        allergies,
        emergency_name,
        emergency_phone,
    }
}

fn edit(s: &mut Session, id: &str, agency: &str, mail: &str, details: Option<PersonDetails>) {
    let name = s.project().team.person(id).unwrap().name.clone();
    team(
        s,
        TeamEdit::EditPerson {
            id: id.into(),
            name,
            department: None,
            function: String::new(),
            agency: agency.into(),
            contact: Contact {
                mail: mail.into(),
                ..Contact::default()
            },
            details: details.map(Box::new),
        },
    );
}

/// Ines plays ANNA, a child's part heard only, with every secret and the agency Nordlicht.
fn filled(name: &str) -> (Session, String) {
    let mut s = open(name);
    let ines = s.add_person("Ines", None).unwrap();
    edit(
        &mut s,
        &ines,
        "Nordlicht",
        "ines@example.org",
        Some(details()),
    );
    let agency = s.overview().groups.agencies[0].id.clone();
    let [contact_person, phone, mail] = AGENCY_SECRETS.map(str::to_owned);
    team(
        &mut s,
        TeamEdit::EditAgency {
            id: agency,
            name: "Nordlicht".into(),
            contact_person,
            phone,
            mail,
        },
    );
    team(
        &mut s,
        TeamEdit::FixCast {
            character: "anna".into(),
            person: Some(ines.clone()),
        },
    );
    let mut profile = s.project().character("anna").unwrap().profile.clone();
    (profile.off_only, profile.minor) = (true, true);
    s.edit_project(ProjectEdit::SetRoleProfile {
        id: "anna".into(),
        profile,
    })
    .unwrap();

    (s, ines)
}

/// A shooting day with a scene, which the daily reports ask for.
fn shooting_day(s: &mut Session) {
    let add = ScheduleEdit::AddSchedule {
        name: "Plan".into(),
    };
    s.edit_project(ProjectEdit::Schedule(add)).unwrap();
    let schedule = s.schedule_list()[0].id.clone();
    let add = ScheduleEdit::AddDay {
        schedule: schedule.clone(),
        date: Some("2027-03-15".into()),
        unit: NonZeroU8::MIN,
    };
    s.edit_project(ProjectEdit::Schedule(add)).unwrap();
    let day = s.schedule(&schedule).unwrap().days[0].id.clone();
    let place = ScheduleEdit::PlaceStrip {
        schedule,
        day,
        at: 0,
        strip: Strip::Scene {
            scene: "aaaa".into(),
        },
    };
    s.edit_project(ProjectEdit::Schedule(place)).unwrap();
}

/// The report as text, written to `<name>.<format>`: tests run at the same time, so each has a
/// name of its own.
fn report(s: &mut Session, name: &str, report: Report, format: ReportFormat) -> String {
    let path = dir_of(&format!("{name}-report")).with_extension(format.name());
    match report {
        Report::Dialogue => s.export_dialogue("anna", format, &path, Language::German),
        _ => s.export_report(report, format, &path, Language::German),
    }
    .unwrap();

    String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned()
}

/// Every file of the folder `dir`, by path.
fn files_below(dir: &Path, found: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files_below(&path, found);
            continue;
        }
        let text = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned();
        found.push((path.to_string_lossy().into_owned(), text));
    }
}

#[test]
fn the_details_are_saved_loaded_and_undone() {
    let (mut s, ines) = filled("person-details");
    s.save(OnOutside::Ask).unwrap();
    let dir = s.dir().to_owned();

    let mut again = Session::open(&dir).unwrap();
    assert_eq!(again.overview().persons[0].details, details());
    assert_eq!(again.overview().persons[0].agency, "Nordlicht");
    let anna = again.project().character("anna").unwrap();
    assert!(anna.profile.off_only && anna.profile.minor);

    // Without details the stored ones stay; empty ones remove them.
    edit(&mut again, &ines, "Nordlicht", "", None);
    assert_eq!(again.overview().persons[0].details, details());
    edit(&mut again, &ines, "", "", Some(PersonDetails::default()));
    assert_eq!(
        again.overview().persons[0].details,
        PersonDetails::default()
    );
    assert_eq!(again.overview().persons[0].agency, "");
    again.undo();
    assert_eq!(again.overview().persons[0].details, details());
    assert_eq!(again.overview().persons[0].agency, "Nordlicht");
}

#[test]
fn only_the_contacts_file_holds_what_is_confidential() {
    let (mut s, _) = filled("person-files");
    s.save(OnOutside::Ask).unwrap();
    let mut files = Vec::new();

    files_below(s.dir(), &mut files);

    for (path, text) in &files {
        let contacts = path.ends_with("kontakte.toml");
        for secret in DETAIL_SECRETS.iter().chain(&AGENCY_SECRETS) {
            assert_eq!(text.contains(secret), contacts, "{secret} in {path}");
        }
    }
}

/// The details are in no report; the agency's contact only in the report of the agencies.
#[test]
fn no_report_tells_the_confidential_details() {
    let (mut s, _) = filled("person-reports");
    shooting_day(&mut s);
    s.lock_version("Weiß", Language::German, OnOutside::Ask)
        .unwrap();

    for which in Report::ALL {
        for format in ReportFormat::ALL {
            let text = report(&mut s, "person-reports", which, format);
            for secret in DETAIL_SECRETS {
                assert!(!text.contains(secret), "{secret} in {}", which.name());
            }
            for secret in AGENCY_SECRETS {
                let named = which == Report::Agencies && format != ReportFormat::Pdf;
                if which != Report::Agencies || named {
                    assert_eq!(text.contains(secret), named, "{secret} in {}", which.name());
                }
            }
        }
    }
}

#[test]
fn the_reports_say_the_marks_of_a_role() {
    let (mut s, _) = filled("person-marks");

    let cast = report(&mut s, "person-marks", Report::Cast, ReportFormat::Csv);
    let agencies = report(&mut s, "person-marks", Report::Agencies, ReportFormat::Csv);

    assert!(cast.contains("ANNA (Off)"), "{cast}");
    assert!(!cast.contains("minderjährig"), "{cast}");
    assert!(agencies.contains("Ines"), "{agencies}");
    assert!(agencies.contains("ANNA (Off, minderjährig)"), "{agencies}");
}

#[test]
fn a_list_reaches_its_members_addresses_once() {
    let (mut s, ines) = filled("person-list");
    let jo = s.add_person("Jo", None).unwrap();
    let contact = Contact {
        mail: "INES@example.org".into(),
        ..Contact::default()
    };
    set_contact(&mut s, &jo, contact);
    let agency = s.overview().groups.agencies[0].id.clone();
    let list = s.add_list("Cast").unwrap();

    team(
        &mut s,
        TeamEdit::SetListMembers {
            id: list.clone(),
            persons: vec![ines.clone(), jo.clone()],
            agencies: vec![agency.clone()],
        },
    );

    let row = s.overview().groups.lists[0].clone();
    assert_eq!(row.addresses, "ines@example.org, geheim@agentur.example");

    // What is removed leaves the lists, and comes back with undo.
    team(&mut s, TeamEdit::RemovePerson { id: ines });
    team(&mut s, TeamEdit::RemoveAgency { id: agency });
    let row = s.overview().groups.lists[0].clone();
    assert_eq!((row.persons, row.agencies), (vec![jo], vec![]));
    s.undo();
    s.undo();
    assert_eq!(s.overview().groups.lists[0].agencies.len(), 1);

    s.save(OnOutside::Ask).unwrap();
    let again = Session::open(s.dir()).unwrap();
    assert_eq!(again.overview().groups.lists[0].name, "Cast");
    team(&mut s, TeamEdit::RemoveList { id: list });
    assert!(s.overview().groups.lists.is_empty());
}

#[test]
fn a_name_makes_one_agency_and_no_two_share_one() {
    let mut s = open("person-agencies");
    let ines = s.add_person("Ines", None).unwrap();
    let jo = s.add_person("Jo", None).unwrap();

    edit(&mut s, &ines, "Nordlicht", "", None);
    edit(&mut s, &jo, "nordlicht", "", None);

    assert_eq!(s.overview().groups.agencies.len(), 1);
    assert_eq!(s.overview().persons[1].agency, "Nordlicht");
    let refused = s.edit_project(ProjectEdit::Team(TeamEdit::AddAgency {
        name: "NORDLICHT".into(),
    }));
    assert!(refused.is_err());
}

/// Two agencies that differ in case only (a Git merge) can still be given a phone.
#[test]
fn an_agency_keeps_its_own_name() {
    let mut twins = project();
    twins.team.agencies = ["Nordlicht", "nordlicht"]
        .iter()
        .enumerate()
        .map(|(i, name)| Agency {
            id: format!("a{i}"),
            name: (*name).into(),
            ..Agency::default()
        })
        .collect();
    let mut s = open_with("person-twins", &twins, BOOK);

    team(
        &mut s,
        TeamEdit::EditAgency {
            id: "a1".into(),
            name: "nordlicht".into(),
            contact_person: String::new(),
            phone: "030".into(),
            mail: String::new(),
        },
    );

    assert_eq!(s.project().team.agencies[1].phone, "030");
}

/// An id without a person or agency (a Git merge) blocks no tick and leaves with it; a new
/// unknown one is refused.
#[test]
fn an_unknown_member_leaves_with_the_next_change() {
    let mut merged = project();
    merged.team.lists = vec![MailingList {
        id: "l1".into(),
        name: "Cast".into(),
        persons: vec!["weg".into()],
        agencies: vec!["fort".into()],
    }];
    let mut s = open_with("person-unknown", &merged, BOOK);
    let jo = s.add_person("Jo", None).unwrap();
    let members = |persons: &[&str]| TeamEdit::SetListMembers {
        id: "l1".into(),
        persons: persons.iter().map(|p| (*p).to_owned()).collect(),
        agencies: vec!["fort".into()],
    };

    team(&mut s, members(&["weg", &jo]));

    let list = s.project().team.lists[0].clone();
    assert_eq!((list.persons, list.agencies), (vec![jo], vec![]));
    let refused = s.edit_project(ProjectEdit::Team(members(&["nie"])));
    assert!(refused.is_err());
}
