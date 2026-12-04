// Test helpers may unwrap; a failure should stop the test.
#![allow(clippy::unwrap_used)]

use klappe_export::{pdf, png, svg, ExportError, Orientation, Page, Paper, Texts, Theme};
use klappe_model::{Dash, Departure, Drawing, DrawingShape, FigureColor, Fill, Note, Point};
use klappe_stellprobe::{render, DisplayList};
use serde_json::Value;

mod common;

use common::*;

const PALETTE_JSON: &str = include_str!("../kante/palette.json");

/// A colour of the embedded palette, looked up the way a designer would.
fn colour(theme: Theme, group: &str, key: &str) -> String {
    let root: Value = serde_json::from_str(PALETTE_JSON).unwrap();
    let (scope, dark) = match theme {
        Theme::Light => (&root["light"], false),
        Theme::Dark => (&root, true),
    };
    let entry = &scope[group][key];
    let text = match (dark, entry.get("bright")) {
        (true, Some(bright)) => bright,
        _ => entry,
    };

    text.as_str().unwrap().to_string()
}

#[test]
fn svg_has_one_element_per_item() {
    let list = list();
    let out = svg(&list, &page(), Theme::Light).unwrap();

    assert_eq!(out.matches("class=\"item ").count(), list.items.len());
    assert!(out.starts_with("<svg "));
}

#[test]
fn svg_colours_come_from_the_palette() {
    let out = svg(&list(), &page(), Theme::Light).unwrap();
    let find = |class: &str| lines_with(&out, &format!("item {class}"))[0].to_string();
    let fg0 = colour(Theme::Light, "foregrounds", "fg0");
    let fg3 = colour(Theme::Light, "foregrounds", "fg3");
    let bg2 = colour(Theme::Light, "backgrounds", "bg2");
    let purple = colour(Theme::Light, "semantic", "purple");
    let red = colour(Theme::Light, "semantic", "red");
    let orange = colour(Theme::Light, "semantic", "orange");

    assert!(find("wall").contains(&format!("stroke=\"{fg0}\"")));
    let object = find("object");
    assert!(object.contains(&format!("fill=\"{bg2}\"")));
    assert!(object.contains(&format!("stroke=\"{fg3}\"")));
    assert!(find("figure purple").contains(&format!("fill=\"{purple}\"")));
    // The plan's first camera, without a colour of its own, takes the first label colour.
    assert!(find("camera red").contains(&format!("fill=\"{red}\"")));
    assert!(find("light").contains(&format!("fill=\"{orange}\"")));
    assert!(find("axis").contains(&format!("stroke=\"{orange}\"")));
}

/// LH-111, decided by the owner on 04.12.2026: only the body takes the camera's colour; its
/// cone and path stay the camera yellow.
#[test]
fn only_the_camera_body_takes_its_colour() {
    let mut plan = plan();
    plan.cameras[0].color = Some(FigureColor::Blue);
    let first = plan.cameras[0].marks[0].clone();
    plan.cameras[0].marks.push(klappe_model::CameraMark {
        at_s: 8.0,
        at: Point::new(14.0, 12.0),
        ..first
    });
    let list = render(&project(), &set(), &plan, 0.0, &|_| None);
    let out = svg(&list, &page(), Theme::Light).unwrap();
    let blue = colour(Theme::Light, "semantic", "blue");
    let yellow = colour(Theme::Light, "semantic", "yellow");
    let find = |class: &str| lines_with(&out, &format!("item {class}"))[0].to_string();

    assert!(
        find("camera blue").contains(&format!("fill=\"{blue}\"")),
        "{out}"
    );
    assert!(find("frustum").contains(&format!("stroke=\"{yellow}\"")));
    assert!(find("camera-path").contains(&format!("stroke=\"{yellow}\"")));
    assert_eq!(out.matches(&blue).count(), 1, "{out}");
}

