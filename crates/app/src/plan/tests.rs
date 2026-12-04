use super::*;
use klappe_services::{FigureColor, Fill, Pose};

fn item(role: Role, shape: Shape, source: Option<Source>) -> Item {
    Item {
        role,
        shape,
        label: Some("A".into()),
        source,
        opacity: 1.0,
    }
}

/// The plan's JSON with nothing picked, dragged or measured.
fn json_of(list: &DisplayList, selected: &dyn Fn(&Source) -> bool) -> String {
    let texts = HeightTexts::default();
    shapes_json(
        Faded::full(list),
        Path::new("/p"),
        selected,
        &[],
        None,
        None,
        &texts,
    )
}

/// Every role as (role, label, stroke, fill) as the canvas gets it; pins `look`.
#[test]
fn every_role_has_its_look() {
    let red = FigureColor::Red;
    let path = |dash| Role::CameraPath { dash };
    let camera_mark = Role::CameraMark { height_m: None };
    let rows = [
        (Role::Background, "muted", "solid", "none"),
        (Role::Picture, "muted", "solid", "none"),
        (Role::Wall, "text", "solid", "none"),
        (Role::Object, "muted", "solid", "tint"),
        (Role::LightBeam, "orange", "solid", "tint"),
        (Role::Light, "orange", "solid", "solid"),
        (Role::SunPatch, "orange", "solid", "tint"),
        (Role::SunRay, "orange", "solid", "solid"),
        (Role::North, "text", "solid", "none"),
        (Role::Note, "text", "solid", "tint"),
        (Role::Door, "text", "solid", "none"),
        (Role::Window, "text", "solid", "none"),
        (Role::ArrowHead(red), "red", "solid", "solid"),
        (Role::Axis, "orange", "dashed", "none"),
        (path(Dash::Solid), "yellow", "solid", "none"),
        (path(Dash::Dashed), "yellow", "dashed", "none"),
        (path(Dash::Dotted), "yellow", "dotted", "none"),
        (Role::Frustum, "yellow", "solid", "tint"),
        (Role::Camera(None), "yellow", "solid", "solid"),
        (Role::Camera(Some(red)), "red", "solid", "solid"),
        (Role::FigurePath(red), "red", "dotted", "none"),
        (Role::Mark(red, Pose::Standing), "red", "solid", "none"),
        (Role::FigureHandle(red), "red", "solid", "solid"),
        (Role::CameraHandle, "yellow", "solid", "solid"),
        (Role::Handle, "accent", "solid", "solid"),
        (Role::Figure(red), "red", "solid", "solid"),
        (Role::GroupDot, "ground", "solid", "solid"),
        (Role::WallLength { cm: 661 }, "muted", "solid", "none"),
        (Role::ShotTag, "yellow", "solid", "none"),
        (Role::VfxTag, "accent", "solid", "none"),
        (camera_mark, "yellow", "solid", "none"),
    ];
    let drawings = [
        (Dash::Solid, Fill::Outline, "solid", "none"),
        (Dash::Solid, Fill::Filled, "solid", "tint"),
        (Dash::Dashed, Fill::Outline, "dashed", "none"),
        (Dash::Dashed, Fill::Filled, "dashed", "tint"),
        (Dash::Dotted, Fill::Outline, "dotted", "none"),
        (Dash::Dotted, Fill::Filled, "dotted", "tint"),
    ];
    let mut cases: Vec<(Role, &str, &str, &str)> = rows.to_vec();
    for (dash, fill, stroke, area) in drawings {
        let role = Role::Drawing {
            color: FigureColor::Blue,
            dash,
            fill,
        };
        cases.push((role, "blue", stroke, area));
    }

    for (role, label, stroke, fill) in cases {
        let circle = Shape::Circle {
            center: Point::new(0.0, 0.0),
            radius_m: 1.0,
        };
        let v =
            shape(Path::new("/p"), &item(role, circle, None), 1.0, &|_| false).unwrap_or_default();

        assert_eq!(v["label"], label, "{role:?}");
        assert_eq!(v["stroke"], stroke, "{role:?}");
        assert_eq!(v["fill"], fill, "{role:?}");
    }
}

