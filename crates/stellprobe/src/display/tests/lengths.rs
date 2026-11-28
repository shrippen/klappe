use super::*;

fn list_with(lengths: Lengths, aids: Aids) -> DisplayList {
    let detail = Detail {
        cones: Cones::Outline,
        aids,
        lengths,
    };

    render_in(&project(), &set(), &plan(), 0.0, &|_| None, detail)
}

fn lengths_of(list: &DisplayList) -> Vec<u32> {
    list.items
        .iter()
        .filter_map(|i| match i.role {
            Role::WallLength { cm } => Some(cm),
            _ => None,
        })
        .collect()
}

/// D-48: each wall shows its length in whole centimetres (the surface words it: "20 m").
#[test]
fn every_wall_shows_its_length() {
    let mut set = set();
    set.walls
        .push(Wall::new(Point::new(0.0, 0.0), Point::new(3.0, 4.0), 0.2));
    let detail = Detail {
        cones: Cones::Outline,
        aids: Aids::Off,
        lengths: Lengths::Shown,
    };
    let list = render_in(&project(), &set, &plan(), 0.0, &|_| None, detail);

    assert_eq!(lengths_of(&list), [2000, 500]);
}

/// Hidden, and in a printout, no wall shows a length.
#[test]
fn a_hidden_length_is_not_listed() {
    let print = render(&project(), &set(), &plan(), 0.0, &|_| None);

    assert!(lengths_of(&list_with(Lengths::Hidden, Aids::On)).is_empty());
    assert!(lengths_of(&print).is_empty());
    assert_eq!(lengths_of(&list_with(Lengths::Shown, Aids::On)), [2000]);
}

/// The caption lies beside the wall, centred on its middle, on the side facing up the plan, and
/// its plate does not cover the wall.
#[test]
fn the_length_lies_beside_the_wall() {
    let list = list_with(Lengths::Shown, Aids::On);
    let length = list
        .items
        .iter()
        .position(|i| matches!(i.role, Role::WallLength { .. }))
        .unwrap();
    let Shape::Circle { center, .. } = list.items[length].shape else {
        panic!("a length is a caption on a point");
    };
    let plates: Vec<_> = list
        .items
        .iter()
        .filter(|i| i.role == Role::Plate && i.source.is_none())
        .collect();
    let [plate] = plates[..] else {
        panic!("one plate expected, found {}", plates.len());
    };
    let Shape::Polygon { points } = &plate.shape else {
        panic!("a plate is a polygon");
    };
    let (low, high) = points
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(p.y_m), hi.max(p.y_m))
        });
    let middle_x = points.iter().map(|p| p.x_m).sum::<f64>() / points.len() as f64;

    // The wall runs along y 0 and is 0.2 m thick.
    assert!(high <= -0.1 + 1e-9, "the plate reaches the wall: {high}");
    assert!(low < high);
    assert!((middle_x - 10.0).abs() < 1e-9, "not centred: {middle_x}");
    assert!(center.y_m < 0.0);
}

/// A wall of no length has nothing to show.
#[test]
fn a_wall_without_length_shows_none() {
    let mut set = set();
    set.walls[0].to = set.walls[0].from;
    let detail = Detail {
        cones: Cones::Outline,
        aids: Aids::Off,
        lengths: Lengths::Shown,
    };
    let list = render_in(&project(), &set, &plan(), 0.0, &|_| None, detail);

    assert!(lengths_of(&list).is_empty());
}
