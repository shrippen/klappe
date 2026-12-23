//! Drehplan: versions, days and strips through the session; the view's sums, unscheduled
//! scenes and Day out of Days; each edit is one undo step and the schedule survives a save.
#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod team_common;

use std::num::NonZeroU8;

use klappe_model::Schedule;
use klappe_services::{
    BreakdownEdit, DayKind, DayMeasure, Daylight, DoodLine, FreeKind, FreeLine, Language,
    OnOutside, ProjectEdit, Saved, ScheduleEdit, ScheduleView, ServiceError, Session, SortKey,
    Strip, WordList,
};
use team_common::{open, open_with, project, scene, BOOK};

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
            Strip::Break(FreeLine {
                note: "Mittag".into(),
                ..FreeLine::default()
            }),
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

/// The day's head prints its sums. By hand: pre-stop 1:30 and 2:40 are 4:10, planned 2:15 and
/// 6:45 are 9:00; scene 1 takes an eighth of a page, scene 3 two.
#[test]
fn a_day_prints_its_sums() {
    let mut s = planned("schedule-printed");
    for (scene, prestop, planned) in [("aaaa", "1:30", "2:15"), ("cccc", "2:40", "6:45")] {
        let sheet = BreakdownEdit::SetSheet {
            scene: scene.into(),
            story_day: String::new(),
            prestop: prestop.into(),
            planned: planned.into(),
            continuity: String::new(),
            note: String::new(),
        };
        s.edit_project(ProjectEdit::Breakdown(sheet)).unwrap();
    }
    s.paginate(Language::English);
    let view = view(&s);
    let day = view.days[0].id.clone();
    let add = ScheduleEdit::PlaceStrip {
        schedule: view.id,
        day,
        at: usize::MAX,
        strip: Strip::Scene {
            scene: "cccc".into(),
        },
    };
    let remove = ScheduleEdit::RemoveStrip {
        schedule: s.schedule_list().remove(0).id,
        day: view.days[1].id.clone(),
        at: 0,
    };
    edit(&mut s, remove);
    edit(&mut s, add);

    let days = self::view(&s).days;

    let printed = (&days[0].pages, &days[0].prestop, &days[0].planned);
    assert_eq!(printed, (&"3/8".into(), &"4:10".into(), &"9:00".into()));
    assert_eq!(
        (&days[1].pages, &days[1].prestop),
        (&String::new(), &String::new())
    );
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

/// A book without scene numbers: the strips count the scenes, as the PDF does.
#[test]
fn a_strip_of_an_unnumbered_book_counts() {
    let book = BOOK
        .replace(" #1#", "")
        .replace(" #2#", "")
        .replace(" #3#", "");
    let mut unnumbered = project();
    // The register as the book makes it.
    unnumbered.scenes.clear();
    let mut s = open_with("schedule-unnumbered", &unnumbered, &book);
    edit(&mut s, ScheduleEdit::AddSchedule { name: "A".into() });

    let numbers: Vec<String> = view(&s).unscheduled.into_iter().map(|r| r.number).collect();

    assert_eq!(numbers, ["1", "2", "3"]);
}

/// A version with one day per entry: date, unit, scene.
fn dated(name: &str, days: &[(&str, u8, &str)]) -> ScheduleView {
    let mut s = open(name);
    edit(&mut s, ScheduleEdit::AddSchedule { name: "A".into() });
    let schedule = view(&s).id;
    for (date, unit, scene) in days {
        let add = ScheduleEdit::AddDay {
            schedule: schedule.clone(),
            date: Some((*date).into()),
            unit: NonZeroU8::new(*unit).unwrap(),
        };
        edit(&mut s, add);
        let place = ScheduleEdit::PlaceStrip {
            schedule: schedule.clone(),
            day: view(&s).days.last().unwrap().id.clone(),
            at: 0,
            strip: Strip::Scene {
                scene: (*scene).into(),
            },
        };
        edit(&mut s, place);
    }

    view(&s)
}

fn line<'a>(view: &'a ScheduleView, character: &str) -> &'a DoodLine {
    view.dood.iter().find(|l| l.character == character).unwrap()
}

