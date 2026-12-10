//! The standard template (LF-14, LF-20, LF-31, LF-42). Labels are catalogue keys
//! `vfx.field.<id>`; the order of the Take fields is that of the example in Lastenheft 6.1.

use klappe_unterwegs::{DeviceId, Mark, Reg};
use uuid::Uuid;

use crate::model::{Filter, FilterSpec};
use crate::template::{ChoiceOption, Field, FieldId, Kind, Label, Level, Template};

/// The filters of a new project and their strengths (LF-48); a filter without any is used
/// without one.
const STANDARD_FILTERS: [(&str, &[&str]); 3] = [
    ("ND", &["0.3", "0.6", "0.9", "1.2", "1.5", "1.8"]),
    ("Black Pro-Mist", &["1/8", "1/4", "1/2", "1"]),
    ("Pol", &[]),
];

/// Gap between two orders, so a user field fits in between.
const ORDER_STEP: u32 = 10;

fn field(id: &str, level: Level, kind: Kind, key: &str) -> Field {
    Field {
        id: FieldId::new(id),
        level,
        label: Label::Key(format!("vfx.field.{id}")),
        kind,
        order: 0,
        enabled: true,
        carry: level == Level::Take,
        required: false,
        condition: None,
        export_key: key.to_string(),
        suggestions: Vec::new(),
        born: Mark::ZERO,
        at: Mark::ZERO,
        deleted: Reg::zero(None),
    }
}

impl Field {
    fn required(mut self) -> Self {
        self.required = true;

        self
    }

    /// A field of version 1 that stays off until the project wants it.
    fn off(mut self) -> Self {
        self.enabled = false;

        self
    }

    /// Preset values offered as chips (LF-46), in their stored form.
    fn suggest(mut self, values: &[&str]) -> Self {
        self.suggestions = values.iter().map(|v| (*v).to_string()).collect();

        self
    }

    fn fresh(mut self) -> Self {
        self.carry = false;

        self
    }

    fn when(mut self, condition: &str) -> Self {
        self.condition = Some(FieldId::new(condition));

        self
    }
}

fn number(unit: Option<&str>) -> Kind {
    Kind::Number {
        unit: unit.map(str::to_string),
    }
}

fn choice(group: &str, values: &[&str]) -> Kind {
    let options = values
        .iter()
        .map(|v| ChoiceOption {
            value: (*v).to_string(),
            label: Label::Key(format!("vfx.choice.{group}.{v}")),
        })
        .collect();

    Kind::Choice { options }
}

const ISO: [&str; 7] = ["100", "200", "400", "800", "1600", "3200", "6400"];
const KELVIN: [&str; 5] = ["2700", "3200", "4300", "5600", "6500"];
const FPS: [&str; 8] = ["23.976", "24", "25", "30", "48", "50", "60", "120"];
const SHUTTER: [&str; 5] = ["45°", "90°", "172.8°", "180°", "360°"];
const APERTURE: [&str; 8] = ["1.4", "2", "2.8", "4", "5.6", "8", "11", "16"];

fn take_fields() -> Vec<Field> {
    let t = Level::Take;

    vec![
        field("iso", t, number(None), "hero.iso")
            .required()
            .suggest(&ISO),
        field("kelvin", t, number(Some("K")), "hero.weissabgleich_k")
            .required()
            .suggest(&KELVIN),
        field("fps", t, number(Some("fps")), "hero.fps")
            .required()
            .suggest(&FPS),
        field("shutter", t, Kind::Text, "hero.shutter")
            .required()
            .suggest(&SHUTTER),
        field("lens", t, Kind::Lens, "objektiv").required(),
        field("aperture", t, number(Some("f/")), "objektiv.blende")
            .required()
            .suggest(&APERTURE),
        field("filter", t, Kind::Filter, "filter"),
        field("tripod", t, Kind::Check, "kamera.stativ"),
        field("height", t, number(Some("cm")), "kamera.hoehe_cm")
            .required()
            .when("tripod"),
        field("osmo", t, Kind::Check, "witness.lief"),
        field("focus_start", t, Kind::Distance, "fokus.start"),
        field("focus_end", t, Kind::Distance, "fokus.ende"),
        field(
            "ring",
            t,
            choice("ring", &["band", "graviert"]),
            "fokusring.art",
        ),
        field("pattern", t, Kind::Check, "muster.drin"),
    ]
}

