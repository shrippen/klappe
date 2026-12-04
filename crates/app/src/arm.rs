//! What the next click on the plan does for the selection, once a key or the command palette
//! has armed it (LH-104, LH-105, LH-109): no tool is switched. Like the tools (`tools.rs`),
//! no geometry here.

use klappe_services::{track_of, PlanEdit, Point, Source, TrackKind};

/// What the next click does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Armed {
    #[default]
    Idle,
    /// Sets the next mark of the selected figure or camera there (a camera comes by dolly).
    NextMark,
    /// Sets a mark before the first one of the selected figure or camera there.
    MarkBefore,
    /// Sets the axis between the selected figure and the figure clicked.
    AxisTo,
}

impl Armed {
    /// The name QML uses; the end of the text key `arm.hint.<name>`.
    pub fn name(self) -> &'static str {
        match self {
            Armed::Idle => "",
            Armed::NextMark => "nextMark",
            Armed::MarkBefore => "markBefore",
            Armed::AxisTo => "axisTo",
        }
    }

    /// The state `name` names; `None` for the empty name and for any other text.
    pub fn from_name(name: &str) -> Option<Self> {
        [Armed::NextMark, Armed::MarkBefore, Armed::AxisTo]
            .into_iter()
            .find(|a| a.name() == name)
    }
}

