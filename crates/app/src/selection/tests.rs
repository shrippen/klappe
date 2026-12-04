use super::*;
use klappe_services::{LightGrip, ObjectGrip, OpeningEnd};

fn p(x_m: f64, y_m: f64) -> Point {
    Point::new(x_m, y_m)
}

/// A right click picks as a left click does: a point selected for itself stays a point.
#[test]
fn a_right_click_on_a_point_selects_the_point() {
    let point = Source::ObjectGrip {
        object: "form".into(),
        grip: ObjectGrip::Point(1),
    };
    let form = Selection::of(Some(Source::Object("form".into())));

    let after = form.context(Some(point.clone()));

    assert_eq!(after.sources(), [point]);
}

#[test]
fn a_right_click_on_a_member_keeps_the_selection() {
    let both = Selection::of(Some(Source::Object("a".into())))
        .click(Some(Source::Object("b".into())), Pick::Extend);

    let after = both.clone().context(Some(Source::Object("b".into())));

    assert_eq!(after, both);
    assert_eq!(both.context(None), Selection::default());
}

#[test]
fn keys_act_on_the_selection_only() {
    let selected = Source::Light("led-1".into());
    let one = Selection::of(Some(selected.clone()));

    assert_eq!(
        key_edit(Key::Remove, &one),
        Some(PlanEdit::Remove {
            source: selected.clone()
        })
    );
    assert_eq!(
        key_edit(Key::Turn { by_deg: -15.0 }, &one),
        Some(PlanEdit::Spin {
            source: selected,
            by_deg: -15.0
        })
    );
    assert_eq!(key_edit(Key::Remove, &Selection::default()), None);
    assert_eq!(
        key_edit(
            Key::Straighten,
            &Selection::of(Some(Source::Camera("a".into())))
        ),
        Some(PlanEdit::Straighten {
            source: Source::Camera("a".into())
        })
    );
}

fn two() -> Selection {
    Selection::of(Some(Source::Wall(0))).click(Some(Source::Wall(1)), Pick::Extend)
}

#[test]
fn keys_on_several_elements_make_group_edits() {
    let sources = vec![Source::Wall(0), Source::Wall(1)];

    assert_eq!(
        key_edit(Key::Remove, &two()),
        Some(PlanEdit::RemoveGroup {
            sources: sources.clone()
        })
    );
    assert_eq!(
        key_edit(Key::Turn { by_deg: 15.0 }, &two()),
        Some(PlanEdit::SpinGroup {
            sources: sources.clone(),
            by_deg: 15.0
        })
    );
    assert_eq!(
        key_edit(Key::Duplicate, &two()),
        Some(PlanEdit::Duplicate {
            sources,
            dx_m: COPY_OFFSET_M,
            dy_m: COPY_OFFSET_M
        })
    );
    // One way at a time.
    assert_eq!(key_edit(Key::Straighten, &two()), None);
}

#[test]
fn one_element_is_copied_too() {
    let one = Selection::of(Some(Source::Note("n1".into())));

    assert!(matches!(
        key_edit(Key::Duplicate, &one),
        Some(PlanEdit::Duplicate { .. })
    ));
    assert_eq!(key_edit(Key::Duplicate, &Selection::default()), None);
}

#[test]
fn a_plain_click_takes_one_and_shift_adds_or_takes_out() {
    let (a, b) = (Source::Wall(0), Source::Wall(1));
    let one = Selection::of(Some(a.clone()));

    let replaced = one.clone().click(Some(b.clone()), Pick::Replace);
    let added = one.clone().click(Some(b.clone()), Pick::Extend);
    let toggled = added.clone().click(Some(a.clone()), Pick::Extend);

    assert_eq!(replaced.sources(), std::slice::from_ref(&b));
    assert_eq!(added.sources(), [a, b.clone()]);
    assert_eq!(toggled.sources(), [b]);
}

#[test]
fn empty_ground_clears_unless_shift_is_held() {
    let two = two();

    assert!(two.clone().click(None, Pick::Replace).is_empty());
    assert_eq!(two.clone().click(None, Pick::Extend), two);
}

#[test]
fn a_box_replaces_or_adds_without_repeats() {
    let found = vec![Source::Wall(1), Source::Wall(2)];
    let one = Selection::of(Some(Source::Wall(0)));

    let replaced = one.clone().boxed(found.clone(), Pick::Replace);
    let added = two().boxed(found, Pick::Extend);

    assert_eq!(replaced.sources(), [Source::Wall(1), Source::Wall(2)]);
    assert_eq!(
        added.sources(),
        [Source::Wall(0), Source::Wall(1), Source::Wall(2)]
    );
}

