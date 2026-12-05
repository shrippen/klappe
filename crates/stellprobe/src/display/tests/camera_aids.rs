use super::*;
use klappe_model::{Rig, Vfx};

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
    render_in(&project(), &set(), plan, 0.0, &|_| None, SCREEN, &[])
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
        .filter(|i| matches!(i.role, Role::CameraMark { .. }))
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

/// D-69: a mark's circle stands for that mark; a click on it does not take the camera.
#[test]
fn a_mark_circle_names_its_mark() {
    let list = on_screen(&moving());
    let sources: Vec<_> = list
        .items
        .iter()
        .filter(|i| matches!(i.role, Role::CameraMark { .. }))
        .map(|i| i.source.clone())
        .collect();

    let mark = |index| {
        Some(Source::CameraMark {
            camera: "a".into(),
            index,
        })
    };
    assert_eq!(sources, [mark(0), mark(1)]);
}

/// One mark is the camera's own place: nothing to number. A printout numbers none either.
#[test]
fn a_camera_on_one_mark_has_no_numbers() {
    let print = render(&project(), &set(), &moving(), 0.0, &|_| None);

    assert_eq!(marks(&on_screen(&plan())), 0);
    assert_eq!(marks(&print), 0);
}

/// The tag is not taken by a click: the camera is picked by its body.
#[test]
fn the_tag_belongs_to_the_camera() {
    let list = on_screen(&moving());

    for item in list.items.iter().filter(|i| i.role == Role::ShotTag) {
        assert_eq!(item.source, Some(Source::Camera("a".into())));
    }
}

/// The way of `moving` flown by a drone, 35.4 m high at its second mark.
fn flown() -> FloorPlan {
    let mut p = moving();
    p.cameras[0].marks[1].rig = Rig::Drone;
    p.cameras[0].marks[1].height_m = 35.4;

    p
}

fn marks(list: &DisplayList) -> usize {
    list.items
        .iter()
        .filter(|i| matches!(i.role, Role::CameraMark { .. }))
        .count()
}

fn captions(list: &DisplayList) -> Vec<Option<String>> {
    list.items
        .iter()
        .filter(|i| matches!(i.role, Role::CameraMark { .. }))
        .map(|i| i.caption("m", &PoseWords::default()))
        .collect()
}

/// D-60: each mark of a drone's way carries its height, with its number in the window.
#[test]
fn a_drone_mark_says_its_height_beside_its_number() {
    // The first mark counts with the leg that leaves it: a drone's.
    assert_eq!(
        captions(&on_screen(&flown())),
        [Some("1 · 2 m".into()), Some("2 · 35 m".into())]
    );
}

/// D-60: the height is on paper too, where nothing else numbers the marks.
#[test]
fn a_printout_shows_the_height_of_a_drone_mark() {
    let print = render(&project(), &set(), &flown(), 0.0, &|_| None);

    assert_eq!(captions(&print), [Some("2 m".into()), Some("35 m".into())]);
}

/// The unit is the caller's, from its language.
#[test]
fn the_unit_of_a_height_is_the_callers() {
    let print = render(&project(), &set(), &flown(), 0.0, &|_| None);

    assert!(captions(&print).iter().flatten().all(|c| c.ends_with('m')));
    let last = print
        .items
        .iter()
        .rfind(|i| matches!(i.role, Role::CameraMark { .. }))
        .unwrap();
    assert_eq!(
        last.caption("ft", &PoseWords::default()).as_deref(),
        Some("35 ft")
    );
}

/// A camera that is no drone shows no heights.
#[test]
fn other_rigs_show_no_height() {
    let mut p = flown();
    p.cameras[0].marks[1].rig = Rig::Crane;

    assert_eq!(
        count(
            &render(&project(), &set(), &p, 0.0, &|_| None),
            Role::CameraMark { height_m: None }
        ),
        0
    );
}

/// Shots 14.1 and 14.3 shoot with camera `a`, 14.2 with `b`; the VFX of each is `vfx`.
fn with_vfx(vfx: [Vfx; 3]) -> FloorPlan {
    let mut p = plan();
    let numbered = |number: &str, camera: &str, vfx: Vfx| Shot {
        number: number.into(),
        camera: camera.into(),
        vfx,
        ..shot(None, 0.0, 8.0)
    };
    let [first, second, third] = vfx;
    p.shots = vec![
        numbered("14.1", "a", first),
        numbered("14.2", "b", second),
        numbered("14.3", "a", third),
    ];

    p
}

fn effect(text: &str) -> Vfx {
    Vfx {
        effect: text.into(),
        ..Vfx::default()
    }
}

