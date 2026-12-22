//! The VFX sheet (LH-126): which shots and points it has, the boxes, and the rows that run over.
#![allow(clippy::unwrap_used)]

use klappe_model::{FloorPlan, Shot, ShotSize, Vfx};
use klappe_stellprobe::{DisplayList, ShotOrder};

use crate::canvas::{Geom, Prim, Sheet};
use crate::palette::palette;
use crate::{vfx_sheet, Orientation, Page, Paper, ShotTexts, Texts, Theme, VfxTexts};

const TITLE: &str = "Szene 14 · Wachraum · Plan A";
const BOX: &str = "vfx-box";
const DONE: &str = "vfx-box done";
const DASH: &str = "\u{2013}";
/// The least width of the effect and the note column, and a cell's padding.
const MIN_COLUMN_PT: f64 = 120.0;
const CELL_PAD_PT: f64 = 2.5;

fn points(names: &[(&str, &str)]) -> Vec<(String, String)> {
    names
        .iter()
        .map(|(id, name)| ((*id).into(), (*name).into()))
        .collect()
}

fn page(orientation: Orientation, points: Vec<(String, String)>) -> Page {
    let texts = Texts {
        figure: "Figur".into(),
        camera: "Kamera".into(),
        light: "Licht".into(),
        axis: "Achse".into(),
        path: "Weg".into(),
        mark: "Mark".into(),
        arrival: "Arrival".into(),
        departure: "Departure".into(),
        drawing: Default::default(),
        unit: "m".into(),
        decimal_separator: ',',
        poses: Default::default(),
        shots: ShotTexts {
            title: "Shotliste".into(),
            columns: crate::ShotColumns {
                number: "Nummer".into(),
                note: "Notiz".into(),
                ..Default::default()
            },
            vfx: VfxTexts {
                title: "VFX-Checkliste".into(),
                effect: "Effekt".into(),
                column: "VFX".into(),
                open: "offen".into(),
                done: "erledigt".into(),
                points,
            },
            ..Default::default()
        },
        lamps: crate::page::LampTexts::default(),
    };

    Page::new(Paper::A4, orientation, TITLE, texts)
}

fn shot(n: usize, vfx: Vfx) -> Shot {
    Shot {
        size: ShotSize::Wide,
        vfx,
        ..Shot::new(format!("s{n}"), format!("14.{n}"), "a", 0.0, 2.5)
    }
}

fn vfx(effect: &str, needs: &[&str], done: &[&str]) -> Vfx {
    Vfx {
        effect: effect.into(),
        needs: needs.iter().map(|s| (*s).into()).collect(),
        done: done.iter().map(|s| (*s).into()).collect(),
    }
}

fn plan(shots: Vec<Shot>) -> FloorPlan {
    let mut plan = FloorPlan::new("a", "Plan A");
    plan.shots = shots;

    plan
}

fn sheets_of(plan: &FloorPlan, page: &Page) -> Vec<Sheet> {
    let pal = palette(Theme::Light).unwrap();

    vfx_sheet::sheets(plan, page, pal, ShotOrder::Cut)
}

