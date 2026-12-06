//! The data: one `Sheet` document per project with flat lists, each entity pointing to its
//! parent by id. The device holds a list of sheets (`merge_projects`).
//!
//! ```text
//! Sheet (project: id, born, name, deleted)
//!  ├─ template  fields per level (what is asked)
//!  ├─ lenses    lens list
//!  ├─ filters   filter list (name, strengths)
//!  ├─ days      Drehtag                 values (Level::Day)
//!  ├─ takes     Take (day_id)           slate, time, values (Level::Take)
//!  ├─ setups    SetupAnswers (day_id)   picture + setup, values (Level::NewSetup)
//!  ├─ splats    Splat (day_id)          S<n>, room, light, values (Level::Splat)
//!  ├─ media     Media (owner)           photo of a take or splat, voice note of a take
//!  (every entity and field: deleted, a register; deleted entries are hidden, not removed)
//! ```
//! Every value that two devices can change is a `Reg`: the value and the mark of its last
//! change, so `merge` can join two copies (LF-61). Field names are English snake_case in the
//! stored YAML (the app's own data).

use std::collections::BTreeMap;

use jiff::civil::{time, Date, Time};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::distance::Unit;
use crate::error::VfxError;
use crate::mark::{Mark, Now, Reg};
use crate::stamp::Stamp;
use crate::template::{Template, Values};

/// Version of the stored data and the backup (NF-09, LF-61). 5 adds the shot of a setup
/// (LF-73), 6 the splat of a take (LF-17), 7 focus as a distance (LF-14, LF-18), 8 the
/// media of takes and splats.
pub const SCHEMA: u32 = 8;
/// The oldest version still read: 4 lacks the shot, 4 and 5 the splat of a take, which read
/// as none, 4 to 7 the media, which read as an empty list. The data sheet is in use on set, so its data from before is kept.
pub const MIN_SCHEMA: u32 = 4;
/// Version written into `datenblatt.json`. 3 adds the `media` list of `datenblatt.json`.
pub const EXPORT_SCHEMA: u32 = 3;

const DEFAULT_SCAN_GAP_H: f64 = 2.0;
const DEFAULT_DAY_START_H: i8 = 6;
const DEFAULT_DAY_END_H: i8 = 20;

/// What the sheet holds by id: used by lookups and the merge.
pub trait Entity {
    fn id(&self) -> Uuid;

    /// The mark of the entity's creation.
    fn born(&self) -> Mark;

    /// The mark of the deletion, `None` for an entry that is not deleted. A deleted entry is
    /// hidden, not removed (LF-63).
    fn deleted(&self) -> Option<Mark>;

    fn is_deleted(&self) -> bool {
        self.deleted().is_some()
    }
}

/// Whether an entry is deleted: the mark of the deletion, or `None`. Deleting and restoring
/// are changes with a mark like any other, the later wins.
pub type Deleted = Reg<Option<Mark>>;

/// The entries this one was joined into (LF-05): a set of edges, each with the mark of the
/// join. It only grows, never shrinks: joining cannot be undone, and two devices that joined
/// different entries both count (union on merge, so the join is commutative, idempotent and
/// associative). Entries linked by edges, in either direction, are one; see `joined/mod.rs`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Belongs(BTreeMap<Uuid, Mark>);

impl Belongs {
    /// Adds the edge to `to`; an edge that is there keeps its earlier mark.
    pub(crate) fn add(&mut self, to: Uuid, at: Mark) {
        let mark = self.0.get(&to).map_or(at, |old| (*old).min(at));
        self.0.insert(to, mark);
    }

    /// The entries this one is joined into.
    pub(crate) fn links(&self) -> Vec<Uuid> {
        self.0.keys().copied().collect()
    }

    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The union of the edges.
    pub(crate) fn join(&self, other: &Self) -> Self {
        let mut out = self.clone();
        for (to, at) in &other.0 {
            out.add(*to, *at);
        }

        out
    }

    pub(crate) fn marks(&self) -> impl Iterator<Item = Mark> + '_ {
        self.0.values().copied()
    }
}

/// One project with all it holds (LF-01). Its id is random (v4): the same name made on two
/// devices is two projects (LF-05).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sheet {
    pub schema: u32,
    pub id: Uuid,
    pub born: Mark,
    pub deleted: Deleted,
    #[serde(default)]
    pub belongs: Belongs,
    pub project: Reg<String>,
    pub settings: Reg<Settings>,
    pub template: Template,
    pub lenses: Vec<Lens>,
    /// Absent in older stored data.
    #[serde(default)]
    pub filters: Vec<Filter>,
    pub days: Vec<Day>,
    pub takes: Vec<Take>,
    pub splats: Vec<Splat>,
    pub setups: Vec<SetupAnswers>,
    /// Absent before schema 8.
    #[serde(default)]
    pub media: Vec<Media>,
}

