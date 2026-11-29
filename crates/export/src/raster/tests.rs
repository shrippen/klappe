#![allow(clippy::unwrap_used)]
mod room;

use super::*;
use crate::canvas::{Dash, Fill};

const PAPER: Rgb = Rgb {
    r: 250,
    g: 250,
    b: 245,
};
const INK: Rgb = Rgb {
    r: 10,
    g: 20,
    b: 30,
};

/// A 96 x 48 pt page; at 150 dpi that is 200 x 100 pixels (2.0833 px per point).
fn doc(plan: Vec<Prim>) -> Doc {
    Doc {
        width_pt: 96.0,
        height_pt: 48.0,
        paper: PAPER,
        clip: Rect {
            x: 0.0,
            y: 0.0,
            w: 96.0,
            h: 48.0,
        },
        plan,
        ..Default::default()
    }
}

fn shape(geom: Geom, fill: Option<Fill>, stroke: Option<Stroke>) -> Prim {
    Prim::Shape {
        class: "t".into(),
        geom,
        fill,
        stroke,
    }
}

fn at(s: &Surface, x: u32, y: u32) -> [u8; 3] {
    let i = (y * s.width + x) as usize * CHANNELS;

    [s.pixels[i], s.pixels[i + 1], s.pixels[i + 2]]
}

fn ink() -> [u8; 3] {
    [INK.r, INK.g, INK.b]
}

#[test]
fn the_page_is_150_dpi_over_paper() {
    let s = render(&doc(Vec::new())).unwrap();

    // 96 pt = 1.3333 in = 200 px; 48 pt = 100 px.
    assert_eq!((s.width, s.height), (200, 100));
    assert_eq!(at(&s, 0, 0), [250, 250, 245]);
    assert_eq!(at(&s, 199, 99), [250, 250, 245]);
}

#[test]
fn a_rect_fills_its_pixels_and_blends_its_edge() {
    // 10..20 pt = 20.83..41.67 px across, 0..24 pt = 0..50 px down.
    let rect = Rect {
        x: 10.0,
        y: 0.0,
        w: 10.0,
        h: 24.0,
    };
    let fill = Fill {
        rgb: INK,
        opacity: 1.0,
    };
    let s = render(&doc(vec![shape(Geom::Rect(rect), Some(fill), None)])).unwrap();

    assert_eq!(at(&s, 30, 25), ink());
    assert_eq!(at(&s, 5, 25), [250, 250, 245]);
    assert_eq!(at(&s, 45, 25), [250, 250, 245]);
    assert_eq!(at(&s, 30, 60), [250, 250, 245]);

    // Pixel 20 is 0.1667 covered: 250 + (10 - 250) * 0.1667 = 210.
    let edge = at(&s, 20, 25);
    assert!((i32::from(edge[0]) - 210).abs() <= 1, "{edge:?}");
}

#[test]
fn opacity_mixes_with_what_is_below() {
    let rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 48.0,
        h: 48.0,
    };
    let fill = Fill {
        rgb: Rgb { r: 0, g: 0, b: 0 },
        opacity: 0.5,
    };
    let s = render(&doc(vec![shape(Geom::Rect(rect), Some(fill), None)])).unwrap();

    assert_eq!(at(&s, 10, 10), [125, 125, 123]);
}

#[test]
fn a_line_has_its_width_and_butt_ends() {
    // 2 pt wide = 4.17 px, from x 10 pt to 30 pt at y 12 pt (25 px).
    let line = Stroke {
        rgb: INK,
        width_pt: 2.0,
        dash: Dash::Solid,
    };
    let geom = Geom::Open(vec![(10.0, 12.0), (30.0, 12.0)]);
    let s = render(&doc(vec![shape(geom, None, Some(line))])).unwrap();

    assert_eq!(at(&s, 30, 25), ink());
    assert_eq!(at(&s, 30, 21), [250, 250, 245]);
    assert_eq!(at(&s, 30, 29), [250, 250, 245]);
    // Butt ends: nothing before 20.83 px or after 62.5 px.
    assert_eq!(at(&s, 19, 25), [250, 250, 245]);
    assert_eq!(at(&s, 64, 25), [250, 250, 245]);
}

