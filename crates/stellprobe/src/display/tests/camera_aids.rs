use super::*;

const SCREEN: Detail = Detail {
    cones: Cones::Outline,
    aids: Aids::On,
    lengths: Lengths::Hidden,
};

/// The plan with camera `a` on a way of two marks, shot 14.1 and 14.3 with it, 14.2 with another.
fn moving() -> FloorPlan {
    let mut p = plan();
    let first = p.cameras[0].marks[0].clone();
    p.cameras[0].marks.push(CameraMark {
        at_s: 8.0,
        at: Point::new(14.0, 12.0),
        ..first
    });
    let numbered = |number: &str, camera: &str| Shot {
        number: number.into(),
        camera: camera.into(),
        ..shot(None, 0.0, 8.0)
    };
    p.shots = vec![
        numbered("14.1", "a"),
        numbered("14.2", "b"),
        numbered("14.3", "a"),
    ];

    p
}

fn on_screen(plan: &FloorPlan) -> DisplayList {
    render_in(&project(), &set(), plan, 0.0, &|_| None, SCREEN)
}

/// D-48: the camera carries the numbers of its shots as the shot list shows them, in list order,
/// below its body.
#[test]
fn a_camera_is_tagged_with_its_shots() {
    let list = on_screen(&moving());
    let tags: Vec<_> = list
        .items
        .iter()
        .filter(|i| i.role == Role::ShotTag)
        .collect();

    let [tag] = tags[..] else {
        panic!("one tag expected, found {}", tags.len());
    };
    assert_eq!(tag.label.as_deref(), Some("14.1 · 14.3"));
    assert_eq!(tag.source, Some(Source::Camera("a".into())));

    let Shape::Circle { center, .. } = tag.shape else {
        panic!("a tag is a caption on a point");
    };
    assert!(
        center.y_m > 12.0,
        "{center:?} is not below the body at y 12"
    );
}

/// A camera no shot uses has no tag, and a printout has none at all.
#[test]
fn a_camera_without_shots_has_no_tag() {
    let list = on_screen(&plan());
    let print = render(&project(), &set(), &moving(), 0.0, &|_| None);

    assert_eq!(count(&list, Role::ShotTag), 0);
    assert_eq!(count(&print, Role::ShotTag), 0);
}

/// The marks of a way are numbered 1, 2 in order, at their places; the path between them stays.
#[test]
fn the_marks_of_a_camera_way_are_numbered() {
    let list = on_screen(&moving());
    let marks: Vec<_> = list
        .items
        .iter()
        .filter(|i| i.role == Role::CameraMark)
        .map(|i| (i.label.clone(), i.shape.clone()))
        .collect();

    assert_eq!(marks.len(), 2);
    assert_eq!(marks[0].0.as_deref(), Some("1"));
    assert_eq!(marks[1].0.as_deref(), Some("2"));
    assert!(matches!(
        marks[1].1,
        Shape::Circle { center, .. } if center == Point::new(14.0, 12.0)
    ));
    assert_eq!(
        list.items
            .iter()
            .filter(|i| matches!(i.role, Role::CameraPath { .. }))
            .count(),
        1
    );
}

/// One mark is the camera's own place: nothing to number. A printout numbers none either.
#[test]
fn a_camera_on_one_mark_has_no_numbers() {
    let print = render(&project(), &set(), &moving(), 0.0, &|_| None);

    assert_eq!(count(&on_screen(&plan()), Role::CameraMark), 0);
    assert_eq!(count(&print, Role::CameraMark), 0);
}

/// Neither tag nor mark is taken by a click: the camera is picked by its body.
#[test]
fn tag_and_numbers_belong_to_the_camera() {
    let list = on_screen(&moving());

    for item in list
        .items
        .iter()
        .filter(|i| matches!(i.role, Role::ShotTag | Role::CameraMark))
    {
        assert_eq!(item.source, Some(Source::Camera("a".into())));
    }
}