#[test]
fn dark_theme_uses_the_bright_tones() {
    let out = svg(&list(), &page(), Theme::Dark).unwrap();
    let line = lines_with(&out, "item figure purple")[0];
    let paper = colour(Theme::Dark, "backgrounds", "bg-panel");

    assert!(line.contains(&format!(
        "fill=\"{}\"",
        colour(Theme::Dark, "semantic", "purple")
    )));
    assert!(lines_with(&out, "paper")[0].contains(&format!("fill=\"{paper}\"")));
}

#[test]
fn information_is_not_only_colour() {
    let out = svg(&list(), &page(), Theme::Light).unwrap();

    assert!(lines_with(&out, "item axis")[0].contains("stroke-dasharray"));
    assert!(lines_with(&out, "item figure-path purple")[0].contains("stroke-dasharray"));
    // Frustum and beam: translucent fill and an outline.
    for class in ["item frustum", "item beam"] {
        let line = lines_with(&out, class)[0];
        assert!(line.contains("fill-opacity"), "{class}");
        assert!(line.contains("stroke=\""), "{class}");
    }
}

#[test]
fn legend_and_scale_bar_are_present() {
    let out = svg(&list(), &page(), Theme::Light).unwrap();

    assert_eq!(lines_with(&out, "legend-label").len(), 6);
    for key in ["figure", "camera", "light", "axis", "path", "mark"] {
        assert!(
            !lines_with(&out, &format!("legend {key}")).is_empty(),
            "{key}"
        );
    }
    for name in ["Figur", "Kamera", "Licht", "Achse", "Weg", "Mark"] {
        assert!(out.contains(&format!(">{name}</text>")), "{name}");
    }
    assert_eq!(lines_with(&out, "scale").len(), 3);
    let label = lines_with(&out, "scale-label")[0];
    assert!(label.contains(" m</text>"));
}

#[test]
fn the_plan_keeps_its_aspect_ratio() {
    let list = list();
    let ratio = list.width_m / list.depth_m;

    for (paper, orientation) in [
        (Paper::A4, Orientation::Landscape),
        (Paper::A4, Orientation::Portrait),
        (Paper::A3, Orientation::Landscape),
    ] {
        let out = svg(
            &list,
            &Page::new(paper, orientation, TITLE, german()),
            Theme::Light,
        )
        .unwrap();
        let frame = lines_with(&out, "frame")[0];

        let got = attr(frame, "width") / attr(frame, "height");
        assert!((got - ratio).abs() < FRAME_TOLERANCE, "{got} vs {ratio}");
    }
}

#[test]
fn text_is_at_least_eight_points() {
    let out = svg(&list(), &page(), Theme::Light).unwrap();

    let sizes: Vec<f64> = out
        .lines()
        .filter(|l| l.starts_with("<text "))
        .map(|l| attr(l, "font-size"))
        .collect();
    assert!(sizes.len() > 6);
    assert!(sizes.iter().all(|s| *s >= 8.0));
}

#[test]
fn the_title_is_written_escaped() {
    let mut other = page();
    other.title = "Tom & <Jerry>".into();
    let out = svg(&list(), &other, Theme::Light).unwrap();

    assert!(out.contains("Tom &amp; &lt;Jerry&gt;"));
    assert!(svg(&list(), &page(), Theme::Light).unwrap().contains(TITLE));
}

#[test]
fn pdf_is_well_formed() {
    let bytes = pdf(&list(), &page(), Theme::Light).unwrap();
    let text = String::from_utf8_lossy(&bytes).to_string();

    assert!(bytes.starts_with(b"%PDF-"));
    assert!(text.ends_with("%%EOF\n"));

    // startxref points at "xref"; each entry points at "n 0 obj".
    let at = |marker: &str| text.rfind(marker).unwrap();
    let xref_at: usize = text[at("startxref") + 10..]
        .lines()
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(bytes[xref_at..].starts_with(b"xref\n"));

    let tail = String::from_utf8_lossy(&bytes[xref_at..]).to_string();
    let mut lines = tail.lines().skip(1);
    let count: usize = lines
        .next()
        .unwrap()
        .split(' ')
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(lines.next().unwrap(), "0000000000 65535 f ");
    for n in 1..count {
        let entry = lines.next().unwrap();
        assert_eq!(entry.len(), 19);
        let offset: usize = entry[..10].parse().unwrap();
        assert!(
            bytes[offset..].starts_with(format!("{n} 0 obj\n").as_bytes()),
            "{n}"
        );
    }
}