#[test]
fn a_dotted_line_has_gaps_where_the_pattern_says() {
    // 1.25 pt wide, dotted: 1.25 on, 3.125 off = 4.375 pt = 9.11 px period; the first
    // dot is 0..2.6 px, the gap 2.6..9.11 px.
    let line = Stroke {
        rgb: INK,
        width_pt: 1.25,
        dash: Dash::Dotted,
    };
    let geom = Geom::Open(vec![(0.0, 12.0), (40.0, 12.0)]);
    let s = render(&doc(vec![shape(geom, None, Some(line))])).unwrap();

    assert_eq!(at(&s, 1, 25), ink());
    assert_eq!(at(&s, 6, 25), [250, 250, 245]);
    assert_eq!(at(&s, 10, 25), ink());
}

#[test]
fn a_corner_is_round() {
    let line = Stroke {
        rgb: INK,
        width_pt: 12.0,
        dash: Dash::Solid,
    };
    let geom = Geom::Open(vec![(10.0, 30.0), (30.0, 30.0), (30.0, 10.0)]);
    let s = render(&doc(vec![shape(geom, None, Some(line))])).unwrap();

    // The outer corner of a mitre would be at (36, 36) pt = (75, 75) px; round stays in.
    assert_eq!(at(&s, 74, 74), [250, 250, 245]);
    assert_eq!(at(&s, 62, 62), ink());
}

#[test]
fn a_circle_is_where_its_centre_and_radius_say() {
    let fill = Fill {
        rgb: INK,
        opacity: 1.0,
    };
    let geom = Geom::Circle {
        center: (24.0, 24.0),
        radius: 12.0,
    };
    let s = render(&doc(vec![shape(geom, Some(fill), None)])).unwrap();

    // Centre (50, 50) px, radius 25 px.
    assert_eq!(at(&s, 50, 50), ink());
    assert_eq!(at(&s, 70, 50), ink());
    assert_eq!(at(&s, 77, 50), [250, 250, 245]);
    assert_eq!(at(&s, 50, 23), [250, 250, 245]);
}

#[test]
fn the_plan_is_clipped_but_the_chrome_is_not() {
    let fill = Fill {
        rgb: INK,
        opacity: 1.0,
    };
    let wide = Rect {
        x: 0.0,
        y: 0.0,
        w: 96.0,
        h: 48.0,
    };
    let mut d = doc(vec![shape(Geom::Rect(wide), Some(fill), None)]);
    d.clip = Rect {
        x: 24.0,
        y: 12.0,
        w: 24.0,
        h: 12.0,
    };
    d.chrome = vec![shape(
        Geom::Rect(Rect {
            x: 72.0,
            y: 36.0,
            w: 12.0,
            h: 6.0,
        }),
        Some(fill),
        None,
    )];
    let s = render(&d).unwrap();

    assert_eq!(at(&s, 75, 37), ink());
    assert_eq!(at(&s, 40, 20), [250, 250, 245]);
    assert_eq!(at(&s, 90, 40), ink());
    assert_eq!(at(&s, 160, 80), ink());
    assert_eq!(at(&s, 190, 10), [250, 250, 245]);
}

#[test]
fn bilinear_blends_neighbours_and_holds_the_edge() {
    let image = Rgb8 {
        width: 2,
        height: 1,
        pixels: vec![0, 0, 0, 100, 200, 250],
    };

    assert_eq!(bilinear(&image, 0.5, 0.5), [0.0, 0.0, 0.0]);
    assert_eq!(bilinear(&image, 1.0, 0.5), [50.0, 100.0, 125.0]);
    assert_eq!(bilinear(&image, 1.5, 0.5), [100.0, 200.0, 250.0]);
    assert_eq!(bilinear(&image, -3.0, 9.0), [0.0, 0.0, 0.0]);
    assert_eq!(bilinear(&image, 7.0, 0.5), [100.0, 200.0, 250.0]);
}

/// Red left, blue right: 20 x 10 pt at (10, 10), turned 90° clockwise about its corner,
/// so its width runs down the page and it lies at x 0..10 pt, y 10..30 pt.
fn picture(opacity: f64) -> Prim {
    let bytes = crate::png_write::encode(2, 1, &[255, 0, 0, 0, 0, 255], RESOLUTION_DPI);

    Prim::Image {
        class: "t".into(),
        at: (10.0, 10.0),
        width_pt: 20.0,
        height_pt: 10.0,
        rotation_deg: 90.0,
        opacity,
        picture: std::sync::Arc::new(Picture::parse("t.png", &bytes).unwrap()),
    }
}