impl Sheet {
    /// A new project with the standard template, born at `now`.
    pub fn new(project: &str, now: Now) -> Self {
        Self {
            schema: SCHEMA,
            id: Uuid::new_v4(),
            born: now.mark,
            deleted: Reg::zero(None),
            belongs: Belongs::default(),
            project: Reg::new(project.to_string(), now.mark),
            settings: Reg::zero(Settings::default()),
            template: Template::standard(),
            lenses: Vec::new(),
            filters: Template::standard_filters(),
            days: Vec::new(),
            takes: Vec::new(),
            splats: Vec::new(),
            setups: Vec::new(),
            media: Vec::new(),
        }
    }
}

/// Adjustable values (LF-32).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    /// Largest allowed gap between the last splat and a take, in hours.
    pub scan_gap_h: f64,
    /// Daylight window `[day_start, day_end)` in local time.
    pub day_start: Time,
    pub day_end: Time,
    /// The unit new focus distances are entered in (LF-14); none before schema 7 is m.
    #[serde(default)]
    pub focus_unit: Unit,
    /// The name of the project's first shooting day; later days count on from the newest.
    #[serde(default = "default_first_day")]
    pub first_day: String,
}

/// Names offered for the first shooting day (DT = Drehtag, SD = shooting day). A project may
/// use any name that ends in a digit; the default is the first.
pub const DAY_PRESETS: &[&str] = &["DT01", "Tag 01", "Day 01", "SD01", "D01"];

fn default_first_day() -> String {
    DAY_PRESETS[0].to_string()
}

impl Settings {
    /// The span is a number of hours of 0 or more; the first day's name ends in a digit.
    pub fn validate(&self) -> Result<(), VfxError> {
        if !self.scan_gap_h.is_finite() || self.scan_gap_h < 0.0 {
            return Err(VfxError::BadSpan);
        }

        let name = self.first_day.trim();
        if name.is_empty() || !name.ends_with(|c: char| c.is_ascii_digit()) {
            return Err(VfxError::BadDayName);
        }

        Ok(())
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            scan_gap_h: DEFAULT_SCAN_GAP_H,
            day_start: time(DEFAULT_DAY_START_H, 0, 0, 0),
            day_end: time(DEFAULT_DAY_END_H, 0, 0, 0),
            focus_unit: Unit::M,
            first_day: default_first_day(),
        }
    }
}

/// Drehtag. Its id is random: the same name made on two devices is two days (LF-05).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Day {
    pub id: Uuid,
    pub born: Mark,
    /// Shooting day name, e.g. `DT05`.
    pub name: Reg<String>,
    pub date: Reg<Date>,
    pub values: Values,
    pub deleted: Deleted,
    #[serde(default)]
    pub belongs: Belongs,
}

/// The slate (Klappe). Picture and setup are text: "12", "4A".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slate {
    pub picture: String,
    pub setup: String,
    pub take: u32,
}

impl Slate {
    /// A slate as typed (LF-10): the picture takes letters and digits and is stored in capitals
    /// (`12a` is `12A`); for the setup see `setup_input`.
    pub fn from_input(picture: &str, setup: &str, take: u32) -> Result<Slate, VfxError> {
        let picture = picture.trim();
        if picture.is_empty() || !picture.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err(VfxError::BadSlate);
        }

        Ok(Slate {
            picture: picture.to_ascii_uppercase(),
            setup: Self::setup_input(setup)?,
            take,
        })
    }

    /// A setup number as typed: digits only, stored without leading zeros (`04` is `4`).
    pub fn setup_input(setup: &str) -> Result<String, VfxError> {
        let setup = setup.trim();
        if setup.is_empty() || !setup.chars().all(|c| c.is_ascii_digit()) {
            return Err(VfxError::BadSlate);
        }

        let zeros = setup.trim_start_matches('0');

        Ok(if zeros.is_empty() { "0" } else { zeros }.to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Take {
    pub id: Uuid,
    pub born: Mark,
    pub day_id: Uuid,
    pub slate: Reg<Slate>,
    pub time: Reg<Stamp>,
    pub values: Values,
    pub deleted: Deleted,
    /// The splat the take belongs to (LF-17), by id; none in data before schema 6.
    #[serde(default = "no_splat")]
    pub splat: Reg<Option<Uuid>>,
}

/// The answers of the "new setup" level, shared by all takes of a day + picture + setup.
/// Its id comes from those three (`SetupAnswers::make_id`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SetupAnswers {
    pub id: Uuid,
    pub born: Mark,
    pub day_id: Uuid,
    pub picture: String,
    pub setup: String,
    pub values: Values,
    /// The shot all takes of the setup belong to (LF-73); none in data of schema 4.
    #[serde(default = "no_shot")]
    pub shot: Reg<Option<ShotRef>>,
}

/// The shot of a setup (LF-73, E-23): one of the Klappe project's plan, or, when the plan
/// lacks it (the unforeseen on set), free text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShotRef {
    /// Klappe's id of the shot, stable through renumbering; `None` for free text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// What is shown and exported: the shot's number as chosen (`12.3`), or the free text.
    pub number: String,
}