/// LH-26: a figure out of the scene is left out of the print; its marks stay.
#[test]
fn a_figure_that_left_is_not_printed() {
    let mut p = plan();
    p.figures[0].marks[0].departure = Departure::Leave;
    let at = |t_s| {
        let list = render(&project(), &set(), &p, t_s, &|_| None);
        svg(&list, &page(), Theme::Light).unwrap()
    };
    let figures = |out: &str| lines_with(out, "item figure purple").len();

    let before = figures(&at(0.0));
    let after = figures(&at(1.0));

    assert!(before > after, "{before} {after}");
    assert_eq!(
        lines_with(&at(0.0), "item mark purple").len(),
        lines_with(&at(1.0), "item mark purple").len()
    );
}

/// LH-16: a note shows in SVG and PDF with its text.
#[test]
fn notes_are_printed_with_their_text() {
    let mut room = set();
    let long = "Der Vorhang wird erst nach dem dritten Gong geschlossen";
    let note = |id: &str, y_m: f64, text: &str| Note {
        id: id.into(),
        at: Point::new(4.0, y_m),
        text: text.into(),
        width_m: 2.4,
        rotation_deg: 0.0,
        bound: None,
    };
    room.notes = vec![note("n1", 3.0, "Vorhang schließen"), note("n2", 8.0, long)];
    let list = render(&project(), &room, &plan(), 0.0, &|_| None);

    let out = svg(&list, &page(), Theme::Light).unwrap();
    let bytes = pdf(&list, &page(), Theme::Light).unwrap();

    assert_eq!(lines_with(&out, "item note").len(), 2);
    assert!(out.contains(">Vorhang schließen<"));
    // Wrapped by stellprobe: one text per line, none with the whole sentence.
    assert!(out.contains(">Der Vorhang wird erst<") && !out.contains(">Der Vorhang wird erst n"));
    // ß = 0xDF = \337 in WinAnsi.
    assert!(String::from_utf8_lossy(&bytes).contains("(Vorhang schlie\\337en) Tj"));
}

/// LH-118: the labels of a camera, its mark and a lamp are printed like notes, with their text.
#[test]
fn labels_of_cameras_and_lamps_are_printed() {
    let mut p = plan();
    let label = |id: &str, y_m: f64, text: &str, bound: &str| Note {
        id: id.into(),
        at: Point::new(9.0, y_m),
        text: text.into(),
        width_m: 2.4,
        rotation_deg: 0.0,
        bound: Some(bound.into()),
    };
    p.labels = vec![
        label("t1", 10.0, "Totale", "camera:a"),
        label("t2", 8.0, "Start", "camera-mark:a:0"),
        label("t3", 3.0, "Spitze", "light:l1"),
    ];
    let list = render(&project(), &set(), &p, 0.0, &|_| None);

    let out = svg(&list, &page(), Theme::Light).unwrap();

    assert_eq!(lines_with(&out, "item note").len(), 3);
    for text in ["Totale", "Start", "Spitze"] {
        assert!(out.contains(&format!(">{text}<")), "{text}");
    }
}

