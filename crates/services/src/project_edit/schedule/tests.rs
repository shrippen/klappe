#![allow(clippy::unwrap_used)]

use klappe_model::{FreeLine, Scene, FIRST_UNIT};

use super::*;

const ONE: NonZeroU8 = NonZeroU8::MIN;

fn project() -> Project {
    let mut project = Project::new("T");
    for id in ["s1", "s2", "s3"] {
        project.scenes.push(Scene {
            id: id.into(),
            ..Scene::default()
        });
    }
    apply(
        &mut project,
        &ScheduleEdit::AddSchedule { name: "A".into() },
    )
    .unwrap();
    let schedule = project.schedules[0].id.clone();
    for _ in 0..2 {
        let edit = ScheduleEdit::AddDay {
            schedule: schedule.clone(),
            date: None,
            unit: ONE,
        };
        apply(&mut project, &edit).unwrap();
    }

    project
}

fn ids(project: &Project) -> (String, String, String) {
    let schedule = &project.schedules[0];

    (
        schedule.id.clone(),
        schedule.days[0].id.clone(),
        schedule.days[1].id.clone(),
    )
}

fn place(project: &mut Project, day: &str, at: usize, scene: &str) {
    let (schedule, _, _) = ids(project);
    let edit = ScheduleEdit::PlaceStrip {
        schedule,
        day: day.into(),
        at,
        strip: Strip::Scene {
            scene: scene.into(),
        },
    };
    apply(project, &edit).unwrap();
}

fn scenes(project: &Project, day: usize) -> Vec<&str> {
    project.schedules[0].days[day].scenes().collect()
}

/// The first version is active, a copy is not; activating one ends the other; removing
/// the active one leaves none.
#[test]
fn one_version_is_active() {
    let mut project = project();
    let (first, _, _) = ids(&project);
    let copy = ScheduleEdit::CopySchedule {
        schedule: first.clone(),
        name: "B".into(),
    };
    apply(&mut project, &copy).unwrap();
    let named = |project: &Project, name: &str| {
        project
            .schedules
            .iter()
            .find(|s| s.name == name)
            .unwrap()
            .clone()
    };
    let (a, b) = (named(&project, "A"), named(&project, "B"));

    assert_eq!(project.active_schedule.as_ref(), Some(&a.id));
    assert_eq!(a.id, first);
    assert_eq!(a.days, b.days);

    let activate = ScheduleEdit::ActivateSchedule {
        schedule: b.id.clone(),
    };
    apply(&mut project, &activate).unwrap();

    assert_eq!(project.active_schedule.as_ref(), Some(&b.id));

    let remove = ScheduleEdit::RemoveSchedule { schedule: b.id };
    apply(&mut project, &remove).unwrap();

    assert_eq!(project.active_schedule, None);
}

/// A scene placed again moves: it is never on two strips.
#[test]
fn a_scene_moves_between_days() {
    let mut project = project();
    let (_, d1, d2) = ids(&project);

    place(&mut project, &d1, 0, "s1");
    place(&mut project, &d1, 9, "s2");
    place(&mut project, &d2, 0, "s1");

    assert_eq!(scenes(&project, 0), ["s2"]);
    assert_eq!(scenes(&project, 1), ["s1"]);

    place(&mut project, &d2, 0, "s2");

    assert!(scenes(&project, 0).is_empty());
    assert_eq!(scenes(&project, 1), ["s2", "s1"]);
}

/// Unknown scenes, versions and days and impossible dates are refused.
#[test]
fn wrong_names_are_refused() {
    let mut project = project();
    let (schedule, day, _) = ids(&project);
    let strip = |scene: &str| Strip::Scene {
        scene: scene.into(),
    };

    let unknown = ScheduleEdit::PlaceStrip {
        schedule: schedule.clone(),
        day: day.clone(),
        at: 0,
        strip: strip("nope"),
    };
    let no_day = ScheduleEdit::PlaceStrip {
        schedule: schedule.clone(),
        day: "nope".into(),
        at: 0,
        strip: strip("s1"),
    };
    let bad_date = ScheduleEdit::EditDay {
        schedule,
        day,
        date: Some("2027-02-30".into()),
        unit: ONE,
        kind: None,
    };

    assert!(matches!(
        apply(&mut project, &unknown),
        Err(ServiceError::NoScene(_))
    ));
    assert!(matches!(
        apply(&mut project, &no_day),
        Err(ServiceError::NoDay(_))
    ));
    assert!(matches!(
        apply(&mut project, &bad_date),
        Err(ServiceError::BadValue { .. })
    ));
    assert!(project.schedules[0].days[0].strips.is_empty());
}

fn move_strip(project: &mut Project, (day, from): (&str, usize), (to_day, at): (&str, usize)) {
    let (schedule, _, _) = ids(project);
    let edit = ScheduleEdit::MoveStrip {
        schedule,
        day: day.into(),
        from,
        to_day: to_day.into(),
        at,
    };
    apply(project, &edit).unwrap();
}