#[test]
fn roles_become_kante_names_and_styles() {
    let list = DisplayList {
        lamps: Vec::new(),
        items: vec![
            item(
                Role::Axis,
                Shape::Line {
                    from: Point::new(0.0, 0.0),
                    to: Point::new(1.0, 0.0),
                    width_m: 0.0,
                },
                None,
            ),
            item(
                Role::Camera(None),
                Shape::Circle {
                    center: Point::new(2.0, 3.0),
                    radius_m: 0.25,
                },
                Some(Source::Camera("a".into())),
            ),
        ],
        width_m: 20.0,
        depth_m: 13.0,
    };
    let is_a = |s: &Source| matches!(s, Source::Camera(id) if id == "a");

    let json = json_of(&list, &is_a);
    let v: Value = serde_json::from_str(&json).unwrap_or_default();

    assert_eq!(v["width"], 20.0);
    assert_eq!(v["shapes"][0]["stroke"], "dashed");
    assert_eq!(v["shapes"][0]["label"], "orange");
    assert_eq!(v["shapes"][1]["kind"], "circle");
    assert_eq!(v["shapes"][1]["points"], json!([2.0, 3.0]));
    assert_eq!(v["shapes"][1]["key"], "camera:a");
    assert_eq!(v["shapes"][1]["selected"], true);
}

/// The dots of a group take the text colour: in the body's colour they would vanish.
#[test]
fn group_dots_stand_out_from_the_body() {
    let at = Point::new(1.0, 1.0);
    let circle = |radius_m| Shape::Circle {
        center: at,
        radius_m,
    };
    let list = DisplayList {
        lamps: Vec::new(),
        items: vec![
            item(Role::Figure(FigureColor::Purple), circle(0.6), None),
            item(Role::GroupDot, circle(0.1), None),
        ],
        width_m: 20.0,
        depth_m: 13.0,
    };

    let json = json_of(&list, &|_| false);
    let v: Value = serde_json::from_str(&json).unwrap_or_default();

    assert_eq!(v["shapes"][1]["label"], "ground");
    assert_eq!(v["shapes"][1]["fill"], "solid");
}

#[test]
fn a_note_is_a_card_with_its_text() {
    let list = DisplayList {
        lamps: Vec::new(),
        items: vec![Item {
            role: Role::Note,
            shape: Shape::Polygon {
                points: vec![
                    Point::new(3.0, 4.0),
                    Point::new(5.0, 4.0),
                    Point::new(5.0, 5.0),
                    Point::new(3.0, 5.0),
                ],
            },
            label: Some("Vorhang schließen".into()),
            source: Some(Source::Note("n1".into())),
            opacity: 1.0,
        }],
        width_m: 20.0,
        depth_m: 13.0,
    };

    let json = json_of(&list, &|_| false);
    let v: Value = serde_json::from_str(&json).unwrap_or_default();

    assert_eq!(v["shapes"][0]["text"], "Vorhang schließen");
    assert_eq!(v["shapes"][0]["key"], "note:n1");
    assert_eq!(v["shapes"][0]["kind"], "polygon");
    assert_eq!(v["shapes"][0]["textAnchor"], "topLeft");
    assert_eq!(v["shapes"][0]["captionSize"], NOTE_TEXT_M);
    assert_eq!(v["shapes"][0]["fill"], "tint");
}