#[test]
fn a_picture_is_turned_about_its_corner() {
    let s = render(&doc(vec![picture(1.0)])).unwrap();

    // Pixels at 5 pt across; 15 pt and 25 pt down: the red half, then the blue.
    let [r, g, b] = at(&s, 10, 31);
    assert!(r > 240 && g < 15 && b < 15, "{r} {g} {b}");
    let [r, g, b] = at(&s, 10, 52);
    assert!(r < 15 && g < 15 && b > 240, "{r} {g} {b}");
    assert_eq!(at(&s, 30, 31), [250, 250, 245]);
    assert_eq!(at(&s, 10, 70), [250, 250, 245]);
    assert_eq!(at(&s, 10, 15), [250, 250, 245]);
}

fn text(rotation_deg: f64) -> Prim {
    Prim::Text {
        class: "t".into(),
        rotation_deg,
        at: (10.0, 10.0),
        anchor: Anchor::Start,
        size_pt: 10.0,
        weight: Weight::Bold,
        rgb: INK,
        text: "HHHHH".into(),
    }
}

/// Whether any pixel of the box (page points) is not paper.
fn inked(s: &Surface, (x0, y0, x1, y1): (f64, f64, f64, f64)) -> bool {
    let px = RESOLUTION_DPI / PT_PER_INCH;
    let range = |a: f64, b: f64| (a * px) as u32..(b * px) as u32;

    range(y0, y1).any(|y| range(x0, x1).any(|x| at(s, x, y) != [250, 250, 245]))
}

/// Clockwise a quarter: the line runs down from its start and its tops point right.
#[test]
fn a_turned_text_runs_down_the_page() {
    let turned = render(&doc(vec![text(90.0)])).unwrap();
    let flat = render(&doc(vec![text(0.0)])).unwrap();
    let below = (11.0, 25.0, 15.0, 35.0);
    let right = (30.0, 4.0, 40.0, 9.0);
    assert!(inked(&turned, below) && !inked(&turned, right));
    assert!(!inked(&flat, below) && inked(&flat, right));
}

#[test]
fn a_picture_with_opacity_shows_the_paper_through() {
    let s = render(&doc(vec![picture(0.5)])).unwrap();
    let [r, g, b] = at(&s, 10, 31);

    assert!(r >= 250 && (g as i32 - 125).abs() <= 4 && (b as i32 - 122).abs() <= 4);
}

#[test]
fn a_picture_that_cannot_be_decoded_is_an_error() {
    let jpeg = [
        0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x11, 0x08, 0x00, 0x14, 0x00, 0x1E, 0x03, 0, 0, 0, 0, 0, 0,
        0, 0, 0,
    ];
    let broken = Prim::Image {
        class: "t".into(),
        at: (0.0, 0.0),
        width_pt: 10.0,
        height_pt: 10.0,
        rotation_deg: 0.0,
        opacity: 1.0,
        picture: std::sync::Arc::new(Picture::parse("t.jpg", &jpeg).unwrap()),
    };

    assert!(matches!(
        render(&doc(vec![broken])),
        Err(ExportError::Image { .. })
    ));
}

/// Coordinates a hand-edited project can carry: far away, and past what a double holds.
const FAR_PT: [f64; 7] = [1e6, 1e12, 1e300, 1e307, f64::MAX, f64::INFINITY, f64::NAN];
const FAR_FINITE_PT: [f64; 3] = [1e6, 1e12, 1e300];
const FAR_BUDGET: std::time::Duration = std::time::Duration::from_secs(5);

/// Whether the coordinate is still a number once scaled to pixels.
fn fits(far: f64) -> bool {
    (far * (RESOLUTION_DPI / PT_PER_INCH)).is_finite()
}

fn timed(prims: Vec<Prim>) -> Surface {
    let start = std::time::Instant::now();
    let s = render(&doc(prims)).unwrap();

    assert!(start.elapsed() < FAR_BUDGET, "took {:?}", start.elapsed());

    s
}

