//! The reports of the shooting schedule through the session: the Day out of Days of roles,
//! locations and elements (N-24) and the extras per shooting day (N-25), in every file and in
//! the window, from the version on view.
#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod team_common;

use std::num::NonZeroU8;

use klappe_model::{Blocked, BookState, Location, Person, Project, RoleSize};
use klappe_services::{
    error_text, BlockedEdit, BlockedOwner, BreakdownEdit, DayKind, ElementCategory, Language,
    ProjectEdit, Report, ReportFormat, ReportTableView, ScheduleEdit, ServiceError, Session, Strip,
    TeamEdit,
};
use team_common::{dir_of, open_with, project, team, BOOK};

fn edit(s: &mut Session, edit: ProjectEdit) {
    s.edit_project(edit).unwrap();
}

fn version(s: &mut Session, name: &str) -> String {
    let add = ScheduleEdit::AddSchedule { name: name.into() };
    edit(s, ProjectEdit::Schedule(add));

    // The list is not in the order of adding: the ids are random.
    let added = s.schedule_list().into_iter().find(|v| v.name == name);

    added.unwrap().id
}

/// A day of `unit` on `date` with the scenes `scenes`, at the end of the version.
fn day(s: &mut Session, schedule: &str, (date, unit): (Option<&str>, u8), scenes: &[&str]) {
    let add = ScheduleEdit::AddDay {
        schedule: schedule.into(),
        date: date.map(str::to_owned),
        unit: NonZeroU8::new(unit).unwrap(),
    };
    edit(s, ProjectEdit::Schedule(add));
    let day = s.schedule(schedule).unwrap().days.pop().unwrap().id;
    for scene in scenes {
        let place = ScheduleEdit::PlaceStrip {
            schedule: schedule.into(),
            day: day.clone(),
            at: usize::MAX,
            strip: Strip::Scene {
                scene: (*scene).into(),
            },
        };
        edit(s, ProjectEdit::Schedule(place));
    }
}

/// Jo is the fixed cast of WÄRTER and away on the second date; CHRIS is a single extra.
/// Scene 1 is shot at the villa, scene 2 and 3 nowhere; scene 1 and 2 need the letter.
fn base(mut project: Project) -> Project {
    project.team.persons = vec![Person {
        id: "p1".into(),
        name: "Jo".into(),
        department: None,
        function: String::new(),
        agency: String::new(),
    }];
    project.locations = vec![Location {
        id: "villa".into(),
        name: "Villa".into(),
        ..Default::default()
    }];
    project.scenes[0].location = Some("villa".into());
    project.characters[4].profile.role_size = Some(RoleSize::Extra);

    project
}

fn open_of(name: &str, project: &Project, book: &str) -> Session {
    let mut s = open_with(name, project, book);
    team(
        &mut s,
        TeamEdit::FixCast {
            character: "waerter".into(),
            person: Some("p1".into()),
        },
    );
    let away = Blocked {
        from: "2027-03-22".into(),
        to: "2027-03-22".into(),
        title: "Theater Hamburg".into(),
        ..Blocked::default()
    };
    edit(
        &mut s,
        ProjectEdit::Blocked(BlockedEdit::AddBlocked {
            owner: BlockedOwner::Person("p1".into()),
            blocked: away,
        }),
    );
    for (scene, character) in [("cccc", "crowd"), ("aaaa", "chris")] {
        let silent = BreakdownEdit::AddSceneCharacter {
            scene: scene.into(),
            character: character.into(),
        };
        edit(&mut s, ProjectEdit::Breakdown(silent));
    }
    let letter = s.add_element(ElementCategory::Prop, "Brief").unwrap();
    for scene in ["aaaa", "bbbb"] {
        let needs = BreakdownEdit::AddSceneElement {
            scene: scene.into(),
            element: letter.clone(),
        };
        edit(&mut s, ProjectEdit::Breakdown(needs));
    }

    s
}

/// Day 1 (15.03.) scene 1, day 2 (22.03.) scene 3, day 3 (no date) scene 2.
///
/// ```text
///         1    2    3
/// ANNA    SW   W    WF
/// WÄRTER  SW   H×   WF
/// BOB          SW   WF
/// CROWD        SWF
/// CHRIS   SWF
/// ```
fn planned(name: &str) -> Session {
    let mut s = open_of(name, &base(project()), BOOK);
    let a = version(&mut s, "A");
    day(&mut s, &a, (Some("2027-03-15"), 1), &["aaaa"]);
    day(&mut s, &a, (Some("2027-03-22"), 1), &["cccc"]);
    day(&mut s, &a, (None, 1), &["bbbb"]);

    s
}

fn tables(s: &mut Session, report: Report) -> Vec<ReportTableView> {
    s.report_tables(report, "", Language::German).unwrap()
}

