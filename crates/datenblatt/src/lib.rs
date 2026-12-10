//! The VFX data sheet without window, files, clock or system (ARCHITECTURE.md): its data,
//! the per-project field template, its rules and the export formats as bytes. Texts are
//! keys only; the catalogue is in `services`.

mod distance;
mod error;
mod export;
mod joined;
mod keys;
mod lookup;
mod merge;
mod model;
mod projects;
mod rules;
mod standard;
mod template;
mod value;

pub use distance::{Distance, Reach, Unit};
pub use error::VfxError;
pub use export::{
    backup_json, check_schema, day_folder, day_json, day_zip, day_zip_stem, device_file,
    device_yaml, drehtag_yaml, read_device, restore, splat_yaml, take_yaml, takes_csv, DayZip,
    DEVICE_FOLDER,
};
pub use jiff::civil::{Date, Time};
pub use joined::{join_projects, project_offers, read_as_one, view_ids, write_back};
pub use keys::all_keys;
// What every module shares, passed on so a user of the data sheet needs one crate.
pub use klappe_unterwegs::{
    clean_name, same_name, Belongs, Deleted, DeviceId, Entity, Mark, Now, Reg, SetError, Stamp,
};
pub use merge::{merge, merge_projects};
pub use model::{
    Day, Filter, FilterSpec, Lens, LensSpec, Media, MediaKind, Optics, Settings, SetupAnswers,
    Sheet, ShotRef, Slate, Splat, Take, DAY_PRESETS, EXPORT_SCHEMA, MIN_SCHEMA, SCHEMA,
};
pub use projects::{find_project, replace_projects, Added};
pub use rules::{
    default_date, EntityKind, FieldEdit, FilterEdit, Gap, GapKind, GoneMedia, LensEdit,
    LightWarning, Open, SplatEdit, Step, Target, TrashEntry, TrashKind, TrashName,
};
pub use template::{ChoiceOption, Field, FieldId, Kind, Label, Level, Template, Values};
pub use value::{FilterUse, Value};

#[cfg(test)]
mod tests;