fn line(dash: Dash) -> Stroke {
    Stroke {
        rgb: INK,
        width_pt: 2.0,
        dash,
    }
}

#[test]
fn a_dashed_path_far_outside_renders_fast_and_in_phase() {
    for far in FAR_PT {
        let geom = Geom::Open(vec![(10.0, 12.0), (far, 12.0)]);
        let s = timed(vec![shape(geom, None, Some(line(Dash::Dashed)))]);

        // 12 pt on from 10 pt = 20.83..45.83 px, then 6 pt (12.5 px) off.
        let drawn = fits(far);
        assert_eq!(at(&s, 30, 25) == ink(), drawn, "{far}");
        assert_eq!(at(&s, 50, 25), [250, 250, 245], "{far}");
    }
}

#[test]
fn a_path_is_cut_at_a_point_that_is_not_finite() {
    for far in [1e308, f64::NAN, f64::INFINITY] {
        let geom = Geom::Open(vec![
            (4.0, 12.0),
            (20.0, 12.0),
            (far, 12.0),
            (70.0, 12.0),
            (90.0, 12.0),
        ]);
        let s = timed(vec![shape(geom, None, Some(line(Dash::Solid)))]);

        // 20 pt = 41.7 px and 70 pt = 145.8 px; 50 pt (104 px) lies in the gap.
        assert_eq!(at(&s, 20, 25), ink(), "{far}");
        assert_eq!(at(&s, 104, 25), [250, 250, 245], "{far}");
        assert_eq!(at(&s, 160, 25), ink(), "{far}");
    }
}

#[test]
fn a_fill_is_made_of_the_finite_points() {
    let fill = Fill {
        rgb: INK,
        opacity: 1.0,
    };
    let geom = Geom::Closed(vec![
        (4.0, 4.0),
        (90.0, 4.0),
        (90.0, 44.0),
        (f64::NAN, 44.0),
        (4.0, 24.0),
    ]);
    let s = timed(vec![shape(geom, Some(fill), None)]);

    // 85 pt, 40 pt lies inside once the closing edge (4, 24) to (90, 44) is there.
    assert_eq!(at(&s, 177, 83), ink());
}

#[test]
fn a_dashed_path_across_the_page_from_far_away_shows() {
    for far in FAR_FINITE_PT {
        let geom = Geom::Open(vec![(-far, 12.0), (far, 12.0)]);
        let s = timed(vec![shape(geom, None, Some(line(Dash::Dashed)))]);

        let inked = (0..s.width).filter(|x| at(&s, *x, 25) == ink()).count();
        assert!(inked > 0 && inked < s.width as usize, "{far}: {inked}");
    }
}

#[test]
fn a_solid_path_far_outside_renders_fast() {
    for far in FAR_PT {
        let geom = Geom::Open(vec![(-far, 12.0), (far, 12.0)]);
        let s = timed(vec![shape(geom, None, Some(line(Dash::Solid)))]);

        let drawn = fits(far);
        assert_eq!(at(&s, 30, 25) == ink(), drawn, "{far}");
    }
}

#[test]
fn a_huge_fill_covers_the_page_or_nothing() {
    let fill = Fill {
        rgb: INK,
        opacity: 1.0,
    };
    for far in FAR_PT {
        let rect = Rect {
            x: -far,
            y: -far,
            w: 2.0 * far,
            h: 2.0 * far,
        };
        let s = timed(vec![shape(Geom::Rect(rect), Some(fill), None)]);
        let drawn = fits(far);
        assert_eq!(at(&s, 30, 25) == ink(), drawn, "{far}");

        let ring = Geom::Closed(vec![(-far, -far), (far, -far), (far, far), (-far, far)]);
        timed(vec![shape(ring, Some(fill), Some(line(Dash::Dotted)))]);
    }
}

#[test]
fn a_huge_circle_renders_fast() {
    let fill = Fill {
        rgb: INK,
        opacity: 1.0,
    };
    for far in FAR_PT {
        let geom = Geom::Circle {
            center: (48.0, 24.0),
            radius: far,
        };
        timed(vec![shape(geom, Some(fill), Some(line(Dash::Dashed)))]);
    }
}
