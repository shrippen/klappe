//! Blocked times (N-51): the edits, their undo, and the marks on the shooting schedule.
#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod team_common;

use std::num::NonZeroU8;

use klappe_model::{Blocked, BookState, Location, Person, Project};
use klappe_services::{
    BlockedEdit, BlockedKind, BlockedOwner, BlockedRow, OnOutside, ProjectEdit, ScheduleEdit,
    ScheduleView, ServiceError, Session, Strip, TeamEdit,
};
use team_common::{open_with, project, team, BOOK};

const SECRET: &str = "Theater Hamburg";

fn time(from: &str, to: &str, title: &str) -> Blocked {
    Blocked {
        from: from.into(),
        to: to.into(),
        title: title.into(),
        ..Blocked::default()
    }
}

fn hours(mut time: Blocked, start: &str, end: &str) -> Blocked {
    time.start = Some(start.into());
    time.end = Some(end.into());

    time
}

fn jo() -> BlockedOwner {
    BlockedOwner::Person("p1".into())
}

fn villa() -> BlockedOwner {
    BlockedOwner::Location("villa".into())
}

fn blocked(s: &mut Session, edit: BlockedEdit) {
    s.edit_project(ProjectEdit::Blocked(edit)).unwrap();
}

fn add(s: &mut Session, owner: BlockedOwner, blocked_time: Blocked) {
    blocked(
        s,
        BlockedEdit::AddBlocked {
            owner,
            blocked: blocked_time,
        },
    );
}

/// Scene 1 (ANNA, WÄRTER) is shot at the villa; Jo is the fixed cast of BOB (scenes 2 and 3).
fn cast_project() -> Project {
    let mut project = project();
    project.team.persons = vec![Person {
        id: "p1".into(),
        name: "Jo".into(),
        department: None,
        function: String::new(),
    }];
    project.locations = vec![Location {
        id: "villa".into(),
        name: "Villa".into(),
        ..Default::default()
    }];
    project.scenes[0].location = Some("villa".into());

    project
}

fn open(name: &str) -> Session {
    let mut s = open_with(name, &cast_project(), BOOK);
    team(
        &mut s,
        TeamEdit::FixCast {
            character: "bob".into(),
            person: Some("p1".into()),
        },
    );
    // The first save settles the book and starts the undo history anew.
    s.save(OnOutside::Ask).unwrap();

    s
}

fn view(s: &Session) -> ScheduleView {
    let first = s.schedule_list().remove(0);

    s.schedule(&first.id).unwrap()
}

/// A version with one day holding the scenes `scenes`, without a date.
fn plan_day(s: &mut Session, scenes: &[&str]) {
    let edit = |s: &mut Session, e| s.edit_project(ProjectEdit::Schedule(e)).unwrap();
    edit(s, ScheduleEdit::AddSchedule { name: "A".into() });
    let schedule = view(s).id;
    let day = ScheduleEdit::AddDay {
        schedule: schedule.clone(),
        date: None,
        unit: NonZeroU8::MIN,
    };
    edit(s, day);
    let day = view(s).days[0].id.clone();
    for scene in scenes {
        let place = ScheduleEdit::PlaceStrip {
            schedule: schedule.clone(),
            day: day.clone(),
            at: usize::MAX,
            strip: Strip::Scene {
                scene: (*scene).into(),
            },
        };
        edit(s, place);
    }
}

/// Sets the date of the day and gives the view.
fn on(s: &mut Session, date: &str) -> ScheduleView {
    let shown = view(s);
    let edit = ScheduleEdit::EditDay {
        schedule: shown.id,
        day: shown.days[0].id.clone(),
        date: Some(date.into()),
        unit: NonZeroU8::MIN,
        kind: None,
    };
    s.edit_project(ProjectEdit::Schedule(edit)).unwrap();

    view(s)
}

fn marked(view: &ScheduleView) -> Vec<bool> {
    view.days[0]
        .strips
        .iter()
        .map(|r| !r.blocked.is_empty())
        .collect()
}

fn jo_row() -> BlockedRow {
    BlockedRow {
        kind: BlockedKind::Person,
        name: "Jo".into(),
        title: String::new(),
        start: String::new(),
        end: String::new(),
    }
}

/// Jo is away 30.03. to 02.04.: the strips of BOB's scenes are marked on the first and last
/// day and across the month, not the day before or after; the day names Jo once for both.
#[test]
fn a_person_marks_the_days_of_the_span() {
    let mut s = open("blocked-person");
    plan_day(&mut s, &["aaaa", "bbbb", "cccc"]);
    add(&mut s, jo(), time("2027-03-30", "2027-04-02", SECRET));

    assert!(view(&s).days[0].blocked.is_empty(), "a day without date");
    for date in ["2027-03-30", "2027-03-31", "2027-04-01", "2027-04-02"] {
        let view = on(&mut s, date);
        assert_eq!(marked(&view), [false, true, true], "{date}");
        assert_eq!(view.days[0].blocked, [jo_row()], "{date}");
        assert_eq!(view.days[0].strips[1].blocked, [jo_row()]);
    }
    for date in ["2027-03-29", "2027-04-03"] {
        let view = on(&mut s, date);
        assert_eq!(marked(&view), [false, false, false], "{date}");
        assert!(view.days[0].blocked.is_empty());
    }
}

