//! What Klappe shows of the data from the set (E-19, `unterwegs/vfx/`): per shot, per shooting
//! day and the configuration it sets for the phones.

use serde::Serialize;

/// A file of `unterwegs/vfx/` that was not read, and why, worded in the language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SetFault {
    /// The file's device id.
    pub device: String,
    pub text: String,
}

/// What the set recorded for one shot of the plan (LF-73): its link is the shot's id.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SetShot {
    pub shot_id: String,
    pub takes: usize,
    /// Shooting days with a take of the shot.
    pub days: usize,
    /// The newest take's slate, `12/4 T3`; empty without a take.
    pub last_slate: String,
    /// When the newest take was shot, `2026-12-08 14:20` in the offset it was written in.
    pub last_time: String,
    /// A setup of the shot answered `hdri` with yes.
    pub hdri: bool,
    /// Labels of the splats of the takes of the shot, `S1`, in order.
    pub splats: Vec<String>,
}

/// One shooting day of the data sheet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SetDay {
    pub id: String,
    pub name: String,
    /// `2026-12-08`.
    pub date: String,
    pub takes: usize,
    pub splats: usize,
    /// Takes, splats and the day itself that have a gap (LF-51).
    pub open_points: usize,
}

/// A checklist point of a shot that the set data says is done, but the plan does not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SetDone {
    pub shot_id: String,
    pub point: String,
    /// The point's name in the language.
    pub name: String,
}

/// Everything the set data shows, read afresh from the files.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SetView {
    /// There is a data sheet at all (a phone or Klappe wrote one).
    pub present: bool,
    pub shots: Vec<SetShot>,
    pub days: Vec<SetDay>,
    pub suggestions: Vec<SetDone>,
    pub faults: Vec<SetFault>,
}

/// A field of the template, worded in the language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SetField {
    pub id: String,
    /// `day`, `take`, `new_setup`, `splat`.
    pub level: String,
    pub label: String,
    /// `check`, `yes_no`, `text`, `number`, `choice`, `lens`, `filter`, `time`, `distance`.
    pub kind: String,
    pub kind_text: String,
    pub enabled: bool,
    pub required: bool,
    pub carry: bool,
    pub export_key: String,
    pub suggestions: Vec<String>,
    /// Only a field of the project's own can be removed.
    pub own: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SetLens {
    pub id: String,
    pub name: String,
    pub focal_mm: Option<f64>,
    /// `spherical`, `anamorphic_133`, `anamorphic_2`, `custom_squeeze`.
    pub optics: String,
    pub squeeze: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SetFilter {
    pub id: String,
    pub name: String,
    pub strengths: Vec<String>,
}

/// A deleted field, lens or filter that can come back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SetGone {
    /// `field`, `lens`, `filter`.
    pub kind: String,
    pub key: String,
    pub name: String,
}

/// What Klappe sets for the phones: the field template, lenses and filters.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct SetConfig {
    pub present: bool,
    pub fields: Vec<SetField>,
    pub lenses: Vec<SetLens>,
    pub filters: Vec<SetFilter>,
    pub gone: Vec<SetGone>,
    pub faults: Vec<SetFault>,
}