/// LH-23: a group is printed larger, with its dots and the head count in its label.
#[test]
fn a_group_is_printed_with_its_count() {
    let mut who = project();
    who.characters[0].group = Some(12);
    let grouped = render(&who, &set(), &plan(), 0.0, &|_| None);

    let out = svg(&grouped, &page(), Theme::Light).unwrap();

    assert!(out.contains(">Elisabeth (12)<"));
    // Three dots in each body (start and end of the way), paper-coloured with an outline, so
    // they stand out on every figure colour.
    let dots = lines_with(&out, "item group-dot");
    assert_eq!(dots.len(), 6);
    let paper = lines_with(&out, "paper")[0];
    let paper_fill = paper
        .split("fill=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    assert!(
        dots[0].contains(&format!(" fill=\"{paper_fill}\"")),
        "{}",
        dots[0]
    );
}

/// A mark's number sits above the figure standing on it, also above a group's wider body.
#[test]
fn a_mark_number_clears_a_group() {
    let mut who = project();
    who.characters[0].group = Some(12);
    let out = svg(
        &render(&who, &set(), &plan(), 0.0, &|_| None),
        &page(),
        Theme::Light,
    )
    .unwrap();

    let body = lines_with(&out, "item figure purple")
        .into_iter()
        .find(|l| l.starts_with("<circle"))
        .unwrap();
    let body_top = attr(body, "cy") - attr(body, "r");
    let number = out
        .lines()
        .filter(|l| l.contains("class=\"label\"") && l.ends_with(">1</text>"))
        .find(|l| (attr(l, "x") - attr(body, "cx")).abs() < 0.01)
        .unwrap();

    assert!(attr(number, "y") < body_top, "{number} {body}");
}

/// LH-19: drawings show in SVG, PDF and PNG; an arrow's head is a filled area, a dash tells
/// a dashed line from a solid one, a fill tints the inside.
#[test]
fn drawings_are_printed() {
    let drawing = |id: &str, shape, dash, fill| Drawing {
        id: id.into(),
        shape,
        color: FigureColor::Red,
        dash,
        fill,
        rotation_deg: 0.0,
    };
    let (a, b) = (Point::new(2.0, 10.0), Point::new(8.0, 12.0));
    let mut with = plan();
    with.drawings = vec![
        drawing(
            "d1",
            DrawingShape::Arrow { from: a, to: b },
            Dash::Dashed,
            Fill::Outline,
        ),
        drawing(
            "d2",
            DrawingShape::Rect { from: a, to: b },
            Dash::Solid,
            Fill::Filled,
        ),
    ];
    let bare = render(&project(), &set(), &plan(), 0.0, &|_| None);
    let list = render(&project(), &set(), &with, 0.0, &|_| None);

    let out = svg(&list, &page(), Theme::Light).unwrap();
    let pdf_bytes = pdf(&list, &page(), Theme::Light).unwrap();
    let png_with = png(&list, &page(), Theme::Light).unwrap();
    let png_bare = png(&bare, &page(), Theme::Light).unwrap();

    let shaft = lines_with(&out, "item drawing red");
    assert_eq!(shaft.len(), 2);
    assert!(shaft[0].contains("stroke-dasharray"));
    assert!(!shaft[1].contains("stroke-dasharray"));
    assert!(!shaft[0].contains("fill-opacity"));
    assert!(shaft[1].contains("fill-opacity"));
    let head = lines_with(&out, "item arrow-head red");
    assert_eq!(head.len(), 1);
    assert!(!head[0].contains("fill=\"none\""));
    assert!(!head[0].contains("fill-opacity"));
    assert!(pdf_bytes.starts_with(b"%PDF"));
    assert_ne!(png_with, png_bare);
}

#[test]
fn pdf_contains_title_and_umlauts() {
    let bytes = pdf(&list(), &page(), Theme::Light).unwrap();
    let text = String::from_utf8_lossy(&bytes);

    // ä = 0xE4 = \344, · = 0xB7 = \267 in WinAnsi.
    assert!(text.contains("(Szene 12 \\267 S\\344ngersaal \\267 Plan A) Tj"));
    assert!(text.contains("/BaseFont /Helvetica "));
    assert!(text.contains("/WinAnsiEncoding"));
}