/// Two units on one date are one working day, and no hold for who works with one of them.
#[test]
fn two_units_share_a_working_day() {
    let days = [
        ("2027-03-15", 1, "aaaa"),
        ("2027-03-15", 2, "cccc"),
        ("2027-03-16", 1, "bbbb"),
    ];

    let view = dated("schedule-units", &days);

    let (anna, waerter) = (line(&view, "anna"), line(&view, "waerter"));
    assert_eq!((anna.work, anna.hold), (2, 0));
    assert_eq!((waerter.work, waerter.hold), (2, 0));
    assert_eq!(waerter.marks, ["SW", "WF"]);
    assert_eq!((waerter.first, waerter.last), (0, 1));
    assert_eq!(view.dood_days[0].date.as_deref(), Some("2027-03-15"));
    let first = [view.days[0].id.clone(), view.days[1].id.clone()];
    assert_eq!(view.dood_days[0].days, first);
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

fn add_version(s: &mut Session, name: &str) {
    edit(s, ScheduleEdit::AddSchedule { name: name.into() });
}

fn names(s: &Session) -> Vec<String> {
    s.schedule_list().into_iter().map(|v| v.name).collect()
}

fn id_of(s: &Session, name: &str) -> String {
    s.schedule_list()
        .into_iter()
        .find(|v| v.name == name)
        .unwrap()
        .id
}

/// No two versions share a name, blanks and case aside; a copy takes the next free one.
#[test]
fn version_names_are_unique() {
    let mut s = open("schedule-names");
    add_version(&mut s, "Sommer");
    add_version(&mut s, "Winter");
    let winter = id_of(&s, "Winter");

    let added = ScheduleEdit::AddSchedule {
        name: " sommer ".into(),
    };
    let renamed = ScheduleEdit::RenameSchedule {
        schedule: winter.clone(),
        name: "SOMMER".into(),
    };
    for refused in [added, renamed] {
        let result = s.edit_project(ProjectEdit::Schedule(refused));
        assert!(
            matches!(result, Err(ServiceError::NameTaken(_))),
            "{result:?}"
        );
    }
    edit(
        &mut s,
        ScheduleEdit::RenameSchedule {
            schedule: winter.clone(),
            name: "winter".into(),
        },
    );
    for _ in 0..2 {
        let copy = ScheduleEdit::CopySchedule {
            schedule: winter.clone(),
            name: "Sommer".into(),
        };
        edit(&mut s, copy);
    }

    let mut all = names(&s);
    all.sort();
    assert_eq!(all, ["Sommer", "Sommer (2)", "Sommer (3)", "winter"]);
}

/// A project that already holds two versions of one name opens, saves and can be edited.
#[test]
fn two_versions_of_one_name_load() {
    let mut twins = project();
    for id in ["1111", "2222"] {
        twins.schedules.push(Schedule {
            id: id.into(),
            name: "A".into(),
            days: Vec::new(),
        });
    }
    let mut s = open_with("schedule-twins", &twins, BOOK);

    let day = ScheduleEdit::AddDay {
        schedule: "1111".into(),
        date: None,
        unit: NonZeroU8::MIN,
    };
    edit(&mut s, day);
    let kept = ScheduleEdit::RenameSchedule {
        schedule: "1111".into(),
        name: "A".into(),
    };
    edit(&mut s, kept);
    s.save(OnOutside::Ask).unwrap();

    assert_eq!(names(&Session::open(s.dir()).unwrap()), ["A", "A"]);
}

/// Two sessions each add the first version: the later save asks, and both versions stay.
#[test]
fn two_first_versions_load() {
    let mut a = open("schedule-two-first");
    let mut b = Session::open(a.dir()).unwrap();
    add_version(&mut a, "A");
    add_version(&mut b, "B");

    a.save(OnOutside::Ask).unwrap();
    assert_eq!(b.save(OnOutside::Ask).unwrap(), Saved::Conflict);
    b.save(OnOutside::Overwrite).unwrap();

    let again = Session::open(a.dir()).unwrap();
    let active: Vec<(String, bool)> = again
        .schedule_list()
        .into_iter()
        .map(|v| (v.name, v.active))
        .collect();
    assert_eq!(active.len(), 2);
    assert!(active.contains(&("A".into(), false)));
    assert!(active.contains(&("B".into(), true)));
}

/// A blank line before the book moves every heading; the days keep the lengths of the last
/// layout.
#[test]
fn lengths_stay_until_the_next_layout() {
    let mut s = planned("schedule-blank-line");
    s.paginate(Language::English);
    let before = view(&s).days;

    let text = format!("\n{}", s.script_text());
    s.set_script_text(&text);

    assert_eq!(view(&s).days, before);
}

/// Two activations from the same state meet as a conflict of `projekt.toml` alone.
#[test]
fn two_activations_are_a_conflict() {
    let mut a = open("schedule-two-activations");
    for name in ["A", "B", "C"] {
        add_version(&mut a, name);
    }
    a.save(OnOutside::Ask).unwrap();
    let mut b = Session::open(a.dir()).unwrap();

    let id = |s: &Session, name: &str| {
        s.schedule_list()
            .into_iter()
            .find(|v| v.name == name)
            .unwrap()
            .id
    };
    let second = id(&a, "B");
    edit(&mut a, ScheduleEdit::ActivateSchedule { schedule: second });
    let third = id(&b, "C");
    edit(&mut b, ScheduleEdit::ActivateSchedule { schedule: third });
    a.save(OnOutside::Ask).unwrap();

    assert_eq!(b.save(OnOutside::Ask).unwrap(), Saved::Conflict);
    let files: Vec<&str> = b.outside().iter().map(|f| f.name.as_str()).collect();
    assert_eq!(files, ["projekt.toml"]);
}

/// Removing the active version leaves none; undo brings the version and the choice back.
#[test]
fn undo_restores_the_active_version() {
    let mut s = planned("schedule-remove-active");
    let before = view(&s);

    let remove = ScheduleEdit::RemoveSchedule {
        schedule: before.id.clone(),
    };
    edit(&mut s, remove);
    assert!(s.schedule_list().is_empty());

    s.undo();
    assert_eq!(view(&s), before);
}

/// A line of `kind` at the end of day `day` (from 0), `duration` as typed.
fn add_line(s: &mut Session, day: usize, kind: FreeKind, duration: &str) {
    let view = view(s);
    let add = ScheduleEdit::AddLine {
        schedule: view.id,
        day: view.days[day].id.clone(),
        at: usize::MAX,
        kind,
        note: "Licht".into(),
        duration: duration.into(),
        no_print: false,
    };
    edit(s, add);
}

/// Free lines count into the day's time, shown apart; kept lines and the days' kinds are saved,
/// each edit one undo step.
#[test]
fn free_lines_and_days_off() {
    let mut s = planned("schedule-lines");
    add_line(&mut s, 0, FreeKind::Rebuild, "1:30");
    add_line(&mut s, 0, FreeKind::Banner, "");

    let day = view(&s).days.remove(0);
    let kinds: Vec<&str> = day.strips.iter().map(|r| r.kind).collect();
    assert_eq!(kinds, ["scene", "rebuild", "banner"]);
    assert_eq!((day.planned.as_str(), day.free.as_str()), ("1:30", "1:30"));
    assert_eq!(day.strips[1].duration, "1:30");

    let shown = view(&s);
    let keep = ScheduleEdit::RememberLine {
        schedule: shown.id.clone(),
        day: shown.days[0].id.clone(),
        at: 1,
    };
    edit(&mut s, keep);
    let off = ScheduleEdit::EditDay {
        schedule: shown.id,
        day: shown.days[0].id.clone(),
        date: None,
        unit: NonZeroU8::MIN,
        kind: Some(DayKind::Off),
    };
    edit(&mut s, off);
    let after = view(&s);
    let numbers: Vec<_> = after.days.iter().map(|d| d.number).collect();
    assert_eq!(numbers, [None, Some(1)]);
    assert_eq!(after.days[0].scenes, 1, "the scene stays");
    assert_eq!(after.templates[0].duration, "1:30");
    assert!(!after.templates[0].no_print);

    s.undo();
    assert_eq!(view(&s).days[0].kind, DayKind::Shoot);
    s.undo();
    assert!(view(&s).templates.is_empty());
    s.redo();
    s.redo();

    s.save(OnOutside::Ask).unwrap();
    assert_eq!(view(&Session::open(s.dir()).unwrap()), after);
}

fn numbers(view: &ScheduleView) -> Vec<String> {
    view.days
        .iter()
        .map(|d| d.strips.iter().map(|r| r.number.as_str()).collect())
        .collect()
}

fn rough(s: &mut Session, sort: &[SortKey], by: DayMeasure, limit: &str) {
    let plan = ScheduleEdit::RoughPlan {
        name: "Rohplan".into(),
        sort: sort.to_vec(),
        by,
        limit: limit.into(),
    };
    edit(s, plan);
}

/// A time of day of the project's own is sorted as the day or night it counts as (K-24).
#[test]
fn own_times_of_day_sort_as_day_or_night() {
    let book = "EXT. A – NACHT #1#\n\nEins.\n\nEXT. B – VORMITTAG #2#\n\nZwei.\n\n\
        EXT. C – BLAUE STUNDE #3#\n\nDrei.\n\nEXT. D – TAG #4#\n\nVier.\n\n";
    let mut own = project();
    own.scenes = vec![
        scene("aaaa", "1", "EXT. A – NACHT"),
        scene("bbbb", "2", "EXT. B – VORMITTAG"),
        scene("cccc", "3", "EXT. C – BLAUE STUNDE"),
        scene("dddd", "4", "EXT. D – TAG"),
    ];
    let mut s = open_with("schedule-own-times", &own, book);
    s.add_word(WordList::Times, "VORMITTAG", Daylight::Day)
        .unwrap();
    s.add_word(WordList::Times, "BLAUE STUNDE", Daylight::Night)
        .unwrap();

    rough(
        &mut s,
        &[SortKey::Time, SortKey::Book],
        DayMeasure::Scenes,
        "2",
    );

    assert_eq!(numbers(&view(&s)), ["24", "13"]);
}

/// A rough plan is a new version of every scene, sorted and split; the old one stays, and one
/// undo takes it back.
#[test]
fn a_rough_plan_is_a_new_version() {
    let mut s = planned("schedule-rough");
    let before = view(&s);

    // Interiors first: 1, 2, then the exterior 3.
    rough(&mut s, &[SortKey::Setting], DayMeasure::Scenes, "2");

    assert_eq!(names(&s).len(), 2);
    let made = s.schedule(&id_of(&s, "Rohplan")).unwrap();
    assert_eq!(numbers(&made), ["12", "3"]);
    assert!(!made.active);
    assert!(made.unscheduled.is_empty());
    assert_eq!(s.schedule(&before.id).unwrap(), before);

    rough(&mut s, &[SortKey::Time], DayMeasure::Scenes, "9");
    let second = s.schedule(&id_of(&s, "Rohplan (2)")).unwrap();
    assert_eq!(numbers(&second), ["132"]);

    s.undo();
    s.undo();
    assert_eq!(names(&s), ["A"]);
}

/// The strips keep their order, the free line with the scene after it.
#[test]
fn days_are_split_anew() {
    let mut s = planned("schedule-split");
    let before = view(&s);
    add_line(&mut s, 0, FreeKind::Move, "0:30");

    let split = ScheduleEdit::SplitDays {
        schedule: before.id.clone(),
        by: DayMeasure::Scenes,
        limit: "5".into(),
        skip_weekends: false,
    };
    let preview = s.preview_plan(&split).unwrap();
    edit(&mut s, split);

    let after = view(&s);
    let kinds: Vec<&str> = after.days[0].strips.iter().map(|r| r.kind).collect();
    assert_eq!(kinds, ["scene", "move", "scene", "break"]);
    assert_eq!((after.days.len(), preview.days), (1, 1));
    assert_eq!(after.days[0].id, before.days[0].id);

    s.undo();
    assert_eq!(view(&s).days.len(), 2);
}

#[test]
fn a_preview_names_what_has_no_length() {
    let mut s = planned("schedule-preview");
    s.paginate(Language::English);
    let id = view(&s).id;
    let of = |by, limit: &str| {
        s.preview_plan(&ScheduleEdit::RoughPlan {
            name: "R".into(),
            sort: Vec::new(),
            by,
            limit: limit.into(),
        })
    };

    let planned = of(DayMeasure::Planned, "0:20").unwrap();
    assert_eq!((planned.days, planned.without_length), (3, 3));
    assert_eq!(planned.fallback, "0:30");
    assert_eq!(planned.oversize, ["1", "2", "3"]);
    assert_eq!(of(DayMeasure::Pages, "4").unwrap().without_length, 0);
    for bad in ["", "0", "x"] {
        assert!(of(DayMeasure::Scenes, bad).is_err(), "{bad}");
    }
    assert!(!id.is_empty());
}

/// The scenes on no day follow the keys asked for; the book order lists them all.
#[test]
fn unscheduled_scenes_are_sorted() {
    let mut s = open("schedule-sorted");
    edit(&mut s, ScheduleEdit::AddSchedule { name: "A".into() });
    let id = view(&s).id;
    let open = |sort: &[SortKey]| -> String {
        let view = s.schedule_sorted(&id, sort).unwrap();
        view.unscheduled.iter().map(|r| r.number.as_str()).collect()
    };

    assert_eq!(open(&[]), "123");
    // Places: DECK, HAFEN, WACHRAUM.
    assert_eq!(open(&[SortKey::ScriptPlace]), "321");
    assert_eq!(open(&[SortKey::Time, SortKey::ScriptPlace]), "312");
    assert_eq!(view(&s).book, ["aaaa", "bbbb", "cccc"]);
}

/// 300 scenes are planned in one edit.
#[test]
fn many_scenes_are_planned() {
    let mut big = project();
    big.scenes = (1..=300)
        .map(|n| {
            let place = if n % 2 == 0 { "HOF" } else { "SAAL" };
            team_common::scene(
                &format!("s{n:03}"),
                &n.to_string(),
                &format!("INT. {place} {n} – TAG"),
            )
        })
        .collect();
    let mut s = open_with("schedule-many", &big, "");

    rough(&mut s, &SortKey::ROUGH, DayMeasure::Scenes, "10");

    assert_eq!(view(&s).days.len(), 30);
}

/// A scene struck from the book stays on the strips, takes nothing and opens no day.
#[test]
fn struck_scenes_count_nothing_when_split() {
    let only_first = &BOOK[..BOOK.find("INT. HAFEN").unwrap()];
    let mut s = open_with("schedule-struck", &project(), only_first);
    edit(&mut s, ScheduleEdit::AddSchedule { name: "A".into() });
    let schedule = view(&s).id;
    let add = ScheduleEdit::AddDay {
        schedule: schedule.clone(),
        date: None,
        unit: NonZeroU8::MIN,
    };
    edit(&mut s, add);
    let day = view(&s).days[0].id.clone();
    for scene in ["aaaa", "bbbb", "cccc"] {
        let place = ScheduleEdit::PlaceStrip {
            schedule: schedule.clone(),
            day: day.clone(),
            at: usize::MAX,
            strip: Strip::Scene {
                scene: scene.into(),
            },
        };
        edit(&mut s, place);
    }
    s.paginate(Language::English);
    let split = |by, limit: &str| ScheduleEdit::SplitDays {
        schedule: schedule.clone(),
        by,
        limit: limit.into(),
        skip_weekends: false,
    };

    let pages = s.preview_plan(&split(DayMeasure::Pages, "4")).unwrap();
    assert_eq!((pages.days, pages.without_length), (1, 0));
    let preview = s.preview_plan(&split(DayMeasure::Scenes, "1")).unwrap();
    assert_eq!((preview.days, preview.struck), (1, 2));

    edit(&mut s, split(DayMeasure::Scenes, "1"));
    assert_eq!(numbers(&view(&s)), ["123"]);
}

/// Places sort as names are read: umlauts with their letter, numbers by value.
#[test]
fn places_sort_by_letter_and_number() {
    let headings = [
        "ZOO",
        "ZIMMER 10",
        "ÖLMÜHLE",
        "ZIMMER 2",
        "BAD",
        "ÄRZTEHAUS",
    ];
    let mut named = project();
    let mut book = String::new();
    named.scenes.clear();
    for (i, place) in headings.iter().enumerate() {
        let (number, heading) = ((i + 1).to_string(), format!("INT. {place} – TAG"));
        book += &format!("{heading} #{number}#\n\nStille.\n\n");
        named
            .scenes
            .push(scene(&format!("s{i}"), &number, &heading));
    }
    let mut s = open_with("schedule-places", &named, &book);
    edit(&mut s, ScheduleEdit::AddSchedule { name: "A".into() });

    let view = s
        .schedule_sorted(&view(&s).id, &[SortKey::ScriptPlace])
        .unwrap();

    let shown: Vec<&str> = view.unscheduled.iter().map(|r| r.number.as_str()).collect();
    // ÄRZTEHAUS, BAD, ÖLMÜHLE, ZIMMER 2, ZIMMER 10, ZOO.
    assert_eq!(shown, ["6", "5", "3", "4", "2", "1"]);
}

/// A day's limit typed without a colon is hours of shooting time, minutes of pre-stop.
#[test]
fn a_bare_day_limit_is_the_larger_unit() {
    let s = planned("schedule-bare-limit");
    let days = |by, limit: &str| {
        let plan = ScheduleEdit::RoughPlan {
            name: "R".into(),
            sort: Vec::new(),
            by,
            limit: limit.into(),
        };
        let found = s.preview_plan(&plan).unwrap();
        (found.days, found.oversize.len())
    };

    assert_eq!(days(DayMeasure::Planned, "10"), (1, 0));
    assert_eq!(days(DayMeasure::Prestop, " 4 "), (1, 0));
}
