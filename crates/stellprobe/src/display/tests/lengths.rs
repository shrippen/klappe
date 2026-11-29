use super::*;

fn list_with(lengths: Lengths, aids: Aids) -> DisplayList {
    let detail = Detail {
        cones: Cones::Outline,
        aids,
        lengths,
    };

    render_in(&project(), &set(), &plan(), 0.0, &|_| None, detail, &[])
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
    let list = render_in(&project(), &set, &plan(), 0.0, &|_| None, detail, &[]);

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

/// The caption's point lies at the wall's middle, clear of its face, on the side facing up the
/// plan; a vertical wall puts it to the right.
#[test]
fn the_length_lies_beside_the_wall() {
    let mut set = set();
    set.walls
        .push(Wall::new(Point::new(5.0, 2.0), Point::new(5.0, 8.0), 0.2));
    let detail = Detail {
        cones: Cones::Outline,
        aids: Aids::Off,
        lengths: Lengths::Shown,
    };
    let list = render_in(&project(), &set, &plan(), 0.0, &|_| None, detail, &[]);
    let points: Vec<Point> = list
        .items
        .iter()
        .filter(|i| matches!(i.role, Role::WallLength { .. }))
        .map(|i| match i.shape {
            Shape::Circle { center, .. } => center,
            _ => panic!("a length is a caption on a point"),
        })
        .collect();

    // The 20 m wall along y 0: above its 0.2 m thickness. The wall along x 5: right of it.
    assert_eq!(points.len(), 2);
    assert!((points[0].x_m - 10.0).abs() < 1e-9 && points[0].y_m < -0.1);
    assert!((points[1].y_m - 5.0).abs() < 1e-9 && points[1].x_m > 5.1);
}

/// A wall too short for its caption shows none: the captions would run into each other.
#[test]
fn a_short_wall_shows_no_length() {
    let mut set = set();
    set.walls
        .push(Wall::new(Point::new(5.0, 2.0), Point::new(5.0, 2.8), 0.2));
    let detail = Detail {
        cones: Cones::Outline,
        aids: Aids::Off,
        lengths: Lengths::Shown,
    };
    let list = render_in(&project(), &set, &plan(), 0.0, &|_| None, detail, &[]);

    assert_eq!(lengths_of(&list), [2000]);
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
    let list = render_in(&project(), &set, &plan(), 0.0, &|_| None, detail, &[]);

    assert!(lengths_of(&list).is_empty());
}
