//! Drehplan: versions, days and strips through the session; the view's sums, unscheduled
//! scenes and Day out of Days; each edit is one undo step and the schedule survives a save.
#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod team_common;

use std::num::NonZeroU8;

use klappe_services::{
    Language, OnOutside, ProjectEdit, ScheduleEdit, ScheduleView, Session, Strip,
};
use team_common::{open, open_with, project, BOOK};

fn edit(s: &mut Session, edit: ScheduleEdit) {
    s.edit_project(ProjectEdit::Schedule(edit)).unwrap();
}

fn view(s: &Session) -> ScheduleView {
    let first = s.schedule_list().remove(0);

    s.schedule(&first.id).unwrap()
}

/// A version with two days: scene 1 on day 1, scene 3 and a break on day 2.
fn planned(name: &str) -> Session {
    let mut s = open(name);
    edit(&mut s, ScheduleEdit::AddSchedule { name: "A".into() });
    let schedule = view(&s).id;
    for _ in 0..2 {
        let day = ScheduleEdit::AddDay {
            schedule: schedule.clone(),
            date: None,
            unit: NonZeroU8::MIN,
        };
        edit(&mut s, day);
    }

    let days: Vec<String> = view(&s).days.into_iter().map(|d| d.id).collect();
    let strips = [
        (
            &days[0],
            Strip::Scene {
                scene: "aaaa".into(),
            },
        ),
        (
            &days[1],
            Strip::Scene {
                scene: "cccc".into(),
            },
        ),
        (
            &days[1],
            Strip::Break {
                note: "Mittag".into(),
            },
        ),
    ];
    for (day, strip) in strips {
        let place = ScheduleEdit::PlaceStrip {
            schedule: schedule.clone(),
            day: day.clone(),
            at: usize::MAX,
            strip,
        };
        edit(&mut s, place);
    }

    s
}

/// Scene 2 is unscheduled; the days carry their scenes and lengths; ANNA works both days,
/// WÄRTER only day 1, BOB and the extras only day 2. Lengths come from the last layout.
#[test]
fn the_view_sums_the_days() {
    let mut s = planned("schedule-view");
    s.paginate(Language::English);
    let view = view(&s);

    assert!(view.active);
    let open: Vec<&str> = view.unscheduled.iter().map(|r| r.number.as_str()).collect();
    assert_eq!(open, ["2"]);
    assert_eq!(view.days[0].scenes, 1);
    assert!(view.days[0].eighths > 0);
    let kinds: Vec<&str> = view.days[1].strips.iter().map(|r| r.kind).collect();
    assert_eq!(kinds, ["scene", "break"]);

    let marks = |id: &str| {
        let line = view.dood.iter().find(|l| l.character == id).unwrap();
        line.marks.clone()
    };
    assert_eq!(marks("anna"), ["SW", "WF"]);
    assert_eq!(marks("waerter"), ["SWF", ""]);
    assert_eq!(marks("bob"), ["", "SWF"]);
    assert_eq!(marks("crowd"), ["", "SWF"]);
}

/// A strip carries what the board prints of its heading and book; the colour follows INT/EXT and
/// day or night.
#[test]
fn a_strip_reads_its_heading() {
    let book = BOOK.replace("#1#\n\n", "#1#\n\n= Die Wache schläft.\n\n");
    let mut s = open_with("schedule-strips", &project(), &book);
    edit(&mut s, ScheduleEdit::AddSchedule { name: "A".into() });
    s.paginate(Language::English);

    let rows = view(&s).unscheduled;

    let tones: Vec<&str> = rows.iter().map(|r| r.tone).collect();
    assert_eq!(tones, ["int-day", "int-night", "ext-day"]);
    assert_eq!((rows[0].setting, rows[0].time.as_str()), ("INT", "TAG"));
    assert_eq!(rows[0].place, "WACHRAUM");
    assert_eq!(rows[0].synopsis, "Die Wache schläft.");
    assert_eq!(rows[1].synopsis, "");
    assert!(!rows[0].length.is_empty());
}

/// Each edit is one undo step; the schedule is saved and opens again.
#[test]
fn edits_undo_and_save() {
    let mut s = planned("schedule-save");
    let before = view(&s);

    s.undo();
    assert_eq!(view(&s).days[1].strips.len(), 1);
    s.redo();
    assert_eq!(view(&s), before);

    s.save(OnOutside::Ask).unwrap();
    let again = Session::open(s.dir()).unwrap();
    assert_eq!(view(&again), before);
}
