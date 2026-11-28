use super::*;

const SCREEN: Detail = Detail {
    cones: Cones::Outline,
    aids: Aids::On,
    lengths: Lengths::Hidden,
};

fn screen_list() -> DisplayList {
    let mut set = set();
    let mut table = object("table", ObjectShape::Rect, 0.0);
    table.label = "Tisch".into();
    table.height_m = Some(0.75);
    set.objects = vec![table];

    render_in(&project(), &set, &plan(), 0.0, &|_| None, SCREEN)
}

fn plates_of(list: &DisplayList) -> Vec<&Item> {
    list.items
        .iter()
        .filter(|i| i.role == Role::Plate)
        .collect()
}

fn box_of(item: &Item) -> (Point, Point) {
    let Shape::Polygon { points } = &item.shape else {
        panic!("a plate is a polygon");
    };
    let min = |f: fn(&Point) -> f64| points.iter().map(f).fold(f64::INFINITY, f64::min);
    let max = |f: fn(&Point) -> f64| points.iter().map(f).fold(f64::NEG_INFINITY, f64::max);

    (
        Point::new(min(|p| p.x_m), min(|p| p.y_m)),
        Point::new(max(|p| p.x_m), max(|p| p.y_m)),
    )
}

/// D-48: every name and measure has a plate: both figures, the table, its height, the lamp and
/// the camera. A plate takes its element's source, so hiding the element hides it.
#[test]
fn names_and_measures_get_a_plate() {
    let list = screen_list();
    let sources: Vec<_> = plates_of(&list).iter().map(|p| p.source.clone()).collect();

    for owner in [
        Some(Source::Figure("e".into())),
        Some(Source::Figure("v".into())),
        Some(Source::Object("o1".into())),
        Some(Source::Light("l1".into())),
        Some(Source::Camera("a".into())),
        None,
    ] {
        assert!(sources.contains(&owner), "no plate for {owner:?}");
    }
    assert_eq!(sources.len(), 6);
}

/// A printout has no plates: its paper is the ground already.
#[test]
fn a_printout_has_no_plates() {
    let list = render(&project(), &set(), &plan(), 0.0, &|_| None);

    assert!(plates_of(&list).is_empty());
}

/// Plates lie over the cones and bodies drawn before them.
#[test]
fn plates_lie_over_the_cones() {
    let list = screen_list();
    let at = |role| list.items.iter().position(|i| i.role == role).unwrap();
    let first_plate = at(Role::Plate);

    assert!(first_plate > at(Role::Frustum));
    assert!(first_plate > at(Role::LightBeam));
    assert!(first_plate > at(Role::Object));
}

/// A circle's caption starts right of its edge: the plate encloses the name's text box.
#[test]
fn a_figure_name_lies_on_its_plate() {
    let list = screen_list();
    let name = list
        .items
        .iter()
        .find(|i| i.label.as_deref() == Some("Elisabeth"))
        .unwrap();
    let Shape::Circle { center, radius_m } = name.shape else {
        panic!("a figure's body is a circle");
    };
    let plate = plates_of(&list)
        .into_iter()
        .find(|p| p.source == name.source)
        .unwrap();
    let (min, max) = box_of(plate);
    let text_end_m = center.x_m + radius_m + CAPTION_M * 0.6 * "Elisabeth".len() as f64;

    assert!(min.x_m >= center.x_m + radius_m - CAPTION_M);
    assert!(max.x_m > text_end_m);
    assert!(min.y_m < center.y_m && max.y_m > center.y_m);
}

/// An object's name is centred on its box: so is its plate.
#[test]
fn an_object_name_lies_on_a_centred_plate() {
    let list = screen_list();
    let plate = plates_of(&list)
        .into_iter()
        .find(|p| p.source == Some(Source::Object("o1".into())))
        .unwrap();
    let (min, max) = box_of(plate);

    assert!(((min.x_m + max.x_m) / 2.0 - 10.0).abs() < 1e-9);
}

/// A missing height gets a longer plate than a short measure: "Höhe ?" against "0,75 m".
#[test]
fn a_plate_is_as_long_as_its_text() {
    let mut set = set();
    let mut short = object("table", ObjectShape::Rect, 0.0);
    short.height_m = Some(0.75);
    let mut missing = object("chair", ObjectShape::Rect, 0.0);
    missing.id = "o2".into();
    set.objects = vec![short, missing];
    let list = render_in(&project(), &set, &plan(), 0.0, &|_| None, SCREEN);
    let heights: Vec<_> = plates_of(&list)
        .into_iter()
        .filter(|p| p.source.is_none())
        .map(|p| box_of(p))
        .map(|(min, max)| max.x_m - min.x_m)
        .collect();

    assert_eq!(heights.len(), 2);
    assert!(heights[1] > heights[0], "{heights:?}");
}