/// Version 1's take fields, off.
fn take_fields_v1() -> Vec<Field> {
    let t = Level::Take;

    vec![
        field("hero_profile", t, Kind::Text, "hero.farbraum").off(),
        field("osmo_profile", t, Kind::Text, "witness.farbraum").off(),
        field(
            "ring_diameter",
            t,
            number(Some("mm")),
            "fokusring.durchmesser_mm",
        )
        .off(),
        field("ring_stroke", t, number(Some("mm")), "fokusring.strich_mm").off(),
        field(
            "ring_carrier",
            t,
            choice("carrier", &["tape", "papier"]),
            "fokusring.traeger",
        )
        .off(),
        field("osmo_fixed", t, Kind::Check, "witness.fest_am_rig").off(),
        field("ring_whole", t, Kind::Check, "fokusring.ganz_im_bildkreis").off(),
        field(
            "movement",
            t,
            choice("movement", &["hand", "gimbal", "dolly", "kran", "schwenk"]),
            "kamera.bewegung",
        )
        .off(),
        field(
            "osmo_lens",
            t,
            choice("osmo_lens", &["vorne", "hinten"]),
            "fokusring.osmo_objektiv",
        )
        .off(),
        field("ring_sweep", t, Kind::Check, "fokusring.sweep").off(),
        field("ring_klecks", t, Kind::Check, "fokusring.in_klecks").off(),
        field("clap", t, Kind::Check, "haken.klappe_hoerbar")
            .off()
            .fresh(),
        field("useful", t, Kind::Check, "haken.brauchbar")
            .off()
            .fresh(),
        field("pattern_from", t, number(Some("s")), "muster.von_s")
            .off()
            .fresh(),
        field("pattern_to", t, number(Some("s")), "muster.bis_s")
            .off()
            .fresh(),
        field("offset", t, number(Some("s")), "versatz_s")
            .off()
            .fresh(),
        field("vfx_tasks", t, Kind::Text, "vfx").off().fresh(),
        field("note", t, Kind::Text, "notizen").off().fresh(),
    ]
}

fn take_all() -> Vec<Field> {
    let mut fields = take_fields();
    fields.extend(take_fields_v1());

    fields
}

fn setup_fields() -> Vec<Field> {
    let n = Level::NewSetup;

    vec![
        field("hdri", n, Kind::YesNo, "einstellung_neu.hdri"),
        // Version 1, off.
        field("hdri_position", n, Kind::Text, "hdri.position").off(),
        field("hdri_height", n, number(Some("cm")), "hdri.hoehe_cm").off(),
        field("hdri_iso", n, number(None), "hdri.iso").off(),
        field("hdri_kelvin", n, number(Some("K")), "hdri.weissabgleich_k").off(),
        field("hdri_count", n, number(None), "hdri.anzahl").off(),
        field("hdri_times", n, Kind::Text, "hdri.belichtungszeiten").off(),
        field("hdri_first", n, Kind::Text, "hdri.datei_erste").off(),
        field("hdri_last", n, Kind::Text, "hdri.datei_letzte").off(),
        field("hdri_time", n, Kind::Time, "hdri.uhrzeit").off(),
        field("camera_body", n, Kind::Text, "kamera.modell").off(),
        field("resolution", n, Kind::Text, "hero.aufloesung").off(),
        field("hdri_fixed", n, Kind::Check, "hdri.iso_wb_fest").off(),
        field("hdri_colorcard", n, Kind::Check, "hdri.farbtafel").off(),
        field("setup_note", n, Kind::Text, "notiz_einstellung").off(),
    ]
}

fn splat_fields() -> Vec<Field> {
    let s = Level::Splat;

    vec![
        field(
            "splat_pattern",
            s,
            Kind::Check,
            "erinnerung.kalibriermuster",
        ),
        field("splat_colorcard", s, Kind::Check, "erinnerung.farbtafel"),
        field("splat_light", s, Kind::Check, "erinnerung.licht_wie_dreh"),
        field("splat_distometer", s, Kind::Check, "erinnerung.distometer"),
        field("splat_osmo", s, Kind::Check, "erinnerung.osmo"),
        field("splat_nikon", s, Kind::Check, "erinnerung.nikon"),
    ]
}

/// Version 1's after-shoot list, off.
fn day_fields() -> Vec<Field> {
    let d = Level::Day;

    vec![
        field("after_folders", d, Kind::Check, "nachher.ordner").off(),
        field("after_backup", d, Kind::Check, "nachher.sicherung").off(),
        field("after_clean_plate", d, Kind::Check, "nachher.clean_plate").off(),
        field(
            "after_clean_plate_clip",
            d,
            Kind::Text,
            "nachher.clean_plate_clip",
        )
        .off(),
    ]
}

impl Template {
    pub fn standard() -> Self {
        let mut fields = Vec::new();
        for group in [day_fields(), take_all(), setup_fields(), splat_fields()] {
            for (n, mut f) in group.into_iter().enumerate() {
                f.order = (n as u32 + 1) * ORDER_STEP;
                fields.push(f);
            }
        }

        let mut template = Self { fields };
        template.normalize();

        template
    }
}

impl Template {
    /// The standard filter list: older than every edit and in the order of the list, so it
    /// reads the same on every device.
    pub(crate) fn standard_filters() -> Vec<Filter> {
        let mut filters = Vec::new();
        for (n, (name, strengths)) in STANDARD_FILTERS.iter().enumerate() {
            let spec = FilterSpec {
                name: (*name).to_string(),
                strengths: strengths.iter().map(|s| (*s).to_string()).collect(),
            };
            filters.push(Filter {
                id: Uuid::new_v4(),
                born: Mark::new(0, n as u32 + 1, DeviceId::ZERO),
                spec: Reg::new(spec, Mark::ZERO),
                deleted: Reg::zero(None),
            });
        }

        filters
    }
}