/// The index is the strip's place afterwards, down a day too; a break moves like a scene.
#[test]
fn a_strip_moves_in_one_edit() {
    let mut project = project();
    let (schedule, d1, d2) = ids(&project);
    for (at, scene) in ["s1", "s2", "s3"].into_iter().enumerate() {
        place(&mut project, &d1, at, scene);
    }

    move_strip(&mut project, (&d1, 0), (&d1, 2));
    assert_eq!(scenes(&project, 0), ["s2", "s3", "s1"]);
    move_strip(&mut project, (&d1, 2), (&d1, 0));
    assert_eq!(scenes(&project, 0), ["s1", "s2", "s3"]);
    move_strip(&mut project, (&d1, 1), (&d2, 9));
    assert_eq!(scenes(&project, 1), ["s2"]);
    move_strip(&mut project, (&d1, 9), (&d2, 0));
    assert_eq!(scenes(&project, 1), ["s2"]);

    let pause = ScheduleEdit::PlaceStrip {
        schedule: schedule.clone(),
        day: d1.clone(),
        at: 0,
        strip: Strip::Break(FreeLine::default()),
    };
    apply(&mut project, &pause).unwrap();
    move_strip(&mut project, (&d1, 0), (&d2, 0));
    let note = ScheduleEdit::EditLine {
        schedule: schedule.clone(),
        day: d2.clone(),
        at: 0,
        note: " Mittag ".into(),
        duration: "0:45".into(),
        no_print: false,
    };
    apply(&mut project, &note).unwrap();

    assert_eq!(
        project.schedules[0].days[1].strips[0],
        Strip::Break(FreeLine {
            note: "Mittag".into(),
            minutes: Some(45),
            no_print: false,
        })
    );
    let lost = ScheduleEdit::MoveStrip {
        schedule,
        day: d1,
        from: 0,
        to_day: "nope".into(),
        at: 0,
    };
    assert!(matches!(
        apply(&mut project, &lost),
        Err(ServiceError::NoDay(_))
    ));
    assert_eq!(scenes(&project, 0), ["s1", "s3"]);
}

/// A day takes its strips to its new place.
#[test]
fn days_change_their_order() {
    let mut project = project();
    let (schedule, d1, d2) = ids(&project);
    let edit = ScheduleEdit::MoveDay {
        schedule,
        day: d1.clone(),
        at: 1,
    };

    apply(&mut project, &edit).unwrap();

    let days: Vec<&String> = project.schedules[0].days.iter().map(|d| &d.id).collect();
    assert_eq!(days, [&d2, &d1]);
}

/// Removing a strip or a day leaves its scenes unscheduled; units are kept.
#[test]
fn removed_strips_are_unscheduled() {
    let mut project = project();
    let (schedule, d1, d2) = ids(&project);
    place(&mut project, &d1, 0, "s1");
    place(&mut project, &d2, 0, "s2");
    let edit = ScheduleEdit::EditDay {
        schedule: schedule.clone(),
        day: d2.clone(),
        date: Some(" 2027-03-16 ".into()),
        unit: NonZeroU8::new(2).unwrap(),
        kind: None,
    };
    apply(&mut project, &edit).unwrap();

    let day = &project.schedules[0].days[1];
    assert_eq!((day.date.as_deref(), day.unit), (Some("2027-03-16"), 2));
    assert_ne!(day.unit, FIRST_UNIT);

    let remove_strip = ScheduleEdit::RemoveStrip {
        schedule: schedule.clone(),
        day: d1,
        at: 0,
    };
    apply(&mut project, &remove_strip).unwrap();
    let remove_day = ScheduleEdit::RemoveDay { schedule, day: d2 };
    apply(&mut project, &remove_day).unwrap();

    assert_eq!(project.schedules[0].days.len(), 1);
    assert_eq!(project.schedules[0].scheduled().count(), 0);
}

fn line(schedule: &str, day: &str, duration: &str) -> ScheduleEdit {
    ScheduleEdit::AddLine {
        schedule: schedule.into(),
        day: day.into(),
        at: usize::MAX,
        kind: FreeKind::Rebuild,
        note: " Licht ".into(),
        duration: duration.into(),
        no_print: true,
    }
}

/// A duration reads as minutes or `h:mm`; anything else adds nothing.
#[test]
fn a_line_reads_its_duration() {
    let mut project = project();
    let (schedule, day, _) = ids(&project);

    apply(&mut project, &line(&schedule, &day, "45")).unwrap();
    apply(&mut project, &line(&schedule, &day, "1:30")).unwrap();
    let bad = apply(&mut project, &line(&schedule, &day, "bald"));

    // Named as the dialog names it, not as the sheet's planned time.
    let Err(ServiceError::BadValue { field, .. }) = bad else {
        panic!("not refused: {bad:?}");
    };
    assert_eq!(field.name(), "line duration");
    let minutes: Vec<_> = project.schedules[0].days[0]
        .strips
        .iter()
        .map(|s| s.line().unwrap().1.minutes)
        .collect();
    assert_eq!(minutes, [Some(45), Some(90)]);
}

/// A kept line is kept once, inserts as it was and can be forgotten; its copies stay.
#[test]
fn a_kept_line_inserts_again() {
    let mut project = project();
    let (schedule, d1, d2) = ids(&project);
    apply(&mut project, &line(&schedule, &d1, "45")).unwrap();
    let keep = ScheduleEdit::RememberLine {
        schedule: schedule.clone(),
        day: d1,
        at: 0,
    };
    apply(&mut project, &keep).unwrap();
    apply(&mut project, &keep).unwrap();
    assert_eq!(project.line_templates.len(), 1);

    let insert = ScheduleEdit::InsertLineTemplate {
        schedule,
        day: d2,
        at: 0,
        template: 0,
    };
    apply(&mut project, &insert).unwrap();
    apply(
        &mut project,
        &ScheduleEdit::RemoveLineTemplate { template: 0 },
    )
    .unwrap();
    apply(&mut project, &insert).unwrap();

    assert!(project.line_templates.is_empty());
    let days = &project.schedules[0].days;
    assert_eq!(days[1].strips, days[0].strips);
}
