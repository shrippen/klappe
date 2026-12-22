//! The viewfinder's data without window, files, clock or system (ARCHITECTURE.md): the
//! saved stills, the project's camera format, their rules and the device file as YAML
//! (FORMAT.md, "Sucher", E-30).

mod edit;
mod error;
mod formats;
mod io;
mod merge;
mod model;

pub use edit::NewStill;
pub use error::SucherError;
pub use formats::{presets, DEFAULT_FORMAT};
pub use io::{device_yaml, read_device};
// What every module shares, passed on so a user of the viewfinder's data needs one crate.
pub use klappe_unterwegs::device_file;
pub use klappe_unterwegs::{Deleted, DeviceId, Entity, Mark, Now, Reg, SetError, Stamp};
pub use merge::merge;
pub use model::{Format, Frame, Position, Sheet, Still, DEVICE_FOLDER, SCHEMA};

#[cfg(test)]
mod tests;
