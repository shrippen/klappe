use super::*;

const OUTLINE: Detail = Detail {
    cones: Cones::Outline,
    aids: Aids::Off,
    lengths: Lengths::Hidden,
};

fn shapes_of(list: &DisplayList, role: Role) -> Vec<&Shape> {
    list.items
        .iter()
        .filter(|i| i.role == role)
        .map(|i| &i.shape)
        .collect()
}

fn list_in(detail: Detail) -> DisplayList {
    render_in(&project(), &set(), &plan(), 0.0, &|_| None, detail, &[])
}

/// D-48: a printout draws cones filled, as a polygon each.
#[test]
fn a_printout_draws_the_cones_filled() {
    let list = render(&project(), &set(), &plan(), 0.0, &|_| None);

    assert!(matches!(
        shapes_of(&list, Role::Frustum)[..],
        [Shape::Polygon { .. }]
    ));
    assert!(matches!(
        shapes_of(&list, Role::LightBeam)[..],
        [Shape::Polygon { .. }]
    ));
    assert_eq!(list, list_in(Detail::PRINT));
}

/// D-48: an outline is the path around the cone, back to its first corner: nothing to fill.
#[test]
fn an_outline_cone_is_a_closed_path() {
    let full = list_in(Detail::PRINT);
    let list = list_in(OUTLINE);

    for role in [Role::Frustum, Role::LightBeam] {
        let [Shape::Polygon { points: corners }] = shapes_of(&full, role)[..] else {
            panic!("{role:?} is not a polygon when full");
        };
        let [Shape::Polyline { points: path }] = shapes_of(&list, role)[..] else {
            panic!("{role:?} is not a path as an outline");
        };

        assert_eq!(path.len(), corners.len() + 1);
        assert_eq!(path.first(), path.last());
        assert_eq!(&path[..corners.len()], &corners[..]);
    }
}

/// The outline is the same element: its role and source stay, so hiding and fading go on.
#[test]
fn an_outline_cone_keeps_role_and_source() {
    let full = list_in(Detail::PRINT);
    let list = list_in(OUTLINE);
    let key = |l: &DisplayList, role| {
        l.items
            .iter()
            .find(|i| i.role == role)
            .map(|i| i.source.clone())
    };

    assert_eq!(key(&list, Role::Frustum), key(&full, Role::Frustum));
    assert_eq!(key(&list, Role::LightBeam), key(&full, Role::LightBeam));
}

/// D-48: a lamp is a small symbol, no larger than a figure's mark, and still its own element.
#[test]
fn a_lamp_is_a_small_symbol() {
    let list = list_in(Detail::PRINT);
    let [lamp] = list
        .items
        .iter()
        .filter(|i| i.role == Role::Light)
        .collect::<Vec<_>>()[..]
    else {
        panic!("one lamp expected");
    };
    let Shape::Circle { radius_m, .. } = lamp.shape else {
        panic!("a lamp is a circle");
    };

    assert!(radius_m <= MARK_RADIUS_M, "{radius_m}");
    assert_eq!(lamp.source, Some(Source::Light("l1".into())));
    assert_eq!(lamp.label.as_deref(), Some("L1"));
}