/// Review of PR 31: a grip shows only while its way is the one selected, so in a
/// selection of several it would be picked unseen and bend or straighten its way.
/// A grip on a drawing's point or edge selects the drawing, so its card, its grips and its
/// keys stay, except a plain click on a point: it selects the point, for Delete; a grip on
/// a way selects itself.
#[test]
fn a_grip_on_a_drawing_selects_the_drawing() {
    let grip = Source::DrawingPoint {
        drawing: "d1".into(),
        index: 1,
    };
    let edge = Source::DrawingEdge {
        drawing: "d1".into(),
        index: 1,
    };
    let drawing = Source::Drawing("d1".into());

    assert_eq!(
        Selection::of(Some(grip.clone())),
        Selection::of(Some(drawing.clone()))
    );
    assert_eq!(
        Selection::of(Some(edge.clone())),
        Selection::of(Some(drawing.clone()))
    );
    assert_eq!(
        Selection::of(None).click(Some(edge), Pick::Replace),
        Selection::of(Some(drawing.clone()))
    );
    assert_eq!(
        Selection::of(None).click(Some(grip.clone()), Pick::Extend),
        Selection::of(Some(drawing.clone()))
    );
    assert_eq!(
        Selection::of(Some(drawing.clone())).grab(Some(grip)),
        Selection::of(Some(drawing))
    );
}

/// A click on a grip takes the element it belongs to, whatever kind of grip it is; the
/// bend grips of a way are the exception, they are selected themselves.
#[test]
fn a_click_on_a_grip_takes_its_element() {
    let cases = [
        (Source::NoteWidth("n".into()), Source::Note("n".into())),
        (
            Source::OpeningEdge {
                wall: 2,
                index: 1,
                end: OpeningEnd::Start,
            },
            Source::Opening { wall: 2, index: 1 },
        ),
        (
            Source::LightGrip {
                light: "l".into(),
                grip: LightGrip::Beam,
            },
            Source::Light("l".into()),
        ),
        (
            Source::DrawingEdge {
                drawing: "d".into(),
                index: 0,
            },
            Source::Drawing("d".into()),
        ),
    ];

    for (grip, element) in cases {
        assert_eq!(
            Selection::of(None).click(Some(grip.clone()), Pick::Replace),
            Selection::of(Some(element.clone())),
            "{grip:?}"
        );
        assert_eq!(
            Selection::of(Some(grip.clone())),
            Selection::of(Some(element)),
            "{grip:?}"
        );
    }

    let bend = Source::FigureVia {
        character: "e".into(),
        index: 1,
        bend: Bend::At(0),
    };
    assert_eq!(Selection::of(Some(bend.clone())).sources(), [bend]);
}

/// A plain click on a free form's point selects the point, for Delete; any other pick of
/// it, and a width grip, stands for the object.
#[test]
fn a_click_on_a_form_point_selects_the_point() {
    let grip = |grip| Source::ObjectGrip {
        object: "o".into(),
        grip,
    };
    let point = grip(ObjectGrip::Point(1));
    let object = Source::Object("o".into());

    assert_eq!(
        Selection::of(None).click(Some(point.clone()), Pick::Replace),
        Selection(vec![point.clone()])
    );
    assert_eq!(
        Selection::of(None).click(Some(point), Pick::Extend),
        Selection::of(Some(object.clone()))
    );
    assert_eq!(
        Selection::of(None).click(Some(grip(ObjectGrip::Width)), Pick::Replace),
        Selection::of(Some(object.clone()))
    );
    assert_eq!(
        Selection::of(None).click(Some(grip(ObjectGrip::Side(1))), Pick::Replace),
        Selection::of(Some(object))
    );
}

/// Delete on a selected point takes the point out, not the drawing.
#[test]
fn delete_on_a_point_removes_the_point() {
    let grip = Source::DrawingPoint {
        drawing: "d1".into(),
        index: 1,
    };
    let clicked = Selection::default().click(Some(grip.clone()), Pick::Replace);

    assert_eq!(
        key_edit(Key::Remove, &clicked),
        Some(PlanEdit::Remove { source: grip })
    );
}

#[test]
fn a_click_on_a_point_selects_the_point() {
    let grip = Source::DrawingPoint {
        drawing: "d1".into(),
        index: 1,
    };
    let clicked =
        Selection::of(Some(Source::Drawing("d1".into()))).click(Some(grip.clone()), Pick::Replace);

    assert_eq!(clicked.sources(), std::slice::from_ref(&grip));
    // Dragging that same point keeps it selected.
    assert_eq!(clicked.clone().grab(Some(grip)), clicked);
}

#[test]
fn a_selection_of_several_holds_no_grip() {
    let grip = Source::FigureVia {
        character: "elisabeth".into(),
        index: 1,
        bend: Bend::New(0),
    };
    let clicked = Selection::of(Some(grip.clone())).click(Some(Source::Wall(0)), Pick::Extend);
    let boxed = Selection::of(Some(grip)).boxed(vec![Source::Wall(0)], Pick::Extend);

    assert_eq!(clicked.sources(), [Source::Wall(0)]);
    assert_eq!(boxed.sources(), [Source::Wall(0)]);
}