/// A turned note card carries its angle, so the canvas turns the caption with it.
#[test]
fn a_note_card_carries_its_text_angle() {
    let card = |points: Vec<Point>| DisplayList {
        items: vec![Item {
            role: Role::Note,
            shape: Shape::Polygon { points },
            label: Some("Vorhang".into()),
            source: Some(Source::Note("n1".into())),
            opacity: 1.0,
        }],
        lamps: Vec::new(),
        width_m: 20.0,
        depth_m: 13.0,
    };
    let angle = |list: &DisplayList| {
        let v: Value = serde_json::from_str(&json_of(list, &|_| false)).unwrap_or_default();
        v["shapes"][0]["textRotation"].as_f64().unwrap_or(f64::NAN)
    };
    let square = |a: (f64, f64), b: (f64, f64)| {
        vec![
            Point::new(a.0, a.1),
            Point::new(b.0, b.1),
            Point::new(b.0 + 1.0, b.1 + 1.0),
            Point::new(a.0 + 1.0, a.1 + 1.0),
        ]
    };

    assert_eq!(angle(&card(square((3.0, 4.0), (5.0, 4.0)))), 0.0);
    assert!((angle(&card(square((3.0, 4.0), (3.0, 6.0)))) - 90.0).abs() < 1e-9);
}

/// A placed image is its picture, which has no key, and its frame, which has: the frame
/// of a missing file carries the file's name.
#[test]
fn an_image_is_a_picture_and_a_frame_with_the_key() {
    let frame = |label: Option<&str>| Item {
        role: Role::Picture,
        shape: Shape::Polygon {
            points: vec![
                Point::new(1.0, 1.0),
                Point::new(3.0, 1.0),
                Point::new(3.0, 2.0),
                Point::new(1.0, 2.0),
            ],
        },
        label: label.map(str::to_owned),
        source: Some(Source::Image("i1".into())),
        opacity: 1.0,
    };
    let picture = Item {
        role: Role::Picture,
        shape: Shape::Image {
            file: "bilder/a.png".into(),
            at: Point::new(1.0, 1.0),
            width_m: 2.0,
            depth_m: 1.0,
            rotation_deg: 0.0,
            opacity: 1.0,
        },
        label: None,
        source: None,
        opacity: 1.0,
    };
    let list = DisplayList {
        lamps: Vec::new(),
        items: vec![picture, frame(None), frame(Some("bilder/b.png"))],
        width_m: 20.0,
        depth_m: 13.0,
    };

    let json = json_of(&list, &|_| false);
    let v: Value = serde_json::from_str(&json).unwrap_or_default();

    assert_eq!(v["shapes"][0]["kind"], "image");
    assert_eq!(v["shapes"][0]["key"], "");
    assert_eq!(v["shapes"][0]["opacity"], 1.0);
    assert_eq!(v["shapes"][1]["key"], "image:i1");
    assert_eq!(v["shapes"][1]["text"], "");
    assert_eq!(v["shapes"][2]["text"], "bilder/b.png");
}

/// A dashed, filled drawing keeps its colour, dash and fill on the canvas; its arrow head
/// is solid whatever the shaft is.
#[test]
fn a_drawing_keeps_colour_dash_and_fill() {
    let at = Some(Source::Drawing("d1".into()));
    let list = DisplayList {
        lamps: Vec::new(),
        items: vec![
            item(
                Role::Drawing {
                    color: FigureColor::Cyan,
                    dash: Dash::Dashed,
                    fill: Fill::Filled,
                },
                Shape::Polygon {
                    points: vec![
                        Point::new(0.0, 0.0),
                        Point::new(1.0, 0.0),
                        Point::new(1.0, 1.0),
                    ],
                },
                at.clone(),
            ),
            item(
                Role::ArrowHead(FigureColor::Cyan),
                Shape::Polygon {
                    points: vec![
                        Point::new(0.0, 0.0),
                        Point::new(1.0, 0.0),
                        Point::new(1.0, 1.0),
                    ],
                },
                at,
            ),
        ],
        width_m: 20.0,
        depth_m: 13.0,
    };

    let json = json_of(&list, &|_| false);
    let v: Value = serde_json::from_str(&json).unwrap_or_default();

    assert_eq!(v["shapes"][0]["label"], "cyan");
    assert_eq!(v["shapes"][0]["stroke"], "dashed");
    assert_eq!(v["shapes"][0]["fill"], "tint");
    assert_eq!(v["shapes"][0]["key"], "drawing:d1");
    assert_eq!(v["shapes"][1]["stroke"], "solid");
    assert_eq!(v["shapes"][1]["fill"], "solid");
}