fn write(s: &mut Session, report: Report, format: ReportFormat, name: &str) -> Vec<u8> {
    let path = dir_of(name).with_extension(format.name());
    s.export_report(report, format, &path, Language::German)
        .unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(&path);

    bytes
}

#[test]
fn the_day_out_of_days_of_the_roles() {
    let mut s = planned("dood-cast");

    let shown = tables(&mut s, Report::Dood);

    let table = &shown[0];
    assert_eq!(table.title, "Day out of Days · Drehplan: A");
    assert_eq!(
        table.head,
        [
            "Nr.",
            "Rolle",
            "Besetzung",
            "Tag 1 15.03.",
            "Tag 2 22.03.",
            "Tag 3",
            "Erster Tag",
            "Letzter Tag",
            "Arbeitstage",
            "Haltetage",
            "Gesamt",
        ]
    );
    let row = |name: &str| table.rows.iter().find(|r| r[1] == name).unwrap().clone();
    assert_eq!(
        row("ANNA")[3..],
        ["SW", "W", "WF", "15.03.2027", "Tag 3", "3", "0", "3"]
    );
    assert_eq!(
        row("WÄRTER"),
        [
            "2",
            "WÄRTER",
            "Jo",
            "SW",
            "H ×",
            "WF",
            "15.03.2027",
            "Tag 3",
            "2",
            "1",
            "3"
        ]
    );
    assert_eq!(row("BOB")[3..6], ["", "SW", "WF"]);
    assert_eq!(row("CROWD")[3..6], ["", "SWF", ""]);
    // By cast number, those without one last.
    let numbers: Vec<&str> = table.rows.iter().map(|r| r[0].as_str()).collect();
    assert_eq!(numbers, ["1", "2", "3", "4", ""]);
    let waerter = table.rows.iter().position(|r| r[1] == "WÄRTER").unwrap();
    assert_eq!(table.shaded, [(waerter, 4)]);
    // The legend is a table of its own.
    assert_eq!(shown[1].title, "Legende");
    let signs: Vec<&str> = shown[1].rows.iter().map(|r| r[0].as_str()).collect();
    assert_eq!(signs, ["SW", "W", "WF", "SWF", "H", "×"]);
}

/// A blocked day outside a role's first and last working day is marked too.
#[test]
fn a_blocked_day_without_a_mark_shows_the_sign() {
    let mut s = open_of("dood-blocked", &base(project()), BOOK);
    let a = version(&mut s, "A");
    day(&mut s, &a, (Some("2027-03-15"), 1), &["aaaa"]);
    day(&mut s, &a, (Some("2027-03-22"), 1), &["cccc"]);

    let table = tables(&mut s, Report::Dood).remove(0);

    let waerter = table.rows.iter().find(|r| r[1] == "WÄRTER").unwrap();
    assert_eq!(waerter[3..5], ["SWF", "×"]);
}

#[test]
fn the_day_out_of_days_of_locations_and_elements() {
    let mut s = planned("dood-places");

    let places = tables(&mut s, Report::DoodPlaces);
    let elements = tables(&mut s, Report::DoodElements);

    assert_eq!(places[0].title, "Day out of Days: Drehorte · Drehplan: A");
    assert_eq!(places[0].head[0], "Drehort");
    assert_eq!(
        places[0].rows,
        [[
            "Villa",
            "SWF",
            "",
            "",
            "15.03.2027",
            "15.03.2027",
            "1",
            "0",
            "1"
        ]]
    );
    assert_eq!(elements[0].head[..2], ["Kategorie", "Element"]);
    assert_eq!(
        elements[0].rows,
        [[
            "Requisite",
            "Brief",
            "SW",
            "H",
            "WF",
            "15.03.2027",
            "Tag 3",
            "2",
            "1",
            "3"
        ]]
    );
    // An element is never blocked.
    assert!(!elements[1].rows.iter().any(|r| r[0] == "×"));
}

/// A struck scene is not shot: no working day, no hold on its day, no extras.
#[test]
fn a_struck_scene_does_not_count() {
    let mut project = base(project());
    project.scenes[2].state = BookState::NotInBook;
    let book = BOOK.split("EXT. DECK").next().unwrap();
    let mut s = open_of("dood-struck", &project, book);
    let a = version(&mut s, "A");
    day(&mut s, &a, (None, 1), &["aaaa"]);
    day(&mut s, &a, (None, 1), &["cccc"]);
    day(&mut s, &a, (None, 1), &["bbbb"]);

    let dood = tables(&mut s, Report::Dood).remove(0);
    let extras = tables(&mut s, Report::Extras).remove(0);

    let anna = dood.rows.iter().find(|r| r[1] == "ANNA").unwrap();
    assert_eq!(anna[3..6], ["SW", "", "WF"]);
    assert!(!dood.rows.iter().any(|r| r[1] == "CROWD"));
    assert!(!extras.rows.iter().any(|r| r[0] == "CROWD"));
    assert_eq!(s.schedule(&a).unwrap().days[1].extras, 0);
}