fn texts(sheet: &Sheet) -> Vec<&str> {
    sheet
        .prims
        .iter()
        .filter_map(|p| match p {
            Prim::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

/// How many shapes of `class` the sheet draws, and how many of them are filled.
fn shapes(sheet: &Sheet, class: &str) -> usize {
    sheet
        .prims
        .iter()
        .filter(|p| matches!(p, Prim::Shape { class: c, .. } if c == class))
        .count()
}

fn count(sheet: &Sheet, text: &str) -> usize {
    texts(sheet).iter().filter(|t| **t == text).count()
}

fn filled(sheet: &Sheet) -> usize {
    sheet
        .prims
        .iter()
        .filter(|p| matches!(p, Prim::Shape { fill: Some(_), class, .. } if class.starts_with(BOX)))
        .count()
}

fn standard() -> Vec<(String, String)> {
    points(&[("a", "Alpha"), ("b", "Beta"), ("c", "Gamma")])
}

#[test]
fn a_scene_without_vfx_shots_has_no_sheet() {
    let plan = plan(vec![shot(1, Vfx::default()), shot(2, Vfx::default())]);

    assert!(sheets_of(&plan, &page(Orientation::Portrait, standard())).is_empty());
}

/// A shot with an effect or a need has a row, in the list's order; one with neither has none.
#[test]
fn only_the_vfx_shots_are_rows() {
    let plan = plan(vec![
        shot(1, vfx("Nebel", &[], &[])),
        shot(2, Vfx::default()),
        shot(3, vfx("", &["a"], &[])),
    ]);

    let sheets = sheets_of(&plan, &page(Orientation::Portrait, standard()));
    let shown = texts(&sheets[0]);

    assert_eq!(sheets.len(), 1);
    assert!(
        shown.contains(&"14.1") && shown.contains(&"14.3"),
        "{shown:?}"
    );
    assert!(!shown.contains(&"14.2"), "{shown:?}");
    assert!(shown.contains(&"Nebel"));
    assert!(shown.contains(&TITLE) || shown.iter().any(|t| t.ends_with("VFX-Checkliste")));
}

/// One column for each point that a shot of the scene needs, in the checklist's order; the
/// effect, the number and the notes have a head too.
#[test]
fn the_columns_are_the_points_a_shot_needs() {
    let plan = plan(vec![
        shot(1, vfx("Nebel", &["c"], &[])),
        shot(2, vfx("Rauch", &["a"], &[])),
    ]);

    let sheets = sheets_of(&plan, &page(Orientation::Portrait, standard()));
    let heads: Vec<&str> = texts(&sheets[0])
        .into_iter()
        .filter(|t| ["Alpha", "Beta", "Gamma"].contains(t))
        .collect();

    assert_eq!(heads, ["Alpha", "Gamma"]);
    for head in ["Nummer", "Effekt", "Notiz"] {
        assert_eq!(count(&sheets[0], head), 1, "{head}");
    }
}

/// A needed point is an empty box, a done one a filled box, a point the shot does not need a
/// dash.
#[test]
fn boxes_are_empty_filled_or_a_dash() {
    let plan = plan(vec![
        shot(1, vfx("Nebel", &["a", "c"], &["a"])),
        shot(2, vfx("Rauch", &["c"], &[])),
    ]);

    let sheets = sheets_of(&plan, &page(Orientation::Portrait, standard()));
    let sheet = &sheets[0];

    assert_eq!(shapes(sheet, BOX), 2, "empty boxes");
    assert_eq!(shapes(sheet, DONE), 1, "done boxes");
    assert_eq!(filled(sheet), 1);
    assert_eq!(count(sheet, DASH), 1, "shot 14.2 does not need Alpha");
}

/// An effect without needs is a row of dashes only.
#[test]
fn an_effect_alone_is_a_row_of_dashes() {
    let plan = plan(vec![
        shot(1, vfx("Nebel", &["a"], &[])),
        shot(2, vfx("Funken", &[], &[])),
    ]);

    let sheets = sheets_of(&plan, &page(Orientation::Portrait, standard()));

    assert_eq!(count(&sheets[0], DASH), 1);
    assert_eq!(shapes(&sheets[0], BOX), 1);
}

/// More rows than a sheet holds go on a next sheet, with the title and the head again.
#[test]
fn rows_that_run_over_repeat_the_head() {
    let shots = (1..=80)
        .map(|n| shot(n, vfx("Nebel", &["a"], &[])))
        .collect();
    let plan = plan(shots);

    let sheets = sheets_of(&plan, &page(Orientation::Portrait, standard()));

    assert!(sheets.len() > 1, "{} sheets", sheets.len());
    for sheet in &sheets {
        for head in ["Nummer", "Effekt", "Alpha", "Notiz"] {
            assert_eq!(count(sheet, head), 1, "{head}");
        }
        assert!(texts(sheet).iter().any(|t| t.contains("VFX-Checkliste")));
    }
    let rows: usize = sheets.iter().map(|s| shapes(s, BOX)).sum();
    assert_eq!(rows, 80);
}

/// All ten points of the standard list fit upright on A4: nothing leaves the sheet.
#[test]
fn ten_points_fit_a_portrait_sheet() {
    let ids: Vec<String> = (1..=10).map(|n| format!("p{n}")).collect();
    let names: Vec<(String, String)> = ids
        .iter()
        .map(|id| (id.clone(), format!("Objektiv- und Kameradaten {id}")))
        .collect();
    let needs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let plan = plan(vec![shot(
        1,
        vfx("Ein langer Effekt, der umbricht", &needs, &[]),
    )]);

    let page = page(Orientation::Portrait, names);
    let sheets = sheets_of(&plan, &page);
    let sheet = &sheets[0];

    assert_eq!(shapes(sheet, BOX), 10);
    for prim in &sheet.prims {
        let (x, y) = match prim {
            Prim::Text { at, .. } => *at,
            Prim::Shape {
                geom: Geom::Rect(r),
                ..
            } => (r.x + r.w, r.y + r.h),
            _ => continue,
        };
        assert!(
            (0.0..=sheet.width_pt).contains(&x) && (0.0..=sheet.height_pt).contains(&y),
            "{prim:?} lies off the sheet"
        );
    }
}

/// A page whose margins leave no room has no sheet, and no error.
#[test]
fn a_page_without_room_has_no_sheet() {
    let plan = plan(vec![shot(1, vfx("Nebel", &["a"], &[]))]);
    let mut page = page(Orientation::Portrait, standard());
    page.margin_mm = 200.0;

    assert!(sheets_of(&plan, &page).is_empty());
}

/// The sheet's title is the page's, ` · ` and the VFX title; without one the page's alone.
#[test]
fn the_title_follows_the_page_title() {
    let plan = plan(vec![shot(1, vfx("Nebel", &["a"], &[]))]);
    let mut page = page(Orientation::Portrait, standard());

    let titled = sheets_of(&plan, &page);
    page.texts.shots.vfx.title = String::new();
    let bare = sheets_of(&plan, &page);

    assert!(texts(&titled[0]).contains(&"Szene 14 · Wachraum · Plan A · VFX-Checkliste"));
    assert!(texts(&bare[0]).contains(&TITLE));
}

/// The sheet follows the plan page's paper and orientation.
#[test]
fn the_sheet_has_the_pages_orientation() {
    let plan = plan(vec![shot(1, vfx("Nebel", &["a"], &[]))]);

    let portrait = sheets_of(&plan, &page(Orientation::Portrait, standard()));
    let landscape = sheets_of(&plan, &page(Orientation::Landscape, standard()));

    assert!(portrait[0].height_pt > portrait[0].width_pt);
    assert!(landscape[0].width_pt > landscape[0].height_pt);
}

fn list() -> DisplayList {
    DisplayList {
        lamps: Vec::new(),
        items: Vec::new(),
        width_m: 20.0,
        depth_m: 13.0,
    }
}

/// In the PDF the sheet comes after the plan and the shot list.
#[test]
fn the_pdf_has_the_sheet_after_plan_and_list() {
    let with = plan(vec![shot(1, vfx("Nebel", &["a"], &[]))]);
    let without = plan(vec![shot(1, Vfx::default())]);
    let page = page(Orientation::Portrait, standard());
    let pages = |plan: &FloorPlan| {
        let bytes =
            crate::pdf_with_shots(&list(), &page, Theme::Light, plan, ShotOrder::Cut).unwrap();

        String::from_utf8_lossy(&bytes)
            .matches("/Type /Page /")
            .count()
    };

    assert_eq!(pages(&without), 2, "plan and shot list");
    assert_eq!(pages(&with), 3, "plan, shot list and VFX sheet");
}

/// A need on a point the list lacks asks for nothing: no row, no sheet.
#[test]
fn a_need_the_list_lacks_has_no_sheet() {
    let plan = plan(vec![shot(1, vfx("", &["alt"], &[]))]);

    assert!(sheets_of(&plan, &page(Orientation::Portrait, standard())).is_empty());
}

fn twenty() -> Vec<(String, String)> {
    (1..=20)
        .map(|n| {
            (
                format!("p{n}"),
                format!("Objektiv- und Kameradaten Nummer {n}"),
            )
        })
        .collect()
}

/// More point columns than the page holds go on further sheets, each with the title, the shot
/// and effect columns and the notes again; every point is printed on one of them.
#[test]
fn points_that_do_not_fit_spread_over_sheets() {
    let names = twenty();
    let needs: Vec<&str> = names.iter().map(|(id, _)| id.as_str()).collect();
    let plan = plan(vec![
        shot(1, vfx("Nebel", &needs, &[])),
        shot(2, vfx("Rauch", &needs[..3], &needs[..1])),
    ]);

    let sheets = sheets_of(&plan, &page(Orientation::Portrait, names.clone()));

    assert!(sheets.len() > 1, "{} sheets", sheets.len());
    for (i, sheet) in sheets.iter().enumerate() {
        for head in ["Nummer", "Effekt", "Notiz", "14.1", "14.2"] {
            assert_eq!(count(sheet, head), 1, "sheet {i}: {head}");
        }
        let title = format!("VFX-Checkliste ({}/{})", i + 1, sheets.len());
        assert!(texts(sheet).iter().any(|t| t.contains(&title)), "{title}");
    }
    let boxes: usize = sheets
        .iter()
        .map(|s| shapes(s, BOX) + shapes(s, DONE))
        .sum();
    assert_eq!(boxes, 20 + 3);
}

/// A name that does not fit two turned lines ends in an ellipsis, not silently short.
#[test]
fn a_cut_name_ends_in_an_ellipsis() {
    let long = "Sehr langer Name eines Punktes der Checkliste mit vielen Wörtern darin \
                die nicht in zwei Zeilen passen sondern weit darüber hinaus gehen";
    let plan = plan(vec![shot(1, vfx("Nebel", &["a"], &[]))]);
    let page = page(Orientation::Portrait, points(&[("a", long)]));

    let sheets = sheets_of(&plan, &page);

    assert!(texts(&sheets[0]).iter().any(|t| t.ends_with('\u{2026}')));
}

/// Every sheet has room to write in both the effect and the note column (#428).
#[test]
fn effect_and_notes_are_each_wide_enough() {
    // Names of two lines: the widest point columns, as of "14 points on A4 upright".
    let ids: Vec<String> = (1..=14).map(|n| format!("p{n}")).collect();
    let names = ids
        .iter()
        .map(|id| (id.clone(), format!("Objektiv- und Kameradaten {id}")))
        .collect();
    let needs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let plan = plan(vec![shot(1, vfx("Nebel", &needs, &[]))]);

    let sheets = sheets_of(&plan, &page(Orientation::Portrait, names));

    for sheet in &sheets {
        let x = |name: &str| {
            sheet
                .prims
                .iter()
                .find_map(|p| match p {
                    Prim::Text { at, text, .. } if text == name => Some(at.0),
                    _ => None,
                })
                .unwrap()
        };
        // The boxes' middles are the point columns' middles.
        let middles: Vec<f64> = sheet
            .prims
            .iter()
            .filter_map(|p| match p {
                Prim::Shape {
                    geom: Geom::Rect(r),
                    ..
                } => Some(r.x + r.w / 2.0),
                _ => None,
            })
            .collect();
        let point = middles[1] - middles[0];
        let margin = x("Nummer") - CELL_PAD_PT;

        let effect = middles[0] - point / 2.0 - (x("Effekt") - CELL_PAD_PT);
        assert!(effect >= MIN_COLUMN_PT, "effect {effect}");
        let note = sheet.width_pt - margin - (x("Notiz") - CELL_PAD_PT);
        assert!(note >= MIN_COLUMN_PT, "note {note}");
    }
}

/// "(2/3)" counts the sheets, also those one group of points runs over (#428).
#[test]
fn every_sheet_has_its_own_number() {
    let shots = (1..=80)
        .map(|n| shot(n, vfx("Nebel", &["a"], &[])))
        .collect();
    let plan = plan(shots);

    let sheets = sheets_of(&plan, &page(Orientation::Portrait, standard()));

    assert!(sheets.len() > 1, "{} sheets", sheets.len());
    for (i, sheet) in sheets.iter().enumerate() {
        let title = format!("VFX-Checkliste ({}/{})", i + 1, sheets.len());
        assert!(texts(sheet).iter().any(|t| t.contains(&title)), "{title}");
    }
}