fn background_list() -> DisplayList {
    DisplayList {
        lamps: Vec::new(),
        items: vec![item(
            Role::Background,
            Shape::Image {
                file: "bilder/Grundriss Nr 1 äö.png".into(),
                at: Point::new(1.0, 2.0),
                width_m: 10.0,
                depth_m: 5.0,
                rotation_deg: 15.0,
                opacity: 0.5,
            },
            None,
        )],
        width_m: 20.0,
        depth_m: 13.0,
    }
}

#[test]
fn the_background_is_an_image_with_an_absolute_url() {
    let json = shapes_json(
        Faded::full(&background_list()),
        Path::new("/home/a b/p#1"),
        &|_| false,
        &[],
        None,
        None,
        &HeightTexts::default(),
    );
    let v: Value = serde_json::from_str(&json).unwrap_or_default();
    let image = &v["shapes"][0];

    assert_eq!(image["kind"], "image");
    assert_eq!(
        image["source"],
        "file:///home/a%20b/p%231/bilder/Grundriss%20Nr%201%20%C3%A4%C3%B6.png"
    );
    assert_eq!(image["points"], json!([1.0, 2.0]));
    assert_eq!(image["width"], 10.0);
    assert_eq!(image["height"], 5.0);
    assert_eq!(image["rotation"], 15.0);
    assert_eq!(image["opacity"], 0.5);
    assert_eq!(image["key"], "");
    assert_eq!(v["shapes"].as_array().map(Vec::len), Some(1));
}

/// A relative project folder becomes an absolute URL: the canvas would resolve it
/// against Kante.
#[test]
fn a_relative_project_folder_gives_an_absolute_url() {
    let url = file_url(Path::new("projekt"), "bilder/a.png");

    assert!(url.starts_with("file:///"), "{url}");
    assert!(url.ends_with("/projekt/bilder/a.png"), "{url}");
}

/// A project folder with a space, a `#` and an umlaut: the URL gives the same path back.
#[test]
fn a_file_url_reads_back_as_the_path() {
    let dir = Path::new("/home/a b/p#1");
    let file = "bilder/Grundriss Nr 1 \u{e4}\u{f6}.png";

    let url = file_url(dir, file);

    assert_eq!(fileurl::to_path(&url), dir.join(file));
}

#[test]
fn a_measurement_is_a_dashed_line_with_its_length() {
    let list = DisplayList::default();
    let measure = Measure {
        points: vec![Point::new(1.0, 1.0), Point::new(4.0, 5.0)],
        caption: "5 m".into(),
    };

    let json = shapes_json(
        Faded::full(&list),
        Path::new("/p"),
        &|_| false,
        &[],
        None,
        Some(&measure),
        &HeightTexts::default(),
    );
    let v: Value = serde_json::from_str(&json).unwrap_or_default();
    let shapes = v["shapes"].as_array().cloned().unwrap_or_default();

    assert_eq!(shapes.len(), 3);
    assert_eq!(shapes[0]["kind"], "line");
    assert_eq!(shapes[0]["stroke"], "dashed");
    assert_eq!(shapes[0]["text"], "5 m");
    assert_eq!(shapes[0]["points"], json!([1.0, 1.0, 4.0, 5.0]));
    assert_eq!(shapes[1]["kind"], "circle");
    assert_eq!(shapes[2]["kind"], "circle");
}

#[test]
fn a_first_measure_point_has_no_line_and_no_text() {
    let list = DisplayList::default();
    let measure = Measure {
        points: vec![Point::new(1.0, 1.0)],
        caption: String::new(),
    };

    let json = shapes_json(
        Faded::full(&list),
        Path::new("/p"),
        &|_| false,
        &[],
        None,
        Some(&measure),
        &HeightTexts::default(),
    );
    let v: Value = serde_json::from_str(&json).unwrap_or_default();

    assert_eq!(v["shapes"].as_array().map(Vec::len), Some(1));
    assert_eq!(v["shapes"][0]["kind"], "circle");
    assert_eq!(v["shapes"][0]["text"], "");
}