fn no_shot() -> Reg<Option<ShotRef>> {
    Reg::zero(None)
}

fn no_splat() -> Reg<Option<Uuid>> {
    Reg::zero(None)
}

impl SetupAnswers {
    pub fn make_id(day_id: Uuid, picture: &str, setup: &str) -> Uuid {
        Uuid::new_v5(&day_id, format!("{picture}\0{setup}").as_bytes())
    }
}

/// An area scan for the Gaussian splat; its slate is `S<number>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Splat {
    pub id: Uuid,
    pub born: Mark,
    pub day_id: Uuid,
    pub number: u32,
    pub room: Reg<String>,
    pub light: Reg<String>,
    pub time: Reg<Option<Stamp>>,
    pub values: Values,
    pub deleted: Deleted,
}

impl Splat {
    /// `S3`.
    pub fn label(&self) -> String {
        format!("S{}", self.number)
    }
}

/// What a medium is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    /// A reference photo of a take or a splat.
    Photo,
    /// A voice note on a take.
    Voice,
}

const PHOTO_EXT: &str = "jpg";
const VOICE_EXT: &str = "m4a";

impl MediaKind {
    /// The extension of the file, which is not stored: it follows from the kind.
    pub fn ext(&self) -> &'static str {
        match self {
            MediaKind::Photo => PHOTO_EXT,
            MediaKind::Voice => VOICE_EXT,
        }
    }
}

/// A photo or voice note of a take or splat. Only the entry is data here; the file is
/// `<id>.<ext>` on the device named by `born` (FORMAT.md, "Daten vom Set").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Media {
    pub id: Uuid,
    /// Its `device()` holds the file and uploads it.
    pub born: Mark,
    /// The id of the take or splat it belongs to.
    pub owner: Uuid,
    pub kind: MediaKind,
    pub deleted: Deleted,
}

/// Lens optics (LF-44).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Optics {
    Spherical,
    Anamorphic133,
    Anamorphic2,
    /// The squeeze is the lens's own `squeeze` value.
    CustomSqueeze,
}

impl Optics {
    pub const ALL: [Optics; 4] = [
        Optics::Spherical,
        Optics::Anamorphic133,
        Optics::Anamorphic2,
        Optics::CustomSqueeze,
    ];

    pub fn key(&self) -> &'static str {
        match self {
            Optics::Spherical => "vfx.optics.spherical",
            Optics::Anamorphic133 => "vfx.optics.anamorphic_133",
            Optics::Anamorphic2 => "vfx.optics.anamorphic_2",
            Optics::CustomSqueeze => "vfx.optics.custom_squeeze",
        }
    }

    /// Squeeze factor; `own` is used for `CustomSqueeze`. `None` for spherical.
    pub fn squeeze(&self, own: Option<f64>) -> Option<f64> {
        match self {
            Optics::Spherical => None,
            Optics::Anamorphic133 => Some(1.33),
            Optics::Anamorphic2 => Some(2.0),
            Optics::CustomSqueeze => own,
        }
    }
}

/// What a lens is: one register, so two devices' edits of a lens do not mix.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LensSpec {
    pub name: String,
    pub focal_mm: Option<f64>,
    pub optics: Optics,
    pub squeeze: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lens {
    pub id: Uuid,
    pub born: Mark,
    pub spec: Reg<LensSpec>,
    pub deleted: Deleted,
}

/// What a filter is (LF-48): one register, so two devices' edits of a filter do not mix. A
/// filter without strengths (a polariser) is used without one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilterSpec {
    pub name: String,
    pub strengths: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Filter {
    pub id: Uuid,
    pub born: Mark,
    pub spec: Reg<FilterSpec>,
    pub deleted: Deleted,
}

macro_rules! entity {
    ($($kind:ty => $deleted:ident),*) => {$(
        impl Entity for $kind {
            fn id(&self) -> Uuid {
                self.id
            }

            fn born(&self) -> Mark {
                self.born
            }

            fn deleted(&self) -> Option<Mark> {
                entity!(@deleted self, $deleted)
            }
        }
    )*};
    (@deleted $this:ident, yes) => {
        $this.deleted.v
    };
    (@deleted $this:ident, no) => {
        None
    };
}

entity!(Sheet => yes, Day => yes, Take => yes, Splat => yes, Lens => yes, Filter => yes, Media => yes, SetupAnswers => no);