/// A group counts its heads, a single extra one; two units are two columns; the sum of each
/// day stays at the end. The day's head in the schedule has the same sum.
#[test]
fn the_extras_of_each_shooting_day() {
    let mut s = open_of("dood-extras", &base(project()), BOOK);
    let silent = BreakdownEdit::AddSceneCharacter {
        scene: "aaaa".into(),
        character: "crowd".into(),
    };
    edit(&mut s, ProjectEdit::Breakdown(silent));
    let a = version(&mut s, "A");
    day(&mut s, &a, (Some("2027-03-15"), 1), &["aaaa"]);
    day(&mut s, &a, (Some("2027-03-15"), 2), &["cccc"]);
    day(&mut s, &a, (None, 1), &["bbbb"]);

    let table = tables(&mut s, Report::Extras).remove(0);

    assert_eq!(table.title, "Komparsen je Drehtag · Drehplan: A");
    assert_eq!(
        table.head,
        [
            "Gruppe",
            "Kopfzahl",
            "Tag 1 15.03. Unit 1",
            "Tag 2 15.03. Unit 2",
            "Tag 3 Unit 1",
        ]
    );
    assert_eq!(
        table.rows,
        [
            ["CHRIS", "1", "1", "", ""],
            ["CROWD", "12", "12", "12", ""],
            ["Summe", "", "13", "12", "0"],
        ]
    );
    assert_eq!(table.foot, 1);
    let view = s.schedule(&a).unwrap();
    let sums: Vec<u64> = view.days.iter().map(|d| d.extras).collect();
    assert_eq!(sums, [13, 12, 0]);
}

#[test]
fn every_report_of_the_schedule_is_every_file() {
    let mut s = planned("dood-files");

    for report in [
        Report::Dood,
        Report::DoodPlaces,
        Report::DoodElements,
        Report::Extras,
    ] {
        for format in ReportFormat::ALL {
            let name = format!("dood-files-{}-{}", report.name(), format.name());

            let bytes = write(&mut s, report, format, &name);

            let start: &[u8] = match format {
                ReportFormat::Pdf => b"%PDF",
                ReportFormat::Csv if report == Report::Extras => b"Komparsen",
                ReportFormat::Csv => b"",
                ReportFormat::Ods | ReportFormat::Xlsx => b"PK\x03\x04",
            };
            assert!(bytes.starts_with(start), "{name}");
        }
    }

    let csv =
        String::from_utf8(write(&mut s, Report::Dood, ReportFormat::Csv, "dood-csv")).unwrap();
    assert!(
        csv.starts_with("Day out of Days · Drehplan: A\r\nNr.,Rolle,Besetzung,Tag 1 15.03.,"),
        "{csv}"
    );
    assert!(csv.contains("2,WÄRTER,Jo,SW,H ×,WF,"), "{csv}");
    assert!(
        csv.contains("Legende\r\nZeichen,Bedeutung\r\nSW,erster Arbeitstag\r\n"),
        "{csv}"
    );
}

/// The reports are of the version on view, else of the active one.
#[test]
fn the_version_on_view_is_reported() {
    let mut s = planned("dood-version");
    let b = version(&mut s, "B");
    day(&mut s, &b, (None, 1), &["aaaa"]);
    let days = |s: &mut Session| tables(s, Report::Dood)[0].head.len() - 8;

    assert_eq!(days(&mut s), 3, "the active one");
    s.show_schedule(&b);
    assert_eq!(days(&mut s), 1, "the one on view");
    s.show_schedule("");
    assert_eq!(days(&mut s), 3);
    s.show_schedule("gone");
    assert_eq!(days(&mut s), 3);
}

#[test]
fn without_a_shooting_day_there_is_none() {
    let mut s = open_of("dood-none", &base(project()), BOOK);
    let ready = |s: &Session| s.overview().reports_ready.contains(&"dood");
    assert!(!ready(&s));
    version(&mut s, "A");

    let error = s
        .report_tables(Report::Extras, "", Language::German)
        .unwrap_err();

    assert!(matches!(error, ServiceError::NoShootDays), "{error}");
    assert_eq!(
        error_text(Language::German, &error),
        "Der Drehplan hat keine Drehtage"
    );
    assert!(!ready(&s));
}