/// The villa is taken for two hours: its scene is marked all the same, with reason and time.
#[test]
fn a_location_marks_with_its_reason_and_hours() {
    let mut s = open("blocked-location");
    plan_day(&mut s, &["aaaa", "bbbb"]);
    let tour = hours(
        time("2027-03-15", "2027-03-15", "Führung"),
        "10:00",
        "12:00",
    );
    add(&mut s, villa(), tour);

    let view = on(&mut s, "2027-03-15");

    let row = BlockedRow {
        kind: BlockedKind::Location,
        name: "Villa".into(),
        title: "Führung".into(),
        start: "10:00".into(),
        end: "12:00".into(),
    };
    assert_eq!(marked(&view), [true, false]);
    assert_eq!(view.days[0].strips[0].blocked, std::slice::from_ref(&row));
    assert_eq!(view.days[0].blocked, [row]);
}

/// A scene struck from the book is not shot: its location warns of nothing.
#[test]
fn a_struck_scene_brings_no_blocked_location() {
    let mut project = cast_project();
    project.scenes[0].state = BookState::NotInBook;
    let book = &BOOK[BOOK.find("INT. HAFEN").unwrap()..];
    let mut s = open_with("blocked-struck", &project, book);
    plan_day(&mut s, &["aaaa"]);
    add(&mut s, villa(), time("2027-03-15", "2027-03-15", "Führung"));

    let view = on(&mut s, "2027-03-15");

    assert_eq!(marked(&view), [false]);
    assert!(view.days[0].blocked.is_empty());
}

/// Only the fixed cast counts: a proposal away that day marks nothing.
#[test]
fn a_proposal_marks_nothing() {
    let mut s = open("blocked-proposal");
    team(
        &mut s,
        TeamEdit::FixCast {
            character: "bob".into(),
            person: None,
        },
    );
    plan_day(&mut s, &["cccc"]);
    add(&mut s, jo(), time("2027-03-15", "2027-03-15", SECRET));

    let view = on(&mut s, "2027-03-15");

    assert_eq!(marked(&view), [false]);
}

/// The schedule never gets a person's title (D-74).
#[test]
fn the_schedule_holds_no_title_of_a_person() {
    let mut s = open("blocked-secret");
    plan_day(&mut s, &["bbbb"]);
    add(&mut s, jo(), time("2027-03-15", "2027-03-15", SECRET));

    let view = on(&mut s, "2027-03-15");

    assert_eq!(marked(&view), [true]);
    let data = serde_json::to_string(&view).unwrap();
    assert!(!data.contains(SECRET), "{data}");
}

/// Kept by first day; each edit is one undo step and survives a save.
#[test]
fn edits_keep_order_undo_and_save() {
    let mut s = open("blocked-edits");
    add(&mut s, jo(), time("2027-05-01", "2027-05-02", "Mai"));
    add(&mut s, jo(), time(" 2027-03-01 ", "2027-03-01", " März "));
    let titles = |s: &Session| -> Vec<String> {
        let list = s.project().team.blocked.get("p1");
        list.map(|l| l.iter().map(|b| b.title.clone()).collect())
            .unwrap_or_default()
    };
    assert_eq!(titles(&s), ["März", "Mai"]);

    blocked(
        &mut s,
        BlockedEdit::ChangeBlocked {
            owner: jo(),
            index: 0,
            blocked: time("2027-06-01", "2027-06-01", "Juni"),
        },
    );
    assert_eq!(titles(&s), ["Mai", "Juni"]);
    s.undo();
    assert_eq!(titles(&s), ["März", "Mai"]);

    blocked(
        &mut s,
        BlockedEdit::RemoveBlocked {
            owner: jo(),
            index: 0,
        },
    );
    assert_eq!(titles(&s), ["Mai"]);
    s.save(OnOutside::Ask).unwrap();
    assert_eq!(titles(&Session::open(s.dir()).unwrap()), ["Mai"]);
    s.undo();
    assert_eq!(titles(&s), ["März", "Mai"]);
}

#[test]
fn an_end_before_the_beginning_is_refused() {
    let mut s = open("blocked-refused");
    let bad = [
        time("2027-03-15", "2027-03-14", ""),
        hours(time("2027-03-15", "2027-03-15", ""), "12:00", "10:00"),
        time("", "2027-03-15", ""),
    ];
    for blocked in bad {
        for owner in [jo(), villa()] {
            let add = BlockedEdit::AddBlocked {
                owner,
                blocked: blocked.clone(),
            };
            let refused = s.edit_project(ProjectEdit::Blocked(add));
            assert!(
                matches!(refused, Err(ServiceError::BadValue { .. })),
                "{blocked:?}"
            );
        }
    }

    let gone = BlockedEdit::RemoveBlocked {
        owner: villa(),
        index: 0,
    };
    assert!(s.edit_project(ProjectEdit::Blocked(gone)).is_err());
    let nobody = BlockedEdit::AddBlocked {
        owner: BlockedOwner::Person("nobody".into()),
        blocked: time("2027-03-15", "2027-03-15", ""),
    };
    assert!(s.edit_project(ProjectEdit::Blocked(nobody)).is_err());
    assert!(s.project().team.blocked.is_empty());
}

/// A deleted person takes their times along; undo brings both back.
#[test]
fn deleting_a_person_takes_the_times() {
    let mut s = open("blocked-delete");
    add(&mut s, jo(), time("2027-03-15", "2027-03-15", SECRET));

    team(&mut s, TeamEdit::RemovePerson { id: "p1".into() });
    assert!(s.project().team.blocked.is_empty());
    s.save(OnOutside::Ask).unwrap();
    assert!(!s.dir().join("kontakte.toml").exists());

    s.undo();
    assert_eq!(s.project().team.blocked["p1"].len(), 1);
}