#[test]
fn pdf_page_size_and_opacity() {
    let page = Page::new(Paper::A3, Orientation::Portrait, TITLE, german());
    let bytes = pdf(&list(), &page, Theme::Light).unwrap();
    let text = String::from_utf8_lossy(&bytes);

    assert!(text.contains("/MediaBox [0 0 841.89 1190.55]"));
    assert!(text.contains("/Type /ExtGState /ca 0.15"));
    assert!(text.contains(" c h"));
}

#[test]
fn a_plan_without_size_is_an_error() {
    let empty = DisplayList::default();

    assert!(matches!(
        svg(&empty, &page(), Theme::Light),
        Err(ExportError::EmptyPlan)
    ));
    assert!(matches!(
        pdf(&empty, &page(), Theme::Light),
        Err(ExportError::EmptyPlan)
    ));
    assert!(matches!(
        png(&empty, &page(), Theme::Light),
        Err(ExportError::EmptyPlan)
    ));
}

#[test]
fn a_page_without_room_is_an_error() {
    let mut page = page();
    page.margin_mm = 200.0;

    assert!(matches!(
        svg(&list(), &page, Theme::Light),
        Err(ExportError::PageTooSmall)
    ));
}

#[test]
fn texts_come_from_the_caller() {
    let mut other = page();
    other.texts = Texts {
        figure: "Actor".into(),
        unit: "metres".into(),
        decimal_separator: '.',
        poses: Default::default(),
        ..german()
    };
    let out = svg(&list(), &other, Theme::Light).unwrap();

    assert!(out.contains(">Actor</text>"));
    assert!(!out.contains(">Figur</text>"));
    assert!(lines_with(&out, "scale-label")[0].contains(" metres</text>"));
}

const PNG_SIGNATURE: [u8; 8] = *b"\x89PNG\r\n\x1a\n";
/// A4 landscape at 150 dpi: 297 mm and 210 mm over 25.4 mm per inch, times 150, rounded.
const A4_LANDSCAPE_PX: (u32, u32) = (1754, 1240);
const PNG_IHDR_AT: usize = 16;
const PNG_RGB_8BIT: [u8; 2] = [8, 2];
#[cfg(not(debug_assertions))]
const PNG_BUDGET_S: f64 = 1.0;

fn be32(bytes: &[u8], at: usize) -> u32 {
    u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap())
}

#[test]
fn png_is_a_150_dpi_rgb_image_of_the_sheet() {
    let bytes = png(&list(), &page(), Theme::Light).unwrap();

    assert!(bytes.starts_with(&PNG_SIGNATURE));
    assert_eq!(&bytes[12..16], b"IHDR");
    assert_eq!(
        (be32(&bytes, PNG_IHDR_AT), be32(&bytes, PNG_IHDR_AT + 4)),
        A4_LANDSCAPE_PX
    );
    assert_eq!(bytes[PNG_IHDR_AT + 8..PNG_IHDR_AT + 10], PNG_RGB_8BIT);
    assert!(bytes.ends_with(b"IEND\xAE\x42\x60\x82"));
}

#[test]
fn png_follows_the_paper_and_the_page_size() {
    let a3 = Page::new(Paper::A3, Orientation::Portrait, TITLE, german());
    let bytes = png(&list(), &a3, Theme::Dark).unwrap();

    // 297 x 420 mm.
    assert_eq!(
        (be32(&bytes, PNG_IHDR_AT), be32(&bytes, PNG_IHDR_AT + 4)),
        (1754, 2480)
    );
}

/// The example plan must render in under a second (release build only; a debug build is
/// many times slower).
#[cfg(not(debug_assertions))]
#[test]
fn png_of_the_example_renders_within_the_budget() {
    let start = std::time::Instant::now();
    let bytes = png(&list(), &page(), Theme::Light).unwrap();
    let took_s = start.elapsed().as_secs_f64();

    eprintln!("png: {} bytes in {took_s:.3} s", bytes.len());
    assert!(took_s < PNG_BUDGET_S, "{took_s} s");
}
