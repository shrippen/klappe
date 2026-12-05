use super::*;

fn path_of(list: &DisplayList, role: Role) -> Vec<Point> {
    let item = list.items.iter().find(|i| i.role == role).unwrap();
    match &item.shape {
        Shape::Polyline { points } => points.clone(),
        other => panic!("{other:?}"),
    }
}

/// A way with a `via` is drawn along the curve; without, it stays two points.
#[test]
fn a_curved_way_is_a_polyline_along_the_curve() {
    let mut p = plan();
    let straight = render(&project(), &set(), &p, 0.0, &|_| None);
    p.figures[0].marks[1].via = vec![Point::new(4.5, 3.0)];
    let curved = render(&project(), &set(), &p, 0.0, &|_| None);

    let role = Role::FigurePath(FigureColor::Purple);
    assert_eq!(path_of(&straight, role).len(), 2);

    // From (2, 6) over (4.5, 3) to (7, 6): the way passes the bend.
    let points = path_of(&curved, role);
    assert!(points.len() > 2);
    assert!(points.contains(&Point::new(4.5, 3.0)));
    assert_eq!(points.first(), Some(&Point::new(2.0, 6.0)));
    assert_eq!(points.last(), Some(&Point::new(7.0, 6.0)));
}

/// The camera's path bends the same way.
#[test]
fn a_curved_camera_path_is_a_polyline_too() {
    let mut p = plan();
    let mut second = p.cameras[0].marks[0].clone();
    second.at = Point::new(12.0, 12.0);
    second.via = vec![Point::new(10.0, 6.0)];
    p.cameras[0].marks.push(second);

    let list = render(&project(), &set(), &p, 0.0, &|_| None);

    assert!(path_of(&list, Role::CameraPath { dash: Dash::Dashed }).len() > 2);
}

/// Grips: one per bend of the selected way and one to pull a new bend out of each piece
/// between them, none in `render`.
#[test]
fn only_the_selected_way_has_handles() {
    let mut p = plan();
    p.figures[0].marks[1].via = vec![Point::new(4.5, 3.0)];

    assert!(render(&project(), &set(), &p, 0.0, &|_| None)
        .items
        .iter()
        .all(|i| !matches!(i.source, Some(Source::FigureVia { .. }))));

    let via = |bend| Source::FigureVia {
        character: "e".into(),
        index: 1,
        bend,
    };
    let grips = grips_of(&p, &Source::Figure("e".into()));
    let sources: Vec<_> = grips.iter().map(|g| g.source.clone()).collect();
    assert_eq!(
        sources,
        [
            Some(via(Bend::New(0))),
            Some(via(Bend::New(1))),
            Some(via(Bend::At(0)))
        ]
    );
    assert!(grips
        .iter()
        .all(|g| g.role == Role::FigureHandle(FigureColor::Purple)));
    assert!(matches!(
        grips[2].shape,
        Shape::Circle { center, .. } if center == Point::new(4.5, 3.0)
    ));

    // The grip of a selected grip, and of a mark, belong to the same way.
    assert_eq!(grips_of(&p, &via(Bend::At(0))), grips);
    let mark = Source::Mark {
        character: "e".into(),
        index: 0,
    };
    assert_eq!(grips_of(&p, &mark), grips);

    // Another way's, a one-mark way's, and a wall's: none.
    assert!(grips_of(&p, &Source::Figure("v".into())).is_empty());
    assert!(grips_of(&p, &Source::Wall(0)).is_empty());
}

#[test]
fn a_camera_has_handles_when_selected() {
    let mut p = plan();
    let mut second = p.cameras[0].marks[0].clone();
    second.at = Point::new(12.0, 12.0);
    p.cameras[0].marks.push(second);

    let grips = grips_of(&p, &Source::Camera("a".into()));

    assert_eq!(grips.len(), 1);
    assert_eq!(grips[0].role, Role::CameraHandle);
    assert_eq!(
        grips[0].source,
        Some(Source::CameraVia {
            camera: "a".into(),
            index: 1,
            bend: Bend::New(0)
        })
    );
}

/// Elisabeth: mark 1 at 0 s, mark 2 (leaves) at 10 s, mark 3 (appears) at 20 s.
fn coming_and_going() -> FloorPlan {
    let mut p = plan();
    let mut track = FigureTrack {
        character: "e".into(),
        gaze: Vec::new(),
        marks: vec![
            mark(0.0, 1.0, 1.0),
            mark(10.0, 5.0, 1.0),
            mark(20.0, 9.0, 1.0),
        ],
    };
    track.marks[1].departure = Departure::Leave;
    track.marks[2].arrival = Arrival::Appear;
    p.figures = vec![track];

    p
}

/// The numbered rings, not their signs.
fn marks(list: &DisplayList) -> usize {
    list.items
        .iter()
        .filter(|i| i.role == Role::Mark(FigureColor::Purple, Pose::Standing) && i.label.is_some())
        .count()
}

fn bodies(list: &DisplayList) -> usize {
    count(list, Role::Figure(FigureColor::Purple))
}

/// A figure that is not in the scene is not drawn; its marks and way stay (LH-26).
#[test]
fn a_figure_out_of_the_scene_is_not_drawn() {
    let p = coming_and_going();
    let at = |t_s| render(&project(), &set(), &p, t_s, &|_| None);

    assert_eq!(bodies(&at(5.0)), 2);
    assert_eq!(bodies(&at(15.0)), 0);
    assert_eq!(bodies(&at(20.5)), 2);
    assert_eq!(marks(&at(15.0)), 3);
    assert_eq!(count(&at(15.0), Role::FigurePath(FigureColor::Purple)), 1);
}

