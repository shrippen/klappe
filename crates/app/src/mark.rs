//! The fields of a mark typed or picked on the card: pose, arrival, departure, pause, pace and
//! the camera's aim, rig and lens, each as a plan edit. Like the tools (`tools.rs`), no geometry here.

use klappe_services::{
    read_number, Arrival, Departure, Field, Pace, PlanEdit, Pose, Range, Rig, Source, Unit,
};

use crate::tools::Typed;

/// The mark of a figure, as a selection names it: itself, or the figure for its mark at the
/// playhead.
fn is_figure_mark(selected: &Source) -> bool {
    matches!(selected, Source::Mark { .. } | Source::Figure(_))
}

/// The pose `name` for the selected figure mark, as an edit. `None` for a selection that is
/// no figure mark or a name that is no pose.
pub fn pose_edit(selected: Option<&Source>, name: &str) -> Option<PlanEdit> {
    let source = selected.filter(|s| is_figure_mark(s))?;
    let pose = Pose::from_name(name)?;

    Some(PlanEdit::SetPose {
        source: source.clone(),
        pose,
    })
}

/// The arrival `name` for the selected figure mark, as an edit. `None` for a selection that
/// is no figure mark or a name that is no arrival.
pub fn arrival_edit(selected: Option<&Source>, name: &str) -> Option<PlanEdit> {
    let source = selected.filter(|s| is_figure_mark(s))?;
    let arrival = Arrival::from_name(name)?;

    Some(PlanEdit::SetArrival {
        source: source.clone(),
        arrival,
    })
}

/// The departure `name` for the selected figure mark, as an edit. `None` for a selection
/// that is no figure mark or a name that is no departure.
pub fn departure_edit(selected: Option<&Source>, name: &str) -> Option<PlanEdit> {
    let source = selected.filter(|s| is_figure_mark(s))?;
    let departure = Departure::from_name(name)?;

    Some(PlanEdit::SetDeparture {
        source: source.clone(),
        departure,
    })
}

/// Whether `selected` is a camera, which stands for its mark at the playhead, or one of its marks.
fn is_camera_mark(selected: &&Source) -> bool {
    matches!(selected, Source::Camera(_) | Source::CameraMark { .. })
}

/// The pause typed for the selected mark (figure, camera or object), as an edit.
pub fn hold_edit(selected: Option<&Source>, text: &str) -> Typed {
    let source = selected.filter(|s| {
        is_figure_mark(s)
            || matches!(
                s,
                Source::Camera(_)
                    | Source::CameraMark { .. }
                    | Source::Object(_)
                    | Source::ObjectMark { .. }
            )
    })?;
    let hold_s = read_number(Field::HoldS, text, Unit::Second, Range::NotNegative);

    Some(hold_s.map(|hold_s| PlanEdit::SetHold {
        source: source.clone(),
        hold_s,
    }))
}

/// The figure `figure` (empty: none) carrying the selected object from its mark on, as an
/// edit (LH-24). `None` for a selection that is no object or object mark.
pub fn carrier_edit(selected: Option<&Source>, figure: &str) -> Option<PlanEdit> {
    let source = selected.filter(|s| matches!(s, Source::Object(_) | Source::ObjectMark { .. }))?;

    Some(PlanEdit::SetCarrier {
        source: source.clone(),
        figure: (!figure.is_empty()).then(|| figure.to_owned()),
    })
}

/// The lens height and the tilt typed for the selected camera mark, as an edit (LH-34). The
/// session checks the limits.
pub fn aim_edit(selected: Option<&Source>, height: &str, tilt: &str) -> Typed {
    let source = selected.filter(is_camera_mark)?;
    let height_m = read_number(Field::Height, height, Unit::Metre, Range::Any);
    let aimed = height_m.and_then(|height_m| {
        Ok(PlanEdit::SetCameraAim {
            source: source.clone(),
            height_m,
            tilt_deg: read_number(Field::Tilt, tilt, Unit::Degree, Range::Any)?,
        })
    });

    Some(aimed)
}

/// The rig `name` for the selected camera mark, as an edit. `None` for a selection that is no
/// camera or a name that is no rig. The session refuses a tripod that would have to move.
pub fn rig_edit(selected: Option<&Source>, name: &str) -> Option<PlanEdit> {
    let source = selected.filter(is_camera_mark)?;
    let rig = Rig::from_name(name)?;

    Some(PlanEdit::SetRig {
        source: source.clone(),
        rig,
    })
}