/// The figure (its character), camera or set object a selection stands for, a grip of its way
/// included.
enum Subject<'a> {
    Figure(&'a str),
    Camera(&'a str),
    Object(&'a str),
}

/// The track of the session's rule is the subject, but not for a lamp, and not for a grip on an
/// object's size or outline: those arm nothing.
fn subject(selected: Option<&Source>) -> Option<Subject<'_>> {
    let source = selected?;

    if matches!(source, Source::ObjectGrip { .. }) {
        return None;
    }

    match track_of(source)? {
        (TrackKind::Figure, id) => Some(Subject::Figure(id)),
        (TrackKind::Camera, id) => Some(Subject::Camera(id)),
        (TrackKind::Object, id) => Some(Subject::Object(id)),
        (TrackKind::Cut | TrackKind::Light, _) => None,
    }
}

/// Whether `armed` has something to work on with this selection: the next mark needs a figure,
/// a camera or an object, the mark before and the axis a figure (a camera for the mark before).
pub fn can_arm(armed: Armed, selected: Option<&Source>) -> bool {
    match (armed, subject(selected)) {
        (Armed::Idle, _) | (_, None) => false,
        (Armed::AxisTo, Some(subject)) => matches!(subject, Subject::Figure(_)),
        (Armed::MarkBefore, Some(Subject::Object(_))) => false,
        (_, Some(_)) => true,
    }
}

/// The edit a click at `at` makes; `None` for `AxisTo` (see `axis_pair`) and for a selection
/// the state does not fit.
pub fn click_edit(armed: Armed, selected: Option<&Source>, at: Point) -> Option<PlanEdit> {
    let subject = subject(selected)?;

    match (armed, subject) {
        (Armed::NextMark, Subject::Figure(character)) => Some(PlanEdit::AddMark {
            character: character.to_owned(),
            at,
        }),
        (Armed::NextMark, Subject::Camera(camera)) => Some(PlanEdit::AddCameraMark {
            camera: camera.to_owned(),
            at,
        }),
        (Armed::NextMark, Subject::Object(object)) => Some(PlanEdit::AddObjectMark {
            object: object.to_owned(),
            at,
        }),
        (Armed::MarkBefore, Subject::Figure(character)) => Some(PlanEdit::AddMarkBefore {
            source: Source::Figure(character.to_owned()),
            at,
        }),
        (Armed::MarkBefore, Subject::Camera(camera)) => Some(PlanEdit::AddMarkBefore {
            source: Source::Camera(camera.to_owned()),
            at,
        }),
        _ => None,
    }
}

/// The two characters of the axis: the selected figure and the figure `clicked` stands for.
/// `None` when either is no figure; two the same are the session's to refuse.
pub fn axis_pair(selected: Option<&Source>, clicked: Option<&Source>) -> Option<(String, String)> {
    let (Subject::Figure(a), Subject::Figure(b)) = (subject(selected)?, subject(clicked)?) else {
        return None;
    };

    Some((a.to_owned(), b.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn figure(id: &str) -> Source {
        Source::Figure(id.into())
    }

    fn at() -> Point {
        Point::new(2.0, 3.0)
    }

    #[test]
    fn names_read_back() {
        for armed in [Armed::NextMark, Armed::MarkBefore, Armed::AxisTo] {
            assert_eq!(Armed::from_name(armed.name()), Some(armed));
        }
        assert_eq!(Armed::from_name(""), None);
        assert_eq!(Armed::Idle.name(), "");
    }

    /// A figure, its mark and a grip of its way all name the figure; a camera comes by dolly.
    #[test]
    fn a_click_sets_the_next_mark_of_the_selected_figure_or_camera() {
        let mark = Source::Mark {
            character: "e".into(),
            index: 1,
        };

        for selected in [figure("e"), mark] {
            assert_eq!(
                click_edit(Armed::NextMark, Some(&selected), at()),
                Some(PlanEdit::AddMark {
                    character: "e".into(),
                    at: at()
                })
            );
        }
        assert_eq!(
            click_edit(Armed::NextMark, Some(&Source::Camera("a".into())), at()),
            Some(PlanEdit::AddCameraMark {
                camera: "a".into(),
                at: at()
            })
        );
        assert_eq!(
            click_edit(Armed::NextMark, Some(&Source::Wall(0)), at()),
            None
        );
        assert_eq!(click_edit(Armed::NextMark, None, at()), None);
    }

    /// An object, its mark and a grip name the object; it has no mark before the first.
    #[test]
    fn a_click_sets_the_next_mark_of_the_selected_object() {
        let mark = Source::ObjectMark {
            object: "chair".into(),
            index: 0,
        };

        for selected in [Source::Object("chair".into()), mark] {
            assert_eq!(
                click_edit(Armed::NextMark, Some(&selected), at()),
                Some(PlanEdit::AddObjectMark {
                    object: "chair".into(),
                    at: at()
                })
            );
            assert!(can_arm(Armed::NextMark, Some(&selected)));
            assert!(!can_arm(Armed::MarkBefore, Some(&selected)));
            assert!(!can_arm(Armed::AxisTo, Some(&selected)));
        }
    }

    #[test]
    fn a_click_sets_a_mark_before_the_first() {
        assert_eq!(
            click_edit(Armed::MarkBefore, Some(&figure("e")), at()),
            Some(PlanEdit::AddMarkBefore {
                source: figure("e"),
                at: at()
            })
        );
        assert_eq!(
            click_edit(Armed::MarkBefore, Some(&Source::Camera("a".into())), at()),
            Some(PlanEdit::AddMarkBefore {
                source: Source::Camera("a".into()),
                at: at()
            })
        );
        assert_eq!(click_edit(Armed::AxisTo, Some(&figure("e")), at()), None);
    }

    #[test]
    fn the_axis_runs_between_two_figures() {
        let mark = Source::Mark {
            character: "b".into(),
            index: 0,
        };

        assert_eq!(
            axis_pair(Some(&figure("a")), Some(&mark)),
            Some(("a".into(), "b".into()))
        );
        assert_eq!(axis_pair(Some(&figure("a")), Some(&Source::Wall(0))), None);
        assert_eq!(axis_pair(Some(&figure("a")), None), None);
        assert_eq!(
            axis_pair(Some(&Source::Camera("a".into())), Some(&figure("b"))),
            None
        );
    }

    /// A lamp, its grip and a grip on an object's size name no subject.
    #[test]
    fn a_lamp_and_an_object_grip_arm_nothing() {
        let grip = Source::ObjectGrip {
            object: "chair".into(),
            grip: klappe_services::ObjectGrip::Width,
        };
        let beam = Source::LightGrip {
            light: "l".into(),
            grip: klappe_services::LightGrip::Beam,
        };

        for selected in [
            Source::Light("l".into()),
            beam,
            grip,
            Source::Note("n".into()),
        ] {
            assert!(!can_arm(Armed::NextMark, Some(&selected)));
            assert_eq!(click_edit(Armed::NextMark, Some(&selected), at()), None);
        }
    }

    /// A grip on a way names the figure or camera it belongs to.
    #[test]
    fn a_grip_on_a_way_arms_its_figure_or_camera() {
        let via = |camera: bool| {
            let bend = klappe_services::Bend::At(0);
            match camera {
                true => Source::CameraVia {
                    camera: "a".into(),
                    index: 1,
                    bend,
                },
                false => Source::FigureVia {
                    character: "e".into(),
                    index: 1,
                    bend,
                },
            }
        };

        assert!(can_arm(Armed::AxisTo, Some(&via(false))));
        assert!(!can_arm(Armed::AxisTo, Some(&via(true))));
        assert_eq!(
            click_edit(Armed::NextMark, Some(&via(true)), at()),
            Some(PlanEdit::AddCameraMark {
                camera: "a".into(),
                at: at()
            })
        );
        assert_eq!(
            click_edit(Armed::NextMark, Some(&via(false)), at()),
            Some(PlanEdit::AddMark {
                character: "e".into(),
                at: at()
            })
        );
    }

    #[test]
    fn what_can_be_armed() {
        let camera = Source::Camera("a".into());

        assert!(can_arm(Armed::NextMark, Some(&camera)));
        assert!(can_arm(Armed::MarkBefore, Some(&figure("e"))));
        assert!(can_arm(Armed::AxisTo, Some(&figure("e"))));
        assert!(!can_arm(Armed::AxisTo, Some(&camera)));
        assert!(!can_arm(Armed::NextMark, None));
        assert!(!can_arm(Armed::Idle, Some(&figure("e"))));
    }
}