/// The last day of the version gets `kind`.
fn last_day_is(s: &mut Session, schedule: &str, date: Option<&str>, kind: DayKind) {
    let day = s.schedule(schedule).unwrap().days.pop().unwrap().id;
    let change = ScheduleEdit::EditDay {
        schedule: schedule.into(),
        day,
        date: date.map(str::to_owned),
        unit: NonZeroU8::MIN,
        kind: Some(kind),
    };
    edit(s, ProjectEdit::Schedule(change));
}

/// A travel day and a day off are no day of the reports, with or without a scene left on them,
/// and take no number.
#[test]
fn a_day_without_shooting_has_no_column() {
    let mut s = open_of("dood-off", &base(project()), BOOK);
    let a = version(&mut s, "A");
    day(&mut s, &a, (Some("2027-03-15"), 1), &["aaaa"]);
    day(&mut s, &a, (Some("2027-03-16"), 1), &[]);
    last_day_is(&mut s, &a, Some("2027-03-16"), DayKind::Travel);
    day(&mut s, &a, (Some("2027-03-17"), 1), &["bbbb"]);
    last_day_is(&mut s, &a, Some("2027-03-17"), DayKind::Off);
    day(&mut s, &a, (Some("2027-03-22"), 1), &["cccc"]);
    let days = ["Tag 1 15.03.", "Tag 2 22.03."];

    let dood = tables(&mut s, Report::Dood).remove(0);
    let extras = tables(&mut s, Report::Extras).remove(0);

    assert_eq!(dood.head[3..dood.head.len() - 5], days);
    assert_eq!(extras.head[2..], days);
    let bob = dood.rows.iter().find(|r| r[1] == "BOB").unwrap();
    assert_eq!(
        bob[3..],
        ["", "SWF", "22.03.2027", "22.03.2027", "1", "0", "1"]
    );
    let sums: Vec<u64> = s
        .schedule(&a)
        .unwrap()
        .days
        .iter()
        .map(|d| d.extras)
        .collect();
    assert_eq!(sums[2], 0, "the day off: {sums:?}");
}

/// A version of days off alone has no shooting day.
#[test]
fn days_off_alone_are_no_shooting_days() {
    let mut s = open_of("dood-off-alone", &base(project()), BOOK);
    let a = version(&mut s, "A");
    day(&mut s, &a, (None, 1), &[]);
    last_day_is(&mut s, &a, None, DayKind::Off);

    let error = s
        .report_tables(Report::Dood, "", Language::German)
        .unwrap_err();

    assert!(matches!(error, ServiceError::NoShootDays), "{error}");
    assert!(!s.overview().reports_ready.contains(&"dood"));
}

/// The first and last day sort by their place in the plan, not by the day of the month.
#[test]
fn the_first_and_last_day_sort_by_date() {
    let mut s = open_of("dood-sort", &base(project()), BOOK);
    let a = version(&mut s, "A");
    day(&mut s, &a, (Some("2027-03-15"), 1), &["aaaa"]);
    day(&mut s, &a, (Some("2027-04-01"), 1), &["cccc"]);

    let table = tables(&mut s, Report::Dood).remove(0);

    let keys = |name: &str| {
        let at = table.rows.iter().position(|r| r[1] == name).unwrap();
        &table.keys[at]
    };
    // ANNA starts on 15.03., BOB on 01.04.; CHRIS ends on 15.03., BOB on 01.04.
    let (first, last) = (table.head.len() - 5, table.head.len() - 4);
    assert!(keys("ANNA")[first] < keys("BOB")[first], "{:?}", table.keys);
    assert!(keys("CHRIS")[last] < keys("BOB")[last], "{:?}", table.keys);

    // Sort and filter leave the legend as it is.
    let legend = tables(&mut s, Report::Dood).remove(1);
    assert_eq!(legend.foot, legend.rows.len());
}

/// The window and every file say which version of the schedule they are of.
#[test]
fn the_reports_name_their_version() {
    let mut s = planned("dood-named");

    for report in [Report::Dood, Report::Extras] {
        let title = tables(&mut s, report).remove(0).title;
        assert!(title.ends_with(" · Drehplan: A"), "{title}");

        for format in [ReportFormat::Csv, ReportFormat::Pdf] {
            let name = format!("dood-named-{}-{}", report.name(), format.name());
            let bytes = write(&mut s, report, format, &name);

            let text = String::from_utf8_lossy(&bytes).into_owned();
            assert!(text.contains("Drehplan: A"), "{name}");
        }
    }
}

/// What can be made goes by the version on view, not by any version.
#[test]
fn the_reports_are_ready_for_the_version_on_view() {
    let mut s = planned("dood-ready");
    let b = version(&mut s, "B");
    let ready = |s: &Session| s.overview().reports_ready.contains(&"dood");
    assert!(ready(&s));

    s.show_schedule(&b);
    assert!(!ready(&s), "the version on view has no day");
    s.show_schedule("");
    assert!(ready(&s));
}