/// The lens typed for the selected camera mark, as an edit (LH-33): an empty text states
/// none. The session checks the limits.
pub fn mark_lens_edit(selected: Option<&Source>, text: &str) -> Typed {
    let source = selected.filter(is_camera_mark)?;
    let lens_mm = match text.trim().is_empty() {
        true => Ok(None),
        false => read_number(Field::Lens, text, Unit::Millimetre, Range::Positive).map(Some),
    };

    Some(lens_mm.map(|lens_mm| PlanEdit::SetMarkLens {
        source: source.clone(),
        lens_mm,
    }))
}

/// The pace for the way to the selected figure mark, as an edit: `text` is a pace name
/// (`walk`, `run`) or a speed in m/s typed in. `None` for a selection that is no figure
/// mark. The session checks the limits of a speed.
pub fn pace_edit(selected: Option<&Source>, text: &str) -> Typed {
    let source = selected.filter(|s| is_figure_mark(s))?;
    let pace = match Pace::from_name(text.trim()) {
        Some(pace) => Ok(pace),
        None => {
            read_number(Field::Pace, text, Unit::MetrePerSecond, Range::Positive).map(Pace::Speed)
        }
    };

    Some(pace.map(|pace| PlanEdit::SetPace {
        source: source.clone(),
        pace,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::edit_of;

    #[test]
    fn a_pose_name_for_a_figure_mark_is_a_set_pose() {
        let mark = Source::Mark {
            character: "elisabeth".into(),
            index: 1,
        };

        assert_eq!(
            pose_edit(Some(&mark), "sitting"),
            Some(PlanEdit::SetPose {
                source: mark.clone(),
                pose: Pose::Sitting
            })
        );
        assert!(pose_edit(Some(&Source::Figure("elisabeth".into())), "lying").is_some());
        assert_eq!(pose_edit(Some(&mark), "flying"), None);
        assert_eq!(pose_edit(Some(&Source::Camera("a".into())), "lying"), None);
        assert_eq!(pose_edit(None, "lying"), None);
    }

    #[test]
    fn arrival_and_departure_names_for_a_figure_mark_are_edits() {
        let mark = Source::Mark {
            character: "elisabeth".into(),
            index: 1,
        };

        assert_eq!(
            arrival_edit(Some(&mark), "appear"),
            Some(PlanEdit::SetArrival {
                source: mark.clone(),
                arrival: Arrival::Appear
            })
        );
        assert_eq!(
            departure_edit(Some(&mark), "leave"),
            Some(PlanEdit::SetDeparture {
                source: mark.clone(),
                departure: Departure::Leave
            })
        );
        assert!(arrival_edit(Some(&Source::Figure("elisabeth".into())), "walk").is_some());
        assert_eq!(arrival_edit(Some(&mark), "fly"), None);
        assert_eq!(departure_edit(Some(&mark), "fly"), None);
        assert_eq!(
            arrival_edit(Some(&Source::Camera("a".into())), "walk"),
            None
        );
        assert_eq!(departure_edit(None, "stay"), None);
        assert_eq!(Arrival::Appear.name(), "appear");
        assert_eq!(Departure::Leave.name(), "leave");
    }

    #[test]
    fn a_pause_typed_for_a_mark_is_a_set_hold() {
        let camera = Source::Camera("a".into());

        assert_eq!(
            edit_of(hold_edit(Some(&camera), " 2,5 ")),
            Some(PlanEdit::SetHold {
                source: camera.clone(),
                hold_s: 2.5
            })
        );
        assert!(edit_of(hold_edit(Some(&camera), "0")).is_some());
        assert_eq!(edit_of(hold_edit(Some(&camera), "-1")), None);
        assert_eq!(edit_of(hold_edit(Some(&camera), "lang")), None);
        assert_eq!(edit_of(hold_edit(Some(&camera), "")), None);
        assert_eq!(edit_of(hold_edit(Some(&Source::Wall(0)), "1")), None);
        assert_eq!(edit_of(hold_edit(None, "1")), None);
    }

    #[test]
    fn a_figure_for_an_object_mark_is_a_set_carrier() {
        let mark = Source::ObjectMark {
            object: "chair".into(),
            index: 1,
        };

        assert_eq!(
            carrier_edit(Some(&mark), "elisabeth"),
            Some(PlanEdit::SetCarrier {
                source: mark.clone(),
                figure: Some("elisabeth".into())
            })
        );
        assert_eq!(
            carrier_edit(Some(&Source::Object("chair".into())), ""),
            Some(PlanEdit::SetCarrier {
                source: Source::Object("chair".into()),
                figure: None
            })
        );
        assert_eq!(carrier_edit(Some(&Source::Figure("e".into())), "e"), None);
        assert_eq!(carrier_edit(None, "e"), None);
        assert!(edit_of(hold_edit(Some(&mark), "2")).is_some());
    }

    #[test]
    fn a_height_and_tilt_typed_for_a_camera_mark_are_a_set_camera_aim() {
        let camera = Source::Camera("a".into());

        assert_eq!(
            edit_of(aim_edit(Some(&camera), " 2,4 ", "-15.5")),
            Some(PlanEdit::SetCameraAim {
                source: camera.clone(),
                height_m: 2.4,
                tilt_deg: -15.5
            })
        );
        assert!(edit_of(aim_edit(Some(&camera), "0", "0")).is_some());
        assert_eq!(edit_of(aim_edit(Some(&camera), "", "0")), None);
        assert_eq!(edit_of(aim_edit(Some(&camera), "1", "")), None);
        assert_eq!(edit_of(aim_edit(Some(&camera), "hoch", "0")), None);
        assert_eq!(edit_of(aim_edit(Some(&camera), "1", "NaN")), None);
        assert_eq!(edit_of(aim_edit(Some(&camera), "inf", "0")), None);
        let figure = Source::Figure("elisabeth".into());
        assert_eq!(edit_of(aim_edit(Some(&figure), "1", "0")), None);
        assert_eq!(edit_of(aim_edit(None, "1", "0")), None);
    }

    #[test]
    fn a_rig_name_for_a_camera_is_a_set_rig() {
        let camera = Source::Camera("a".into());

        assert_eq!(
            rig_edit(Some(&camera), "crane"),
            Some(PlanEdit::SetRig {
                source: camera.clone(),
                rig: Rig::Crane
            })
        );
        assert_eq!(
            rig_edit(Some(&camera), "drone"),
            Some(PlanEdit::SetRig {
                source: camera.clone(),
                rig: Rig::Drone
            })
        );
        assert_eq!(rig_edit(Some(&camera), "hovercraft"), None);
        assert_eq!(rig_edit(Some(&Source::Figure("e".into())), "crane"), None);
        assert_eq!(rig_edit(None, "crane"), None);
    }

    #[test]
    fn a_lens_typed_for_a_camera_mark_is_a_set_mark_lens() {
        let camera = Source::Camera("a".into());
        let lens = |text| edit_of(mark_lens_edit(Some(&camera), text));
        let set = |lens_mm| {
            Some(PlanEdit::SetMarkLens {
                source: camera.clone(),
                lens_mm,
            })
        };

        assert_eq!(lens(" 85 mm "), set(Some(85.0)));
        assert_eq!(lens("35,5"), set(Some(35.5)));
        assert_eq!(lens("  "), set(None));
        assert_eq!(lens("0"), None);
        assert_eq!(lens("-5"), None);
        assert_eq!(lens("weit"), None);
        assert_eq!(edit_of(mark_lens_edit(Some(&Source::Wall(0)), "50")), None);
        assert_eq!(edit_of(mark_lens_edit(None, "50")), None);
    }

    #[test]
    fn a_pace_name_or_speed_for_a_figure_mark_is_a_set_pace() {
        let mark = Source::Mark {
            character: "elisabeth".into(),
            index: 1,
        };
        let pace_of = |text| match pace_edit(Some(&mark), text) {
            Some(Ok(PlanEdit::SetPace { pace, .. })) => Some(pace),
            _ => None,
        };

        assert_eq!(pace_of("run"), Some(Pace::Run));
        assert_eq!(pace_of("walk"), Some(Pace::Walk));
        assert_eq!(pace_of("2,5"), Some(Pace::Speed(2.5)));
        assert_eq!(pace_of("2.5 m/s"), Some(Pace::Speed(2.5)));
        assert_eq!(pace_of("0"), None);
        assert_eq!(pace_of("crawl"), None);
        assert!(matches!(pace_edit(Some(&mark), "0"), Some(Err(_))));
        assert!(pace_edit(Some(&Source::Camera("a".into())), "run").is_none());
        assert!(pace_edit(None, "run").is_none());
    }
}