fn needs(id: &str) -> Vfx {
    Vfx {
        needs: vec![id.into()],
        ..Vfx::default()
    }
}

fn tags(list: &DisplayList) -> Vec<&Item> {
    list.items
        .iter()
        .filter(|i| i.role == Role::VfxTag)
        .collect()
}

/// The plan drawn for print, the checklist in use being `known`.
fn printed(plan: &FloorPlan, known: &[&str]) -> DisplayList {
    let known: Vec<String> = known.iter().map(|s| (*s).to_owned()).collect();

    render_in(
        &project(),
        &set(),
        plan,
        0.0,
        &|_| None,
        Detail::PRINT,
        &known,
    )
}

/// LH-127: a camera that shoots one VFX shot carries "VFX" and its number, on screen and on
/// paper.
#[test]
fn a_camera_with_one_vfx_shot_is_tagged() {
    let plan = with_vfx([Vfx::default(), Vfx::default(), effect("Nebel")]);
    let known = vec!["hdri".to_owned()];
    let screen = render_in(&project(), &set(), &plan, 0.0, &|_| None, SCREEN, &known);

    for list in [&printed(&plan, &["hdri"]), &screen] {
        let [tag] = tags(list)[..] else {
            panic!("one tag expected, found {}", tags(list).len());
        };
        assert_eq!(tag.label.as_deref(), Some("VFX 14.3"));
        assert_eq!(tag.source, Some(Source::Camera("a".into())));
    }
}

/// The tag belongs to a circle around the body, so a surface can set the caption off the body
/// in its own units.
#[test]
fn the_tag_is_a_ring_around_the_body() {
    let plan = with_vfx([Vfx::default(), Vfx::default(), effect("Nebel")]);
    let list = printed(&plan, &[]);

    let [tag] = tags(&list)[..] else {
        panic!("one tag expected");
    };
    let Shape::Circle { center, radius_m } = tag.shape else {
        panic!("a tag is a caption on a circle");
    };
    assert_eq!(center, Point::new(8.0, 12.0));
    assert_eq!(radius_m, BODY_RADIUS_M + NOSE_M);
}

/// Two VFX shots of one camera: both numbers, in list order; a need on a point of the list
/// counts alone.
#[test]
fn a_camera_with_two_vfx_shots_lists_both() {
    let plan = with_vfx([needs("hdri"), Vfx::default(), effect("Nebel")]);
    let list = printed(&plan, &["hdri"]);

    let [tag] = tags(&list)[..] else {
        panic!("one tag expected, found {}", tags(&list).len());
    };
    assert_eq!(tag.label.as_deref(), Some("VFX 14.1 · 14.3"));
}

/// No VFX shot, no tag: not for a camera whose shots ask for none, even when another camera's
/// shot does.
#[test]
fn a_camera_without_vfx_shots_has_no_tag() {
    let none = with_vfx([Vfx::default(), Vfx::default(), Vfx::default()]);
    let other = with_vfx([Vfx::default(), effect("Rauch"), Vfx::default()]);

    for plan in [none, other] {
        assert!(tags(&printed(&plan, &["hdri"])).is_empty());
    }
}

/// A need on a point the list does not know (a merge took it out) asks for nothing: no effect,
/// no tag. With an effect the shot still counts.
#[test]
fn a_need_the_list_lacks_does_not_tag() {
    let plan = with_vfx([needs("alt"), Vfx::default(), Vfx::default()]);
    assert!(tags(&printed(&plan, &["hdri"])).is_empty());

    let with_effect = with_vfx([
        Vfx {
            effect: "Nebel".into(),
            needs: vec!["alt".into()],
            ..Vfx::default()
        },
        Vfx::default(),
        Vfx::default(),
    ]);
    assert_eq!(tags(&printed(&with_effect, &["hdri"])).len(), 1);
}

/// LH-111, decided by the owner on 04.12.2026: the body takes the camera's colour, its own or
/// the one its place in the plan gives (cone, path and marks keep their roles, see `look`).
#[test]
fn the_body_takes_the_cameras_colour() {
    let mut plan = moving();
    let body = |list: &DisplayList| {
        list.items
            .iter()
            .find(|i| matches!(i.role, Role::Camera(_)))
            .map(|i| i.role)
    };

    // The first camera of the plan, without a colour of its own: Kante's first label colour.
    assert_eq!(
        body(&on_screen(&plan)),
        Some(Role::Camera(Some(FigureColor::Red)))
    );
    plan.cameras[0].color = Some(FigureColor::Blue);

    assert_eq!(
        body(&on_screen(&plan)),
        Some(Role::Camera(Some(FigureColor::Blue)))
    );
}
