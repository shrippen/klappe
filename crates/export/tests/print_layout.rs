//! The layout of the printed plan: legend symbols, the scale bar, the places of labels and
//! the clearance of mark numbers.
#![allow(clippy::unwrap_used)]

use klappe_export::{svg, Orientation, Page, Paper, Theme};
use klappe_stellprobe::{render, DisplayList};

mod common;

use common::*;

const MIN_LABEL_PT: f64 = 8.0;

#[test]
fn legend_symbols_differ_in_shape_not_only_colour() {
    let out = svg(&list(), &page(), Theme::Light).unwrap();
    let mut seen: Vec<(String, String)> = Vec::new();

    for key in ["figure", "camera", "light", "axis", "path", "mark"] {
        let mut parts: Vec<String> = lines_with(&out, &format!("legend {key}"))
            .into_iter()
            .map(signature)
            .collect();
        parts.sort();
        let sig = parts.join(" | ");

        if let Some((other, _)) = seen.iter().find(|(_, s)| *s == sig) {
            panic!("legend {key} looks like legend {other}: {sig}");
        }
        seen.push((key.to_string(), sig));
    }
}

/// A4 landscape is 297 x 210 mm = 841.89 x 595.28 pt (72 / 25.4 pt per mm); margin 10 mm
/// = 28.35 pt. Content width 841.89 - 2 * 28.35 = 785.20 pt. Footer = scale row 26 +
/// one legend row 16 = 42 pt (9 legend columns fit), title band 24, two gaps of 6. Plan
/// area height 595.28 - 56.69 - 24 - 42 - 12 = 460.58 pt. Scale = min(785.20 / 20 m,
/// 460.58 / 13 m) = 35.43 pt/m. Frame 708.59 x 460.58 pt, centred: x = 28.35 + (785.20 -
/// 708.59) / 2 = 66.65, y = 28.35 + 24 + 6 = 58.35. Longest round bar <= 160 pt is 2 m.
#[test]
fn the_scale_matches_hand_worked_numbers() {
    let out = svg(&list(), &page(), Theme::Light).unwrap();
    let frame = lines_with(&out, "frame")[0];
    let near = |got: f64, want: f64| assert!((got - want).abs() < 0.011, "{got} vs {want}");

    near(attr(frame, "x"), 66.65);
    near(attr(frame, "y"), 58.35);
    near(attr(frame, "width"), 708.59);
    near(attr(frame, "height"), 460.58);

    let bar = lines_with(&out, "scale")[0];
    let points = bar
        .split(" points=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let xs: Vec<f64> = points
        .split(' ')
        .map(|p| p.split(',').next().unwrap().parse().unwrap())
        .collect();
    near(xs[1] - xs[0], 70.86);
    assert!(lines_with(&out, "scale-label")[0].contains(">2 m<"));
}

#[test]
fn bar_and_label_agree_on_tiny_plans() {
    let tiny = DisplayList {
        width_m: 0.2,
        depth_m: 0.2,
        ..DisplayList::default()
    };
    let out = svg(&tiny, &page(), Theme::Light).unwrap();
    let scale = attr(lines_with(&out, "frame")[0], "width") / 0.2;

    let bar = lines_with(&out, "scale")[0];
    let points = bar
        .split(" points=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let xs: Vec<f64> = points
        .split(' ')
        .map(|p| p.split(',').next().unwrap().parse().unwrap())
        .collect();
    let label = lines_with(&out, "scale-label")[0];
    let text = label
        .split('>')
        .nth(1)
        .unwrap()
        .split(" m<")
        .next()
        .unwrap();
    let metres: f64 = text.replace(',', ".").parse().unwrap();

    assert!(((xs[1] - xs[0]) / scale - metres).abs() < 0.001, "{label}");
}

#[test]
fn labels_under_circles_are_centred() {
    let out = svg(&list(), &page(), Theme::Light).unwrap();
    let label = out
        .lines()
        .find(|l| l.contains("class=\"label\"") && l.contains(">Elisabeth<"))
        .unwrap();

    assert!(label.contains("text-anchor=\"middle\""));
}

/// A figure on its mark: the number and the name must not sit on top of each other.
#[test]
fn mark_number_and_name_do_not_overlap() {
    let out = svg(&list(), &page(), Theme::Light).unwrap();
    let labels = lines_with(&out, "label");
    let name = labels.iter().find(|l| l.contains(">Elisabeth<")).unwrap();
    let number = labels
        .iter()
        .find(|l| l.contains(">1<") && (attr(l, "x") - attr(name, "x")).abs() < FRAME_TOLERANCE)
        .unwrap();

    let apart = (attr(number, "y") - attr(name, "y")).abs();

    assert!(apart >= MIN_LABEL_PT, "{apart} pt apart\n{number}\n{name}");
}

/// The plan draws a lamp as a circle with a cone; the legend must show the same.
#[test]
fn legend_light_is_a_circle_with_a_cone() {
    let out = svg(&list(), &page(), Theme::Light).unwrap();
    let parts = lines_with(&out, "legend light");

    let circles = parts.iter().filter(|l| l.starts_with("<circle")).count();
    let cones = parts
        .iter()
        .filter(|l| l.starts_with("<polygon") && signature(l).contains("points=3"))
        .count();

    assert_eq!((circles, cones, parts.len()), (1, 1, 2), "{parts:#?}");
}

/// A circle's centre y and radius from its svg line.
fn circle_y_r(line: &str) -> (f64, f64) {
    (attr(line, "cy"), attr(line, "r"))
}

/// The number above a mark must clear the figure standing on it, at every scale.
#[test]
fn mark_number_clears_the_figure() {
    let sizes_m = [(20.0, 13.0), (3.0, 2.0), (80.0, 50.0)];
    let papers = [Paper::A4, Paper::A3];

    for (width_m, depth_m) in sizes_m {
        for paper in papers {
            let mut room = set();
            (room.width_m, room.depth_m) = (width_m, depth_m);
            let mut plan = plan();
            plan.figures.truncate(1);
            plan.figures[0].marks = vec![mark(0.0, width_m / 2.0, depth_m / 2.0)];
            let list = render(&project(), &room, &plan, 0.0, &|_| None);
            let page = Page::new(paper, Orientation::Landscape, TITLE, german());
            let out = svg(&list, &page, Theme::Light).unwrap();

            let figure = out
                .lines()
                .find(|l| l.contains("class=\"item figure ") && l.contains("<circle"))
                .unwrap();
            let (cy, r) = circle_y_r(figure);
            let number = lines_with(&out, "label")
                .into_iter()
                .find(|l| l.contains(">1<"))
                .unwrap();

            // Digits have no descender: the baseline is the glyph's lowest point.
            let clear_pt = cy - r - attr(number, "y");
            assert!(
                clear_pt > 0.0,
                "{width_m}x{depth_m} {paper:?}: {clear_pt} pt\n{figure}\n{number}"
            );
        }
    }
}