/// A grip pulled out makes a bend, which is what stays selected; a grip that was not moved
/// makes none, and other edits leave the selection.
#[test]
fn a_pulled_grip_selects_its_bend() {
    let grip = |bend| Source::FigureVia {
        character: "elisabeth".into(),
        index: 1,
        bend,
    };
    let camera = Source::CameraVia {
        camera: "a".into(),
        index: 1,
        bend: Bend::New(2),
    };
    let shift = |source: &Source, dx_m| PlanEdit::Shift {
        source: source.clone(),
        dx_m,
        dy_m: 0.0,
    };
    let new = Selection::of(Some(grip(Bend::New(1))));

    assert_eq!(
        new.clone().pulled(&shift(&grip(Bend::New(1)), 1.0), (0, 1)),
        Selection::of(Some(grip(Bend::At(1))))
    );
    assert_eq!(
        Selection::of(Some(camera.clone())).pulled(&shift(&camera, 1.0), (0, 1)),
        Selection::of(Some(Source::CameraVia {
            camera: "a".into(),
            index: 1,
            bend: Bend::At(2),
        }))
    );
    assert_eq!(
        new.clone().pulled(&shift(&grip(Bend::New(1)), 0.0), (0, 0)),
        new
    );

    // A pull that left the bends as they were (snapped back onto the grip) made none.
    let kept = Selection::of(Some(camera.clone()));
    assert_eq!(kept.clone().pulled(&shift(&camera, 0.01), (1, 1)), kept);

    let bend = Selection::of(Some(grip(Bend::At(0))));
    assert_eq!(
        bend.clone().pulled(&shift(&grip(Bend::At(0)), 1.0), (1, 1)),
        bend
    );
}

/// A drag of a point a click took ends with its element selected; a bend stays.
#[test]
fn a_released_point_selects_its_element() {
    let point = Source::ObjectGrip {
        object: "o".into(),
        grip: ObjectGrip::Point(1),
    };
    let corner = Source::DrawingPoint {
        drawing: "d".into(),
        index: 2,
    };
    let bend = Source::CameraVia {
        camera: "c".into(),
        index: 0,
        bend: Bend::At(0),
    };

    assert_eq!(
        Selection(vec![point]).released(),
        Selection::of(Some(Source::Object("o".into())))
    );
    assert_eq!(
        Selection(vec![corner]).released(),
        Selection::of(Some(Source::Drawing("d".into())))
    );
    assert_eq!(
        Selection(vec![bend.clone()]).released(),
        Selection(vec![bend])
    );
}

#[test]
fn only_is_one_element_and_not_several() {
    assert_eq!(Selection::default().only(), None);
    assert_eq!(
        Selection::of(Some(Source::Wall(0))).only(),
        Some(&Source::Wall(0))
    );
    assert_eq!(two().only(), None);
}

#[test]
fn grabbing_a_member_drags_all_and_another_only_itself() {
    let outside = Some(Source::Wall(5));

    assert_eq!(two().grab(Some(Source::Wall(1))), two());
    assert_eq!(two().grab(outside.clone()), Selection::of(outside));
}

#[test]
fn a_group_drag_moves_all_with_the_grabbed_one_first() {
    let edit = group_drag_edit(&two(), &Source::Wall(1), p(1.0, 1.0), p(3.0, 0.5));

    assert_eq!(
        edit,
        Some(PlanEdit::ShiftGroup {
            sources: vec![Source::Wall(1), Source::Wall(0)],
            dx_m: 2.0,
            dy_m: -0.5
        })
    );
}

#[test]
fn a_drag_of_one_or_of_a_stranger_is_no_group_drag() {
    let one = Selection::of(Some(Source::Wall(0)));

    assert_eq!(
        group_drag_edit(&one, &Source::Wall(0), p(0.0, 0.0), p(1.0, 0.0)),
        None
    );
    assert_eq!(
        group_drag_edit(&two(), &Source::Wall(7), p(0.0, 0.0), p(1.0, 0.0)),
        None
    );
}

#[test]
fn a_copy_is_what_the_plan_shows_anew() {
    let before = [Source::Wall(0), Source::Object("o1".into())];
    let after = [
        Source::Wall(0),
        Source::Object("o1".into()),
        Source::Object("o2".into()),
    ];

    assert_eq!(
        added(&before, &after).sources(),
        [Source::Object("o2".into())]
    );
}

#[test]
fn what_is_gone_leaves_the_selection() {
    let kept = two().keep(|s| *s == Source::Wall(1));

    assert_eq!(kept.sources(), [Source::Wall(1)]);
}

/// The camera is the one element picked, not a grip on its way and not one of several.
#[test]
fn the_camera_is_the_one_camera_picked() {
    let camera = Source::Camera("a".into());
    let via = Source::CameraVia {
        camera: "a".into(),
        index: 1,
        bend: Bend::At(0),
    };

    assert_eq!(Selection::of(Some(camera.clone())).camera(), Some("a"));
    assert_eq!(Selection::of(Some(via)).camera(), None);
    assert_eq!(Selection::of(Some(Source::Wall(0))).camera(), None);
    assert_eq!(Selection::default().camera(), None);
    let two = Selection::default()
        .click(Some(camera), Pick::Extend)
        .click(Some(Source::Camera("b".into())), Pick::Extend);
    assert_eq!(two.camera(), None);
}
