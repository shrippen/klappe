//! Rules and exports through the public API.

use std::sync::atomic::{AtomicI64, Ordering};

use jiff::civil::date;
use serde_json::{json, Value as Json};
use uuid::Uuid;

use crate::*;

mod days;
mod device_file;
mod device_pins;
mod devices;
mod edit;
mod export;
mod export_media;
mod export_three;
mod fields;
mod filters;
mod focus;
mod join_days;
mod join_filters;
mod join_sheets;
mod keys;
mod media;
mod merge;
mod order;
mod replicas;
use replicas::{undelete, undelete_field};
mod rules;
mod shot;
mod splat_take;
mod trash;

const STAMP_A: &str = "2026-12-03T21:30:00+01:00";
/// The name of the project the exports are made for.
const PROJECT: &str = "Mythos Wartburg";
const TAKE_TIME: &str = "2026-12-03T22:13:00+01:00";

fn stamp(text: &str) -> Stamp {
    text.parse().unwrap()
}

/// Marks of the single-sheet tests: one device, every call later than the one before, so
/// the order things were made in is the order of the calls.
static CLOCK: AtomicI64 = AtomicI64::new(1);

/// The moment of an edit at `text`.
fn at(text: &str) -> Now {
    let secs = CLOCK.fetch_add(1, Ordering::Relaxed);

    Now {
        stamp: stamp(text),
        mark: Mark::new(secs, 0, DeviceId::new(1)),
    }
}

/// A new sheet made at `STAMP_A`.
fn new_sheet() -> Sheet {
    Sheet::new(at(STAMP_A))
}

fn id(name: &str) -> FieldId {
    FieldId::new(name)
}

/// A sheet with the standard template, one day DT05 and the two lenses.
struct Fx {
    sheet: Sheet,
    day: Uuid,
    sirui: Uuid,
    nikkor: Uuid,
}

fn fixture() -> Fx {
    let now = at(STAMP_A);
    let mut sheet = new_sheet();
    let day = sheet.add_day("DT05", now).unwrap().id();
    sheet.days[0].date.v = date(2026, 12, 3);

    let sirui = sheet.add_lens("SIRUI 75 mm 1,33x", now);
    let edit = LensEdit {
        focal_mm: Some(Some(75.0)),
        optics: Some(Optics::Anamorphic133),
        ..LensEdit::default()
    };
    sheet.edit_lens(sirui, edit, now).unwrap();
    let nikkor = sheet.add_lens("Nikkor 35 mm", now);
    let edit = LensEdit {
        focal_mm: Some(Some(35.0)),
        ..LensEdit::default()
    };
    sheet.edit_lens(nikkor, edit, now).unwrap();

    Fx {
        sheet,
        day,
        sirui,
        nikkor,
    }
}

/// A source with no files.
fn no_media(_: &Media) -> Option<Vec<u8>> {
    None
}

/// The ZIP of a day whose media have no files.
fn zip_of(sheet: &Sheet, day: Uuid) -> Vec<u8> {
    day_zip(PROJECT, sheet, day, &no_media, None).unwrap().bytes
}

fn slate(picture: &str, setup: &str, take: u32) -> Slate {
    Slate {
        picture: picture.to_string(),
        setup: setup.to_string(),
        take,
    }
}

fn set(sheet: &mut Sheet, kind: EntityKind, entity: Uuid, field: &str, value: Json) {
    sheet
        .set_value(kind, entity, &id(field), &value, at(STAMP_A))
        .unwrap();
}

/// The take of Lastenheft 6.1 (12 / 4 / 3) with every standard value filled.
fn spec_sheet() -> (Fx, Uuid) {
    let mut fx = fixture();
    let sheet = &mut fx.sheet;
    let take = sheet
        .add_take(fx.day, slate("12", "4", 3), at(STAMP_A))
        .unwrap();
    sheet
        .set_take_time(take, stamp(TAKE_TIME), at(STAMP_A))
        .unwrap();

    let values = [
        ("iso", json!(800)),
        ("kelvin", json!(3200)),
        ("fps", json!(25)),
        ("shutter", json!("180°")),
        ("lens", json!(fx.sirui.to_string())),
        ("aperture", json!(2.8)),
        (
            "filter",
            json!([
                filters::entry(sheet, "ND", Some("0.6")),
                filters::entry(sheet, "Pol", None)
            ]),
        ),
        ("tripod", json!(true)),
        ("height", json!(142)),
        ("osmo", json!(true)),
        ("focus_start", json!({"reach": 2.4, "unit": "m"})),
        ("focus_end", json!({"reach": 1.1, "unit": "m"})),
        ("ring", json!("band")),
        ("pattern", json!(true)),
    ];
    for (field, value) in values {
        set(sheet, EntityKind::Take, take, field, value);
    }
    let setup = sheet.answers_of(sheet.take(take).unwrap()).unwrap().id;
    set(sheet, EntityKind::Setup, setup, "hdri", json!(true));

    (fx, take)
}