/// The way to a mark that is appeared at is not drawn: two marks and no way after it.
#[test]
fn no_way_leads_to_an_appearing_mark() {
    let mut p = coming_and_going();
    let way = |p: &FloorPlan| {
        let list = render(&project(), &set(), p, 0.0, &|_| None);
        list.items
            .iter()
            .filter_map(|i| match (&i.role, &i.shape) {
                (Role::FigurePath(_), Shape::Polyline { points }) => Some(points.len()),
                _ => None,
            })
            .collect::<Vec<_>>()
    };

    assert_eq!(way(&p), [2]);

    // Review of PR 35: after a leave the figure is gone at a walked-to mark as well, so
    // no way leads there either.
    p.figures[0].marks[2].arrival = Arrival::Walk;
    assert_eq!(way(&p), [2]);

    p.figures[0].marks[1].departure = Departure::Stay;
    assert_eq!(way(&p), [3]);
}

/// Review of PR 35: no grip on a way after a leave, which the figure does not walk.
#[test]
fn a_way_after_a_leave_has_no_grip() {
    let mut p = coming_and_going();
    p.figures[0].marks[2].arrival = Arrival::Walk;
    let grips = grips_of(&p, &Source::Figure("e".into()));

    assert_eq!(grips.len(), 1);
}

/// An appearing mark has no way, so no grip to bend it (LH-26).
#[test]
fn an_appearing_mark_has_no_grip() {
    let p = coming_and_going();
    let grips = grips_of(&p, &Source::Figure("e".into()));

    assert_eq!(grips.len(), 1);
    assert_eq!(
        grips[0].source,
        Some(Source::FigureVia {
            character: "e".into(),
            index: 1,
            bend: Bend::New(0)
        })
    );
}

/// A chevron says it: pointing at the ring behind it where the figure appears, away from it in
/// front where it leaves; the numbers stay plain.
#[test]
fn marks_show_appearing_and_leaving() {
    let list = render(&project(), &set(), &coming_and_going(), 0.0, &|_| None);
    let mark_items = || {
        list.items
            .iter()
            .filter(|i| matches!(i.role, Role::Mark(FigureColor::Purple, _)))
    };
    let labels: Vec<_> = mark_items().filter_map(|i| i.label.as_deref()).collect();
    assert_eq!(labels, ["1", "2", "3"]);

    // Facing 0: the figure walks along +x. Sign of mark 2 (x = 5, leaves): ahead of the ring.
    // Sign of mark 3 (x = 9, appears): behind it.
    let sign_tip = |index: usize| {
        mark_items()
            .filter(|i| i.label.is_none())
            .find_map(|i| match (&i.source, &i.shape) {
                (Some(Source::Mark { index: n, .. }), Shape::Polyline { points })
                    if *n == index =>
                {
                    Some(points[1])
                }
                _ => None,
            })
    };
    assert_eq!(sign_tip(0), None);
    assert!(sign_tip(1).unwrap().x_m > 5.0 + MARK_RADIUS_M);
    assert!(sign_tip(2).unwrap().x_m < 9.0 - MARK_RADIUS_M);
}

/// A figure fades with the item list's opacity: its own items carry it, the marks stay full.
#[test]
fn a_fading_figure_carries_its_opacity() {
    let p = coming_and_going();
    let list = render(&project(), &set(), &p, 10.25, &|_| None);
    let faded: Vec<_> = list
        .items
        .iter()
        .filter(|item| item.opacity < 1.0)
        .collect();

    assert_eq!(faded.len(), 2);
    for item in faded {
        assert!(matches!(item.role, Role::Figure(_)));
        assert!((item.opacity - 0.5).abs() < 1e-9, "{}", item.opacity);
    }

    let still = render(&project(), &set(), &p, 5.0, &|_| None);
    assert!(still.items.iter().all(|i| i.opacity == 1.0));
}

/// LH-22: a mark carries its figure's pose; the caption says it after the number, standing
/// says nothing and the chevrons stay without text.
#[test]
fn a_mark_caption_names_its_pose() {
    let mut p = coming_and_going();
    p.figures[0].marks[1].pose = Pose::Sitting;
    p.figures[0].marks[2].pose = Pose::Lying;
    let list = render(&project(), &set(), &p, 0.0, &|_| None);
    let words = PoseWords {
        sitting: "sitzt".into(),
        lying: "liegt".into(),
    };
    let captions: Vec<_> = list
        .items
        .iter()
        .filter(|i| matches!(i.role, Role::Mark(FigureColor::Purple, _)))
        .map(|i| i.caption("m", &words))
        .collect();

    // Rings 1 to 3, then the chevrons of mark 2 (leaves) and mark 3 (appears), in list order.
    let mut rings: Vec<_> = captions.iter().flatten().cloned().collect();
    rings.sort();
    assert_eq!(rings, ["1", "2 · sitzt", "3 · liegt"]);
    assert_eq!(captions.iter().filter(|c| c.is_none()).count(), 2);

    // Without words the number stays alone.
    let plain: Vec<_> = list
        .items
        .iter()
        .filter_map(|i| i.caption("m", &PoseWords::default()))
        .collect();
    assert!(plain.iter().all(|c| !c.contains(" · ")), "{plain:?}");
}
